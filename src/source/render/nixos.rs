//! NixOS 二进制缓存与频道源配置渲染。

use std::path::Path;

use crate::errors::{Error, Result};
use crate::mirror::Endpoint;
use crate::source::change::FileChange;
use crate::source::files;
use crate::system::SystemInfo;

const NIX_CONF: &str = "/etc/nix/nix.conf";
const OFFICIAL_CACHE: &str = "https://cache.nixos.org/";
const OFFICIAL_CHANNELS: &str = "https://nixos.org/channels";

/// 生成 NixOS 换源计划。
pub fn plan(_sys: &SystemInfo, endpoint: &Endpoint, root: &Path) -> Result<Vec<FileChange>> {
    let existing = files::read_existing(root, NIX_CONF).unwrap_or_default();
    let substituters = if endpoint.official {
        format!("substituters = {OFFICIAL_CACHE}")
    } else {
        format!(
            "substituters = {}/store {OFFICIAL_CACHE}",
            endpoint.main_url()
        )
    };
    let content = replace_or_append(&existing, "substituters", &substituters);
    Ok(vec![FileChange::new(NIX_CONF, content)])
}

/// 生成切换 NixOS 频道需要执行的命令。
pub fn commands(sys: &SystemInfo, endpoint: &Endpoint) -> Result<Vec<Vec<String>>> {
    if sys.version_id.is_empty() {
        return Err(Error::unsupported(format!(
            "cannot determine version for NixOS {}",
            sys.codename
        )));
    }
    let channel_base = if endpoint.official {
        OFFICIAL_CHANNELS.to_string()
    } else {
        endpoint.main_url()
    };
    let url = format!("{channel_base}/nixos-{}", sys.version_id);
    Ok(vec![
        vec![
            "nix-channel".to_string(),
            "--add".to_string(),
            url,
            "nixos".to_string(),
        ],
        vec!["nix-channel".to_string(), "--update".to_string()],
    ])
}

fn replace_or_append(content: &str, key: &str, new_line: &str) -> String {
    let mut found = false;
    let mut lines: Vec<String> = content
        .lines()
        .map(|line| {
            if line.trim_start().starts_with(key) {
                found = true;
                new_line.to_string()
            } else {
                line.to_string()
            }
        })
        .collect();
    if !found {
        lines.push(new_line.to_string());
    }
    let mut result = lines.join("\n");
    result.push('\n');
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mirror::{Protocol, build_endpoint, official_endpoint};
    use crate::system::{Arch, Distro};

    fn nixos() -> SystemInfo {
        SystemInfo {
            distro: Distro::NixOS,
            name: "NixOS".to_string(),
            version_id: "25.11".to_string(),
            version_major: 25,
            codename: "xantusia".to_string(),
            ubuntu_codename: None,
            debian_codename: None,
            arch: Arch::X86_64,
            board: String::new(),
            pkg_arch: String::new(),
        }
    }

    #[test]
    fn rewrites_substituters_and_keeps_other_settings() {
        let input =
            "experimental-features = nix-command flakes\nsubstituters = https://cache.nixos.org/\n";
        let output = replace_or_append(
            input,
            "substituters",
            "substituters = https://mirrors.tuna.tsinghua.edu.cn/nix-channels/store https://cache.nixos.org/",
        );
        assert_eq!(output.matches("substituters").count(), 1);
        assert!(output.contains("experimental-features = nix-command flakes"));
    }

    #[test]
    fn builds_mirror_and_official_commands() {
        let sys = nixos();
        let mirror = build_endpoint(&sys, "mirrors.ustc.edu.cn", Protocol::Https);
        let mirror_commands = commands(&sys, &mirror).expect("commands");
        assert_eq!(
            mirror_commands[0][2],
            "https://mirrors.ustc.edu.cn/nix-channels/nixos-25.11"
        );
        assert_eq!(mirror_commands[1], vec!["nix-channel", "--update"]);

        let official = official_endpoint(&sys, Protocol::Https);
        let changes = plan(&sys, &official, Path::new("/nonexistent-root")).expect("plan");
        assert!(
            changes[0]
                .content
                .contains("substituters = https://cache.nixos.org/")
        );
        let official_commands = commands(&sys, &official).expect("commands");
        assert_eq!(
            official_commands[0][2],
            "https://nixos.org/channels/nixos-25.11"
        );
    }
}
