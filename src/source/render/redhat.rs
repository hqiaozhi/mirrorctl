//! RedHat 系（dnf/yum）仓库文件渲染：既有文件 URL 改写与最小 CentOS 模板。

use std::path::Path;

use crate::errors::{Error, Result};
use crate::mirror::Endpoint;
use crate::source::change::FileChange;
use crate::source::files;
use crate::source::render::url::replace_scheme_prefix;
use crate::system::{Distro, SystemInfo};

const REPOS_DIR: &str = "/etc/yum.repos.d";
const CENTOS_REPO: &str = "/etc/yum.repos.d/centos.repo";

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
    let paths = files::list_files(root, REPOS_DIR, ".repo");
    if paths.is_empty() {
        return Err(Error::unsupported(format!(
            "no repository files found in {REPOS_DIR}"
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
    let mut changes = Vec::new();
    for path in files::list_files(root, REPOS_DIR, ".repo") {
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
                for (from, to) in rules {
                    updated = replace_scheme_prefix(&updated, from, to);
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

fn canonical_centos_stream(base: &str, major: u32) -> String {
    let mut out = String::from("# Generated by mirrorctl\n");
    for (name, path) in [
        ("baseos", "BaseOS"),
        ("appstream", "AppStream"),
        ("crb", "CRB"),
    ] {
        out.push_str(&format!(
            "\n[{name}]\nname=CentOS Stream {major} - {name}\nbaseurl={base}/{major}-stream/{path}/$basearch/os/\nenabled=1\ngpgcheck=0\n"
        ));
    }
    out
}

fn canonical_centos7(base: &str) -> String {
    let mut out = String::from("# Generated by mirrorctl\n");
    for (name, path) in [("base", "os"), ("updates", "updates"), ("extras", "extras")] {
        out.push_str(&format!(
            "\n[{name}]\nname=CentOS 7 - {name}\nbaseurl={base}/7.9.2009/{path}/$basearch/\nenabled=1\ngpgcheck=0\n"
        ));
    }
    out
}

fn canonical_centos8(base: &str) -> String {
    let mut out = String::from("# Generated by mirrorctl\n");
    for (name, path) in [
        ("baseos", "BaseOS"),
        ("appstream", "AppStream"),
        ("extras", "extras"),
        ("crb", "crb"),
    ] {
        out.push_str(&format!(
            "\n[{name}]\nname=CentOS 8 - {name}\nbaseurl={base}/8.5.2111/{path}/$basearch/os/\nenabled=1\ngpgcheck=0\n"
        ));
    }
    out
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
