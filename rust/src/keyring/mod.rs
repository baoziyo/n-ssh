use crate::error::{ErrorCode, NsshError};

/// Credential storage abstraction — mock for tests, real for runtime
pub trait CredentialRepository: Send + Sync {
    fn set_password(&self, host: &str, port: u16, user: &str, password: &str) -> Result<(), NsshError>;
    fn get_password(&self, host: &str, port: u16, user: &str) -> Result<String, NsshError>;
    fn delete_password(&self, host: &str, port: u16, user: &str) -> Result<(), NsshError>;
}

fn make_username(host: &str, port: u16, user: &str) -> String {
    format!("{}|{}|{}", host, port, user)
}

pub struct KeyringRepository;

impl CredentialRepository for KeyringRepository {
    fn set_password(&self, host: &str, port: u16, user: &str, password: &str) -> Result<(), NsshError> {
        let entry = keyring::Entry::new("n-ssh", &make_username(host, port, user))
            .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;
        entry.set_password(password)
            .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("Cannot save password: {}", e)))?;
        Ok(())
    }

    fn get_password(&self, host: &str, port: u16, user: &str) -> Result<String, NsshError> {
        let entry = keyring::Entry::new("n-ssh", &make_username(host, port, user))
            .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;
        entry.get_password()
            .map_err(|_| NsshError::new(ErrorCode::AuthFailed, "No saved password found"))
    }

    fn delete_password(&self, host: &str, port: u16, user: &str) -> Result<(), NsshError> {
        let entry = keyring::Entry::new("n-ssh", &make_username(host, port, user))
            .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;
        entry.delete_credential()
            .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("Cannot delete password: {}", e)))?;
        Ok(())
    }
}
// NO #[cfg(test)] — tests in rust/tests/keyring_test.rs
