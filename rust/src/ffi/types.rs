use std::os::raw::c_char;

/// 认证类型（C ABI）
#[repr(u8)]
pub enum AuthTypeC {
    Password = 0,
    PublicKey = 1,
}

/// Exec 结果（C ABI）
#[repr(C)]
pub struct ExecResultC {
    pub exit_code: i32,
    pub stdout: *mut c_char,
    pub stdout_len: u32,
    pub stderr: *mut c_char,
    pub stderr_len: u32,
}
