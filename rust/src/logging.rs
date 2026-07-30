use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

static INIT: AtomicBool = AtomicBool::new(false);

pub fn init_logging() {
    if INIT.swap(true, Ordering::SeqCst) {
        return; // already initialized
    }

    let log_dir = dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".n-ssh")
        .join("logs");

    fs::create_dir_all(&log_dir).ok();

    let file_appender = RollingFileAppender::new(Rotation::DAILY, log_dir, "nssh.log");
    let file_layer = fmt::layer().with_ansi(false).with_writer(file_appender);
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::registry().with(filter).with(file_layer).init();
}
// NO #[cfg(test)] — tests moved to rust/tests/logging_test.rs
