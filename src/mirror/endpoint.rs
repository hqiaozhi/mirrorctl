//! 镜像端点：协议、仓库基地址与官方源地址构造。

use crate::constants::{
    DEBIAN_ARCHIVE_HOST, DEBIAN_MAIN_HOST, RASPBIAN_HOST, UBUNTU_ARCHIVE_HOST, UBUNTU_PORTS_HOST,
};
use crate::mirror::branch::{
    debian_main_branch, debian_major, debian_security_branch, repo_branch,
};
use crate::mirror::official::official_addresses;
use crate::system::{Arch, CloudVendor, Distro, SystemInfo};

/// 官方源占位名。
pub const OFFICIAL: &str = "official";

/// 传输协议。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    Http,
    Https,
}

impl Protocol {
    /// 协议字符串。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Http => "http",
            Self::Https => "https",
        }
    }

    /// 解析协议名称。
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.to_ascii_lowercase().as_str() {
            "http" => Some(Self::Http),
            "https" => Some(Self::Https),
            _ => None,
        }
    }
}

/// 一个仓库基地址：主机（可含路径前缀）+ 仓库分支目录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoBase {
    pub host: String,
    pub branch: String,
}

impl RepoBase {
    pub fn new(host: impl Into<String>, branch: impl Into<String>) -> Self {
        Self {
            host: host.into(),
            branch: branch.into(),
        }
    }

    /// 拼接完整 URL。
    pub fn url(&self, protocol: Protocol) -> String {
        if self.branch.is_empty() {
            format!("{}://{}", protocol.as_str(), self.host)
        } else {
            format!("{}://{}/{}", protocol.as_str(), self.host, self.branch)
        }
    }
}

/// 换源端点：主仓库、安全更新仓库与 Linux Mint 底层系统仓库。
#[derive(Debug, Clone)]
pub struct Endpoint {
    pub protocol: Protocol,
    pub official: bool,
    pub main: RepoBase,
    pub security: RepoBase,
    pub base: Option<RepoBase>,
}

impl Endpoint {
    /// 主仓库 URL。
    pub fn main_url(&self) -> String {
        self.main.url(self.protocol)
    }

    /// 安全更新仓库 URL。
    pub fn security_url(&self) -> String {
        self.security.url(self.protocol)
    }

    /// 底层系统仓库 URL（仅 Linux Mint 使用）。
    pub fn base_url(&self) -> Option<String> {
        self.base.as_ref().map(|base| base.url(self.protocol))
    }

    /// 展示用地址：官方源附加 official 标记。
    pub fn display(&self) -> String {
        let mut text = self.main_url();
        if self.official {
            text.push_str(" (official)");
        }
        text
    }
}

/// 规范化用户输入的镜像地址：去掉协议前缀与尾部斜杠。
pub fn normalize_host(raw: &str) -> String {
    let trimmed = raw.trim();
    let without_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);
    without_scheme.trim_end_matches('/').to_string()
}

/// 构造指定镜像 host 的换源端点。
pub fn build_endpoint(sys: &SystemInfo, raw_host: &str, protocol: Protocol) -> Endpoint {
    let host = normalize_host(raw_host);
    if host == OFFICIAL {
        return official_endpoint(sys, protocol);
    }
    // 阿里云、华为云、天翼云内网镜像仅支持 HTTP，匹配后强制使用 HTTP。
    let protocol = match CloudVendor::from_intranet_host(&host) {
        Some(vendor) if vendor.intranet_http_only() => Protocol::Http,
        _ => protocol,
    };
    let main = RepoBase::new(host.clone(), repo_branch(sys, Some(&host)));
    let security = if sys.distro == Distro::Debian {
        RepoBase::new(host.clone(), debian_security_branch(sys))
    } else {
        main.clone()
    };
    let base = derived_base(sys, &host, false);
    Endpoint {
        protocol,
        official: false,
        main,
        security,
        base,
    }
}

/// 构造官方源端点。
pub fn official_endpoint(sys: &SystemInfo, protocol: Protocol) -> Endpoint {
    // Linux Mint 官方仓库 packages.linuxmint.com 不提供 HTTPS
    let protocol = if sys.distro == Distro::LinuxMint {
        Protocol::Http
    } else {
        protocol
    };
    let (host, branch, security) = official_addresses(sys);
    let main_branch = if branch.is_empty() && sys.distro == Distro::Deepin {
        repo_branch(sys, None)
    } else {
        branch.to_string()
    };
    let main = RepoBase::new(host, main_branch);
    let security = match security {
        Some((host, branch)) => RepoBase::new(host, branch),
        None => main.clone(),
    };
    let base = derived_base(sys, host, true);
    Endpoint {
        protocol,
        official: true,
        main,
        security,
        base,
    }
}

fn derived_base(sys: &SystemInfo, host: &str, official: bool) -> Option<RepoBase> {
    match sys.distro {
        Distro::LinuxMint => mint_base(sys, host, official),
        Distro::RaspberryPiOs => Some(raspberry_base(sys, host, official)),
        _ => None,
    }
}

fn mint_base(sys: &SystemInfo, host: &str, official: bool) -> Option<RepoBase> {
    if sys.name.to_ascii_uppercase().contains("LMDE") {
        let codename = sys
            .debian_codename
            .clone()
            .unwrap_or_else(|| "bookworm".to_string());
        let branch = match codename.as_str() {
            "jessie" | "stretch" | "buster" | "bullseye" => "debian-archive/debian",
            _ => "debian",
        };
        if official {
            Some(RepoBase::new(DEBIAN_MAIN_HOST, branch))
        } else {
            Some(RepoBase::new(host, branch))
        }
    } else {
        let branch = if sys.arch.is_x86() {
            "ubuntu"
        } else {
            "ubuntu-ports"
        };
        if official {
            let base_host = if sys.arch.is_x86() {
                UBUNTU_ARCHIVE_HOST
            } else {
                UBUNTU_PORTS_HOST
            };
            Some(RepoBase::new(base_host, branch))
        } else {
            Some(RepoBase::new(host, branch))
        }
    }
}

