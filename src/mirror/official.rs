//! 各发行版官方源地址表。

use crate::constants::{
    ALMA_OFFICIAL_HOST, ALPINE_OFFICIAL_HOST, ANOLIS_HOST, ARCH_ARM_OFFICIAL_HOST,
    ARCH_OFFICIAL_HOST, CENTOS_STREAM_HOST, CENTOS_VAULT_HOST, DEBIAN_ARCHIVE_HOST,
    DEBIAN_MAIN_HOST, DEBIAN_SECURITY_HOST, DEEPIN_HOST, FEDORA_OFFICIAL_HOST,
    GENTOO_DISTFILES_HOST, KALI_HOST, LINUX_MINT_HOST, MANJARO_OFFICIAL_HOST, NIXOS_CACHE_HOST,
    OPENCLOUDOS_HOST, OPENEULER_HOST, OPENKYLIN_HOST, OPENSUSE_DOWNLOAD_HOST,
    OPENWRT_DOWNLOAD_HOST, RASPBERRY_PI_ARCHIVE_HOST, ROCKY_OFFICIAL_HOST, UBUNTU_ARCHIVE_HOST,
    UBUNTU_PORTS_HOST, VOID_OFFICIAL_HOST,
};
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
                DEBIAN_ARCHIVE_HOST
            } else {
                DEBIAN_SECURITY_HOST
            };
            let main_host = if sys.version_major <= 11 {
                DEBIAN_ARCHIVE_HOST
            } else {
                DEBIAN_MAIN_HOST
            };
            (
                main_host,
                "debian",
                Some((security_host, "debian-security")),
            )
        }
        Distro::Ubuntu | Distro::Zorin => {
            if sys.arch.is_x86() {
                (UBUNTU_ARCHIVE_HOST, "ubuntu", None)
            } else {
                (UBUNTU_PORTS_HOST, "ubuntu-ports", None)
            }
        }
        Distro::Kali => (KALI_HOST, "kali", None),
        Distro::LinuxMint => (LINUX_MINT_HOST, "", None),
        Distro::Deepin => (DEEPIN_HOST, "", None),
        Distro::RaspberryPiOs => (RASPBERRY_PI_ARCHIVE_HOST, "debian", None),
        Distro::OpenKylin => (OPENKYLIN_HOST, "openkylin", None),
        Distro::NixOS => (NIXOS_CACHE_HOST, "", None),
        Distro::OpenWrt => (OPENWRT_DOWNLOAD_HOST, "", None),
        Distro::Rhel | Distro::CentOS => {
            if sys.version_major <= 8 {
                let branch = if sys.version_major == 7 && !sys.arch.is_x86() {
                    "altarch"
                } else {
                    ""
                };
                (CENTOS_VAULT_HOST, branch, None)
            } else {
                (CENTOS_STREAM_HOST, "", None)
            }
        }
        Distro::CentOSStream | Distro::Oracle => {
            if sys.version_major == 8 {
                (CENTOS_VAULT_HOST, "", None)
            } else {
                (CENTOS_STREAM_HOST, "", None)
            }
        }
        Distro::Rocky => (ROCKY_OFFICIAL_HOST, "pub/rocky", None),
        Distro::AlmaLinux => (ALMA_OFFICIAL_HOST, "almalinux", None),
        Distro::Fedora => {
            if sys.version_major > 0 && sys.version_major < 39 {
                (FEDORA_OFFICIAL_HOST, "pub/archive/fedora/linux", None)
            } else {
                (FEDORA_OFFICIAL_HOST, "pub/fedora/linux", None)
            }
        }
        Distro::OpenEuler => (OPENEULER_HOST, "", None),
        Distro::Anolis => (ANOLIS_HOST, "anolis", None),
        Distro::OpenCloudOS => {
            let branch = if sys.name.to_ascii_lowercase().contains("stream") {
                "opencloudos-stream"
            } else {
                "opencloudos"
            };
            (OPENCLOUDOS_HOST, branch, None)
        }
        Distro::Arch => {
            if sys.arch.is_x86() {
                (ARCH_OFFICIAL_HOST, "", None)
            } else {
                (ARCH_ARM_OFFICIAL_HOST, "", None)
            }
        }
        Distro::Manjaro => (MANJARO_OFFICIAL_HOST, "", None),
        Distro::Alpine => (ALPINE_OFFICIAL_HOST, "alpine", None),
        Distro::OpenSuseLeap | Distro::OpenSuseTumbleweed => (OPENSUSE_DOWNLOAD_HOST, "", None),
        Distro::Gentoo => (GENTOO_DISTFILES_HOST, "", None),
        Distro::Void => (VOID_OFFICIAL_HOST, "", None),
    }
}
