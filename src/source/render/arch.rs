//! Arch Linux / Manjaro pacman 镜像列表渲染。

use std::path::Path;

use crate::errors::Result;
use crate::mirror::Endpoint;
use crate::source::change::FileChange;
use crate::system::{Distro, SystemInfo};

const MIRRORLIST: &str = "/etc/pacman.d/mirrorlist";

/// 生成 pacman 换源计划。
pub fn plan(sys: &SystemInfo, endpoint: &Endpoint, _root: &Path) -> Result<Vec<FileChange>> {
    let base = endpoint.main_url();
    let server = if sys.distro == Distro::Manjaro {
        format!("Server = {base}/stable/$repo/$arch")
    } else if sys.arch.is_x86() {
        format!("Server = {base}/$repo/os/$arch")
    } else {
        format!("Server = {base}/$arch/$repo")
    };
    let content = format!("##\n## mirrorctl generated mirrorlist\n##\n{server}\n");
    Ok(vec![FileChange::new(MIRRORLIST, content)])
}
