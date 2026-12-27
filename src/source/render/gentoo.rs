//! Gentoo portage 源配置渲染。

use std::path::Path;

use crate::constants::GENTOO_RSYNC_HOST;
use crate::errors::Result;
use crate::mirror::Endpoint;
use crate::source::change::FileChange;
use crate::source::files;
use crate::system::SystemInfo;

const MAKE_CONF: &str = "/etc/portage/make.conf";
const GENTOO_CONF: &str = "/etc/portage/repos.conf/gentoo.conf";

/// 生成 Gentoo 换源计划。
pub fn plan(_sys: &SystemInfo, endpoint: &Endpoint, root: &Path) -> Result<Vec<FileChange>> {
    let mirror = endpoint.main_url();
    let existing_make = files::read_existing(root, MAKE_CONF).unwrap_or_default();
    let make_line = format!("GENTOO_MIRRORS=\"{mirror}\"");
    let make_conf = replace_or_append(&existing_make, "GENTOO_MIRRORS=", &make_line);
    let sync_uri = format!("sync-uri = {}", portage_sync_uri(endpoint));
    let repos_conf = match files::read_existing(root, GENTOO_CONF) {
        Some(content) => replace_or_append(&content, "sync-uri", &sync_uri),
        None => format!(
            "[DEFAULT]\nmain-repo = gentoo\n\n[gentoo]\nlocation = /var/db/repos/gentoo\nsync-type = rsync\n{sync_uri}\nauto-sync = yes\n"
        ),
    };
    Ok(vec![
        FileChange::new(MAKE_CONF, make_conf),
        FileChange::new(GENTOO_CONF, repos_conf),
    ])
}

/// 官方源使用 rsync.gentoo.org，镜像源使用镜像主机上的 gentoo-portage 模块。
fn portage_sync_uri(endpoint: &Endpoint) -> String {
    let host = if endpoint.official {
        GENTOO_RSYNC_HOST
    } else {
        endpoint
            .main
            .host
            .split('/')
            .next()
            .unwrap_or(&endpoint.main.host)
    };
    format!("rsync://{host}/gentoo-portage")
}

fn replace_or_append(content: &str, key: &str, new_line: &str) -> String {
    let mut found = false;
    let mut lines: Vec<String> = content
        .lines()
        .map(|line| {
            if line.trim_start().starts_with(key) {
                found = true;
                new_line.to_string()
            } else {
                line.to_string()
            }
        })
        .collect();
    if !found {
        lines.push(new_line.to_string());
    }
    let mut result = lines.join("\n");
    result.push('\n');
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_existing_assignment_without_duplicates() {
        let input = "CFLAGS=\"-O2\"\nGENTOO_MIRRORS=\"https://old.example\"\n";
        let output = replace_or_append(
            input,
            "GENTOO_MIRRORS=",
            "GENTOO_MIRRORS=\"https://new.example\"",
        );
        assert_eq!(
            output.matches("GENTOO_MIRRORS=").count(),
            1,
            "should keep a single assignment"
        );
        assert!(output.contains("CFLAGS=\"-O2\""));
    }

    #[test]
    fn appends_when_missing() {
        let output = replace_or_append(
            "[gcc]\n",
            "GENTOO_MIRRORS=",
            "GENTOO_MIRRORS=\"https://new.example\"",
        );
        assert!(output.ends_with("GENTOO_MIRRORS=\"https://new.example\"\n"));
    }
}
