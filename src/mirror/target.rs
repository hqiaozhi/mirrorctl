//! 测速探测路径构造：为每个发行版给出可验证内容的小文件路径。

use crate::mirror::endpoint::{Protocol, build_endpoint};
use crate::mirror::{debian_main_branch, openwrt_release_path, openwrt_uses_apk};
use crate::system::{Arch, Distro, SystemInfo};

/// 构造用于测速的候选相对路径列表（按优先级排序）。
pub fn probe_paths(sys: &SystemInfo, raw_host: &str) -> Vec<String> {
    let endpoint = build_endpoint(sys, raw_host, Protocol::Https);
    let branch = endpoint.main.branch.trim_matches('/');
    let arch = sys.arch.as_str();
    let mut paths = Vec::new();

    match sys.distro {
        Distro::Debian
        | Distro::Ubuntu
        | Distro::Zorin
        | Distro::Kali
        | Distro::LinuxMint
        | Distro::Deepin
        | Distro::RaspberryPiOs
        | Distro::OpenKylin => {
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
            // Anolis 8 使用 BaseOS 布局，Anolis 23 使用 os/updates 布局
            let layout = if sys.version_major == 23 {
                "os"
            } else {
                "BaseOS"
            };
            paths.push(join(
                branch,
                &format!("{}/{layout}/{arch}/os/repodata/repomd.xml", sys.version_id),
            ));
        }
        Distro::OpenCloudOS => {
            // OpenCloudOS Stream 23 的仓库位于 releases 子目录
            let path = if sys.name.to_ascii_lowercase().contains("stream") {
                format!(
                    "releases/{}/BaseOS/{arch}/os/repodata/repomd.xml",
                    sys.version_id
                )
            } else {
                format!("{}/BaseOS/{arch}/os/repodata/repomd.xml", sys.version_id)
            };
            paths.push(join(branch, &path));
        }
        Distro::Manjaro => {
            paths.push(join(branch, &format!("stable/core/{arch}/core.db")));
        }
        Distro::Void => {
            // Void 官方 aarch64 仓库位于 current/aarch64 子目录
            let repodata = if sys.arch == Arch::Aarch64 {
                "current/aarch64/aarch64-repodata".to_string()
            } else {
                format!("current/{arch}-repodata")
            };
            paths.push(join(branch, &repodata));
        }
        Distro::OpenEuler | Distro::Gentoo => {
            paths.push(join(branch, ""));
        }
        Distro::NixOS => {
            paths.push(join(branch, "store/nix-cache-info"));
            if !sys.version_id.is_empty() {
                paths.push(join(branch, &format!("nixos-{}", sys.version_id)));
            }
        }
        Distro::OpenWrt => {
            let release = openwrt_release_path(sys);
            let (index, feed_index) = if openwrt_uses_apk(sys) {
                ("packages.adb", "packages.adb")
            } else {
                ("Packages.gz", "Packages.gz")
            };
            if !sys.pkg_arch.is_empty() {
                paths.push(join(
                    branch,
                    &format!("{release}/packages/{}/base/{feed_index}", sys.pkg_arch),
                ));
            }
            if !sys.board.is_empty() {
                paths.push(join(
                    branch,
                    &format!("{release}/targets/{}/packages/{index}", sys.board),
                ));
            }
        }
    }
    paths.dedup();
    paths
}

