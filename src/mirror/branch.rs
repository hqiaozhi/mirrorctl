//! 发行版到镜像站仓库目录的映射规则。

use crate::constants::{ALIYUN_MIRROR_HOST, VOLCES_MIRROR_HOST};
use crate::system::{Distro, SystemInfo};

/// 镜像站上该发行版的默认仓库目录。
pub fn repo_branch(sys: &SystemInfo, host: Option<&str>) -> String {
    match sys.distro {
        Distro::Debian => debian_main_branch(sys).to_string(),
        Distro::Ubuntu | Distro::Zorin => {
            if sys.arch.is_x86() {
                "ubuntu"
            } else {
                "ubuntu-ports"
            }
        }
        .to_string(),
        Distro::Kali => "kali".to_string(),
        Distro::LinuxMint => "linuxmint".to_string(),
        Distro::RaspberryPiOs => "raspberrypi".to_string(),
        Distro::OpenKylin => "openkylin".to_string(),
        Distro::NixOS => "nix-channels".to_string(),
        Distro::OpenWrt => "openwrt".to_string(),
        Distro::Deepin => {
            if sys.version_major >= 25 && !sys.codename.is_empty() {
                format!("deepin/{}", sys.codename.to_ascii_lowercase())
            } else {
                "deepin".to_string()
            }
        }
        Distro::Rhel => match sys.version_major {
            7 | 8 => alt_arch_or_vault(sys),
            _ => "centos-stream".to_string(),
        },
        Distro::CentOS => alt_arch_or_vault(sys),
        Distro::CentOSStream | Distro::Oracle => {
            if sys.version_major == 8 {
                alt_arch_or_vault(sys)
            } else {
                "centos-stream".to_string()
            }
        }
        Distro::Rocky => {
            let host = host.unwrap_or_default();
            if host == ALIYUN_MIRROR_HOST || host == VOLCES_MIRROR_HOST {
                "rockylinux".to_string()
            } else {
                "rocky".to_string()
            }
        }
        Distro::AlmaLinux => "almalinux".to_string(),
        Distro::Fedora => {
            if sys.version_major > 0 && sys.version_major < 39 {
                "fedora-archive".to_string()
            } else {
                "fedora".to_string()
            }
        }
        Distro::OpenEuler => "openeuler".to_string(),
        Distro::Anolis => "anolis".to_string(),
        Distro::OpenCloudOS => {
            if sys.name.to_ascii_lowercase().contains("stream") {
                "opencloudos-stream".to_string()
            } else {
                "opencloudos".to_string()
            }
        }
        Distro::Arch => {
            if sys.arch.is_x86() {
                "archlinux"
            } else {
                "archlinuxarm"
            }
        }
        .to_string(),
        Distro::Manjaro => "manjaro".to_string(),
        Distro::Alpine => "alpine".to_string(),
        Distro::OpenSuseLeap | Distro::OpenSuseTumbleweed => "opensuse".to_string(),
        Distro::Gentoo => "gentoo".to_string(),
        Distro::Void => "voidlinux".to_string(),
    }
}

/// OpenWrt 仓库版本路径（releases/<version> 或 snapshots）。
pub fn openwrt_release_path(sys: &SystemInfo) -> String {
    if sys.version_id.eq_ignore_ascii_case("SNAPSHOT") || sys.version_id.is_empty() {
        "snapshots".to_string()
    } else {
        format!("releases/{}", sys.version_id)
    }
}

/// OpenWrt 25.12 起与快照版本使用 apk，早期版本使用 opkg。
pub fn openwrt_uses_apk(sys: &SystemInfo) -> bool {
    sys.version_id.eq_ignore_ascii_case("SNAPSHOT") || sys.version_major >= 25
}

/// Debian 主仓库目录：8~11 使用归档目录。
pub fn debian_main_branch(sys: &SystemInfo) -> &'static str {
    if debian_major(sys) <= 11 {
        "debian-archive/debian"
    } else {
        "debian"
    }
}

/// Debian 安全更新仓库目录：8~10 使用归档安全目录。
pub fn debian_security_branch(sys: &SystemInfo) -> String {
    if debian_major(sys) <= 10 {
        "debian-archive/debian-security".to_string()
    } else {
        "debian-security".to_string()
    }
}

/// Debian 大版本号：优先使用底层的 debian_codename，其次按版本代号判断。
pub fn debian_major(sys: &SystemInfo) -> u32 {
    let codename = sys
        .debian_codename
        .as_deref()
        .filter(|value| !value.is_empty())
        .unwrap_or(&sys.codename);
    match codename {
        "jessie" => 8,
        "stretch" => 9,
        "buster" => 10,
        "bullseye" => 11,
        "bookworm" => 12,
        "trixie" => 13,
        "forky" => 14,
        _ => sys.version_major,
    }
}

fn alt_arch_or_vault(sys: &SystemInfo) -> String {
    // CentOS 8 的 8.5.2111 归档在 centos-vault 中才包含非 x86 架构
    if sys.arch.is_x86() || sys.version_major >= 8 {
        "centos-vault"
    } else {
        "centos-altarch"
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::Arch;

    fn sys(distro: Distro, major: u32, arch: Arch) -> SystemInfo {
        SystemInfo {
            distro,
            name: distro.display_name().to_string(),
            version_id: major.to_string(),
            version_major: major,
            codename: String::new(),
            ubuntu_codename: None,
            debian_codename: None,
            arch,
            board: String::new(),
            pkg_arch: String::new(),
        }
    }

    #[test]
    fn centos_branch_handles_alt_arch_versions() {
        let centos7 = sys(Distro::CentOS, 7, Arch::Aarch64);
        assert_eq!(repo_branch(&centos7, None), "centos-altarch");
        let centos8 = sys(Distro::CentOS, 8, Arch::Aarch64);
        assert_eq!(repo_branch(&centos8, None), "centos-vault");
        let centos8_x86 = sys(Distro::CentOS, 8, Arch::X86_64);
        assert_eq!(repo_branch(&centos8_x86, None), "centos-vault");
    }

    #[test]
    fn new_distros_map_mirror_branches() {
        let zorin_arm = sys(Distro::Zorin, 18, Arch::Aarch64);
        assert_eq!(repo_branch(&zorin_arm, None), "ubuntu-ports");
        let rpi = sys(Distro::RaspberryPiOs, 12, Arch::Aarch64);
        assert_eq!(repo_branch(&rpi, None), "raspberrypi");
        let kylin = sys(Distro::OpenKylin, 2, Arch::X86_64);
        assert_eq!(repo_branch(&kylin, None), "openkylin");
        let nix = sys(Distro::NixOS, 25, Arch::X86_64);
        assert_eq!(repo_branch(&nix, None), "nix-channels");
    }
}
