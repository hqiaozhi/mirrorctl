//! 换源计划：根据系统信息与端点生成待写入文件列表。

use std::path::Path;

use crate::errors::Result;
use crate::mirror::Endpoint;
use crate::source::change::FileChange;
use crate::source::render;
use crate::system::{Distro, SystemInfo};

/// 一次换源的完整计划。
#[derive(Debug, Clone)]
pub struct SwitchPlan {
    pub system: SystemInfo,
    pub endpoint: Endpoint,
    pub changes: Vec<FileChange>,
}

/// 构造换源计划，root 为文件系统根目录（正常运行时为 "/"）。
pub fn build_plan(sys: &SystemInfo, endpoint: &Endpoint, root: &Path) -> Result<SwitchPlan> {
    let changes = match sys.distro {
        Distro::Debian | Distro::Ubuntu | Distro::Kali | Distro::LinuxMint | Distro::Deepin => {
            render::debian::plan(sys, endpoint, root)?
        }
        Distro::Rhel
        | Distro::CentOS
        | Distro::CentOSStream
        | Distro::Rocky
        | Distro::AlmaLinux
        | Distro::Oracle
        | Distro::Fedora
        | Distro::OpenEuler
        | Distro::Anolis
        | Distro::OpenCloudOS => render::redhat::plan(sys, endpoint, root)?,
        Distro::OpenSuseLeap | Distro::OpenSuseTumbleweed => {
            render::suse::plan(sys, endpoint, root)?
        }
        Distro::Arch | Distro::Manjaro => render::arch::plan(sys, endpoint, root)?,
        Distro::Alpine => render::alpine::plan(sys, endpoint, root)?,
        Distro::Gentoo => render::gentoo::plan(sys, endpoint, root)?,
        Distro::Void => render::void::plan(sys, endpoint, root)?,
    };
    Ok(SwitchPlan {
        system: sys.clone(),
        endpoint: endpoint.clone(),
        changes,
    })
}
