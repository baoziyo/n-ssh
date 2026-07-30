use std::os::raw::c_char;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;
use crate::error::NsshError;
use crate::session;
use crate::ssh::auth::PasswordAuth;
use crate::ssh::connect::ConnectParamsBuilder;
use super::macros::cstr_to_str;

#[no_mangle]
pub extern "C" fn nssh_connect(
    host: *const c_char,
    port: u16,
    user: *const c_char,
    _auth_type: u8,
    credential: *const c_char,
    timeout_secs: u32,
) -> u32 {
    let result = (|| -> Result<u32, NsshError> {
        let host_str = unsafe { cstr_to_str(host)? };
        let user_str = unsafe { cstr_to_str(user)? };
        let credential_str = unsafe { cstr_to_str(credential)? };

        let params = ConnectParamsBuilder::new()
            .host(host_str)
            .port(port)
            .user(user_str)
            .timeout(Duration::from_secs(timeout_secs as u64))
            .build()?;
        let auth = PasswordAuth { password: credential_str.to_string() };
        let conn = crate::ssh::connect::connect(params, &auth)?;
        let keepalive = Arc::new(AtomicBool::new(true));
        Ok(session::register(conn, keepalive))
    })();

    match result {
        Ok(id) => id,
        Err(e) => {
            crate::error::set_last_error(e);
            0
        }
    }
}

#[no_mangle]
pub extern "C" fn nssh_disconnect(session_id: u32) -> u8 {
    ffi_try!(session::with_session(session_id, |_| Ok(())));
    session::unregister(session_id);
    0
}
