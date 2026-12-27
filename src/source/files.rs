//! 系统根目录感知的文件读取辅助函数，便于在测试中注入临时根目录。

use std::fs;
use std::path::{Path, PathBuf};

/// 把系统绝对路径（如 /etc/apt/sources.list）解析到实际根目录下。
pub fn rooted(root: &Path, abs: &str) -> PathBuf {
    root.join(abs.trim_start_matches('/'))
}

/// 读取已存在的文件内容；文件不存在或不可读时返回 None（由后续写入阶段暴露问题）。
pub fn read_existing(root: &Path, abs: &str) -> Option<String> {
    fs::read_to_string(rooted(root, abs)).ok()
}

/// 判断文件是否存在。
pub fn exists(root: &Path, abs: &str) -> bool {
    rooted(root, abs).exists()
}

/// 是否存在有效配置行（非空且非注释）。
pub fn has_active_lines(content: &str) -> bool {
    content
        .lines()
        .any(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
}

/// 列出目录下指定后缀的文件，返回系统绝对路径并排序；目录不可读时返回空列表。
pub fn list_files(root: &Path, abs_dir: &str, suffix: &str) -> Vec<String> {
    let dir = rooted(root, abs_dir);
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(_) => return Vec::new(),
    };
    let mut names: Vec<String> = entries
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(suffix))
        .collect();
    names.sort();
    names
        .into_iter()
        .map(|name| format!("{}/{}", abs_dir.trim_end_matches('/'), name))
        .collect()
}
