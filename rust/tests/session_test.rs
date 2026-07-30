use nssh_core::session;

#[test]
fn test_nonexistent_session() {
    assert!(session::with_session(99999, |_| Ok(())).is_err());
}
