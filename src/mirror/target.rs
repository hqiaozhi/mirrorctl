//! 测速探测路径构造：为每个发行版给出可验证内容的小文件路径。

use crate::mirror::endpoint::{Protocol, build_endpoint};
use crate::system::{Distro, SystemInfo};

/// 构造用于测速的候选相对路径列表（按优先级排序）。
pub fn probe_paths(sys: &SystemInfo, raw_host: &str) -> Vec<String> {
    let endpoint = build_endpoint(sys, raw_host, Protocol::Https);
    let branch = endpoint.main.branch.trim_matches('/');
    let arch = sys.arch.as_str();
    let mut paths = Vec::new();

    match sys.distro {
        Distro::Debian | Distro::Ubuntu | Distro::Kali | Distro::LinuxMint | Distro::Deepin => {
            let suite = if sys.codename.is_empty() {
                sys.version_id.clone()
            } else {
                sys.codename.clone()
            };
            paths.push(join(branch, &format!("dists/{suite}/Release")));
        }
        Distro::Arch => {
            if sys.arch.is_x86() {
                paths.push(join(branch, &format!("core/os/{arch}/core.db")));
            } else {
                paths.push(join(branch, &format!("{arch}/core/core.db")));
            }
        }
        Distro::Alpine => {
            let version = if sys.name.to_ascii_lowercase().contains("edge") {
                "edge".to_string()
            } else {
                format!("v{}.{}", sys.version_major, minor_version(&sys.version_id))
            };
            paths.push(join(
                branch,
                &format!("{version}/main/{arch}/APKINDEX.tar.gz"),
            ));
            paths.push(join(
                branch,
                &format!("{version}/main/x86_64/APKINDEX.tar.gz"),
            ));
        }
        Distro::OpenSuseLeap => {
            paths.push(join(
                branch,
                &format!(
                    "distribution/leap/{}/repo/oss/repodata/repomd.xml",
                    sys.version_id
                ),
            ));
        }
        Distro::OpenSuseTumbleweed => {
            paths.push(join(branch, "tumbleweed/repo/oss/repodata/repomd.xml"));
        }
        Distro::Fedora => {
            paths.push(join(
                branch,
                &format!(
                    "releases/{}/Everything/{arch}/os/repodata/repomd.xml",
                    sys.version_id
                ),
            ));
        }
        Distro::Rocky | Distro::AlmaLinux => {
            paths.push(join(
                branch,
                &format!("{}/BaseOS/{arch}/os/repodata/repomd.xml", sys.version_major),
            ));
        }
        Distro::CentOSStream | Distro::Oracle => {
            if sys.version_major == 8 {
                paths.push(join(
                    branch,
                    &format!("8.5.2111/BaseOS/{arch}/os/repodata/repomd.xml"),
                ));
            } else {
                paths.push(join(
                    branch,
                    &format!(
                        "{}-stream/BaseOS/{arch}/os/repodata/repomd.xml",
                        sys.version_major
                    ),
                ));
            }
        }
        Distro::CentOS | Distro::Rhel => {
            if sys.version_major == 7 {
                paths.push(join(
                    branch,
                    &format!("7.9.2009/os/{arch}/repodata/repomd.xml"),
                ));
            } else {
                paths.push(join(
                    branch,
                    &format!("8.5.2111/BaseOS/{arch}/os/repodata/repomd.xml"),
                ));
            }
        }
        Distro::Anolis => {
            paths.push(join(
                branch,
                &format!("{}/BaseOS/{arch}/os/repodata/repomd.xml", sys.version_id),
            ));
            paths.push(join(branch, ""));
        }
        Distro::OpenCloudOS => {
            paths.push(join(
                branch,
                &format!("{}/BaseOS/{arch}/os/repodata/repomd.xml", sys.version_major),
            ));
            paths.push(join(branch, ""));
        }
        Distro::Manjaro => {
            paths.push(join(branch, &format!("stable/core/{arch}/core.db")));
            paths.push(join(branch, ""));
        }
        Distro::Void => {
            paths.push(join(branch, "live/current/"));
            paths.push(join(branch, ""));
        }
        Distro::OpenEuler | Distro::Gentoo => {
            paths.push(join(branch, ""));
        }
    }
    paths.dedup();
    paths
}

fn minor_version(version_id: &str) -> &str {
    version_id.split('.').nth(1).unwrap_or("0")
}

fn join(branch: &str, path: &str) -> String {
    let branch = branch.trim_matches('/');
    let path = path.trim_matches('/');
    match (branch.is_empty(), path.is_empty()) {
        (true, true) => String::new(),
        (true, false) => path.to_string(),
        (false, true) => format!("{branch}/"),
        (false, false) => format!("{branch}/{path}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::{Arch, Distro};

    fn sys(distro: Distro, major: u32, codename: &str, arch: Arch) -> SystemInfo {
        SystemInfo {
            distro,
            name: distro.display_name().to_string(),
            version_id: major.to_string(),
            version_major: major,
            codename: codename.to_string(),
            ubuntu_codename: None,
            debian_codename: None,
            arch,
        }
    }

    #[test]
    fn probe_paths_cover_core_distros() {
        let debian = sys(Distro::Debian, 12, "bookworm", Arch::X86_64);
        assert_eq!(
            probe_paths(&debian, "mirrors.aliyun.com"),
            vec!["debian/dists/bookworm/Release".to_string()]
        );
        let rocky = sys(Distro::Rocky, 9, "", Arch::X86_64);
        assert_eq!(
            probe_paths(&rocky, "mirrors.aliyun.com"),
            vec!["rockylinux/9/BaseOS/x86_64/os/repodata/repomd.xml".to_string()]
        );
    }

    #[test]
    fn alpine_probe_uses_version_series() {
        let mut alpine = sys(Distro::Alpine, 3, "", Arch::X86_64);
        alpine.version_id = "3.20.3".to_string();
        assert_eq!(
            probe_paths(&alpine, "mirrors.tuna.tsinghua.edu.cn"),
            vec!["alpine/v3.20/main/x86_64/APKINDEX.tar.gz".to_string()]
        );
    }
}
