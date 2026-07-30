pub mod types;
pub mod callbacks;

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::ptr;
use crate::config::models::AuthType;
use crate::error::{ErrorCode, set_last_error, take_last_error, NsshError};
use crate::keyring::CredentialRepository;
use crate::session;
use self::callbacks::{ShellDataCallback, ProgressCallback};

// ========== 辅助函数 ==========

unsafe fn cstr_to_str<'a>(ptr: *const c_char) -> Result<&'a str, NsshError> {
    if ptr.is_null() {
        return Err(NsshError::new(ErrorCode::Unknown, "参数为空"));
    }
    CStr::from_ptr(ptr).to_str()
        .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("编码错误: {}", e)))
}

fn into_raw_ptr(s: String) -> *mut c_char {
    CString::new(s).unwrap_or_default().into_raw()
}

// ========== 连接管理 ==========

#[no_mangle]
pub extern "C" fn nssh_connect(
    host: *const c_char,
    port: u16,
    user: *const c_char,
    auth_type: u8,
    credential: *const c_char,
    timeout_secs: u32,
) -> u32 {
    let result = (|| -> Result<u32, NsshError> {
        let host = unsafe { cstr_to_str(host)? };
        let user = unsafe { cstr_to_str(user)? };
        let credential = unsafe { cstr_to_str(credential)? };

        let auth = match auth_type {
            0 => AuthType::Password,
            1 => AuthType::PublicKey,
            _ => return Err(NsshError::new(ErrorCode::Unknown, "未知认证类型")),
        };

        let conn = crate::ssh::connect::connect(
            host, port, user, auth, credential, timeout_secs, true,
        )?;
        Ok(session::register(conn))
    })();

    match result {
        Ok(id) => id,
        Err(e) => {
            set_last_error(e);
            0
        }
    }
}

#[no_mangle]
pub extern "C" fn nssh_disconnect(session_id: u32) -> u8 {
    match session::with_session(session_id, |_| Ok(())) {
        Ok(_) => {
            session::unregister(session_id);
            0
        }
        Err(e) => {
            let code = e.code as u8;
            set_last_error(e);
            code
        }
    }
}

// ========== Exec ==========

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

    let result = (|| -> Result<(), NsshError> {
        let cmd = unsafe { cstr_to_str(command)? };
        session::with_session(session_id, |h| {
            let conn = h.conn.as_ref()
                .ok_or_else(|| NsshError::new(ErrorCode::Unknown, "会话未连接"))?;
            let exec_result = crate::ssh::exec::exec(&conn.session, cmd)?;

            unsafe {
                *exit_code = exec_result.exit_code;
                *stdout_buf = into_raw_ptr(exec_result.stdout);
                *stdout_len = 0; // Dart 侧用 strlen 确定长度，设为 0 表示用 CString
                *stderr_buf = into_raw_ptr(exec_result.stderr);
                *stderr_len = 0;
            }
            Ok(())
        })
    })();

    match result {
        Ok(_) => 0,
        Err(e) => {
            let code = e.code as u8;
            set_last_error(e);
            code
        }
    }
}

// ========== Shell ==========

#[no_mangle]
pub extern "C" fn nssh_shell_open(
    session_id: u32,
    rows: u16,
    cols: u16,
    data_cb: ShellDataCallback,
) -> u8 {
    let result = session::with_session(session_id, |h| {
        let conn = h.conn.as_ref()
            .ok_or_else(|| NsshError::new(ErrorCode::Unknown, "会话未连接"))?;
        let shell_handle = crate::ssh::shell::open_shell(
            &conn.session,
            rows,
            cols,
            Box::new(move |data: &[u8]| {
                data_cb(session_id, data.as_ptr(), data.len() as u32);
            }),
        )?;
        h.shell = Some(shell_handle);
        Ok(())
    });

    match result {
        Ok(_) => 0,
        Err(e) => {
            let code = e.code as u8;
            set_last_error(e);
            code
        }
    }
}

#[no_mangle]
pub extern "C" fn nssh_shell_write(
    session_id: u32,
    data: *const u8,
    data_len: u32,
) -> u8 {
    if data.is_null() || data_len == 0 {
        set_last_error(NsshError::new(ErrorCode::Unknown, "参数为空"));
        return ErrorCode::Unknown as u8;
    }

    let result = session::with_session(session_id, |h| {
        let shell = h.shell.as_ref()
            .ok_or_else(|| NsshError::new(ErrorCode::Unknown, "Shell 未打开"))?;
        let bytes = unsafe { std::slice::from_raw_parts(data, data_len as usize) };
        shell.stdin_tx.send(bytes.to_vec())
            .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("写入失败: {}", e)))?;
        Ok(())
    });

    match result {
        Ok(_) => 0,
        Err(e) => {
            let code = e.code as u8;
            set_last_error(e);
            code
        }
    }
}

