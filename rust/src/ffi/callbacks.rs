use std::os::raw::c_char;

/// Shell 数据回调: session_id, data_ptr, data_len
pub type ShellDataCallback = extern "C" fn(u32, *const u8, u32);

/// SCP 进度回调: session_id, filename, bytes_sent, total_bytes
pub type ProgressCallback = extern "C" fn(u32, *const c_char, u64, u64);
