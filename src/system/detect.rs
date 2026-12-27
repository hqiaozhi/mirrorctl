//! 系统探测：读取 /etc/os-release 与 uname，识别发行版、版本、代号与架构。

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::errors::{Error, Result};
use crate::system::os_release::parse_os_release;

/// 支持的发行版。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Distro {
    Debian,
    Ubuntu,
    Zorin,
    Kali,
    LinuxMint,
    Deepin,
    RaspberryPiOs,
    OpenKylin,
    Rhel,
    CentOS,
    CentOSStream,
    Rocky,
    AlmaLinux,
    Oracle,
    Fedora,
    OpenEuler,
    Anolis,
    OpenCloudOS,
    Arch,
    Manjaro,
    Alpine,
    OpenSuseLeap,
    OpenSuseTumbleweed,
    Gentoo,
    Void,
    NixOS,
    OpenWrt,
}

impl Distro {
    /// 全部支持的发行版。
    pub const ALL: [Self; 27] = [
        Self::Debian,
        Self::Ubuntu,
        Self::Zorin,
        Self::Kali,
        Self::LinuxMint,
        Self::Deepin,
        Self::RaspberryPiOs,
        Self::OpenKylin,
        Self::Rhel,
        Self::CentOS,
        Self::CentOSStream,
        Self::Rocky,
        Self::AlmaLinux,
        Self::Oracle,
        Self::Fedora,
        Self::OpenEuler,
        Self::Anolis,
        Self::OpenCloudOS,
        Self::Arch,
        Self::Manjaro,
        Self::Alpine,
        Self::OpenSuseLeap,
        Self::OpenSuseTumbleweed,
        Self::Gentoo,
        Self::Void,
        Self::NixOS,
        Self::OpenWrt,
    ];

    /// 发行版展示名称。
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Debian => "Debian",
            Self::Ubuntu => "Ubuntu",
            Self::Zorin => "Zorin OS",
            Self::Kali => "Kali Linux",
            Self::LinuxMint => "Linux Mint",
            Self::Deepin => "Deepin",
            Self::RaspberryPiOs => "Raspberry Pi OS",
            Self::OpenKylin => "openKylin",
            Self::Rhel => "Red Hat Enterprise Linux",
            Self::CentOS => "CentOS",
            Self::CentOSStream => "CentOS Stream",
            Self::Rocky => "Rocky Linux",
            Self::AlmaLinux => "AlmaLinux",
            Self::Oracle => "Oracle Linux",
            Self::Fedora => "Fedora",
            Self::OpenEuler => "openEuler",
            Self::Anolis => "Anolis OS",
            Self::OpenCloudOS => "OpenCloudOS",
            Self::Arch => "Arch Linux",
            Self::Manjaro => "Manjaro",
            Self::Alpine => "Alpine Linux",
            Self::OpenSuseLeap => "openSUSE Leap",
            Self::OpenSuseTumbleweed => "openSUSE Tumbleweed",
            Self::Gentoo => "Gentoo",
            Self::Void => "Void Linux",
            Self::NixOS => "NixOS",
            Self::OpenWrt => "OpenWrt",
        }
    }

    /// 该发行版支持切换的版本范围（用于 `-d/--distros` 展示）。
    ///
    /// 取值依据参考项目 LinuxMirrors 官方适配版本表；OpenWrt 依据官方
    /// downloads.openwrt.org 当前稳定版与旧稳定版分支。
    pub fn supported_releases(self) -> &'static str {
        match self {
            Self::Debian => "8 ~ 13",
            Self::Ubuntu => "14 ~ 26",
            Self::Zorin => "all",
            Self::Kali => "all",
            Self::LinuxMint => "17 ~ 27 / LMDE 2 ~ 7",
            Self::Deepin => "all",
            Self::RaspberryPiOs => "all",
            Self::OpenKylin => "all",
            Self::Rhel => "7 ~ 10",
            Self::CentOS => "7 ~ 8",
            Self::CentOSStream => "8 ~ 10",
            Self::Rocky => "8 ~ 10",
            Self::AlmaLinux => "8 ~ 10",
            Self::Oracle => "8 ~ 10",
            Self::Fedora => "30 ~ 45",
            Self::OpenEuler => "20 ~ 26",
            Self::Anolis => "8 / 23",
            Self::OpenCloudOS => "8.6 ~ 9 / Stream 23",
            Self::Arch => "all",
            Self::Manjaro => "all",
            Self::Alpine => "v3 / edge",
            Self::OpenSuseLeap => "15 ~ 16",
            Self::OpenSuseTumbleweed => "rolling",
            Self::Gentoo => "all",
            Self::Void => "all",
            Self::NixOS => "19 ~ 26",
            Self::OpenWrt => "24.10 / 25.12 / SNAPSHOT",
        }
    }
}

