//! openSUSE zypper 仓库文件渲染。

use std::path::Path;

use crate::constants::{OPENSUSE_CDN_HOST, OPENSUSE_DOWNLOAD_HOST};
use crate::errors::{Error, Result};
use crate::mirror::Endpoint;
use crate::source::change::FileChange;
use crate::source::files;
use crate::source::render::url::replace_scheme_prefix;
use crate::system::SystemInfo;

const REPOS_DIR: &str = "/etc/zypp/repos.d";

/// 生成 openSUSE 换源计划：改写 zypper repo 的 baseurl。
pub fn plan(_sys: &SystemInfo, endpoint: &Endpoint, root: &Path) -> Result<Vec<FileChange>> {
    let base = endpoint.main_url();
    let paths = files::list_files(root, REPOS_DIR, ".repo");
    if paths.is_empty() {
        return Err(Error::unsupported(format!(
            "no repository files found in {REPOS_DIR}"
        )));
    }
    let mut changes = Vec::new();
    for path in paths {
        let Some(original) = files::read_existing(root, &path) else {
            continue;
        };
        let updated = rewrite_repo_content(&original, &base);
        if updated != original {
            changes.push(FileChange::new(&path, updated));
        }
    }
    Ok(changes)
}

fn rewrite_repo_content(content: &str, base: &str) -> String {
    let mut lines = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("baseurl=") || trimmed.starts_with("gpgkey=") {
            let mut updated = replace_scheme_prefix(line, OPENSUSE_DOWNLOAD_HOST, base);
            updated = replace_scheme_prefix(&updated, OPENSUSE_CDN_HOST, base);
            lines.push(updated);
        } else {
            lines.push(line.to_string());
        }
    }
    let mut result = lines.join("\n");
    if content.ends_with('\n') {
        result.push('\n');
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_opensuse_baseurls() {
        let input = "[repo-oss]\nname=Main Repository\nbaseurl=http://download.opensuse.org/distribution/leap/15.6/repo/oss/\ngpgkey=http://download.opensuse.org/distribution/leap/15.6/repo/oss/repodata/repomd.xml.key\nenabled=1\n";
        let output = rewrite_repo_content(input, "https://mirrors.aliyun.com/opensuse");
        assert!(output.contains(
            "baseurl=https://mirrors.aliyun.com/opensuse/distribution/leap/15.6/repo/oss/"
        ));
        assert!(output.contains(
            "gpgkey=https://mirrors.aliyun.com/opensuse/distribution/leap/15.6/repo/oss/repodata/repomd.xml.key"
        ));
        assert!(output.contains("enabled=1"));
    }
}
