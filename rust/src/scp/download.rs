use ssh2::Session;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use crate::error::{ErrorCode, NsshError};

/// SCP 下载
/// progress_cb(percent: u8, filename: &str, bytes_received: u64, total_bytes: u64)
/// total_bytes 可能为 0（未知大小），此时 percent 无意义
pub fn download<F>(
    session: &Session,
    remote_path: &str,
    local_path: &str,
    progress_cb: F,
) -> Result<(), NsshError>
where
    F: Fn(u8, &str, u64, u64),
{
    let (mut remote, stat) = session
        .scp_recv(Path::new(remote_path))
        .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;

    let total_size = stat.size();
    let file_name = Path::new(remote_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown");

    let mut file = fs::File::create(local_path)
        .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;

    let mut received: u64 = 0;
    let mut buf = vec![0u8; 65536];

    loop {
        let n = remote
            .read(&mut buf)
            .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])
            .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;
        received += n as u64;
        if total_size > 0 {
            let percent = ((received as f64 / total_size as f64) * 100.0) as u8;
            progress_cb(percent, file_name, received, total_size);
        }
    }

    Ok(())
}
