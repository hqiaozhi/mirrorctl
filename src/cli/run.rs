//! 命令分发与自动换源流程。

use std::path::Path;
use std::time::Duration;

use crate::cli::args::{Cli, Command, SwitchOptions, TuiArgs};
use crate::errors::{Error, Result};
use crate::logger;
use crate::mirror::{
    Endpoint, Group, Protocol, build_endpoint, fastest, mirrors, official_endpoint, probe_all,
    probe_paths,
};
use crate::source::{ApplyOptions, SwitchPlan, apply, build_plan, ensure_root};
use crate::system::{SystemInfo, detect};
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

fn run_auto(options: &SwitchOptions) -> Result<()> {
    if options.mirror.is_some() && options.official {
        return Err(Error::Input(
            "--mirror and --official cannot be used together".to_string(),
        ));
    }
    let (group, protocol) = parse_common(&options.group, &options.protocol)?;
    let root = options.root.as_path();
    let sys = detect(root)?;
    logger::info(&format!("detected system: {}", sys.summary()));
    let endpoint = choose_endpoint(&sys, options, group, protocol)?;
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
    group: Group,
    protocol: Protocol,
) -> Result<Endpoint> {
    if options.official {
        return Ok(official_endpoint(sys, protocol));
    }
    if let Some(host) = &options.mirror {
        if host.trim().is_empty() {
            return Err(Error::Input("--mirror must not be empty".to_string()));
        }
        return Ok(build_endpoint(sys, host, protocol));
    }
    let candidates: Vec<String> = mirrors(group)
        .iter()
        .map(|mirror| mirror.host.to_string())
        .collect();
    logger::info(&format!(
        "testing {} mirrors in group '{}'...",
        candidates.len(),
        group.label()
    ));
    let results = probe_all(&candidates, |host| probe_paths(sys, host), PROBE_TIMEOUT);
    let best = fastest(&results).ok_or_else(|| {
        Error::NoMirror(format!(
            "no reachable mirror found in group '{}'",
            group.label()
        ))
    })?;
    let score = best.total_ms.or(best.latency_ms).unwrap_or(0);
    logger::info(&format!("fastest mirror: {} ({score} ms)", best.host));
    Ok(build_endpoint(sys, &best.host, protocol))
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
}
