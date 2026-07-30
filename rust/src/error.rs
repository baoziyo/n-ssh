use std::cell::RefCell;
use std::fmt;

/// FFI error codes. 0 = success.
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
            Self::Success => "Success",
            Self::Timeout => "Connection timed out",
            Self::AuthFailed => "Authentication failed — check credentials",
            Self::HostKeyMismatch => "Host key mismatch",
            Self::NetworkError => "Network error — cannot reach host",
            Self::PermissionDenied => "Permission denied",
            Self::Unknown => "Unknown error",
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
        Self { code, detail: detail.into() }
    }
}

impl fmt::Display for NsshError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.code.message(), self.detail)
    }
}

impl std::error::Error for NsshError {}

thread_local! {
    static LAST_ERROR: RefCell<Option<NsshError>> = RefCell::new(None);
}

pub fn set_last_error(err: NsshError) {
    LAST_ERROR.with(|cell| { *cell.borrow_mut() = Some(err); });
}

pub fn take_last_error() -> Option<NsshError> {
    LAST_ERROR.with(|cell| cell.borrow_mut().take())
}
// NO #[cfg(test)] in this file — tests moved to rust/tests/error_test.rs
