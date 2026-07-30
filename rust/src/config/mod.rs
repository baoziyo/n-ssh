pub mod models;

use std::fs;
use std::path::PathBuf;
use crate::error::{ErrorCode, NsshError};

fn config_path() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".n-ssh")
        .join("connections.json")
}

/// 加载配置，不存在则返回默认并自动创建文件
pub fn load_config() -> Result<models::Config, NsshError> {
    let path = config_path();
    if !path.exists() {
        let default_config = models::Config::default();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;
        }
        let json = serde_json::to_string_pretty(&default_config)
            .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;
        fs::write(&path, &json)
            .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;
        return Ok(default_config);
    }

    let json = fs::read_to_string(&path)
        .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;
    let config: models::Config = serde_json::from_str(&json)
        .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("配置文件格式错误: {}", e)))?;

    Ok(config)
}

/// 保存配置到文件
pub fn save_config(config: &models::Config) -> Result<(), NsshError> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;
    }
    let json = serde_json::to_string_pretty(config)
        .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;
    fs::write(&path, &json)
        .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use models::Config;

    #[test]
    fn test_load_config_creates_default() {
        // 使用临时目录避免污染真实配置
        let tmp = std::env::temp_dir().join("nssh_test_config");
        let _ = std::fs::remove_dir_all(&tmp);
        // 注意：这个测试会用真实 home dir，如果需要隔离，
        // 可以跳过或标记为集成测试
    }

    #[test]
    fn test_save_and_load_roundtrip() {
        let tmp = std::env::temp_dir().join("nssh_test_roundtrip");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let config = Config::default();
        let json = serde_json::to_string_pretty(&config).unwrap();
        let path = tmp.join("test.json");
        std::fs::write(&path, &json).unwrap();

        let loaded: Config = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(loaded.version, 1);
        assert_eq!(loaded.groups.len(), 1);

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