/// 归一化后的 CPU 架构。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Arch {
    X86_64,
    X86,
    Aarch64,
    Armv7,
    Armv6,
    Other(String),
}

impl Arch {
    /// 从 uname -m 输出解析架构。
    pub fn parse(raw: &str) -> Self {
        match raw.trim() {
            "x86_64" | "amd64" => Self::X86_64,
            "i386" | "i486" | "i586" | "i686" | "x86" => Self::X86,
            "aarch64" | "arm64" => Self::Aarch64,
            "armv7l" | "armv7" | "armv8l" => Self::Armv7,
            "armv6l" | "armv6" => Self::Armv6,
            other => Self::Other(other.to_string()),
        }
    }

    /// 是否为 x86 架构（含 32/64 位）。
    pub fn is_x86(&self) -> bool {
        matches!(self, Self::X86_64 | Self::X86)
    }

    /// 用于仓库路径与探测地址的架构字符串。
    pub fn as_str(&self) -> &str {
        match self {
            Self::X86_64 => "x86_64",
            Self::X86 => "i686",
            Self::Aarch64 => "aarch64",
            Self::Armv7 => "armv7l",
            Self::Armv6 => "armv6l",
            Self::Other(value) => value,
        }
    }
}

/// 探测得到的系统信息。
#[derive(Debug, Clone)]
pub struct SystemInfo {
    pub distro: Distro,
    pub name: String,
    pub version_id: String,
    pub version_major: u32,
    pub codename: String,
    pub ubuntu_codename: Option<String>,
    pub debian_codename: Option<String>,
    pub arch: Arch,
    pub board: String,
    pub pkg_arch: String,
}

impl SystemInfo {
    /// 人类可读的系统描述。
    pub fn summary(&self) -> String {
        if self.version_id.is_empty() {
            format!("{} ({})", self.distro.display_name(), self.arch.as_str())
        } else {
            format!(
                "{} {} ({})",
                self.distro.display_name(),
                self.version_id,
                self.arch.as_str()
            )
        }
    }
}

/// 探测当前系统，root 为文件系统根目录（正常运行时为 "/"）。
pub fn detect(root: &Path) -> Result<SystemInfo> {
    let raw_arch = current_arch();
    detect_with_arch(root, &raw_arch)
}

/// 使用指定架构字符串进行探测，便于测试注入。
pub fn detect_with_arch(root: &Path, raw_arch: &str) -> Result<SystemInfo> {
    let release_path = root.join("etc/os-release");
    let content = match fs::read_to_string(&release_path) {
        Ok(content) => content,
        // 非 Linux 系统（如 macOS/Windows）没有 os-release，直接提示当前系统不支持。
        Err(_) => {
            return Err(Error::unsupported(format!(
                "unsupported system: {}",
                current_system_name()
            )));
        }
    };
    let values = parse_os_release(&content);
    let id = values
        .get("ID")
        .map(|value| value.to_ascii_lowercase())
        .unwrap_or_default();
    let name = values
        .get("NAME")
        .or_else(|| values.get("PRETTY_NAME"))
        .cloned()
        .unwrap_or_else(|| id.clone());
    let version_id = values.get("VERSION_ID").cloned().unwrap_or_default();
    let version_major = parse_major(&version_id);
    let has_rpi_issue = fs::metadata(root.join("etc/rpi-issue")).is_ok();
    let distro = map_distro(&id, &name, has_rpi_issue)?;

    let codename = resolve_codename(distro, &values, version_major);
    let ubuntu_codename = values.get("UBUNTU_CODENAME").cloned();
    let debian_codename = values.get("DEBIAN_CODENAME").cloned();
    let board = values.get("OPENWRT_BOARD").cloned().unwrap_or_default();
    let pkg_arch = values.get("OPENWRT_ARCH").cloned().unwrap_or_default();

    Ok(SystemInfo {
        distro,
        name,
        version_id,
        version_major,
        codename,
        ubuntu_codename,
        debian_codename,
        arch: Arch::parse(raw_arch),
        board,
        pkg_arch,
    })
}

