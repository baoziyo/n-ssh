use ssh2::Session;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use crate::error::{ErrorCode, NsshError};

/// SCP 上传
/// progress_cb(percent: u8, filename: &str, bytes_sent: u64, total_bytes: u64)
pub fn upload<F>(
    session: &Session,
    local_path: &str,
    remote_path: &str,
    progress_cb: F,
) -> Result<(), NsshError>
where
    F: Fn(u8, &str, u64, u64),
{
    let path = Path::new(local_path);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown");

    let metadata = fs::metadata(path)
        .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;
    let file_size = metadata.len();
    let mode = (metadata.permissions().mode() & 0o777) as i32;

    let mut file = fs::File::open(path)
        .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;

    let mut remote = session
        .scp_send(Path::new(remote_path), mode, file_size, None)
        .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;

    let mut sent: u64 = 0;
    let mut buf = vec![0u8; 65536];

    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;
        if n == 0 {
            break;
        }
        remote
            .write_all(&buf[..n])
            .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;
        sent += n as u64;
        let percent = ((sent as f64 / file_size as f64) * 100.0) as u8;
        progress_cb(percent, file_name, sent, file_size);
    }

    remote
        .send_eof()
        .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;
    remote
        .wait_eof()
        .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;

    Ok(())
}
