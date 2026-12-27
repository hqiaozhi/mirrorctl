//! 软件源模块：生成换源计划、备份并写入系统源文件。

mod apply;
mod change;
mod files;
mod plan;
mod render;

pub use apply::{ApplyOptions, ApplyReport, apply, ensure_root};
pub use change::FileChange;
pub use plan::{SwitchPlan, build_plan};
