use std::os::raw::c_char;
use std::time::Duration;
use crate::error::{ErrorCode, set_last_error, NsshError};
use crate::session;
use super::macros::{cstr_to_str, into_raw_ptr};

#[no_mangle]
pub extern "C" fn nssh_exec(
    session_id: u32,
    command: *const c_char,
    exit_code: *mut i32,
    stdout_buf: *mut *mut c_char,
    stdout_len: *mut u32,
    stderr_buf: *mut *mut c_char,
    stderr_len: *mut u32,
) -> u8 {
    if exit_code.is_null() || stdout_buf.is_null() || stdout_len.is_null()
        || stderr_buf.is_null() || stderr_len.is_null() || command.is_null()
    {
        set_last_error(NsshError::new(ErrorCode::Unknown, "参数为空"));
        return ErrorCode::Unknown as u8;
    }

    ffi_try!((|| -> Result<(), NsshError> {
        let cmd = unsafe { cstr_to_str(command)? };
        session::with_session(session_id, |h| {
            let timeout = Duration::from_secs(30);
            let exec_result = crate::ssh::exec::exec(&h.conn.session, cmd, timeout)?;

            unsafe {
                *exit_code = exec_result.exit_code;
                *stdout_buf = into_raw_ptr(exec_result.stdout);
                *stdout_len = 0;
                *stderr_buf = into_raw_ptr(exec_result.stderr);
                *stderr_len = 0;
            }
            Ok(())
        })
    })());

    0
}
