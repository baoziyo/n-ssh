pub mod models;

use std::fs;
use std::path::{Path, PathBuf};
use crate::error::{ErrorCode, NsshError};

pub fn config_path(override_path: Option<&Path>) -> PathBuf {
    if let Some(p) = override_path {
        return p.to_path_buf();
    }
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".n-ssh")
        .join("connections.json")
}

pub fn load_config_with_path(path: &Path) -> Result<models::Config, NsshError> {
    if !path.exists() {
        let default_config = models::Config::default();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;
        }
        let json = serde_json::to_string_pretty(&default_config)
            .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;
        fs::write(path, &json)
            .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;
        return Ok(default_config);
    }
    let json = fs::read_to_string(path)
        .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;
    let config: models::Config = serde_json::from_str(&json)
        .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("Config parse error: {}", e)))?;
    Ok(config)
}

pub fn load_config() -> Result<models::Config, NsshError> {
    let path = config_path(None);
    load_config_with_path(&path)
}

pub fn save_config(config: &models::Config) -> Result<(), NsshError> {
    let path = config_path(None);
    save_config_with_path(config, &path)
}

pub fn save_config_with_path(config: &models::Config, path: &Path) -> Result<(), NsshError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;
    }
    let json = serde_json::to_string_pretty(config)
        .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;
    fs::write(path, &json)
        .map_err(|e| NsshError::new(ErrorCode::PermissionDenied, e.to_string()))?;
    Ok(())
}
// NO #[cfg(test)]
