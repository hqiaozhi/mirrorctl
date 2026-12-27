#!/bin/sh
# mirrorctl 一键自动换源脚本：按当前系统与架构从 GitHub Release 下载对应二进制并执行。
set -eu

DEFAULT_VERSION="v0.1.0"

detect_latest_version() {
  if command -v curl >/dev/null 2>&1; then
    curl -fsSLI -o /dev/null -w '%{url_effective}' \
      https://github.com/hqiaozhi/mirrorctl/releases/latest 2>/dev/null \
      | sed -n 's#.*/tag/##p'
  elif command -v wget >/dev/null 2>&1; then
    wget -qO- https://api.github.com/repos/hqiaozhi/mirrorctl/releases/latest 2>/dev/null \
      | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n 1
  fi
}

if [ -n "${MIRRORCTL_VERSION:-}" ]; then
  VERSION="$MIRRORCTL_VERSION"
else
  VERSION="$(detect_latest_version || true)"
  [ -n "$VERSION" ] || VERSION="$DEFAULT_VERSION"
fi

if [ "$(uname -s)" != "Linux" ]; then
  echo "mirrorctl only supports Linux and OpenWrt" >&2
  exit 1
fi

if [ "$(id -u)" -ne 0 ]; then
  echo "please run as root (e.g. with sudo)" >&2
  exit 1
fi

MACHINE="$(uname -m)"
if [ -f /etc/openwrt_release ]; then
  case "$MACHINE" in
    aarch64) TARGET=openwrt-aarch64 ;;
    armv7l|armv7) TARGET=openwrt-armv7 ;;
    mipsel) TARGET=openwrt-mipsel ;;
    mips) TARGET=openwrt-mips ;;
    *) echo "unsupported OpenWrt arch: $MACHINE" >&2; exit 1 ;;
  esac
else
  case "$MACHINE" in
    x86_64|amd64) TARGET=linux-amd64 ;;
    aarch64|arm64) TARGET=linux-arm64 ;;
    *) echo "unsupported Linux arch: $MACHINE" >&2; exit 1 ;;
  esac
fi

ASSET="mirrorctl-${VERSION#v}-${TARGET}"
URL="https://github.com/hqiaozhi/mirrorctl/releases/download/${VERSION}/${ASSET}"
BIN="$(mktemp /tmp/mirrorctl.XXXXXX)"
trap "rm -f $BIN" 0

echo "Downloading $URL"
if command -v curl >/dev/null 2>&1; then
  curl -fsSL "$URL" -o "$BIN"
else
  wget -qO "$BIN" "$URL"
fi
chmod +x "$BIN"
mkdir -p /usr/local/bin
cp "$BIN" /usr/local/bin/mirrorctl
chmod 0755 /usr/local/bin/mirrorctl
echo "Installed to /usr/local/bin/mirrorctl"
/usr/local/bin/mirrorctl
