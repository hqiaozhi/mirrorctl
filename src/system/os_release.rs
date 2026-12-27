//! /etc/os-release 解析。

use std::collections::HashMap;

/// 解析 os-release 内容为键值表，自动去除引号与首尾空白。
pub fn parse_os_release(content: &str) -> HashMap<String, String> {
    let mut values = HashMap::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        let value = value.trim().trim_matches('"').trim_matches('\'');
        values.insert(key.to_string(), value.to_string());
    }
    values
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_quoted_and_plain_values() {
        let content = r#"
            # comment
            NAME="Ubuntu"
            VERSION_ID='24.04'
            ID=ubuntu
            PRETTY_NAME="Ubuntu 24.04.1 LTS"
        "#;
        let values = parse_os_release(content);
        assert_eq!(values.get("NAME").map(String::as_str), Some("Ubuntu"));
        assert_eq!(values.get("VERSION_ID").map(String::as_str), Some("24.04"));
        assert_eq!(values.get("ID").map(String::as_str), Some("ubuntu"));
        assert_eq!(
            values.get("PRETTY_NAME").map(String::as_str),
            Some("Ubuntu 24.04.1 LTS")
        );
    }

    #[test]
    fn ignores_invalid_lines() {
        let values = parse_os_release("BROKEN\n=value\nEMPTY=\n");
        assert_eq!(values.get("EMPTY").map(String::as_str), Some(""));
        assert_eq!(values.len(), 1);
    }
}
