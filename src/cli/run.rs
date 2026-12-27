//! 命令分发与自动换源流程。

use std::path::Path;
use std::time::Duration;

use crate::cli::args::{Cli, Command, SwitchOptions, TuiArgs};
use crate::errors::{Error, Result};
use crate::logger;
use crate::mirror::{
    Endpoint, Group, OFFICIAL, ProbeStatus, Protocol, build_endpoint, fastest, filter_http_path,
    filter_rsync_capable, find_by_id, intranet_protocol, intranet_target, measure_mirror, mirrors,
    normalize_host, official_endpoint, probe_all, probe_paths, required_base_path,
};
use crate::source::{ApplyOptions, SwitchPlan, apply, build_plan, ensure_root};
use crate::system::{CloudVendor, Distro, SystemInfo, detect, detect_cloud};
use crate::tui;

/// 单镜像测速超时时间。
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(4);

/// 进入执行流程。
pub fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Some(Command::Tui(args)) => run_tui(&args),
        None => run_auto(&cli.options),
    }
}

fn run_tui(args: &TuiArgs) -> Result<()> {
    let (group, protocol) = parse_common(&args.group, &args.protocol)?;
    tui::run(&args.root, protocol, group)
}

fn parse_common(raw_group: &str, raw_protocol: &str) -> Result<(Group, Protocol)> {
    let group = Group::parse(raw_group).ok_or_else(|| {
        Error::Input(format!(
            "invalid group '{raw_group}' (expected default, edu or abroad)"
        ))
    })?;
    let protocol = Protocol::parse(raw_protocol).ok_or_else(|| {
        Error::Input(format!(
            "invalid protocol '{raw_protocol}' (expected https or http)"
        ))
    })?;
    Ok((group, protocol))
}

fn resolve_protocol(options: &SwitchOptions) -> Result<Protocol> {
    if options.http {
        return Ok(Protocol::Http);
    }
    if options.https {
        return Ok(Protocol::Https);
    }
    match options.protocol.as_deref() {
        Some(raw) => Protocol::parse(raw).ok_or_else(|| {
            Error::Input(format!("invalid protocol '{raw}' (expected https or http)"))
        }),
        None => Ok(Protocol::Https),
    }
}

fn resolve_group(raw: Option<&str>) -> Result<Option<Group>> {
    match raw {
        None => Ok(None),
        Some(value) => Group::parse(value).map(Some).ok_or_else(|| {
            Error::Input(format!(
                "invalid group '{value}' (expected default, edu or abroad)"
            ))
        }),
    }
}

fn run_auto(options: &SwitchOptions) -> Result<()> {
    let protocol = resolve_protocol(options)?;
    if options.distros {
        print_distros();
        return Ok(());
    }
    if options.list {
        print_sources(options, protocol)?;
        return Ok(());
    }
    if options.mirror.is_some() && options.official {
        return Err(Error::Input(
            "--mirror and --official cannot be used together".to_string(),
        ));
    }
    if options.use_source.is_some() && options.official {
        return Err(Error::Input(
            "--use and --official cannot be used together".to_string(),
        ));
    }
    let group = resolve_group(options.group.as_deref())?;
    let root = options.root.as_path();
    let sys = detect(root)?;
    logger::info(&format!("detected system: {}", sys.summary()));
    let cloud = if root == Path::new("/") {
        detect_cloud()
    } else {
        None
    };
    if let Some(vendor) = cloud {
        logger::info(&format!(
            "detected cloud: {} (intranet mirror: {})",
            vendor.display_name(),
            vendor.intranet_host()
        ));
    }
    let endpoint = choose_endpoint(&sys, options, group, protocol, cloud)?;
    logger::info(&format!("selected mirror: {}", endpoint.display()));
    let plan = build_plan(&sys, &endpoint, root)?;
    if plan.changes.is_empty() {
        logger::info("source files already use the selected mirror, nothing to change");
        return Ok(());
    }
    if options.dry_run {
        print_plan(&plan);
        return Ok(());
    }
    if root == Path::new("/") {
        ensure_root()?;
    }
    let report = apply(
        &plan,
        root,
        &ApplyOptions {
            backup: !options.no_backup,
        },
    )?;
    if let Some(dir) = report.backup_dir {
        logger::info(&format!("backup saved to {}", dir.display()));
    }
    for path in report.written {
        logger::info(&format!("updated {}", path.display()));
    }
    logger::info("mirror switch completed");
    Ok(())
}

