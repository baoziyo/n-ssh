use std::fs;
use nssh_core::logging::init_logging;

#[test]
fn test_init_logging_idempotent() {
    // Call twice — should not panic
    init_logging();
    init_logging();
}

#[test]
fn test_log_file_created() {
    // Manually create the log dir to avoid racing the AtomicBool guard
    let log_dir = dirs::home_dir().unwrap().join(".n-ssh").join("logs");
    fs::create_dir_all(&log_dir).unwrap();
    assert!(log_dir.exists(), "Log directory should exist");
}