#[no_mangle]
pub extern "C" fn nssh_shell_resize(
    session_id: u32,
    rows: u16,
    cols: u16,
) -> u8 {
    let result = session::with_session(session_id, |h| {
        let shell = h.shell.as_ref()
            .ok_or_else(|| NsshError::new(ErrorCode::Unknown, "Shell 未打开"))?;
        shell.resize_tx.send((rows, cols))
            .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("Resize 失败: {}", e)))?;
        Ok(())
    });

    match result {
        Ok(_) => 0,
        Err(e) => {
            let code = e.code as u8;
            set_last_error(e);
            code
        }
    }
}

// ========== SCP ==========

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

    let result = (|| -> Result<(), NsshError> {
        let local = unsafe { cstr_to_str(local_path)? };
        let remote = unsafe { cstr_to_str(remote_path)? };
        session::with_session(session_id, |h| {
            let conn = h.conn.as_ref()
                .ok_or_else(|| NsshError::new(ErrorCode::Unknown, "会话未连接"))?;
            crate::scp::upload::upload(
                &conn.session,
                local,
                remote,
                |_percent, fname, sent, total| {
                    let fname_c = CString::new(fname).unwrap_or_default();
                    progress_cb(session_id, fname_c.as_ptr(), sent, total);
                },
            )?;
            Ok(())
        })
    })();

    match result {
        Ok(_) => 0,
        Err(e) => {
            let code = e.code as u8;
            set_last_error(e);
            code
        }
    }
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

    let result = (|| -> Result<(), NsshError> {
        let remote = unsafe { cstr_to_str(remote_path)? };
        let local = unsafe { cstr_to_str(local_path)? };
        session::with_session(session_id, |h| {
            let conn = h.conn.as_ref()
                .ok_or_else(|| NsshError::new(ErrorCode::Unknown, "会话未连接"))?;
            crate::scp::download::download(
                &conn.session,
                remote,
                local,
                |_percent, fname, received, total| {
                    let fname_c = CString::new(fname).unwrap_or_default();
                    progress_cb(session_id, fname_c.as_ptr(), received, total);
                },
            )?;
            Ok(())
        })
    })();

    match result {
        Ok(_) => 0,
        Err(e) => {
            let code = e.code as u8;
            set_last_error(e);
            code
        }
    }
}

// ========== 配置管理 ==========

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

    let result = (|| -> Result<(), NsshError> {
        let json_str = unsafe { cstr_to_str(json)? };
        let config: crate::config::models::Config = serde_json::from_str(json_str)
            .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("JSON 解析错误: {}", e)))?;
        crate::config::save_config(&config)?;
        Ok(())
    })();

    match result {
        Ok(_) => 0,
        Err(e) => {
            let code = e.code as u8;
            set_last_error(e);
            code
        }
    }
}

// ========== Keyring ==========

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

    let result = (|| -> Result<(), NsshError> {
        let host = unsafe { cstr_to_str(host)? };
        let user = unsafe { cstr_to_str(user)? };
        let password = unsafe { cstr_to_str(password)? };
        let repo = crate::keyring::KeyringRepository;
        repo.set_password(host, port, user, password)
    })();

    match result {
        Ok(_) => 0,
        Err(e) => {
            let code = e.code as u8;
            set_last_error(e);
            code
        }
    }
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

    let result = (|| -> Result<(), NsshError> {
        let host = unsafe { cstr_to_str(host)? };
        let user = unsafe { cstr_to_str(user)? };
        let repo = crate::keyring::KeyringRepository;
        repo.delete_password(host, port, user)
    })();

    match result {
        Ok(_) => 0,
        Err(e) => {
            let code = e.code as u8;
            set_last_error(e);
            code
        }
    }
}

// ========== 错误处理 ==========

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

// ========== 内存管理 ==========

#[no_mangle]
pub extern "C" fn nssh_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe { drop(CString::from_raw(ptr)); }
    }
}

// ========== 初始化 ==========

#[no_mangle]
pub extern "C" fn nssh_init_logging() {
    crate::logging::init_logging();
}
