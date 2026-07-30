use ssh2::Session;
use std::path::PathBuf;
use crate::error::{ErrorCode, NsshError};

/// 密码认证
pub fn try_password(session: &Session, user: &str, password: &str) -> Result<(), NsshError> {
    session.userauth_password(user, password)
        .map_err(|e| NsshError::new(ErrorCode::AuthFailed, e.to_string()))?;
    if !session.authenticated() {
        return Err(NsshError::new(ErrorCode::AuthFailed, "认证失败"));
    }
    Ok(())
}

/// SSH 密钥目录
fn ssh_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".ssh")
}

/// 公钥认证：用指定密钥文件
pub fn try_pubkey_file(session: &Session, user: &str, key_path: &str) -> Result<(), NsshError> {
    let path = PathBuf::from(key_path);
    try_pubkey(session, user, &path)
}

/// 公钥认证（内部）
fn try_pubkey(session: &Session, user: &str, key_path: &std::path::Path) -> Result<(), NsshError> {
    session.userauth_pubkey_file(user, None, key_path, None)
        .map_err(|e| NsshError::new(ErrorCode::AuthFailed,
            format!("公钥认证失败 ({}): {}", key_path.display(), e)))?;
    Ok(())
}

/// 自动尝试默认密钥（id_ed25519 → id_rsa），返回成功使用的密钥名
pub fn try_default_keys(session: &Session, user: &str) -> Result<String, NsshError> {
    let ssh_dir = ssh_dir();
    let keys = ["id_ed25519", "id_rsa"];

    for key_name in &keys {
        let key_path = ssh_dir.join(key_name);
        if key_path.exists() {
            tracing::info!("尝试密钥: {}", key_path.display());
            match try_pubkey(session, user, &key_path) {
                Ok(()) => return Ok(key_name.to_string()),
                Err(_) => continue,
            }
        }
    }
    Err(NsshError::new(ErrorCode::AuthFailed, "没有可用的 SSH 密钥"))
}

/// 获取可用的默认密钥列表（供 UI 展示）
pub fn available_keys() -> Vec<String> {
    let ssh_dir = ssh_dir();
    ["id_ed25519", "id_rsa", "id_ecdsa", "id_dsa"]
        .iter()
        .filter(|name| ssh_dir.join(name).exists())
        .map(|s| s.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_available_keys_returns_vec() {
        let keys = available_keys();
        // 只是验证不崩溃，返回什么取决于系统
        assert!(keys.iter().all(|k| !k.is_empty()));
    }

    #[test]
    fn test_ssh_dir_exists() {
        let dir = ssh_dir();
        assert!(dir.to_string_lossy().contains(".ssh"));
    }
}
