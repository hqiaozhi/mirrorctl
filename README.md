# mirrorctl

Linux 通用发行版换源工具：自动识别系统、并发测速选择最快镜像并切换软件源，同时提供交互式终端界面。

支持 Debian、Ubuntu、Zorin OS、Kali、Linux Mint、Deepin、Raspberry Pi OS、openKylin、RHEL、CentOS、Rocky Linux、AlmaLinux、Oracle Linux、Fedora、openEuler、Anolis OS、OpenCloudOS、Arch Linux、Manjaro、Alpine、openSUSE Leap/Tumbleweed、Gentoo、Void Linux、NixOS、OpenWrt。

## 构建

依赖：Rust、cargo-zigbuild、zig、nfpm、wixl（Windows 安装包）、hdiutil（macOS 安装包）。

```sh
make
```

产物输出到 `dist/`，包含多平台二进制、deb/rpm 安装包以及 msi/dmg 安装包。也可直接用 `cargo build --release` 构建当前平台可执行文件。

OpenWrt 路由器版本（musl 静态链接）会同时产出 `openwrt-aarch64`、`openwrt-armv7`、`openwrt-mipsel`、`openwrt-mips`，其中 MIPS 目标依赖 nightly 工具链与 `rust-src`。首次构建前可执行 `make router-toolchain` 安装所需工具链组件，也可单独执行 `make router-bins` 只构建路由器版本。

## 安装

从 `dist/` 选择对应平台的安装包安装，例如：

```sh
sudo dpkg -i dist/mirrorctl_0.1.0_amd64.deb
sudo rpm -i dist/mirrorctl-0.1.0-1.x86_64.rpm
```

## 一键自动换源

直接执行发布页脚本，自动识别系统与架构、下载对应二进制并完成自动换源（需要 root 权限）：

```sh
sudo sh -c "$(curl -fsSL https://github.com/hqiaozhi/mirrorctl/releases/latest/download/mirrorctl.sh)"
```

脚本支持 Linux `amd64`/`arm64` 以及 OpenWrt `aarch64`/`armv7`/`mipsel`/`mips`，默认自动识别最新 Release 版本，可通过环境变量 `MIRRORCTL_VERSION` 指定其他版本（如 `v0.1.0`）。

## 使用

自动并发探测国内镜像（default + edu），按延迟选择最快源并以 https 模式切换；在云厂商实例上优先使用已验证可用的内网源（需要 root 权限）：

```sh
sudo mirrorctl
```

查看帮助与版本：

```sh
mirrorctl -h
mirrorctl --version
```

查看支持的 Linux 发行版：

```sh
mirrorctl -d
mirrorctl --distros
```

查看可选源（显示 ID、名称、地址）：

```sh
mirrorctl -l
mirrorctl --list

# 只看某个分组，或查看 http 地址
mirrorctl -l -g edu
mirrorctl -l --http
```

按 ID 切换源（默认使用 https，可搭配 `--http` / `--https`）：

```sh
sudo mirrorctl -u aliyun
sudo mirrorctl --use tuna --http
sudo mirrorctl -u official
```

启动交互式换源界面：

```sh
sudo mirrorctl tui
```

常用选项：

```sh
# 限定镜像分组：default（默认）、edu（教育网）、abroad（海外）；不指定时探测国内镜像（default + edu）
sudo mirrorctl -g edu

# 指定协议：https（默认）或 http
sudo mirrorctl -p http
sudo mirrorctl --http
sudo mirrorctl --https

# 跳过测速，使用指定镜像主机
sudo mirrorctl -m mirrors.ustc.edu.cn

# 恢复官方源
sudo mirrorctl --official

# 仅预览将要修改的源文件，不写入
mirrorctl --dry-run

# 不备份原有源文件
sudo mirrorctl --no-backup

# TUI 指定分组与协议
sudo mirrorctl tui -g edu -p https
```

换源前原文件会备份到 `/var/backups/mirrorctl/`。NixOS 换源会更新 `/etc/nix/nix.conf` 并执行 `nix-channel --add/--update` 切换频道。TUI 内按键：`↑/↓` 或 `j/k` 选择，`Enter` 确认应用，`p` 切换协议，`r` 重新测速，`Tab` 切换分组，`q` 退出。

## 云厂商内网源

在阿里云、腾讯云、华为云、天翼云、火山引擎实例上运行时，会自动识别云厂商并优先使用内网镜像源，无需手动指定：

- 阿里云：`mirrors.cloud.aliyuncs.com`（仅 HTTP）
- 腾讯云：`mirrors.tencentyun.com`（支持 HTTP / HTTPS）
- 华为云：`mirrors.myhuaweicloud.com`（仅 HTTP）
- 天翼云：`internal.mirrors.ctyun.cn`（仅 HTTP）
- 火山引擎：`mirrors.ivolces.com`（支持 HTTPS）

自动模式下内网源会作为候选参与测速，验证可用时优先使用，其余国内源按延迟选择；手动指定 `-u aliyun`、`-u tencent`、`-u huaweicloud`、`-u ctyun`、`-u volces` 或对应 `-m` 主机时也会自动切换为内网地址，若内网源不可用则回退到公网源。其中阿里云、华为云、天翼云内网源仅支持 HTTP，使用时会自动强制为 HTTP；腾讯云与火山引擎内网源支持 HTTPS，沿用请求的协议。TUI 的 `default` 分组列表中会额外显示对应内网源。
