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
fn detects_zorin_raspberry_pi_openkylin_and_nixos() {
    let zorin = detect_os(
        "NAME=\"Zorin OS\"\nID=zorin\nVERSION_ID=\"18\"\nVERSION_CODENAME=noble\n",
        "x86_64",
    );
    assert_eq!(zorin.distro, Distro::Zorin);
    assert_eq!(zorin.codename, "noble");

    let kylin = detect_os(
        "NAME=\"openKylin\"\nID=openkylin\nVERSION_ID=\"2.0\"\nVERSION_CODENAME=nile\n",
        "x86_64",
    );
    assert_eq!(kylin.distro, Distro::OpenKylin);
    assert_eq!(kylin.codename, "nile");

    let nix = detect_os(
        "NAME=NixOS\nID=nixos\nVERSION_ID=\"25.11\"\nVERSION_CODENAME=xantusia\n",
        "x86_64",
    );
    assert_eq!(nix.distro, Distro::NixOS);
    assert_eq!(nix.version_id, "25.11");

    let openwrt = detect_os(
        "NAME=\"OpenWrt\"\nID=\"openwrt\"\nVERSION_ID=\"25.12.7\"\nOPENWRT_BOARD=\"x86/64\"\nOPENWRT_ARCH=\"x86_64\"\n",
        "x86_64",
    );
    assert_eq!(openwrt.distro, Distro::OpenWrt);
    assert_eq!(openwrt.board, "x86/64");
    assert_eq!(openwrt.pkg_arch, "x86_64");

    let root = temp_root(
        "PRETTY_NAME=\"Raspbian GNU/Linux 12 (bookworm)\"\nID=debian\nVERSION_ID=\"12\"\n",
    );
    fs::write(root.join("etc/rpi-issue"), "Raspberry Pi reference\n").expect("write rpi-issue");
    let rpi = detect_with_arch(&root, "aarch64").expect("detect raspberry pi os");
    assert_eq!(rpi.distro, Distro::RaspberryPiOs);
    assert_eq!(rpi.codename, "bookworm");
    fs::remove_dir_all(&root).expect("cleanup temp root");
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
