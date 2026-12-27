//! 统一错误类型：库层返回具体错误，应用层转换为用户提示与退出码。

use std::fmt;
use std::io;

/// mirrorctl 的统一错误类型。
#[derive(Debug)]
pub enum Error {
    /// 带上下文信息的 IO 错误。
    Io { context: String, source: io::Error },
    /// 不支持的系统或发行版。
    Unsupported(String),
    /// 需要 root 权限。
    PermissionDenied,
    /// 用户输入或参数非法。
    Input(String),
    /// 外部命令执行失败。
    Command { context: String, message: String },
    /// 没有可用镜像。
    NoMirror(String),
    /// 内部异常（如系统时间不可用）。
    Internal(String),
}

impl Error {
    /// 为 IO 错误附加上下文。
    pub fn io(context: impl Into<String>, source: io::Error) -> Self {
        Self::Io {
            context: context.into(),
            source,
        }
    }

    /// 构造不支持系统的错误。
    pub fn unsupported(message: impl Into<String>) -> Self {
        Self::Unsupported(message.into())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { context, source } => write!(f, "{context}: {source}"),
            Self::Unsupported(message) => write!(f, "{message}"),
            Self::PermissionDenied => write!(
                f,
                "permission denied, please run as root (e.g. sudo mirrorctl)"
            ),
            Self::Input(message) => write!(f, "{message}"),
            Self::Command { context, message } => write!(f, "{context}: {message}"),
            Self::NoMirror(message) => write!(f, "{message}"),
            Self::Internal(message) => write!(f, "internal error: {message}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// 库内统一 Result 别名。
pub type Result<T> = std::result::Result<T, Error>;
