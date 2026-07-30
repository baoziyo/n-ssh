use std::ffi::CString;
use std::os::raw::c_char;
use crate::error::{ErrorCode, set_last_error, NsshError};
use crate::session;
use super::callbacks::ProgressCallback;
use super::macros::cstr_to_str;

#[no_mangle]
pub extern "C" fn nssh_scp_upload(
    session_id: u32,
    local_path: *const c_char,
    remote_path: *const c_char,
    progress_cb: ProgressCallback,
) -> u8 {
    if local_path.is_null() || remote_path.is_null() {
        set_last_error(NsshError::new(ErrorCode::Unknown, "参数为空"));
        return ErrorCode::Unknown as u8;
    }

    ffi_try!((|| -> Result<(), NsshError> {
        let local = unsafe { cstr_to_str(local_path)? };
        let remote = unsafe { cstr_to_str(remote_path)? };
        session::with_session(session_id, |h| {
            crate::scp::upload::upload(
                &h.conn.session,
                local,
                remote,
                |_percent, fname, sent, total| {
                    let fname_c = CString::new(fname).unwrap_or_default();
                    progress_cb(session_id, fname_c.as_ptr(), sent, total);
                },
            )?;
            Ok(())
        })
    })());

    0
}

#[no_mangle]
pub extern "C" fn nssh_scp_download(
    session_id: u32,
    remote_path: *const c_char,
    local_path: *const c_char,
    progress_cb: ProgressCallback,
) -> u8 {
    if remote_path.is_null() || local_path.is_null() {
        set_last_error(NsshError::new(ErrorCode::Unknown, "参数为空"));
        return ErrorCode::Unknown as u8;
    }

    ffi_try!((|| -> Result<(), NsshError> {
        let remote = unsafe { cstr_to_str(remote_path)? };
        let local = unsafe { cstr_to_str(local_path)? };
        session::with_session(session_id, |h| {
            crate::scp::download::download(
                &h.conn.session,
                remote,
                local,
                |_percent, fname, received, total| {
                    let fname_c = CString::new(fname).unwrap_or_default();
                    progress_cb(session_id, fname_c.as_ptr(), received, total);
                },
            )?;
            Ok(())
        })
    })());

    0
}