/// Raspberry Pi OS 底层系统仓库：64 位使用 Debian，32 位使用 Raspbian。
fn raspberry_base(sys: &SystemInfo, host: &str, official: bool) -> RepoBase {
    let debian_arch = sys.arch.is_x86() || sys.arch == Arch::Aarch64;
    if debian_arch {
        if official {
            let base_host = if debian_major(sys) <= 11 {
                DEBIAN_ARCHIVE_HOST
            } else {
                DEBIAN_MAIN_HOST
            };
            RepoBase::new(base_host, "debian")
        } else {
            RepoBase::new(host, debian_main_branch(sys))
        }
    } else if official {
        RepoBase::new(RASPBIAN_HOST, "raspbian")
    } else {
        RepoBase::new(host, "raspbian/raspbian")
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
    fn builds_mirror_urls_with_overrides() {
        let rocky = sys(Distro::Rocky, 9, "", Arch::X86_64);
        let aliyun = build_endpoint(&rocky, "https://mirrors.aliyun.com/", Protocol::Https);
        assert_eq!(aliyun.main_url(), "https://mirrors.aliyun.com/rockylinux");
        let tuna = build_endpoint(&rocky, "mirrors.tuna.tsinghua.edu.cn", Protocol::Http);
        assert_eq!(tuna.main_url(), "http://mirrors.tuna.tsinghua.edu.cn/rocky");
    }

    #[test]
    fn debian_archive_and_security_rules() {
        let bullseye = sys(Distro::Debian, 11, "bullseye", Arch::X86_64);
        let endpoint = build_endpoint(&bullseye, "mirrors.aliyun.com", Protocol::Https);
        assert_eq!(endpoint.main.branch, "debian-archive/debian");
        assert_eq!(endpoint.security.branch, "debian-security");

        let buster = sys(Distro::Debian, 10, "buster", Arch::X86_64);
        let endpoint = build_endpoint(&buster, "mirrors.aliyun.com", Protocol::Https);
        assert_eq!(endpoint.security.branch, "debian-archive/debian-security");
    }

    #[test]
    fn ubuntu_arm_uses_ports() {
        let arm = sys(Distro::Ubuntu, 24, "noble", Arch::Aarch64);
        let endpoint = build_endpoint(&arm, "mirrors.ustc.edu.cn", Protocol::Https);
        assert_eq!(endpoint.main.branch, "ubuntu-ports");
    }

    #[test]
    fn http_only_intranet_hosts_force_http() {
        let ubuntu = sys(Distro::Ubuntu, 24, "noble", Arch::X86_64);
        for host in [
            "mirrors.cloud.aliyuncs.com",
            "mirrors.myhuaweicloud.com",
            "internal.mirrors.ctyun.cn",
        ] {
            let endpoint = build_endpoint(&ubuntu, host, Protocol::Https);
            assert_eq!(endpoint.protocol, Protocol::Http, "{host}");
            assert!(endpoint.main_url().starts_with("http://"), "{host}");
        }
        for host in ["mirrors.tencentyun.com", "mirrors.ivolces.com"] {
            let https = build_endpoint(&ubuntu, host, Protocol::Https);
            assert_eq!(https.protocol, Protocol::Https, "{host}");
            assert!(https.main_url().starts_with("https://"), "{host}");
            let http = build_endpoint(&ubuntu, host, Protocol::Http);
            assert_eq!(http.protocol, Protocol::Http, "{host}");
        }
    }

    #[test]
    fn official_endpoints_are_distro_specific() {
        let debian = sys(Distro::Debian, 12, "bookworm", Arch::X86_64);
        let official = official_endpoint(&debian, Protocol::Https);
        assert_eq!(official.main_url(), "https://deb.debian.org/debian");
        assert_eq!(
            official.security_url(),
            "https://security.debian.org/debian-security"
        );

        let rocky = sys(Distro::Rocky, 9, "", Arch::X86_64);
        let official = official_endpoint(&rocky, Protocol::Http);
        assert_eq!(official.main_url(), "http://dl.rockylinux.org/pub/rocky");

        let stream = sys(Distro::CentOSStream, 9, "", Arch::X86_64);
        let official = official_endpoint(&stream, Protocol::Https);
        assert_eq!(official.main_url(), "https://mirror.stream.centos.org");

        let mint = sys(Distro::LinuxMint, 22, "wilma", Arch::X86_64);
        let official = official_endpoint(&mint, Protocol::Https);
        assert_eq!(official.main_url(), "http://packages.linuxmint.com");

        let bullseye = sys(Distro::Debian, 11, "bullseye", Arch::X86_64);
        let official = official_endpoint(&bullseye, Protocol::Https);
        assert_eq!(official.main_url(), "https://archive.debian.org/debian");
        assert_eq!(
            official.security_url(),
            "https://security.debian.org/debian-security"
        );

        let ubuntu_arm = sys(Distro::Ubuntu, 24, "noble", Arch::Aarch64);
        let official = official_endpoint(&ubuntu_arm, Protocol::Https);
        assert_eq!(official.main_url(), "https://ports.ubuntu.com/ubuntu-ports");

        let centos7_arm = sys(Distro::CentOS, 7, "", Arch::Aarch64);
        let official = official_endpoint(&centos7_arm, Protocol::Https);
        assert_eq!(official.main_url(), "https://vault.centos.org/altarch");
    }
}
