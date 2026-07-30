use std::cell::RefCell;
use std::fmt;

/// FFI 错误码，0=成功
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ErrorCode {
    Success = 0,
    Timeout = 1,
    AuthFailed = 2,
    HostKeyMismatch = 3,
    NetworkError = 4,
    PermissionDenied = 5,
    Unknown = 6,
}

impl ErrorCode {
    pub fn from_u8(code: u8) -> Self {
        match code {
            0 => Self::Success,
            1 => Self::Timeout,
            2 => Self::AuthFailed,
            3 => Self::HostKeyMismatch,
            4 => Self::NetworkError,
            5 => Self::PermissionDenied,
            _ => Self::Unknown,
        }
    }

    pub fn message(&self) -> &'static str {
        match self {
            Self::Success => "成功",
            Self::Timeout => "连接超时",
            Self::AuthFailed => "认证失败，请检查用户名和密码/密钥",
            Self::HostKeyMismatch => "主机密钥不匹配",
            Self::NetworkError => "网络错误，无法连接到主机",
            Self::PermissionDenied => "权限不足",
            Self::Unknown => "未知错误",
        }
    }
}

#[derive(Debug)]
pub struct NsshError {
    pub code: ErrorCode,
    pub detail: String,
}

impl NsshError {
    pub fn new(code: ErrorCode, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for NsshError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.code.message(), self.detail)
    }
}

// 线程本地错误存储（供 FFI 查询）
thread_local! {
    static LAST_ERROR: RefCell<Option<NsshError>> = RefCell::new(None);
}

/// 设置当前线程的最新错误
pub fn set_last_error(err: NsshError) {
    LAST_ERROR.with(|cell| {
        *cell.borrow_mut() = Some(err);
    });
}

/// 获取并清除当前线程的错误
pub fn take_last_error() -> Option<NsshError> {
    LAST_ERROR.with(|cell| cell.borrow_mut().take())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_code_from_u8() {
        assert_eq!(ErrorCode::from_u8(0), ErrorCode::Success);
        assert_eq!(ErrorCode::from_u8(1), ErrorCode::Timeout);
        assert_eq!(ErrorCode::from_u8(2), ErrorCode::AuthFailed);
        assert_eq!(ErrorCode::from_u8(7), ErrorCode::Unknown);
    }

    #[test]
    fn test_error_code_message() {
        assert_eq!(ErrorCode::Success.message(), "成功");
        assert_eq!(ErrorCode::AuthFailed.message(), "认证失败，请检查用户名和密码/密钥");
    }

    #[test]
    fn test_nssh_error_display() {
        let err = NsshError::new(ErrorCode::Timeout, "连接 1.1.1.1 超时");
        let msg = format!("{}", err);
        assert!(msg.contains("连接超时"));
        assert!(msg.contains("1.1.1.1"));
    }

    #[test]
    fn test_last_error_set_and_take() {
        set_last_error(NsshError::new(ErrorCode::NetworkError, "test"));
        let err = take_last_error();
        assert!(err.is_some());
        assert_eq!(err.unwrap().code, ErrorCode::NetworkError);
        // 取走后应该为空
        assert!(take_last_error().is_none());
    }
}
