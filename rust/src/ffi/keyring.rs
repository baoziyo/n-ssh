use std::os::raw::c_char;
use std::ptr;
use crate::error::{ErrorCode, set_last_error, NsshError};
use crate::keyring::CredentialRepository;
use super::macros::{cstr_to_str, into_raw_ptr};

#[no_mangle]
pub extern "C" fn nssh_keyring_set(
    host: *const c_char,
    port: u16,
    user: *const c_char,
    password: *const c_char,
) -> u8 {
    if host.is_null() || user.is_null() || password.is_null() {
        set_last_error(NsshError::new(ErrorCode::Unknown, "参数为空"));
        return ErrorCode::Unknown as u8;
    }

    ffi_try!((|| -> Result<(), NsshError> {
        let host = unsafe { cstr_to_str(host)? };
        let user = unsafe { cstr_to_str(user)? };
        let password = unsafe { cstr_to_str(password)? };
        let repo = crate::keyring::KeyringRepository;
        repo.set_password(host, port, user, password)
    })());

    0
}

#[no_mangle]
pub extern "C" fn nssh_keyring_get(
    host: *const c_char,
    port: u16,
    user: *const c_char,
) -> *mut c_char {
    if host.is_null() || user.is_null() {
        set_last_error(NsshError::new(ErrorCode::Unknown, "参数为空"));
        return ptr::null_mut();
    }

    match (|| -> Result<String, NsshError> {
        let host = unsafe { cstr_to_str(host)? };
        let user = unsafe { cstr_to_str(user)? };
        let repo = crate::keyring::KeyringRepository;
        repo.get_password(host, port, user)
    })() {
        Ok(pwd) => into_raw_ptr(pwd),
        Err(e) => {
            set_last_error(e);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "C" fn nssh_keyring_delete(
    host: *const c_char,
    port: u16,
    user: *const c_char,
) -> u8 {
    if host.is_null() || user.is_null() {
        set_last_error(NsshError::new(ErrorCode::Unknown, "参数为空"));
        return ErrorCode::Unknown as u8;
    }

    ffi_try!((|| -> Result<(), NsshError> {
        let host = unsafe { cstr_to_str(host)? };
        let user = unsafe { cstr_to_str(user)? };
        let repo = crate::keyring::KeyringRepository;
        repo.delete_password(host, port, user)
    })());

    0
}
