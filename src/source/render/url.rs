//! 仓库文件 URL 前缀替换辅助函数。

/// 将文本中 `http(s)://<from>` 前缀替换为 `to`。
pub fn replace_scheme_prefix(line: &str, from: &str, to: &str) -> String {
    let target = to.trim_end_matches('/');
    let mut result = line.to_string();
    for scheme in ["https://", "http://"] {
        let needle = format!("{scheme}{from}");
        if result.contains(&needle) {
            result = result.replace(&needle, target);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_both_schemes_and_keeps_suffix() {
        let line = "baseurl=http://repo.example.org/os/$basearch/";
        let updated =
            replace_scheme_prefix(line, "repo.example.org", "https://mirror.example.com/repo/");
        assert_eq!(
            updated,
            "baseurl=https://mirror.example.com/repo/os/$basearch/"
        );
    }
}
