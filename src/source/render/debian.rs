//! Debian 系（Debian/Ubuntu/Zorin/Kali/Deepin/openKylin）apt 源换源计划。

use std::path::Path;

use crate::errors::{Error, Result};
use crate::mirror::Endpoint;
use crate::mirror::debian_major;
use crate::source::change::FileChange;
use crate::source::files;
use crate::source::render::debian_spec::{
    AptSpec, HEADER, debian_components, debian_security_suite, debian_suites, ubuntu_spec,
};
use crate::system::{Distro, SystemInfo};

pub const SOURCES_LIST: &str = "/etc/apt/sources.list";
const DEBIAN_SOURCES: &str = "/etc/apt/sources.list.d/debian.sources";
const UBUNTU_SOURCES: &str = "/etc/apt/sources.list.d/ubuntu.sources";

/// Debian 系发行版的换源计划。
pub fn plan(sys: &SystemInfo, endpoint: &Endpoint, root: &Path) -> Result<Vec<FileChange>> {
    if sys.distro == Distro::LinuxMint {
        return super::mint::plan(sys, endpoint, root);
    }
    let spec = apt_spec(sys, endpoint)?;
    let (target, deb822) = match sys.distro {
        Distro::Debian if files::exists(root, DEBIAN_SOURCES) => (DEBIAN_SOURCES, true),
        Distro::Ubuntu if files::exists(root, UBUNTU_SOURCES) => (UBUNTU_SOURCES, true),
        _ => (SOURCES_LIST, false),
    };
    let content = if deb822 {
        spec.render_deb822()
    } else {
        spec.render_one_line()
    };
    let mut changes = vec![FileChange::new(target, content)];
    if target != SOURCES_LIST {
        if let Some(existing) = files::read_existing(root, SOURCES_LIST) {
            if files::has_active_lines(&existing) {
                changes.push(FileChange::new(
                    SOURCES_LIST,
                    format!("{HEADER}\n# Sources are managed in /etc/apt/sources.list.d/\n"),
                ));
            }
        }
    }
    Ok(changes)
}

fn apt_spec(sys: &SystemInfo, endpoint: &Endpoint) -> Result<AptSpec> {
    let codename = require_codename(sys)?;
    let url = endpoint.main_url();
    match sys.distro {
        Distro::Debian => {
            let security_suite = if codename == "sid" {
                None
            } else {
                debian_security_suite(&codename)
            };
            Ok(AptSpec {
                url,
                security_url: Some(endpoint.security_url()),
                suites: debian_suites(&codename),
                security_suite,
                disabled_suites: Vec::new(),
                components: debian_components(debian_major(sys)).to_string(),
                signed_by: "/usr/share/keyrings/debian-archive-keyring.gpg".to_string(),
            })
        }
        Distro::Ubuntu | Distro::Zorin => {
            Ok(ubuntu_spec(&url, &endpoint.security_url(), &codename))
        }
        Distro::Kali => Ok(AptSpec {
            url,
            security_url: None,
            suites: vec![codename],
            security_suite: None,
            disabled_suites: Vec::new(),
            components: "main contrib non-free non-free-firmware".to_string(),
            signed_by: "/usr/share/keyrings/kali-archive-keyring.gpg".to_string(),
        }),
        Distro::Deepin => Ok(AptSpec {
            url,
            security_url: None,
            suites: vec![codename],
            security_suite: None,
            disabled_suites: Vec::new(),
            components: if sys.version_major >= 25 {
                "main commercial community"
            } else {
                "main contrib non-free"
            }
            .to_string(),
            signed_by: "/usr/share/keyrings/deepin-archive-keyring.gpg".to_string(),
        }),
        Distro::OpenKylin => Ok(AptSpec {
            url,
            security_url: None,
            suites: vec![
                codename.clone(),
                format!("{codename}-security"),
                format!("{codename}-updates"),
            ],
            security_suite: None,
            disabled_suites: Vec::new(),
            components: "main cross pty".to_string(),
            signed_by: "/etc/apt/trusted.gpg.d/openkylin-archive-keyring.gpg".to_string(),
        }),
        other => Err(Error::unsupported(format!(
            "unsupported apt distribution: {}",
            other.display_name()
        ))),
    }
}

