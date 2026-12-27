//! 各发行版官方源地址表。

use crate::system::{Distro, SystemInfo};

/// 返回官方源地址：(主仓库 host, 主仓库 branch 或空, 安全更新仓库 host/branch)。
pub fn official_addresses(
    sys: &SystemInfo,
) -> (
    &'static str,
    &'static str,
    Option<(&'static str, &'static str)>,
) {
    match sys.distro {
        Distro::Debian => {
            let security_host = if sys.version_major <= 10 {
                "archive.debian.org"
            } else {
                "security.debian.org"
            };
            let main_host = if sys.version_major <= 11 {
                "archive.debian.org"
            } else {
                "deb.debian.org"
            };
            (
                main_host,
                "debian",
                Some((security_host, "debian-security")),
            )
        }
        Distro::Ubuntu | Distro::Zorin => {
            if sys.arch.is_x86() {
                ("archive.ubuntu.com", "ubuntu", None)
            } else {
                ("ports.ubuntu.com", "ubuntu-ports", None)
            }
        }
        Distro::Kali => ("http.kali.org", "kali", None),
        Distro::LinuxMint => ("packages.linuxmint.com", "", None),
        Distro::Deepin => ("community-packages.deepin.com", "", None),
        Distro::RaspberryPiOs => ("archive.raspberrypi.org", "debian", None),
        Distro::OpenKylin => ("archive.build.openkylin.top", "openkylin", None),
        Distro::NixOS => ("cache.nixos.org", "", None),
        Distro::OpenWrt => ("downloads.openwrt.org", "", None),
        Distro::Rhel | Distro::CentOS => {
            if sys.version_major <= 8 {
                let branch = if sys.version_major == 7 && !sys.arch.is_x86() {
                    "altarch"
                } else {
                    ""
                };
                ("vault.centos.org", branch, None)
            } else {
                ("mirror.stream.centos.org", "", None)
            }
        }
        Distro::CentOSStream | Distro::Oracle => {
            if sys.version_major == 8 {
                ("vault.centos.org", "", None)
            } else {
                ("mirror.stream.centos.org", "", None)
            }
        }
        Distro::Rocky => ("dl.rockylinux.org", "pub/rocky", None),
        Distro::AlmaLinux => ("repo.almalinux.org", "almalinux", None),
        Distro::Fedora => {
            if sys.version_major > 0 && sys.version_major < 39 {
                ("dl.fedoraproject.org", "pub/archive/fedora/linux", None)
            } else {
                ("dl.fedoraproject.org", "pub/fedora/linux", None)
            }
        }
        Distro::OpenEuler => ("repo.openeuler.org", "", None),
        Distro::Anolis => ("mirrors.openanolis.cn", "anolis", None),
        Distro::OpenCloudOS => {
            let branch = if sys.name.to_ascii_lowercase().contains("stream") {
                "opencloudos-stream"
            } else {
                "opencloudos"
            };
            ("mirrors.opencloudos.tech", branch, None)
        }
        Distro::Arch => {
            if sys.arch.is_x86() {
                ("mirror.pkgbuild.com", "", None)
            } else {
                ("mirror.archlinuxarm.org", "", None)
            }
        }
        Distro::Manjaro => ("mirrors2.manjaro.org", "", None),
        Distro::Alpine => ("dl-cdn.alpinelinux.org", "alpine", None),
        Distro::OpenSuseLeap | Distro::OpenSuseTumbleweed => ("download.opensuse.org", "", None),
        Distro::Gentoo => ("distfiles.gentoo.org", "", None),
        Distro::Void => ("repo-default.voidlinux.org", "", None),
    }
}
