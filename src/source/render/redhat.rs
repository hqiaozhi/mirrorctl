//! RedHat 系（dnf/yum）仓库文件渲染：既有文件 URL 改写与最小 CentOS 模板。

use std::path::Path;

use crate::errors::{Error, Result};
use crate::mirror::Endpoint;
use crate::source::change::FileChange;
use crate::source::files;
use crate::source::render::url::replace_scheme_prefix;
use crate::system::{Distro, SystemInfo};

use super::redhat_repo::{canonical_centos_stream, canonical_centos7, canonical_centos8};

const REPOS_DIR: &str = "/etc/yum.repos.d";
const DNF5_REPOS_DIR: &str = "/usr/share/dnf5/repos.d";
const CENTOS_REPO: &str = "/etc/yum.repos.d/centos.repo";

/// Fedora 45 起改用 dnf5 仓库目录，其余发行版仍使用 yum.repos.d。
fn repos_dir(sys: &SystemInfo) -> &'static str {
    if sys.distro == Distro::Fedora && sys.version_major >= 45 {
        DNF5_REPOS_DIR
    } else {
        REPOS_DIR
    }
}

/// RedHat 系发行版的换源计划。
pub fn plan(sys: &SystemInfo, endpoint: &Endpoint, root: &Path) -> Result<Vec<FileChange>> {
    match sys.distro {
        Distro::Rhel | Distro::Oracle => plan_generated(sys, endpoint, root),
        _ => plan_rewrite(sys, endpoint, root),
    }
}

fn plan_rewrite(sys: &SystemInfo, endpoint: &Endpoint, root: &Path) -> Result<Vec<FileChange>> {
    let base = endpoint.main_url();
    let rules = rewrite_rules(sys, &base);
    let freeze = freeze_releasever(sys);
    let repos_dir = repos_dir(sys);
    let paths = files::list_files(root, repos_dir, ".repo");
    if paths.is_empty() {
        return Err(Error::unsupported(format!(
            "no repository files found in {repos_dir}"
        )));
    }
    let mut changes = Vec::new();
    for path in paths {
        let Some(original) = files::read_existing(root, &path) else {
            continue;
        };
        let updated = rewrite_repo_content(&original, &rules, freeze);
        if updated != original {
            changes.push(FileChange::new(&path, updated));
        }
    }
    Ok(changes)
}

fn plan_generated(sys: &SystemInfo, endpoint: &Endpoint, root: &Path) -> Result<Vec<FileChange>> {
    let base = endpoint.main_url();
    let content = match sys.version_major {
        7 => canonical_centos7(&base),
        8 => canonical_centos8(&base),
        major if major >= 9 => canonical_centos_stream(&base, major),
        _ => {
            return Err(Error::unsupported(format!(
                "unsupported {} version {}",
                sys.distro.display_name(),
                sys.version_id
            )));
        }
    };
    let repos_dir = repos_dir(sys);
    let mut changes = Vec::new();
    for path in files::list_files(root, repos_dir, ".repo") {
        if path == CENTOS_REPO {
            continue;
        }
        changes.push(FileChange::new(
            &path,
            "# Disabled by mirrorctl (replaced by centos.repo)\n".to_string(),
        ));
    }
    changes.push(FileChange::new(CENTOS_REPO, content));
    Ok(changes)
}

fn freeze_releasever(sys: &SystemInfo) -> Option<&'static str> {
    match sys.distro {
        Distro::CentOS | Distro::Rhel => match sys.version_major {
            7 => Some("7.9.2009"),
            8 => Some("8.5.2111"),
            _ => None,
        },
        _ => None,
    }
}

