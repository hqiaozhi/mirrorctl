//! 统一日志出口：业务代码只调用这里，不直接使用打印宏。

/// 输出普通信息到标准输出。
pub fn info(message: &str) {
    println!("[INFO] {message}");
}

/// 输出警告到标准错误。
pub fn warn(message: &str) {
    eprintln!("[WARN] {message}");
}

/// 输出错误到标准错误。
pub fn error(message: &str) {
    eprintln!("[ERROR] {message}");
}
