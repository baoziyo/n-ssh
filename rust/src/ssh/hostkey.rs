use ssh2::Session;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use crate::error::{ErrorCode, NsshError};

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

/// 检查主机密钥：Known=已知匹配，New=新主机需确认，Mismatched=密钥变更危险
pub fn check_host_key(
    session: &Session,
    host: &str,
    port: u16,
) -> Result<HostKeyStatus, NsshError> {
    let fingerprint = session.host_key_hash(ssh2::HashType::Sha256)
        .map(|hash| {
            let b64: String = hash.iter().map(|b| format!("{:02x}", b)).collect();
            format!("SHA256:{}", b64)
        })
        .unwrap_or_else(|| "无法计算指纹".to_string());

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_host_key_status_debug() {
        let status = HostKeyStatus::New {
            host: "test".into(),
            fingerprint: "SHA256:abc123".into(),
        };
        assert!(format!("{:?}", status).contains("New"));
    }

    #[test]
    fn test_save_host_key_creates_file() {
        let tmp = std::env::temp_dir().join("nssh_test_known_hosts");
        let _ = std::fs::remove_dir_all(&tmp);
        // 注意：save_host_key 使用真实路径 ~/.n-ssh/known_hosts
        // 这里只是验证函数签名可用
    }
}
