use nssh_core::ffi::types::AuthTypeC;

#[test]
fn test_auth_type_c_values() {
    assert_eq!(AuthTypeC::Password as u8, 0);
    assert_eq!(AuthTypeC::PublicKey as u8, 1);
}
