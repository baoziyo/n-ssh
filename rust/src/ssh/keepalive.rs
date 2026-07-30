use ssh2::Session;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

/// 启动 keepalive 后台线程，每 interval_secs 秒发送一次
pub fn start_keepalive(session: Session, interval_secs: u64) -> Arc<AtomicBool> {
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    thread::spawn(move || {
        while r.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_secs(interval_secs));
            if !r.load(Ordering::Relaxed) {
                break;
            }
            session.keepalive_send().ok();
        }
    });

    running
}