fn rewrite_rules(sys: &SystemInfo, base: &str) -> Vec<(String, String)> {
    let base = base.to_string();
    match sys.distro {
        Distro::Rocky => vec![
            ("dl.rockylinux.org/$contentdir".to_string(), base.clone()),
            (
                "download.rockylinux.org/pub/rocky".to_string(),
                base.clone(),
            ),
            ("mirrors.rockylinux.org".to_string(), base),
        ],
        Distro::AlmaLinux => vec![
            ("repo.almalinux.org/almalinux".to_string(), base.clone()),
            ("repo.almalinux.org/vault".to_string(), base.clone()),
            ("mirrors.almalinux.org/mirrorlist".to_string(), base),
        ],
        Distro::Fedora => vec![
            (
                "download.example/pub/fedora/linux".to_string(),
                base.clone(),
            ),
            (
                "download.fedoraproject.org/pub/fedora/linux".to_string(),
                base.clone(),
            ),
            ("dl.fedoraproject.org/pub/fedora/linux".to_string(), base),
        ],
        Distro::CentOSStream => vec![
            ("mirror.stream.centos.org".to_string(), base.clone()),
            ("mirrors.centos.org/metalink".to_string(), base),
        ],
        Distro::CentOS => {
            let frozen = freeze_releasever(sys).unwrap_or_default();
            let frozen_base = format!("{base}/{frozen}");
            vec![
                (
                    "mirror.centos.org/$contentdir/$releasever".to_string(),
                    frozen_base.clone(),
                ),
                (
                    "vault.centos.org/$contentdir/$releasever".to_string(),
                    frozen_base.clone(),
                ),
                (
                    "mirror.centos.org/centos/$releasever".to_string(),
                    frozen_base.clone(),
                ),
                (
                    "vault.centos.org/centos/$releasever".to_string(),
                    frozen_base,
                ),
                ("mirror.centos.org/$contentdir".to_string(), base.clone()),
                ("vault.centos.org/$contentdir".to_string(), base.clone()),
                ("mirror.centos.org/centos".to_string(), base.clone()),
                ("vault.centos.org".to_string(), base),
            ]
        }
        Distro::OpenEuler => vec![("repo.openeuler.org".to_string(), base)],
        Distro::Anolis => vec![("mirrors.openanolis.cn/anolis".to_string(), base)],
        Distro::OpenCloudOS => vec![
            (
                "mirrors.opencloudos.tech/opencloudos-stream".to_string(),
                base.clone(),
            ),
            ("mirrors.opencloudos.tech/opencloudos".to_string(), base),
        ],
        _ => Vec::new(),
    }
}

