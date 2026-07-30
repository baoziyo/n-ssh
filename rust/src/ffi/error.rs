use std::ffi::CString;
use std::os::raw::c_char;
use crate::error::take_last_error;

#[no_mangle]
pub extern "C" fn nssh_last_error(buf: *mut c_char, buf_size: u32) -> u32 {
    if buf.is_null() || buf_size == 0 {
        return 0;
    }

    match take_last_error() {
        Some(err) => {
            let msg = format!("{}\0", err);
            let bytes = msg.as_bytes();
            let copy_len = std::cmp::min(bytes.len(), buf_size as usize);
            unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf as *mut u8, copy_len);
            }
            copy_len as u32
        }
        None => {
            let msg = "0\0";
            unsafe {
                std::ptr::copy_nonoverlapping(msg.as_ptr(), buf as *mut u8, 2);
            }
            2
        }
    }
}

#[no_mangle]
pub extern "C" fn nssh_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe { drop(CString::from_raw(ptr)); }
    }
}
