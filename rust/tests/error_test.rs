use nssh_core::error::*;

#[test]
fn test_error_code_from_u8() {
    assert_eq!(ErrorCode::from_u8(0), ErrorCode::Success);
    assert_eq!(ErrorCode::from_u8(1), ErrorCode::Timeout);
    assert_eq!(ErrorCode::from_u8(2), ErrorCode::AuthFailed);
    assert_eq!(ErrorCode::from_u8(7), ErrorCode::Unknown);
}

#[test]
fn test_error_code_message() {
    assert_eq!(ErrorCode::Success.message(), "Success");
    assert!(ErrorCode::AuthFailed.message().contains("Authentication"));
}

#[test]
fn test_nssh_error_display() {
    let err = NsshError::new(ErrorCode::Timeout, "connection to 1.1.1.1 timed out");
    let msg = format!("{}", err);
    assert!(msg.contains("timed out"));
    assert!(msg.contains("1.1.1.1"));
}

#[test]
fn test_last_error_set_and_take() {
    set_last_error(NsshError::new(ErrorCode::NetworkError, "test"));
    let err = take_last_error().unwrap();
    assert_eq!(err.code, ErrorCode::NetworkError);
    assert!(take_last_error().is_none());
}

#[test]
fn test_error_trait() {
    let err = NsshError::new(ErrorCode::Unknown, "something");
    let _: &dyn std::error::Error = &err; // must compile
}
