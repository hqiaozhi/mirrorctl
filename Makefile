# 构建与打包编排：执行 make 一次性产出全部目标架构的二进制与安装包到 dist/

NAME := mirrorctl
VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
RELEASE := 1
DIST := dist

LINUX_AMD64 := x86_64-unknown-linux-gnu
LINUX_ARM64 := aarch64-unknown-linux-gnu
MACOS_AMD64 := x86_64-apple-darwin
MACOS_ARM64 := aarch64-apple-darwin
WINDOWS_AMD64 := x86_64-pc-windows-gnu

# OpenWrt 路由器 musl 静态目标：前两者为 Tier 2，后两者需 nightly 的 build-std
ROUTER_ARM64 := aarch64-unknown-linux-musl
ROUTER_ARMV7 := armv7-unknown-linux-musleabihf
ROUTER_MIPSEL := mipsel-unknown-linux-musl
ROUTER_MIPS := mips-unknown-linux-musl
ROUTER_NIGHTLY := nightly
# 路由器版本启用体积优化并关闭 unwind
ROUTER_ENV := CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 CARGO_PROFILE_RELEASE_PANIC=abort
# Zig 0.17 的 libzigc 与 rustc 的 strip 链接参数在 MIPS 目标下冲突，改为链接后由 rust-objcopy 去符号
ROUTER_MIPS_ENV := $(ROUTER_ENV) CARGO_PROFILE_RELEASE_STRIP=none
RUST_HOST = $(shell rustc +$(ROUTER_NIGHTLY) -vV | sed -n 's/^host: //p')
RUST_OBJCOPY = $(shell rustc +$(ROUTER_NIGHTLY) --print sysroot)/lib/rustlib/$(RUST_HOST)/bin/rust-objcopy

.PHONY: all clean bins packages linux-packages dmg msi router-toolchain router-bins

all: bins packages router-bins

clean:
	rm -rf $(DIST)

bins: clean
	@mkdir -p $(DIST)
	cargo zigbuild --release --target $(LINUX_AMD64)
	cp target/$(LINUX_AMD64)/release/$(NAME) $(DIST)/$(NAME)-$(VERSION)-linux-amd64
	cargo zigbuild --release --target $(LINUX_ARM64)
	cp target/$(LINUX_ARM64)/release/$(NAME) $(DIST)/$(NAME)-$(VERSION)-linux-arm64
	cargo zigbuild --release --target $(MACOS_AMD64)
	cp target/$(MACOS_AMD64)/release/$(NAME) $(DIST)/$(NAME)-$(VERSION)-darwin-amd64
	cargo zigbuild --release --target $(MACOS_ARM64)
	cp target/$(MACOS_ARM64)/release/$(NAME) $(DIST)/$(NAME)-$(VERSION)-darwin-arm64
	cargo zigbuild --release --target $(WINDOWS_AMD64)
	cp target/$(WINDOWS_AMD64)/release/$(NAME).exe $(DIST)/$(NAME)-$(VERSION)-windows-amd64.exe
	chmod +x $(DIST)/$(NAME)-$(VERSION)-linux-* $(DIST)/$(NAME)-$(VERSION)-darwin-*

router-toolchain:
	@rustup toolchain list | grep -q '^$(ROUTER_NIGHTLY)-' || rustup toolchain install $(ROUTER_NIGHTLY) --profile minimal --component rust-src
	@rustup component list --toolchain $(ROUTER_NIGHTLY) --installed | grep -q '^rust-src' || rustup component add rust-src --toolchain $(ROUTER_NIGHTLY)
	@rustup target list --installed | grep -qx '$(ROUTER_ARM64)' || rustup target add $(ROUTER_ARM64)
	@rustup target list --installed | grep -qx '$(ROUTER_ARMV7)' || rustup target add $(ROUTER_ARMV7)

router-bins: router-toolchain
	@mkdir -p $(DIST)
	$(ROUTER_ENV) cargo zigbuild --release --target $(ROUTER_ARM64)
	cp target/$(ROUTER_ARM64)/release/$(NAME) $(DIST)/$(NAME)-$(VERSION)-openwrt-aarch64
	$(ROUTER_ENV) cargo zigbuild --release --target $(ROUTER_ARMV7)
	cp target/$(ROUTER_ARMV7)/release/$(NAME) $(DIST)/$(NAME)-$(VERSION)-openwrt-armv7
	$(ROUTER_MIPS_ENV) cargo +$(ROUTER_NIGHTLY) zigbuild --release --target $(ROUTER_MIPSEL) -Z build-std=std,panic_abort
	rm -f $(DIST)/$(NAME)-$(VERSION)-openwrt-mipsel
	$(RUST_OBJCOPY) --strip-all target/$(ROUTER_MIPSEL)/release/$(NAME) $(DIST)/$(NAME)-$(VERSION)-openwrt-mipsel
	$(ROUTER_MIPS_ENV) cargo +$(ROUTER_NIGHTLY) zigbuild --release --target $(ROUTER_MIPS) -Z build-std=std,panic_abort
	rm -f $(DIST)/$(NAME)-$(VERSION)-openwrt-mips
	$(RUST_OBJCOPY) --strip-all target/$(ROUTER_MIPS)/release/$(NAME) $(DIST)/$(NAME)-$(VERSION)-openwrt-mips
	chmod +x $(DIST)/$(NAME)-$(VERSION)-openwrt-*