fn choose_endpoint(
    sys: &SystemInfo,
    options: &SwitchOptions,
    group: Option<Group>,
    protocol: Protocol,
    cloud: Option<CloudVendor>,
) -> Result<Endpoint> {
    if options.official {
        return Ok(official_endpoint(sys, protocol));
    }
    if let Some(id) = &options.use_source {
        let id = id.trim();
        if id.is_empty() {
            return Err(Error::Input(
                "--use requires a non-empty source id".to_string(),
            ));
        }
        if id.eq_ignore_ascii_case(OFFICIAL) {
            return Ok(official_endpoint(sys, protocol));
        }
        let mirror = find_by_id(id).ok_or_else(|| {
            Error::Input(format!(
                "unknown source id '{id}', run 'mirrorctl --list' to see available sources"
            ))
        })?;
        logger::info(&format!("using source: {} ({})", mirror.id, mirror.label));
        return Ok(mirror_endpoint(sys, mirror.host, protocol, cloud));
    }
    if let Some(host) = &options.mirror {
        if host.trim().is_empty() {
            return Err(Error::Input("--mirror must not be empty".to_string()));
        }
        return Ok(mirror_endpoint(sys, host, protocol, cloud));
    }
    // 未指定分组时只探测国内镜像（默认 + 教育网），避免探测海外源的额外耗时。
    let (mut candidates, scope) = match group {
        Some(group) => (
            mirrors(group)
                .iter()
                .map(|mirror| mirror.host.to_string())
                .collect::<Vec<_>>(),
            format!("group '{}'", group.label()),
        ),
        None => (domestic_candidates(), "domestic groups".to_string()),
    };
    if let Some(vendor) = cloud
        && matches!(group, None | Some(Group::Default))
        && !candidates.iter().any(|host| host == vendor.intranet_host())
    {
        candidates.push(vendor.intranet_host().to_string());
    }
    logger::info(&format!(
        "testing {} mirrors in {}...",
        candidates.len(),
        scope
    ));
    let mut results = probe_all(&candidates, |host| probe_paths(sys, host), PROBE_TIMEOUT);
    if sys.distro == Distro::Gentoo {
        filter_rsync_capable(&mut results, "gentoo-portage", PROBE_TIMEOUT);
    }
    if let Some(path) = required_base_path(sys) {
        filter_http_path(&mut results, &path, PROBE_TIMEOUT);
    }
    // 云厂商内网源验证可用时优先使用，否则按延迟选择最快的国内源。
    let preferred_intranet = cloud.and_then(|vendor| {
        results.iter().find(|result| {
            result.host == vendor.intranet_host() && result.status == ProbeStatus::Verified
        })
    });
    let best = preferred_intranet
        .or_else(|| fastest(&results))
        .ok_or_else(|| Error::NoMirror(format!("no reachable mirror found in {scope}")))?;
    let latency = best.latency_ms.or(best.total_ms).unwrap_or(0);
    let best_host = best.host.clone();
    let mut best_protocol = protocol;
    if let Some(vendor) = cloud
        && vendor.intranet_host() == best_host
    {
        logger::info(&format!(
            "using {} intranet mirror: {best_host} ({latency} ms)",
            vendor.display_name()
        ));
        best_protocol = intranet_protocol(vendor, protocol);
    } else {
        logger::info(&format!("fastest mirror: {best_host} ({latency} ms)"));
    }
    Ok(build_endpoint(sys, &best_host, best_protocol))
}

/// 默认自动探测的国内候选：default 与 edu 分组去重后的主机列表。
fn domestic_candidates() -> Vec<String> {
    let mut hosts = Vec::new();
    for mirror in mirrors(Group::Default).iter().chain(mirrors(Group::Edu)) {
        if !hosts.iter().any(|host| host == mirror.host) {
            hosts.push(mirror.host.to_string());
        }
    }
    hosts
}

fn mirror_endpoint(
    sys: &SystemInfo,
    host: &str,
    protocol: Protocol,
    cloud: Option<CloudVendor>,
) -> Endpoint {
    if let Some(vendor) = cloud
        && let Some((target, target_protocol)) = intranet_target(vendor, host, protocol)
    {
        let already_intranet = normalize_host(host).eq_ignore_ascii_case(vendor.intranet_host());
        if already_intranet || intranet_repo_available(sys, &target) {
            logger::info(&format!(
                "using {} intranet mirror: {target}",
                vendor.display_name()
            ));
            return build_endpoint(sys, &target, target_protocol);
        }
        logger::info(&format!(
            "intranet mirror {target} is unavailable, falling back to {host}"
        ));
    }
    build_endpoint(sys, host, protocol)
}

