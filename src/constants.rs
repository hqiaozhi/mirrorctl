//! 仓库地址常量：集中定义官方源主机、特殊仓库 URL 与公共镜像主机。

/// Debian 归档仓库主机。
pub const DEBIAN_ARCHIVE_HOST: &str = "archive.debian.org";
/// Debian 安全更新仓库主机。
pub const DEBIAN_SECURITY_HOST: &str = "security.debian.org";
/// Debian 主仓库主机。
pub const DEBIAN_MAIN_HOST: &str = "deb.debian.org";

/// Ubuntu 官方主仓库主机。
pub const UBUNTU_ARCHIVE_HOST: &str = "archive.ubuntu.com";
/// Ubuntu 非 x86 架构仓库主机。
pub const UBUNTU_PORTS_HOST: &str = "ports.ubuntu.com";

/// Kali Linux 官方仓库主机。
pub const KALI_HOST: &str = "http.kali.org";
/// Linux Mint 官方仓库主机。
pub const LINUX_MINT_HOST: &str = "packages.linuxmint.com";
/// Deepin 官方仓库主机。
pub const DEEPIN_HOST: &str = "community-packages.deepin.com";
/// Raspberry Pi OS 专用仓库主机。
pub const RASPBERRY_PI_ARCHIVE_HOST: &str = "archive.raspberrypi.org";
/// Raspbian 官方仓库主机。
pub const RASPBIAN_HOST: &str = "raspbian.raspberrypi.org";
/// openKylin 官方仓库主机。
pub const OPENKYLIN_HOST: &str = "archive.build.openkylin.top";

/// NixOS 官方二进制缓存主机。
pub const NIXOS_CACHE_HOST: &str = "cache.nixos.org";
/// NixOS 官方二进制缓存地址。
pub const NIXOS_OFFICIAL_CACHE_URL: &str = "https://cache.nixos.org/";
/// NixOS 官方频道地址。
pub const NIXOS_OFFICIAL_CHANNELS_URL: &str = "https://nixos.org/channels";

/// OpenWrt 官方下载主机。
pub const OPENWRT_DOWNLOAD_HOST: &str = "downloads.openwrt.org";

/// CentOS 归档仓库主机。
pub const CENTOS_VAULT_HOST: &str = "vault.centos.org";
/// CentOS Stream 官方仓库主机。
pub const CENTOS_STREAM_HOST: &str = "mirror.stream.centos.org";
/// CentOS 历史镜像主机。
pub const CENTOS_MIRROR_HOST: &str = "mirror.centos.org";
/// CentOS 镜像列表主机。
pub const CENTOS_METALINK_HOST: &str = "mirrors.centos.org";

/// Rocky Linux 官方仓库主机。
pub const ROCKY_OFFICIAL_HOST: &str = "dl.rockylinux.org";
/// Rocky Linux 下载主机。
pub const ROCKY_DOWNLOAD_HOST: &str = "download.rockylinux.org";
/// Rocky Linux 镜像列表主机。
pub const ROCKY_MIRROR_HOST: &str = "mirrors.rockylinux.org";

/// AlmaLinux 官方仓库主机。
pub const ALMA_OFFICIAL_HOST: &str = "repo.almalinux.org";
/// AlmaLinux 镜像列表主机。
pub const ALMA_MIRROR_HOST: &str = "mirrors.almalinux.org";

/// Fedora 官方仓库主机。
pub const FEDORA_OFFICIAL_HOST: &str = "dl.fedoraproject.org";
/// Fedora 下载主机。
pub const FEDORA_DOWNLOAD_HOST: &str = "download.fedoraproject.org";
/// Fedora 仓库模板占位主机。
pub const FEDORA_TEMPLATE_HOST: &str = "download.example";

/// openEuler 官方仓库主机。
pub const OPENEULER_HOST: &str = "repo.openeuler.org";
/// Anolis OS 官方仓库主机。
pub const ANOLIS_HOST: &str = "mirrors.openanolis.cn";
/// OpenCloudOS 官方仓库主机。
pub const OPENCLOUDOS_HOST: &str = "mirrors.opencloudos.tech";

/// Arch Linux 官方仓库主机。
pub const ARCH_OFFICIAL_HOST: &str = "mirror.pkgbuild.com";
/// Arch Linux ARM 官方仓库主机。
pub const ARCH_ARM_OFFICIAL_HOST: &str = "mirror.archlinuxarm.org";
/// Manjaro 官方仓库主机。
pub const MANJARO_OFFICIAL_HOST: &str = "mirrors2.manjaro.org";

/// Alpine Linux 官方仓库主机。
pub const ALPINE_OFFICIAL_HOST: &str = "dl-cdn.alpinelinux.org";
/// openSUSE 官方下载主机。
pub const OPENSUSE_DOWNLOAD_HOST: &str = "download.opensuse.org";
/// openSUSE CDN 主机。
pub const OPENSUSE_CDN_HOST: &str = "cdn.opensuse.org";
/// Gentoo distfiles 主机。
pub const GENTOO_DISTFILES_HOST: &str = "distfiles.gentoo.org";
/// Gentoo 官方 rsync 主机。
pub const GENTOO_RSYNC_HOST: &str = "rsync.gentoo.org";
/// Void Linux 官方仓库主机。
pub const VOID_OFFICIAL_HOST: &str = "repo-default.voidlinux.org";

/// 阿里云镜像主机。
pub const ALIYUN_MIRROR_HOST: &str = "mirrors.aliyun.com";
/// 腾讯云镜像主机。
pub const TENCENT_MIRROR_HOST: &str = "mirrors.tencent.com";
/// 华为云镜像主机。
pub const HUAWEICLOUD_MIRROR_HOST: &str = "mirrors.huaweicloud.com";
/// 天翼云镜像主机。
pub const CTYUN_MIRROR_HOST: &str = "mirrors.ctyun.cn";
/// 火山引擎镜像主机。
pub const VOLCES_MIRROR_HOST: &str = "mirrors.volces.com";

/// 阿里云 ECS 内网镜像主机。
pub const ALIYUN_INTRANET_HOST: &str = "mirrors.cloud.aliyuncs.com";
/// 腾讯云内网镜像主机。
pub const TENCENT_INTRANET_HOST: &str = "mirrors.tencentyun.com";
/// 华为云内网镜像主机。
pub const HUAWEICLOUD_INTRANET_HOST: &str = "mirrors.myhuaweicloud.com";
/// 天翼云内网镜像主机。
pub const CTYUN_INTRANET_HOST: &str = "internal.mirrors.ctyun.cn";
/// 火山引擎内网镜像主机。
pub const VOLCES_INTRANET_HOST: &str = "mirrors.ivolces.com";