packages: linux-packages dmg msi

linux-packages: bins
	@set -eu; for pair in amd64:x86_64 arm64:aarch64; do \
	  arch="$${pair%%:*}"; rpmarch="$${pair##*:}"; \
	  dir="$(DIST)/.nfpm/$$arch"; mkdir -p "$$dir"; \
	  printf '%s\n' \
	    'name: $(NAME)' \
	    "arch: $$arch" \
	    'platform: linux' \
	    'version: $(VERSION)' \
	    'release: $(RELEASE)' \
	    'section: utils' \
	    'priority: optional' \
	    'maintainer: $(NAME)' \
	    'description: Automatic package mirror switcher for Linux' \
	    'license: MIT' \
	    'contents:' \
	    '  - src: $(CURDIR)/$(DIST)/$(NAME)-$(VERSION)-linux-'"$$arch" \
	    '    dst: /usr/local/bin/$(NAME)' \
	    > "$$dir/nfpm.yaml"; \
	  nfpm package --config "$$dir/nfpm.yaml" --packager deb --target "$(DIST)/$(NAME)_$(VERSION)_$$arch.deb"; \
	  nfpm package --config "$$dir/nfpm.yaml" --packager rpm --target "$(DIST)/$(NAME)-$(VERSION)-$(RELEASE).$$rpmarch.rpm"; \
	done; rm -rf $(DIST)/.nfpm

dmg: bins
	@set -eu; for arch in amd64 arm64; do \
	  stage="$(DIST)/.dmg/$$arch"; rm -rf "$$stage"; mkdir -p "$$stage"; \
	  cp "$(DIST)/$(NAME)-$(VERSION)-darwin-$$arch" "$$stage/$(NAME)"; \
	  chmod +x "$$stage/$(NAME)"; \
	  hdiutil create -quiet -volname "$(NAME) $(VERSION)" -srcfolder "$$stage" -ov -format UDZO "$(DIST)/$(NAME)-$(VERSION)-$$arch.dmg"; \
	done; rm -rf $(DIST)/.dmg

msi: bins
	@set -eu; mkdir -p "$(DIST)/.wix"; \
	printf '%s\n' \
	  '<?xml version="1.0" encoding="UTF-8"?>' \
	  '<Wix xmlns="http://schemas.microsoft.com/wix/2006/wi">' \
	  '  <Product Id="{8F0D4A52-3F7E-4C9A-9A11-7D6E2F5B1C00}" Name="$(NAME)" Language="1033" Version="$(VERSION)" Manufacturer="$(NAME)" UpgradeCode="{8F0D4A52-3F7E-4C9A-9A11-7D6E2F5B1C01}">' \
	  '    <Package InstallerVersion="200" Compressed="yes" InstallScope="perMachine" />' \
	  '    <Media Id="1" Cabinet="product.cab" EmbedCab="yes" />' \
	  '    <Directory Id="TARGETDIR" Name="SourceDir">' \
	  '      <Directory Id="ProgramFiles64Folder">' \
	  '        <Directory Id="INSTALLFOLDER" Name="$(NAME)">' \
	  '          <Component Id="MirrorctlExe" Guid="{8F0D4A52-3F7E-4C9A-9A11-7D6E2F5B1C02}">' \
	  '            <File Id="MirrorctlExeFile" Source="$(CURDIR)/$(DIST)/$(NAME)-$(VERSION)-windows-amd64.exe" KeyPath="yes" />' \
	  '          </Component>' \
	  '        </Directory>' \
	  '      </Directory>' \
	  '    </Directory>' \
	  '    <Feature Id="Main" Title="$(NAME)" Level="1">' \
	  '      <ComponentRef Id="MirrorctlExe" />' \
	  '    </Feature>' \
	  '  </Product>' \
	  '</Wix>' > "$(DIST)/.wix/$(NAME).wxs"; \
	wixl -a x64 -o "$(DIST)/$(NAME)-$(VERSION)-amd64.msi" "$(DIST)/.wix/$(NAME).wxs"; \
	rm -rf $(DIST)/.wix