fn intranet_repo_available(sys: &SystemInfo, host: &str) -> bool {
    measure_mirror(host, &probe_paths(sys, host), PROBE_TIMEOUT).status == ProbeStatus::Verified
}

fn print_distros() {
    println!("{}Supported releases", pad_column("Distribution", 28));
    for distro in Distro::ALL {
        println!(
            "{}{}",
            pad_column(distro.display_name(), 28),
            distro.supported_releases()
        );
    }
}

fn print_sources(options: &SwitchOptions, protocol: Protocol) -> Result<()> {
    let selected = resolve_group(options.group.as_deref())?;
    // 非 Linux 环境无法解析发行版分支，地址退化为通用主机地址。
    let system = detect(&options.root).ok();
    let groups: Vec<Group> = match selected {
        Some(group) => vec![group],
        None => Group::all().to_vec(),
    };
    for group in groups {
        println!("{}", group.label());
        print_source_header();
        for mirror in mirrors(group) {
            let address = match &system {
                Some(sys) => build_endpoint(sys, mirror.host, protocol).main_url(),
                None => format!("{}://{}", protocol.as_str(), mirror.host),
            };
            println!(
                "{}{}{}",
                pad_column(mirror.id, 20),
                pad_column(mirror.label, 24),
                address
            );
        }
        println!();
    }
    println!("{OFFICIAL}");
    print_source_header();
    let official_address = match &system {
        Some(sys) => official_endpoint(sys, protocol).main_url(),
        None => "unavailable (system not detected)".to_string(),
    };
    println!(
        "{}{}{}",
        pad_column(OFFICIAL, 20),
        pad_column("Official", 24),
        official_address
    );
    Ok(())
}

fn print_source_header() {
    println!("{}{}ADDRESS", pad_column("ID", 20), pad_column("NAME", 24));
}

fn pad_column(text: &str, width: usize) -> String {
    let mut display_width = 0usize;
    for ch in text.chars() {
        display_width += if (ch as u32) >= 0x2E80 { 2 } else { 1 };
    }
    format!("{text}{}", " ".repeat(width.saturating_sub(display_width)))
}

fn print_plan(plan: &SwitchPlan) {
    logger::info(&format!(
        "dry-run: {} file(s) would be changed",
        plan.changes.len()
    ));
    for change in &plan.changes {
        println!("==== {} ====", change.path);
        print!("{}", change.content);
    }
    if !plan.commands.is_empty() {
        logger::info(&format!(
            "dry-run: {} command(s) would run",
            plan.commands.len()
        ));
        for command in &plan.commands {
            println!("$ {}", command.join(" "));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    fn options_from(args: &[&str]) -> SwitchOptions {
        Cli::try_parse_from(args).expect("parse cli").options
    }

    #[test]
    fn protocol_defaults_to_https() {
        assert_eq!(
            resolve_protocol(&options_from(&["mirrorctl"])).expect("protocol"),
            Protocol::Https
        );
    }

    #[test]
    fn protocol_flag_selects_http() {
        assert_eq!(
            resolve_protocol(&options_from(&["mirrorctl", "-u", "aliyun", "--http"]))
                .expect("protocol"),
            Protocol::Http
        );
    }

    #[test]
    fn protocol_flag_selects_https_and_legacy_option() {
        assert_eq!(
            resolve_protocol(&options_from(&["mirrorctl", "-u", "aliyun", "--https"]))
                .expect("protocol"),
            Protocol::Https
        );
        assert_eq!(
            resolve_protocol(&options_from(&["mirrorctl", "-p", "http"])).expect("protocol"),
            Protocol::Http
        );
    }

    #[test]
    fn pads_wide_characters() {
        assert_eq!(pad_column("ID", 6), "ID    ");
        assert_eq!(pad_column("阿里", 6), "阿里  ");
    }

    #[test]
    fn default_candidates_cover_domestic_groups_only() {
        let hosts = domestic_candidates();
        let mut unique = hosts.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(hosts.len(), unique.len());
        assert!(hosts.iter().any(|host| host == "mirrors.aliyun.com"));
        assert!(hosts.iter().any(|host| host == "mirrors.sjtug.sjtu.edu.cn"));
        assert!(!hosts.iter().any(|host| host.contains("xtom.hk")));
        assert!(!hosts.iter().any(|host| host.contains("nus.edu.sg")));
    }
}
