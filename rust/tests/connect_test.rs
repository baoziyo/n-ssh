use std::time::Duration;
use nssh_core::ssh::connect::*;
use nssh_core::error::ErrorCode;

#[test]
fn test_builder_defaults() {
    let params = ConnectParamsBuilder::new()
        .host("1.1.1.1")
        .user("test")
        .build()
        .unwrap();
    assert_eq!(params.host, "1.1.1.1");
    assert_eq!(params.user, "test");
    assert_eq!(params.port, 22);
    assert_eq!(params.keepalive_secs, 30);
}

#[test]
fn test_builder_custom() {
    let params = ConnectParamsBuilder::new()
        .host("example.com")
        .port(2222)
        .user("admin")
        .timeout(Duration::from_secs(5))
        .keepalive(60)
        .auto_accept_hostkey(false)
        .build()
        .unwrap();
    assert_eq!(params.port, 2222);
    assert_eq!(params.hostkey_auto_accept, false);
    assert_eq!(params.keepalive_secs, 60);
}

#[test]
fn test_builder_missing_host() {
    let result = ConnectParamsBuilder::new().build();
    assert!(result.is_err());
}

#[test]
fn test_connect_timeout() {
    use nssh_core::ssh::auth::PasswordAuth;
    let params = ConnectParamsBuilder::new()
        .host("192.0.2.1") // TEST-NET-1, unroutable
        .user("root")
        .timeout(Duration::from_secs(2))
        .build()
        .unwrap();
    let auth = PasswordAuth { password: "test".into() };
    let result = connect(params, &auth);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.code == ErrorCode::Timeout || err.code == ErrorCode::NetworkError);
}