fn map_distro(id: &str, name: &str, has_rpi_issue: bool) -> Result<Distro> {
    let distro = match id {
        "debian" if has_rpi_issue => Distro::RaspberryPiOs,
        "debian" => Distro::Debian,
        "raspbian" => Distro::RaspberryPiOs,
        "ubuntu" => Distro::Ubuntu,
        "zorin" => Distro::Zorin,
        "kali" => Distro::Kali,
        "linuxmint" => Distro::LinuxMint,
        "deepin" => Distro::Deepin,
        "openkylin" => Distro::OpenKylin,
        "rhel" => Distro::Rhel,
        "centos" => {
            if name.to_ascii_lowercase().contains("stream") {
                Distro::CentOSStream
            } else {
                Distro::CentOS
            }
        }
        "rocky" => Distro::Rocky,
        "almalinux" => Distro::AlmaLinux,
        "ol" => Distro::Oracle,
        "fedora" => Distro::Fedora,
        "openeuler" => Distro::OpenEuler,
        "anolis" => Distro::Anolis,
        "opencloudos" => Distro::OpenCloudOS,
        "arch" | "endeavouros" => Distro::Arch,
        "manjaro" => Distro::Manjaro,
        "alpine" => Distro::Alpine,
        "opensuse-leap" => Distro::OpenSuseLeap,
        "opensuse-tumbleweed" => Distro::OpenSuseTumbleweed,
        "gentoo" => Distro::Gentoo,
        "void" => Distro::Void,
        "nixos" => Distro::NixOS,
        "openwrt" => Distro::OpenWrt,
        other => {
            return Err(Error::Unsupported(format!(
                "unsupported system: {name} (id: {other})"
            )));
        }
    };
    Ok(distro)
}

fn parse_major(version_id: &str) -> u32 {
    version_id
        .split('.')
        .next()
        .and_then(|part| part.parse::<u32>().ok())
        .unwrap_or(0)
}

fn resolve_codename(
    distro: Distro,
    values: &std::collections::HashMap<String, String>,
    version_major: u32,
) -> String {
    if let Some(codename) = values.get("VERSION_CODENAME") {
        if !codename.is_empty() && codename != "n/a" {
            return codename.clone();
        }
    }
    match distro {
        Distro::Debian | Distro::RaspberryPiOs => debian_codename(version_major).to_string(),
        Distro::Ubuntu | Distro::Zorin | Distro::LinuxMint => {
            values.get("UBUNTU_CODENAME").cloned().unwrap_or_default()
        }
        _ => String::new(),
    }
}

fn debian_codename(major: u32) -> &'static str {
    match major {
        8 => "jessie",
        9 => "stretch",
        10 => "buster",
        11 => "bullseye",
        12 => "bookworm",
        13 => "trixie",
        14 => "forky",
        _ => "",
    }
}

fn current_system_name() -> &'static str {
    match std::env::consts::OS {
        "macos" => "macOS",
        "windows" => "Windows",
        other => other,
    }
}

fn current_arch() -> String {
    let output = Command::new("uname").arg("-m").output();
    match output {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).trim().to_string()
        }
        Ok(output) => {
            crate::logger::warn(&format!(
                "uname -m exited with status {}, falling back to compile-time arch",
                output.status
            ));
            std::env::consts::ARCH.to_string()
        }
        Err(error) => {
            crate::logger::warn(&format!(
                "failed to run uname -m ({error}), falling back to compile-time arch"
            ));
            std::env::consts::ARCH.to_string()
        }
    }
}

#[cfg(test)]
#[path = "detect_tests.rs"]
mod tests;
