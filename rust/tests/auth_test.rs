use nssh_core::ssh::auth::*;
use std::path::PathBuf;

#[test]
fn test_password_auth_method_name() {
    let auth = PasswordAuth { password: "s3cret".into() };
    assert_eq!(auth.method_name(), "password");
}

#[test]
fn test_pubkey_auth_method_name() {
    let auth = PublicKeyAuth { key_path: PathBuf::from("/nonexistent") };
    assert_eq!(auth.method_name(), "publickey");
}

#[test]
fn test_available_keys_returns_vec() {
    let keys = available_keys();
    assert!(keys.iter().all(|k| !k.is_empty()));
}
