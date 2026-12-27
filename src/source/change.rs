//! 单文件变更描述。

use std::path::{Path, PathBuf};

use crate::source::files;

/// 计划写入的一个文件：path 为系统绝对路径，content 为完整新内容。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    pub path: String,
    pub content: String,
}

impl FileChange {
    pub fn new(path: &str, content: String) -> Self {
        Self {
            path: path.to_string(),
            content,
        }
    }

    /// 解析为实际根目录下的目标路径。
    pub fn target(&self, root: &Path) -> PathBuf {
        files::rooted(root, &self.path)
    }
}
