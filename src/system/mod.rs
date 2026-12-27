//! 系统识别模块。

mod detect;
mod os_release;

pub use detect::{Arch, Distro, SystemInfo, detect, detect_with_arch};
pub use os_release::parse_os_release;
