use std::collections::HashMap;
use std::sync::{Arc, Mutex, atomic::{AtomicU32, Ordering}};
use std::sync::atomic::AtomicBool;
use std::time::Duration;
use once_cell::sync::Lazy;
use crate::error::{ErrorCode, NsshError};
use crate::ssh::connect::SshConnection;
use crate::ssh::shell::ShellHandle;
use crate::ssh::exec::ExecResult;

pub struct SessionHandle {
    pub id: u32,
    pub conn: SshConnection,
    pub shell: Option<ShellHandle>,
    pub keepalive: Arc<AtomicBool>,
}

impl SessionHandle {
    pub fn exec(&self, cmd: &str, timeout: Duration) -> Result<ExecResult, NsshError> {
        crate::ssh::exec::exec(&self.conn.session, cmd, timeout)
    }

    pub fn write(&self, data: &[u8]) {
        if let Some(ref shell) = self.shell {
            shell.stdin_tx.send(data.to_vec()).ok();
        }
    }

    pub fn resize(&self, rows: u16, cols: u16) {
        if let Some(ref shell) = self.shell {
            shell.resize_tx.send((rows, cols)).ok();
        }
    }

    pub fn open_shell(&mut self, rows: u16, cols: u16, cb: crate::ssh::shell::DataCallback)
        -> Result<(), NsshError>
    {
        let shell = crate::ssh::shell::open_shell(
            &self.conn.session, rows, cols, cb)?;
        self.shell = Some(shell);
        Ok(())
    }

    pub fn close_shell(&mut self) {
        if let Some(shell) = self.shell.take() {
            shell.reader_close_tx.send(()).ok();
            shell.close_tx.send(()).ok();
        }
    }
}

impl Drop for SessionHandle {
    fn drop(&mut self) {
        self.keepalive.store(false, Ordering::Relaxed);
        self.close_shell();
        tracing::info!("Session {} dropped", self.id);
    }
}

static SESSIONS: Lazy<Arc<Mutex<HashMap<u32, SessionHandle>>>> =
    Lazy::new(|| Arc::new(Mutex::new(HashMap::new())));
static NEXT_ID: AtomicU32 = AtomicU32::new(1);

pub fn register(conn: SshConnection, keepalive: Arc<AtomicBool>) -> u32 {
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    SESSIONS.lock().unwrap().insert(id, SessionHandle {
        id, conn, shell: None, keepalive,
    });
    tracing::info!("Session {} registered", id);
    id
}

pub fn with_session<F, R>(id: u32, f: F) -> Result<R, NsshError>
where F: FnOnce(&mut SessionHandle) -> Result<R, NsshError>
{
    SESSIONS.lock().unwrap().get_mut(&id)
        .ok_or_else(|| NsshError::new(ErrorCode::Unknown, format!("Session {} not found", id)))
        .and_then(|h| f(h))
}

pub fn unregister(id: u32) {
    SESSIONS.lock().unwrap().remove(&id);
    tracing::info!("Session {} unregistered", id);
}

pub fn close_all() {
    SESSIONS.lock().unwrap().clear();
    tracing::info!("All sessions closed");
}
