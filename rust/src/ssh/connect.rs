use ssh2::Session;
use std::net::TcpStream;
use std::path::PathBuf;
use std::time::Duration;
use crate::config::models::AuthType;
use crate::error::{ErrorCode, NsshError};
use crate::ssh::auth::{AuthStrategy, PasswordAuth, PublicKeyAuth};
use crate::ssh::hostkey::{self, HostKeyStatus};

pub struct SshConnection {
    pub session: Session,
    pub tcp: TcpStream,
    pub host: String,
    pub port: u16,
}

/// 建立 TCP 连接 + SSH 握手 + 主机密钥检查 + 认证
pub fn connect(
    host: &str,
    port: u16,
    user: &str,
    auth_type: AuthType,
    credential: &str,
    timeout_secs: u32,
    hostkey_auto_accept: bool,
) -> Result<SshConnection, NsshError> {
    // 1. TCP 连接
    let addr = format!("{}:{}", host, port);
    let tcp = TcpStream::connect_timeout(
        &addr.parse().map_err(|e: std::net::AddrParseError| NsshError::new(ErrorCode::NetworkError, e.to_string()))?,
        Duration::from_secs(timeout_secs as u64),
    )
    .map_err(|e| {
        if e.kind() == std::io::ErrorKind::TimedOut {
            NsshError::new(ErrorCode::Timeout, format!("连接 {} 超时 ({}秒)", addr, timeout_secs))
        } else {
            NsshError::new(ErrorCode::NetworkError, format!("无法连接 {}: {}", addr, e))
        }
    })?;

    // 2. SSH 会话 + 握手
    let mut session = Session::new()
        .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;
    session
        .set_tcp_stream(tcp.try_clone().map_err(|e| NsshError::new(ErrorCode::NetworkError, e.to_string()))?);
    session
        .handshake()
        .map_err(|e| NsshError::new(ErrorCode::NetworkError, format!("SSH 握手失败: {}", e)))?;

    // 3. 主机密钥检查
    match hostkey::check_host_key(&session, host, port)? {
        HostKeyStatus::Known => { /* OK */ }
        HostKeyStatus::New { fingerprint, .. } => {
            if hostkey_auto_accept {
                hostkey::save_host_key(host, port, &fingerprint)?;
            } else {
                return Err(NsshError::new(
                    ErrorCode::HostKeyMismatch,
                    format!("新主机，指纹: {}\n设置 hostkey_auto_accept=true 自动接受", fingerprint),
                ));
            }
        }
        HostKeyStatus::Mismatched {
            actual_fingerprint,
            expected_fingerprint,
            ..
        } => {
            return Err(NsshError::new(
                ErrorCode::HostKeyMismatch,
                format!(
                    "主机密钥不匹配！\n期望: {}\n实际: {}",
                    expected_fingerprint, actual_fingerprint
                ),
            ));
        }
    }

    // 4. 认证
    match auth_type {
        AuthType::Password => {
            PasswordAuth { password: credential.into() }.authenticate(&session, user)?;
        }
        AuthType::PublicKey => {
            PublicKeyAuth { key_path: PathBuf::from(credential) }.authenticate(&session, user)?;
        }
    }

    tracing::info!("成功连接 {}:{} user={}", host, port, user);

    Ok(SshConnection {
        session,
        tcp,
        host: host.to_string(),
        port,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_connect_timeout() {
        let result = connect(
            "192.0.2.1",  // TEST-NET-1, 不可路由
            22,
            "root",
            AuthType::Password,
            "test",
            2,
            true,
        );
        assert!(result.is_err());
        // 应该是超时或网络错误
        let err = result.err().unwrap();
        assert!(
            err.code == ErrorCode::Timeout || err.code == ErrorCode::NetworkError,
            "期望超时或网络错误，实际: {:?}", err.code
        );
    }
}
