use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use crate::error::{ErrorCode, NsshError};

/// 将 C 字符串指针转为 Rust &str
pub(crate) unsafe fn cstr_to_str<'a>(ptr: *const c_char) -> Result<&'a str, NsshError> {
    if ptr.is_null() {
        return Err(NsshError::new(ErrorCode::Unknown, "参数为空"));
    }
    CStr::from_ptr(ptr).to_str()
        .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("编码错误: {}", e)))
}

/// 将 Rust String 转为 C 字符串指针（调用方负责释放）
pub(crate) fn into_raw_ptr(s: String) -> *mut c_char {
    CString::new(s).unwrap_or_default().into_raw()
}

/// FFI 错误处理宏：Ok 时返回成功值，Err 时设置 last_error 并返回错误码
#[macro_export]
macro_rules! ffi_try {
    ($expr:expr) => {{
        match $expr {
            Ok(v) => v,
            Err(e) => {
                let code = e.code as u8;
                $crate::error::set_last_error(e);
                return code;
            }
        }
    }};
}

/// FFI 空指针检查宏：指针为空时设置 last_error 并返回 Unknown 错误码
#[macro_export]
macro_rules! ffi_null_check {
    ($ptr:expr, $name:expr) => {
        if $ptr.is_null() {
            $crate::error::set_last_error(
                $crate::error::NsshError::new(
                    $crate::error::ErrorCode::Unknown,
                    concat!($name, " 为空"),
                ),
            );
            return $crate::error::ErrorCode::Unknown as u8;
        }
    };
}
