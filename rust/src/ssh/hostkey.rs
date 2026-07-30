use ssh2::Session;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use crate::error::{ErrorCode, NsshError};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};

fn known_hosts_path() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".n-ssh")
        .join("known_hosts")
}

#[derive(Debug)]
pub enum HostKeyStatus {
    Known,
    New { host: String, fingerprint: String },
    Mismatched {
        host: String,
        expected_fingerprint: String,
        actual_fingerprint: String,
    },
}

pub fn fingerprint_base64(session: &Session) -> Result<String, NsshError> {
    session.host_key_hash(ssh2::HashType::Sha256)
        .map(|hash| format!("SHA256:{}", BASE64.encode(&hash)))
        .ok_or_else(|| NsshError::new(ErrorCode::HostKeyMismatch, "无法获取主机密钥哈希"))
}

/// 检查主机密钥：Known=已知匹配，New=新主机需确认，Mismatched=密钥变更危险
pub fn check_host_key(
    session: &Session,
    host: &str,
    port: u16,
) -> Result<HostKeyStatus, NsshError> {
    let fingerprint = match fingerprint_base64(session) {
        Ok(f) => f,
        Err(_) => "无法计算指纹".to_string(),
    };

    let expected_entry = format!("[{}]:{} {}", host, port, fingerprint);

    let path = known_hosts_path();
    if !path.exists() {
        return Ok(HostKeyStatus::New {
            host: host.to_string(),
            fingerprint,
        });
    }

    let content = fs::read_to_string(&path)
        .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;

    let host_port_prefix = format!("[{}]:{} ", host, port);
    for line in content.lines() {
        if line.starts_with(&host_port_prefix) {
            if line == expected_entry {
                return Ok(HostKeyStatus::Known);
            } else {
                return Ok(HostKeyStatus::Mismatched {
                    host: host.to_string(),
                    expected_fingerprint: line[host_port_prefix.len()..].to_string(),
                    actual_fingerprint: fingerprint,
                });
            }
        }
    }

    Ok(HostKeyStatus::New {
        host: host.to_string(),
        fingerprint,
    })
}

/// 保存主机密钥到 known_hosts
pub fn save_host_key(host: &str, port: u16, fingerprint: &str) -> Result<(), NsshError> {
    let path = known_hosts_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;
    }
    let entry = format!("[{}]:{} {}\n", host, port, fingerprint);
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;
    file.write_all(entry.as_bytes())
        .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;
    Ok(())
}
// NO #[cfg(test)]
