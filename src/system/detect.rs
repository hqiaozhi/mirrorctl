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
    Kali,
    LinuxMint,
    Deepin,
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
}

impl Distro {
    /// 全部支持的发行版。
    pub const ALL: [Self; 22] = [
        Self::Debian,
        Self::Ubuntu,
        Self::Kali,
        Self::LinuxMint,
        Self::Deepin,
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
    ];

    /// 发行版展示名称。
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Debian => "Debian",
            Self::Ubuntu => "Ubuntu",
            Self::Kali => "Kali Linux",
            Self::LinuxMint => "Linux Mint",
            Self::Deepin => "Deepin",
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
    let distro = map_distro(&id, &name)?;

    let codename = resolve_codename(distro, &values, version_major);
    let ubuntu_codename = values.get("UBUNTU_CODENAME").cloned();
    let debian_codename = values.get("DEBIAN_CODENAME").cloned();

    Ok(SystemInfo {
        distro,
        name,
        version_id,
        version_major,
        codename,
        ubuntu_codename,
        debian_codename,
        arch: Arch::parse(raw_arch),
    })
}

fn map_distro(id: &str, name: &str) -> Result<Distro> {
    let distro = match id {
        "debian" => Distro::Debian,
        "ubuntu" => Distro::Ubuntu,
        "kali" => Distro::Kali,
        "linuxmint" => Distro::LinuxMint,
        "deepin" => Distro::Deepin,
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
        Distro::Debian => debian_codename(version_major).to_string(),
        Distro::Ubuntu | Distro::LinuxMint => {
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
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    fn temp_root(os_release: &str) -> std::path::PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::SeqCst);
        let root = std::env::temp_dir().join(format!("mirrorctl-test-{}-{id}", std::process::id()));
        fs::create_dir_all(root.join("etc")).expect("create temp etc dir");
        fs::write(root.join("etc/os-release"), os_release).expect("write os-release");
        root
    }

    fn detect_os(content: &str, arch: &str) -> SystemInfo {
        let root = temp_root(content);
        let result = detect_with_arch(&root, arch).expect("detect system");
        fs::remove_dir_all(&root).expect("cleanup temp root");
        result
    }

    #[test]
    fn detects_ubuntu_version_and_codename() {
        let info = detect_os(
            "NAME=\"Ubuntu\"\nID=ubuntu\nVERSION_ID=\"24.04\"\nVERSION_CODENAME=noble\n",
            "x86_64",
        );
        assert_eq!(info.distro, Distro::Ubuntu);
        assert_eq!(info.version_major, 24);
        assert_eq!(info.codename, "noble");
        assert!(info.arch.is_x86());
    }

    #[test]
    fn detects_centos_stream_by_name() {
        let info = detect_os(
            "NAME=\"CentOS Stream\"\nID=\"centos\"\nVERSION_ID=\"9\"\n",
            "aarch64",
        );
        assert_eq!(info.distro, Distro::CentOSStream);
        assert_eq!(info.version_major, 9);
        assert!(!info.arch.is_x86());
    }

    #[test]
    fn detects_rocky_and_debian_codename_fallback() {
        let rocky = detect_os(
            "NAME=\"Rocky Linux\"\nID=\"rocky\"\nVERSION_ID=\"9.4\"\n",
            "x86_64",
        );
        assert_eq!(rocky.distro, Distro::Rocky);
        assert_eq!(rocky.version_major, 9);

        let debian = detect_os(
            "PRETTY_NAME=\"Debian GNU/Linux 12\"\nID=debian\nVERSION_ID=\"12\"\n",
            "x86_64",
        );
        assert_eq!(debian.distro, Distro::Debian);
        assert_eq!(debian.codename, "bookworm");
    }

    #[test]
    fn rejects_unknown_distribution() {
        let root = temp_root("NAME=Unknown\nID=unknownos\n");
        let result = detect_with_arch(&root, "x86_64");
        match result {
            Err(Error::Unsupported(message)) => {
                assert!(message.contains("unsupported system: Unknown"));
            }
            other => panic!("expected unsupported error, got {other:?}"),
        }
        fs::remove_dir_all(&root).expect("cleanup temp root");
    }

    #[test]
    fn reports_unsupported_system_without_os_release() {
        let root = std::env::temp_dir().join(format!(
            "mirrorctl-test-missing-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(&root).expect("create empty root");
        let result = detect_with_arch(&root, "x86_64");
        match result {
            Err(Error::Unsupported(message)) => {
                assert!(message.starts_with("unsupported system: "));
            }
            other => panic!("expected unsupported error, got {other:?}"),
        }
        fs::remove_dir_all(&root).expect("cleanup temp root");
    }
}
