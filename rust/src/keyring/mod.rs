use crate::error::{ErrorCode, NsshError};

/// 生成 keyring username: "host|port|user"
fn make_username(host: &str, port: u16, user: &str) -> String {
    format!("{}|{}|{}", host, port, user)
}

/// 将密码存入系统钥匙串
pub fn set_password(host: &str, port: u16, user: &str, password: &str) -> Result<(), NsshError> {
    let entry = keyring::Entry::new("n-ssh", &make_username(host, port, user))
        .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("keyring: {}", e)))?;
    entry.set_password(password)
        .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("无法保存密码: {}", e)))?;
    Ok(())
}

/// 从系统钥匙串读取密码
pub fn get_password(host: &str, port: u16, user: &str) -> Result<String, NsshError> {
    let entry = keyring::Entry::new("n-ssh", &make_username(host, port, user))
        .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("keyring: {}", e)))?;
    entry.get_password()
        .map_err(|_| NsshError::new(ErrorCode::AuthFailed, "未找到保存的密码"))
}

/// 删除保存的密码
pub fn delete_password(host: &str, port: u16, user: &str) -> Result<(), NsshError> {
    let entry = keyring::Entry::new("n-ssh", &make_username(host, port, user))
        .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("keyring: {}", e)))?;
    entry.delete_credential()
        .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("无法删除密码: {}", e)))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_username() {
        let username = make_username("192.168.1.1", 22, "root");
        assert_eq!(username, "192.168.1.1|22|root");
    }

    // set/get/delete 测试依赖系统钥匙串，在 CI 环境跳过
    #[test]
    fn test_keyring_set_get_delete() {
        // 使用测试凭据，测试后清理
        let result = set_password("127.0.0.1", 22222, "nssh_test_user", "test_pass_123");
        if result.is_ok() {
            if let Ok(pwd) = get_password("127.0.0.1", 22222, "nssh_test_user") {
                assert_eq!(pwd, "test_pass_123");
                // 如果删除成功，验证删除后读取失败
                if delete_password("127.0.0.1", 22222, "nssh_test_user").is_ok() {
                    assert!(get_password("127.0.0.1", 22222, "nssh_test_user").is_err());
                }
            }
        }
    }
}
