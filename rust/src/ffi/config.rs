use std::os::raw::c_char;
use std::ptr;
use crate::error::{ErrorCode, set_last_error, NsshError};
use super::macros::{cstr_to_str, into_raw_ptr};

#[no_mangle]
pub extern "C" fn nssh_config_load() -> *mut c_char {
    match crate::config::load_config() {
        Ok(config) => {
            match serde_json::to_string(&config) {
                Ok(json) => into_raw_ptr(json),
                Err(e) => {
                    set_last_error(NsshError::new(ErrorCode::Unknown, e.to_string()));
                    ptr::null_mut()
                }
            }
        }
        Err(e) => {
            set_last_error(e);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "C" fn nssh_config_save(json: *const c_char) -> u8 {
    if json.is_null() {
        set_last_error(NsshError::new(ErrorCode::Unknown, "参数为空"));
        return ErrorCode::Unknown as u8;
    }

    ffi_try!((|| -> Result<(), NsshError> {
        let json_str = unsafe { cstr_to_str(json)? };
        let config: crate::config::models::Config = serde_json::from_str(json_str)
            .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("JSON 解析错误: {}", e)))?;
        crate::config::save_config(&config)?;
        Ok(())
    })());

    0
}
