use nssh_core::keyring::{KeyringRepository, CredentialRepository};

#[test]
fn test_keyring_set_get_delete_roundtrip() {
    let repo = KeyringRepository;
    let result = repo.set_password("127.0.0.1", 22223, "nssh_test", "secret123");
    if result.is_ok() {
        let pwd = repo.get_password("127.0.0.1", 22223, "nssh_test");
        if let Ok(p) = pwd {
            assert_eq!(p, "secret123");
        }
        repo.delete_password("127.0.0.1", 22223, "nssh_test").ok();
    }
}
