use ssh2::Session;
use crossbeam_channel::{unbounded, Sender};
use std::thread;
use std::time::Duration;
use std::io::{Read, Write};
use crate::error::{ErrorCode, NsshError};

pub type DataCallback = Box<dyn Fn(&[u8]) + Send + 'static>;

pub struct ShellHandle {
    pub stdin_tx: Sender<Vec<u8>>,
    pub resize_tx: Sender<(u16, u16)>,
    pub close_tx: Sender<()>,
    pub reader_close_tx: Sender<()>,
    pub reader_handle: Option<thread::JoinHandle<()>>,
    pub writer_handle: Option<thread::JoinHandle<()>>,
}

impl Drop for ShellHandle {
    fn drop(&mut self) {
        // 发送关闭信号给 reader 和 writer 线程
        self.close_tx.send(()).ok();
        self.reader_close_tx.send(()).ok();
        if let Some(h) = self.reader_handle.take() { h.join().ok(); }
        if let Some(h) = self.writer_handle.take() { h.join().ok(); }
    }
}

/// 打开交互式 Shell，分配 PTY
pub fn open_shell(session: &Session, rows: u16, cols: u16, data_cb: DataCallback)
    -> Result<ShellHandle, NsshError>
{
    let mut channel = session.channel_session()
        .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;
    channel.request_pty("xterm-256color", None, Some((cols as u32, rows as u32, 0, 0)))
        .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("PTY 分配失败: {}", e)))?;
    channel.shell()
        .map_err(|e| NsshError::new(ErrorCode::Unknown, format!("打开 Shell 失败: {}", e)))?;

    // 设置非阻塞
    session.set_blocking(false);

    let (stdin_tx, stdin_rx) = unbounded::<Vec<u8>>();
    let (resize_tx, resize_rx) = unbounded::<(u16, u16)>();
    let (close_writer_tx, close_writer_rx) = unbounded::<()>();
    let (close_reader_tx, close_reader_rx) = unbounded::<()>();

    // Writer thread — 处理 stdin 和 resize
    let mut write_ch = channel.clone();

    let writer_handle = thread::spawn(move || {
        loop {
            crossbeam_channel::select! {
                recv(close_writer_rx) -> _ => break,
                recv(resize_rx) -> msg => {
                    if let Ok((r, c)) = msg {
                        write_ch.request_pty_size(c as u32, r as u32, None, None).ok();
                    }
                }
                recv(stdin_rx) -> msg => {
                    if let Ok(data) = msg {
                        if write_ch.write_all(&data).is_err() { break; }
                    }
                }
            }
        }
    });

    // Reader thread — 读取 SSH channel 数据，通过 data_cb 回调
    let reader_handle = thread::spawn(move || {
        let mut buf = vec![0u8; 4096];
        loop {
            crossbeam_channel::select! {
                recv(close_reader_rx) -> _ => break,
                default => {
                    match channel.read(&mut buf) {
                        Ok(0) => break,
                        Ok(n) => data_cb(&buf[..n]),
                        Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(50));
                            continue;
                        }
                        Err(_) => break,
                    }
                }
            }
        }
    });

    Ok(ShellHandle {
        stdin_tx, resize_tx, close_tx: close_writer_tx,
        reader_close_tx: close_reader_tx,
        reader_handle: Some(reader_handle),
        writer_handle: Some(writer_handle),
    })
}
