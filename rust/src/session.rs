use std::collections::HashMap;
use std::sync::{Arc, Mutex, atomic::{AtomicU32, Ordering}};
use once_cell::sync::Lazy;
use crate::ssh::connect::SshConnection;
use crate::ssh::shell::ShellHandle;
use crate::error::{ErrorCode, NsshError};

static SESSIONS: Lazy<Arc<Mutex<HashMap<u32, SessionHandle>>>> =
    Lazy::new(|| Arc::new(Mutex::new(HashMap::new())));
static NEXT_ID: Lazy<AtomicU32> = Lazy::new(|| AtomicU32::new(1));

pub struct SessionHandle {
    pub id: u32,
    pub conn: Option<SshConnection>,
    pub shell: Option<ShellHandle>,
}

/// Register a new session, returns session_id
pub fn register(conn: SshConnection) -> u32 {
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    let handle = SessionHandle {
        id,
        conn: Some(conn),
        shell: None,
    };
    SESSIONS.lock().unwrap().insert(id, handle);
    tracing::info!("session {} registered", id);
    id
}

/// Execute an operation on a session
pub fn with_session<F, R>(id: u32, f: F) -> Result<R, NsshError>
where
    F: FnOnce(&mut SessionHandle) -> Result<R, NsshError>,
{
    let mut sessions = SESSIONS.lock().unwrap();
    let handle = sessions
        .get_mut(&id)
        .ok_or_else(|| NsshError::new(ErrorCode::Unknown, format!("session {} not found", id)))?;
    f(handle)
}

/// Attach a Shell to a session
pub fn attach_shell(id: u32, shell: ShellHandle) -> Result<(), NsshError> {
    with_session(id, |h| {
        h.shell = Some(shell);
        Ok(())
    })
}

/// Unregister a session (disconnect and clean up)
pub fn unregister(id: u32) {
    SESSIONS.lock().unwrap().remove(&id);
    tracing::info!("session {} unregistered", id);
}

/// Close all sessions
pub fn close_all() {
    let mut sessions = SESSIONS.lock().unwrap();
    sessions.clear();
    tracing::info!("all sessions closed");
}
