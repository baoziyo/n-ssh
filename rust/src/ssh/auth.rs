use ssh2::Session;
use std::path::PathBuf;
use crate::error::{ErrorCode, NsshError};

/// Authentication strategy — extensible to agent forwarding, keyboard-interactive, etc.
pub trait AuthStrategy: Send + Sync {
    fn authenticate(&self, session: &Session, user: &str) -> Result<(), NsshError>;
    fn method_name(&self) -> &'static str;
}

pub struct PasswordAuth { pub password: String }

impl AuthStrategy for PasswordAuth {
    fn authenticate(&self, session: &Session, user: &str) -> Result<(), NsshError> {
        session.userauth_password(user, &self.password)
            .map_err(|e| NsshError::new(ErrorCode::AuthFailed, e.to_string()))?;
        if !session.authenticated() {
            return Err(NsshError::new(ErrorCode::AuthFailed, "Authentication failed"));
        }
        Ok(())
    }
    fn method_name(&self) -> &'static str { "password" }
}

pub struct PublicKeyAuth { pub key_path: PathBuf }

impl AuthStrategy for PublicKeyAuth {
    fn authenticate(&self, session: &Session, user: &str) -> Result<(), NsshError> {
        session.userauth_pubkey_file(user, None, &self.key_path, None)
            .map_err(|e| NsshError::new(ErrorCode::AuthFailed,
                format!("Public key auth failed ({}): {}", self.key_path.display(), e)))?;
        Ok(())
    }
    fn method_name(&self) -> &'static str { "publickey" }
}

fn ssh_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join(".ssh")
}

/// Auto-try default keys (ed25519 → rsa), returns key name on success
pub fn try_default_keys(session: &Session, user: &str) -> Result<String, NsshError> {
    let keys = [("id_ed25519", PublicKeyAuth { key_path: ssh_dir().join("id_ed25519") }),
                ("id_rsa", PublicKeyAuth { key_path: ssh_dir().join("id_rsa") })];
    for (name, auth) in &keys {
        if auth.key_path.exists() {
            tracing::info!("Trying key: {}", auth.key_path.display());
            match auth.authenticate(session, user) {
                Ok(()) => return Ok(name.to_string()),
                Err(_) => continue,
            }
        }
    }
    Err(NsshError::new(ErrorCode::AuthFailed, "No usable SSH key found"))
}

pub fn available_keys() -> Vec<String> {
    let ssh_dir = ssh_dir();
    ["id_ed25519", "id_rsa", "id_ecdsa", "id_dsa"]
        .iter().filter(|n| ssh_dir.join(n).exists()).map(|s| s.to_string()).collect()
}
// NO #[cfg(test)]
