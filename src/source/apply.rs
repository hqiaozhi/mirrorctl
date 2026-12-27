//! 换源计划的落地：权限检查、备份与写入。

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::errors::{Error, Result};
use crate::source::files;
use crate::source::plan::SwitchPlan;

/// 写入选项。
#[derive(Debug, Clone)]
pub struct ApplyOptions {
    /// 写入前是否备份原有文件。
    pub backup: bool,
}

/// 写入结果。
#[derive(Debug, Default)]
pub struct ApplyReport {
    /// 备份目录（实际根目录下的绝对路径）。
    pub backup_dir: Option<PathBuf>,
    /// 已写入的文件路径。
    pub written: Vec<PathBuf>,
}

/// 检查当前进程是否具备 root 权限（仅 Linux 有效）。
pub fn ensure_root() -> Result<()> {
    let status = fs::read_to_string("/proc/self/status")
        .map_err(|error| Error::io("read /proc/self/status", error))?;
    let uid_line = status
        .lines()
        .find(|line| line.starts_with("Uid:"))
        .ok_or_else(|| Error::Internal("Uid line missing in /proc/self/status".to_string()))?;
    let effective = uid_line
        .split_whitespace()
        .nth(2)
        .and_then(|value| value.parse::<u32>().ok())
        .ok_or_else(|| Error::Internal("cannot parse effective uid".to_string()))?;
    if effective != 0 {
        return Err(Error::PermissionDenied);
    }
    Ok(())
}

/// 执行换源计划：先备份全部将修改的既有文件，再统一写入。
pub fn apply(plan: &SwitchPlan, root: &Path, options: &ApplyOptions) -> Result<ApplyReport> {
    if plan.changes.is_empty() {
        return Ok(ApplyReport::default());
    }
    let backup_dir = if options.backup {
        Some(backup_existing(plan, root)?)
    } else {
        None
    };
    let mut written = Vec::new();
    for change in &plan.changes {
        let target = change.target(root);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                Error::io(format!("create directory {}", parent.display()), error)
            })?;
        }
        fs::write(&target, change.content.as_bytes())
            .map_err(|error| Error::io(format!("write {}", target.display()), error))?;
        written.push(target);
    }
    Ok(ApplyReport {
        backup_dir,
        written,
    })
}

fn backup_existing(plan: &SwitchPlan, root: &Path) -> Result<PathBuf> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| Error::Internal(format!("system clock error: {error}")))?
        .as_secs();
    let abs_dir = format!("/var/backups/mirrorctl/{stamp}");
    let backup_dir = files::rooted(root, &abs_dir);
    fs::create_dir_all(&backup_dir)
        .map_err(|error| Error::io(format!("create backup dir {}", backup_dir.display()), error))?;
    for change in &plan.changes {
        let target = change.target(root);
        if !target.exists() {
            continue;
        }
        let backup = backup_dir.join(change.path.trim_start_matches('/'));
        if let Some(parent) = backup.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                Error::io(
                    format!("create backup directory {}", parent.display()),
                    error,
                )
            })?;
        }
        fs::copy(&target, &backup).map_err(|error| {
            Error::io(
                format!("backup {} to {}", target.display(), backup.display()),
                error,
            )
        })?;
    }
    Ok(backup_dir)
}
