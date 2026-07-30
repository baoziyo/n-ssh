use ssh2::Session;
use std::io::Read;
use std::time::Duration;
use crate::error::{ErrorCode, NsshError};

pub struct ExecResult {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// 阻塞执行远程命令
pub fn exec(session: &Session, command: &str, timeout: Duration) -> Result<ExecResult, NsshError> {
    let mut channel = session
        .channel_session()
        .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;

    channel
        .exec(command)
        .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;

    // Set timeout on the session so blocking reads on the channel respect it
    session.set_timeout(timeout.as_millis() as u32);

    let mut stdout = String::new();
    channel
        .read_to_string(&mut stdout)
        .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;

    let mut stderr = String::new();
    channel.stderr().read_to_string(&mut stderr).ok();

    channel
        .wait_close()
        .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;

    let exit_code = channel.exit_status().unwrap_or(-1);

    Ok(ExecResult {
        exit_code,
        stdout,
        stderr,
    })
}
