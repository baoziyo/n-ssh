use ssh2::Session;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use std::io::Read;
use std::io::Write;
use crate::error::{ErrorCode, NsshError};

pub type ShellDataCallback = Box<dyn Fn(&[u8]) + Send + 'static>;

pub struct ShellHandle {
    pub stdin_tx: mpsc::Sender<Vec<u8>>,
    pub resize_tx: mpsc::Sender<(u16, u16)>,
    pub close_tx: mpsc::Sender<()>,
    pub reader_handle: thread::JoinHandle<()>,
}

/// 打开交互式 Shell，分配 PTY
pub fn open_shell(
    session: &Session,
    rows: u16,
    cols: u16,
    data_cb: ShellDataCallback,
) -> Result<ShellHandle, NsshError> {
    let mut channel = session
        .channel_session()
        .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;

    // PTY
    channel
        .request_pty("xterm-256color", None, Some((cols as u32, rows as u32, 0, 0)))
        .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("PTY 分配失败: {}", e)))?;

    channel
        .shell()
        .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("打开 Shell 失败: {}", e)))?;

    // 设置非阻塞
    session
        .set_blocking(false);

    let (stdin_tx, stdin_rx) = mpsc::channel::<Vec<u8>>();
    let (resize_tx, resize_rx) = mpsc::channel::<(u16, u16)>();
    let (close_tx, close_rx) = mpsc::channel::<()>();

    // 写入线程
    let mut write_channel = channel.clone();
    thread::spawn(move || loop {
        if let Ok(data) = stdin_rx.try_recv() {
            if write_channel.write_all(&data).is_err() {
                break;
            }
        }
        if let Ok((r, c)) = resize_rx.try_recv() {
            write_channel
                .request_pty_size(c as u32, r as u32, None, None)
                .ok();
        }
        if close_rx.try_recv().is_ok() {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    });

    // 读线程
    let mut read_channel = channel;
    let reader_handle = thread::spawn(move || {
        let mut buf = vec![0u8; 4096];
        loop {
            match read_channel.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => data_cb(&buf[..n]),
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(50));
                    continue;
                }
                Err(_) => break,
            }
        }
    });

    Ok(ShellHandle {
        stdin_tx,
        resize_tx,
        close_tx,
        reader_handle,
    })
}