/// Raspberry Pi OS 需要额外校验底层仓库路径，避免选中只有专用源的镜像。
pub fn required_base_path(sys: &SystemInfo) -> Option<String> {
    if sys.distro != Distro::RaspberryPiOs {
        return None;
    }
    let suite = if sys.codename.is_empty() {
        sys.version_id.as_str()
    } else {
        sys.codename.as_str()
    };
    let branch = if sys.arch.is_x86() || sys.arch == Arch::Aarch64 {
        debian_main_branch(sys)
    } else {
        "raspbian/raspbian"
    };
    Some(join(branch, &format!("dists/{suite}/Release")))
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
            board: String::new(),
            pkg_arch: String::new(),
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
    fn probe_paths_match_anolis_opencloudos_and_void_layouts() {
        let mut anolis = sys(Distro::Anolis, 23, "", Arch::X86_64);
        anolis.version_id = "23.5".to_string();
        assert_eq!(
            probe_paths(&anolis, "mirrors.aliyun.com"),
            vec!["anolis/23.5/os/x86_64/os/repodata/repomd.xml".to_string()]
        );
        let mut stream = sys(Distro::OpenCloudOS, 23, "", Arch::X86_64);
        stream.name = "OpenCloudOS Stream".to_string();
        stream.version_id = "23".to_string();
        assert_eq!(
            probe_paths(&stream, "mirrors.tencent.com")[0],
            "opencloudos-stream/releases/23/BaseOS/x86_64/os/repodata/repomd.xml"
        );
        let void = sys(Distro::Void, 0, "", Arch::X86_64);
        assert_eq!(
            probe_paths(&void, "mirrors.tuna.tsinghua.edu.cn"),
            vec!["voidlinux/current/x86_64-repodata".to_string()]
        );
        let void_arm = sys(Distro::Void, 0, "", Arch::Aarch64);
        assert_eq!(
            probe_paths(&void_arm, "mirrors.ctyun.cn"),
            vec!["voidlinux/current/aarch64/aarch64-repodata".to_string()]
        );
    }

    #[test]
    fn probe_paths_cover_new_distros() {
        let zorin = sys(Distro::Zorin, 18, "noble", Arch::Aarch64);
        assert_eq!(
            probe_paths(&zorin, "mirrors.aliyun.com"),
            vec!["ubuntu-ports/dists/noble/Release".to_string()]
        );
        let rpi = sys(Distro::RaspberryPiOs, 12, "bookworm", Arch::Aarch64);
        assert_eq!(
            probe_paths(&rpi, "mirrors.aliyun.com"),
            vec!["raspberrypi/dists/bookworm/Release".to_string()]
        );
        assert_eq!(
            required_base_path(&rpi),
            Some("debian/dists/bookworm/Release".to_string())
        );
        let rpi32 = sys(Distro::RaspberryPiOs, 12, "bookworm", Arch::Armv7);
        assert_eq!(
            required_base_path(&rpi32),
            Some("raspbian/raspbian/dists/bookworm/Release".to_string())
        );
        let kylin = sys(Distro::OpenKylin, 2, "nile", Arch::X86_64);
        assert_eq!(
            probe_paths(&kylin, "mirrors.aliyun.com"),
            vec!["openkylin/dists/nile/Release".to_string()]
        );
        let nix = sys(Distro::NixOS, 25, "", Arch::X86_64);
        assert_eq!(
            probe_paths(&nix, "mirrors.ustc.edu.cn"),
            vec![
                "nix-channels/store/nix-cache-info".to_string(),
                "nix-channels/nixos-25".to_string()
            ]
        );
        let openwrt = SystemInfo {
            distro: Distro::OpenWrt,
            name: "OpenWrt".to_string(),
            version_id: "25.12.7".to_string(),
            version_major: 25,
            codename: String::new(),
            ubuntu_codename: None,
            debian_codename: None,
            arch: Arch::X86_64,
            board: "x86/64".to_string(),
            pkg_arch: "x86_64".to_string(),
        };
        assert_eq!(
            probe_paths(&openwrt, "mirrors.aliyun.com"),
            vec![
                "openwrt/releases/25.12.7/packages/x86_64/base/packages.adb".to_string(),
                "openwrt/releases/25.12.7/targets/x86/64/packages/packages.adb".to_string()
            ]
        );
        let mut opkg = openwrt.clone();
        opkg.version_id = "24.10.8".to_string();
        opkg.version_major = 24;
        assert_eq!(
            probe_paths(&opkg, "mirrors.aliyun.com")[0],
            "openwrt/releases/24.10.8/packages/x86_64/base/Packages.gz"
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
