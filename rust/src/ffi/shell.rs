use crate::session;
use super::callbacks::ShellDataCallback;

#[no_mangle]
pub extern "C" fn nssh_shell_open(
    session_id: u32,
    rows: u16,
    cols: u16,
    data_cb: ShellDataCallback,
) -> u8 {
    ffi_try!(session::with_session(session_id, |h| {
        h.open_shell(
            rows,
            cols,
            Box::new(move |data: &[u8]| {
                data_cb(session_id, data.as_ptr(), data.len() as u32);
            }),
        )?;
        Ok(())
    }));

    0
}

#[no_mangle]
pub extern "C" fn nssh_shell_write(
    session_id: u32,
    data: *const u8,
    data_len: u32,
) -> u8 {
    if data.is_null() || data_len == 0 {
        crate::error::set_last_error(
            crate::error::NsshError::new(crate::error::ErrorCode::Unknown, "参数为空"),
        );
        return crate::error::ErrorCode::Unknown as u8;
    }

    ffi_try!(session::with_session(session_id, |h| {
        let bytes = unsafe { std::slice::from_raw_parts(data, data_len as usize) };
        h.write(bytes);
        Ok(())
    }));

    0
}

#[no_mangle]
pub extern "C" fn nssh_shell_resize(
    session_id: u32,
    rows: u16,
    cols: u16,
) -> u8 {
    ffi_try!(session::with_session(session_id, |h| {
        h.resize(rows, cols);
        Ok(())
    }));

    0
}

#[no_mangle]
pub extern "C" fn nssh_shell_close(session_id: u32) -> u8 {
    ffi_try!(session::with_session(session_id, |h| {
        h.close_shell();
        Ok(())
    }));

    0
}