fn require_codename(sys: &SystemInfo) -> Result<String> {
    if sys.codename.is_empty() {
        return Err(Error::unsupported(format!(
            "cannot determine codename for {} {}",
            sys.distro.display_name(),
            sys.version_id
        )));
    }
    Ok(sys.codename.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mirror::{Protocol, build_endpoint};
    use crate::system::{Arch, Distro};

    fn debian(major: u32, codename: &str) -> SystemInfo {
        SystemInfo {
            distro: Distro::Debian,
            name: "Debian".to_string(),
            version_id: major.to_string(),
            version_major: major,
            codename: codename.to_string(),
            ubuntu_codename: None,
            debian_codename: None,
            arch: Arch::X86_64,
            board: String::new(),
            pkg_arch: String::new(),
        }
    }

    #[test]
    fn debian_bookworm_one_line_contains_updates_backports_and_security() {
        let sys = debian(12, "bookworm");
        let endpoint = build_endpoint(&sys, "mirrors.aliyun.com", Protocol::Https);
        let changes = plan(&sys, &endpoint, Path::new("/nonexistent-root")).expect("plan");
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].path, SOURCES_LIST);
        let content = &changes[0].content;
        assert!(content.contains("deb https://mirrors.aliyun.com/debian/ bookworm main contrib non-free non-free-firmware"));
        assert!(content.contains("deb https://mirrors.aliyun.com/debian/ bookworm-backports main contrib non-free non-free-firmware"));
        assert!(content.contains(
            "deb https://mirrors.aliyun.com/debian-security/ bookworm-security main contrib non-free non-free-firmware"
        ));
    }

    #[test]
    fn debian_buster_security_uses_codename_suite() {
        let sys = debian(10, "buster");
        let endpoint = build_endpoint(&sys, "mirrors.ustc.edu.cn", Protocol::Https);
        let changes = plan(&sys, &endpoint, Path::new("/nonexistent-root")).expect("plan");
        let content = &changes[0].content;
        assert!(content.contains("deb https://mirrors.ustc.edu.cn/debian-archive/debian-security/ buster main contrib non-free"));
    }

    #[test]
    fn ubuntu_deb822_detected_from_existing_file() {
        let root = std::env::temp_dir().join(format!("mirrorctl-deb822-{}", std::process::id()));
        std::fs::create_dir_all(root.join("etc/apt/sources.list.d")).expect("mkdir");
        std::fs::write(
            root.join("etc/apt/sources.list"),
            "deb http://archive.ubuntu.com/ubuntu noble main\n",
        )
        .expect("write sources.list");
        std::fs::write(root.join("etc/apt/sources.list.d/ubuntu.sources"), "old")
            .expect("write ubuntu.sources");
        let sys = SystemInfo {
            distro: Distro::Ubuntu,
            name: "Ubuntu".to_string(),
            version_id: "24.04".to_string(),
            version_major: 24,
            codename: "noble".to_string(),
            ubuntu_codename: None,
            debian_codename: None,
            arch: Arch::X86_64,
            board: String::new(),
            pkg_arch: String::new(),
        };
        let endpoint = build_endpoint(&sys, "mirrors.aliyun.com", Protocol::Https);
        let changes = plan(&sys, &endpoint, &root).expect("plan");
        assert_eq!(changes.len(), 2);
        assert_eq!(changes[0].path, UBUNTU_SOURCES);
        assert!(changes[0].content.contains("Types: deb"));
        assert!(
            changes[0]
                .content
                .contains("Suites: noble noble-updates noble-backports")
        );
        assert!(
            changes[0]
                .content
                .contains("Components: main restricted universe multiverse")
        );
        assert_eq!(changes[1].path, SOURCES_LIST);
        assert!(!files::has_active_lines(&changes[1].content));
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn zorin_uses_ubuntu_repository_layout() {
        let sys = SystemInfo {
            distro: Distro::Zorin,
            name: "Zorin OS".to_string(),
            version_id: "18".to_string(),
            version_major: 18,
            codename: "noble".to_string(),
            ubuntu_codename: None,
            debian_codename: None,
            arch: Arch::X86_64,
            board: String::new(),
            pkg_arch: String::new(),
        };
        let endpoint = build_endpoint(&sys, "mirrors.aliyun.com", Protocol::Https);
        let changes = plan(&sys, &endpoint, Path::new("/nonexistent-root")).expect("plan");
        assert_eq!(changes[0].path, SOURCES_LIST);
        assert!(changes[0].content.contains(
            "deb https://mirrors.aliyun.com/ubuntu/ noble main restricted universe multiverse"
        ));
        assert!(changes[0].content.contains(
            "deb https://mirrors.aliyun.com/ubuntu/ noble-security main restricted universe multiverse"
        ));
    }

    #[test]
    fn openkylin_renders_security_and_updates_suites() {
        let sys = SystemInfo {
            distro: Distro::OpenKylin,
            name: "openKylin".to_string(),
            version_id: "2.0".to_string(),
            version_major: 2,
            codename: "nile".to_string(),
            ubuntu_codename: None,
            debian_codename: None,
            arch: Arch::X86_64,
            board: String::new(),
            pkg_arch: String::new(),
        };
        let endpoint = build_endpoint(&sys, "mirrors.aliyun.com", Protocol::Https);
        let changes = plan(&sys, &endpoint, Path::new("/nonexistent-root")).expect("plan");
        let content = &changes[0].content;
        assert!(content.contains("deb https://mirrors.aliyun.com/openkylin/ nile main cross pty"));
        assert!(
            content
                .contains("deb https://mirrors.aliyun.com/openkylin/ nile-security main cross pty")
        );
        assert!(
            content
                .contains("deb https://mirrors.aliyun.com/openkylin/ nile-updates main cross pty")
        );
    }
}