fn rewrite_repo_content(content: &str, rules: &[(String, String)], freeze: Option<&str>) -> String {
    let mut lines = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("mirrorlist=") || trimmed.starts_with("metalink=") {
            lines.push(format!("# {line}"));
            continue;
        }
        let baseurl = if let Some(rest) = trimmed.strip_prefix("#baseurl=") {
            Some(format!("baseurl={rest}"))
        } else if let Some(rest) = trimmed.strip_prefix("# baseurl=") {
            Some(format!("baseurl={rest}"))
        } else if trimmed.starts_with("baseurl=") {
            Some(trimmed.to_string())
        } else {
            None
        };
        match baseurl {
            Some(mut updated) => {
                // 只应用第一条命中的规则，避免官方源地址再次被后续规则改写
                for (from, to) in rules {
                    let matched = updated.contains(&format!("https://{from}"))
                        || updated.contains(&format!("http://{from}"));
                    if matched {
                        updated = replace_scheme_prefix(&updated, from, to);
                        break;
                    }
                }
                if let Some(frozen) = freeze {
                    updated = updated.replace("$releasever", frozen);
                }
                lines.push(updated);
            }
            None => lines.push(line.to_string()),
        }
    }
    let mut result = lines.join("\n");
    if content.ends_with('\n') {
        result.push('\n');
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mirror::{Protocol, build_endpoint};
    use crate::system::{Arch, Distro};

    fn rocky() -> SystemInfo {
        SystemInfo {
            distro: Distro::Rocky,
            name: "Rocky Linux".to_string(),
            version_id: "9.4".to_string(),
            version_major: 9,
            codename: String::new(),
            ubuntu_codename: None,
            debian_codename: None,
            arch: Arch::X86_64,
            board: String::new(),
            pkg_arch: String::new(),
        }
    }

    #[test]
    fn rewrites_rocky_repo_file() {
        let sys = rocky();
        let endpoint = build_endpoint(&sys, "mirrors.aliyun.com", Protocol::Https);
        let base = endpoint.main_url();
        let rules = rewrite_rules(&sys, &base);
        let input = "[baseos]\nname=Rocky $releasever - BaseOS\nmirrorlist=https://mirrors.rockylinux.org/mirrorlist?arch=$basearch&repo=BaseOS-$releasever\n#baseurl=http://dl.rockylinux.org/$contentdir/$releasever/BaseOS/$basearch/os/\nenabled=1\n";
        let output = rewrite_repo_content(input, &rules, None);
        assert!(output.contains("# mirrorlist="));
        assert!(output.contains(
            "baseurl=https://mirrors.aliyun.com/rockylinux/$releasever/BaseOS/$basearch/os/"
        ));
        assert!(!output.contains("\nbaseurl=#"));
    }

    #[test]
    fn rewrites_centos_vault_with_frozen_version() {
        let sys = SystemInfo {
            distro: Distro::CentOS,
            name: "CentOS Linux".to_string(),
            version_id: "7".to_string(),
            version_major: 7,
            codename: String::new(),
            ubuntu_codename: None,
            debian_codename: None,
            arch: Arch::X86_64,
            board: String::new(),
            pkg_arch: String::new(),
        };
        let endpoint = build_endpoint(&sys, "mirrors.ustc.edu.cn", Protocol::Https);
        let rules = rewrite_rules(&sys, &endpoint.main_url());
        let input = "[base]\n#baseurl=http://mirror.centos.org/$contentdir/$releasever/os/$basearch/\nmirrorlist=http://mirrorlist.centos.org/?release=$releasever&arch=$basearch&repo=os\nenabled=1\n";
        let output = rewrite_repo_content(input, &rules, freeze_releasever(&sys));
        assert!(
            output.contains(
                "baseurl=https://mirrors.ustc.edu.cn/centos-vault/7.9.2009/os/$basearch/"
            )
        );
    }

    #[test]
    fn fedora_45_uses_dnf5_repos_dir() {
        let mut sys = rocky();
        sys.distro = Distro::Fedora;
        sys.version_major = 44;
        assert_eq!(repos_dir(&sys), REPOS_DIR);
        sys.version_major = 45;
        assert_eq!(repos_dir(&sys), DNF5_REPOS_DIR);
    }

    #[test]
    fn opencloudos_stream_keeps_single_suffix() {
        let mut sys = rocky();
        sys.distro = Distro::OpenCloudOS;
        sys.name = "OpenCloudOS Stream".to_string();
        let endpoint = build_endpoint(&sys, "mirrors.aliyun.com", Protocol::Https);
        let input = "baseurl=https://mirrors.opencloudos.tech/opencloudos-stream/releases/23/BaseOS/$basearch/os/\n";
        let rules = rewrite_rules(&sys, &endpoint.main_url());
        let output = rewrite_repo_content(input, &rules, None);
        assert!(
            output.contains("https://mirrors.aliyun.com/opencloudos-stream/releases/23/BaseOS/")
        );
        assert!(!output.contains("-stream-stream"));
        let official = build_endpoint(&sys, crate::mirror::OFFICIAL, Protocol::Https);
        let output = rewrite_repo_content(input, &rewrite_rules(&sys, &official.main_url()), None);
        assert_eq!(
            output.trim(),
            "baseurl=https://mirrors.opencloudos.tech/opencloudos-stream/releases/23/BaseOS/$basearch/os/"
        );
    }

    #[test]
    fn generates_centos_repo_for_rhel() {
        let sys = SystemInfo {
            distro: Distro::Rhel,
            name: "Red Hat Enterprise Linux".to_string(),
            version_id: "9.4".to_string(),
            version_major: 9,
            codename: String::new(),
            ubuntu_codename: None,
            debian_codename: None,
            arch: Arch::X86_64,
            board: String::new(),
            pkg_arch: String::new(),
        };
        let endpoint = build_endpoint(&sys, "mirrors.aliyun.com", Protocol::Https);
        let content = canonical_centos_stream(&endpoint.main_url(), 9);
        assert!(content.contains(
            "baseurl=https://mirrors.aliyun.com/centos-stream/9-stream/BaseOS/$basearch/os/"
        ));
        assert!(content.contains("[appstream]"));
        assert!(content.contains("[crb]"));
    }
}
