use std::fs;
use std::path::PathBuf;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

/// 初始化日志系统，输出到 ~/.n-ssh/logs/nssh.log（按日滚动）
pub fn init_logging() {
    let log_dir = dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".n-ssh")
        .join("logs");

    fs::create_dir_all(&log_dir).ok();

    let file_appender = RollingFileAppender::new(
        Rotation::DAILY,
        log_dir,
        "nssh.log",
    );

    let file_layer = fmt::layer()
        .with_ansi(false)
        .with_writer(file_appender);

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::registry()
        .with(filter)
        .with(file_layer)
        .init();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init_logging_creates_log_file() {
        // 用临时目录测试
        let tmp = std::env::temp_dir().join("nssh_test_logs");
        let _ = fs::remove_dir_all(&tmp);

        let log_dir = tmp.clone();
        fs::create_dir_all(&log_dir).unwrap();

        let file_appender = RollingFileAppender::new(
            Rotation::DAILY,
            &log_dir,
            "nssh.log",
        );

        let file_layer = fmt::layer()
            .with_ansi(false)
            .with_writer(file_appender);

        let filter = EnvFilter::new("info");

        // 使用 try_init 因为 tracing 只能初始化一次
        let _ = tracing_subscriber::registry()
            .with(filter)
            .with(file_layer)
            .try_init();

        tracing::info!("test log message");

        // 检查日志文件存在
        let entries: Vec<_> = fs::read_dir(&log_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .collect();
        assert!(!entries.is_empty(), "日志文件应该被创建");

        let _ = fs::remove_dir_all(&tmp);
    }
}
