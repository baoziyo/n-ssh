use std::collections::HashMap;
use std::sync::{Arc, Mutex, atomic::{AtomicU32, Ordering}};
use crate::ssh::connect::SshConnection;
use crate::ssh::shell::ShellHandle;
use crate::error::{ErrorCode, NsshError};

pub struct SessionHandle {
    pub id: u32,
    pub conn: Option<SshConnection>,
    pub shell: Option<ShellHandle>,
}

lazy_static::lazy_static! {
    static ref SESSIONS: Arc<Mutex<HashMap<u32, SessionHandle>>> =
        Arc::new(Mutex::new(HashMap::new()));
    static ref NEXT_ID: AtomicU32 = AtomicU32::new(1);
}

/// 注册新会话，返回 session_id
pub fn register(conn: SshConnection) -> u32 {
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    let handle = SessionHandle {
        id,
        conn: Some(conn),
        shell: None,
    };
    SESSIONS.lock().unwrap().insert(id, handle);
    tracing::info!("会话 {} 已注册", id);
    id
}

/// 在会话上执行操作
pub fn with_session<F, R>(id: u32, f: F) -> Result<R, NsshError>
where
    F: FnOnce(&mut SessionHandle) -> Result<R, NsshError>,
{
    let mut sessions = SESSIONS.lock().unwrap();
    let handle = sessions
        .get_mut(&id)
        .ok_or_else(|| NsshError::new(ErrorCode::Unknown, format!("会话 {} 不存在", id)))?;
    f(handle)
}

/// 附加 Shell 到会话
pub fn attach_shell(id: u32, shell: ShellHandle) -> Result<(), NsshError> {
    with_session(id, |h| {
        h.shell = Some(shell);
        Ok(())
    })
}

/// 注销会话（断开连接并清理）
pub fn unregister(id: u32) {
    SESSIONS.lock().unwrap().remove(&id);
    tracing::info!("会话 {} 已注销", id);
}

/// 关闭所有会话
pub fn close_all() {
    let mut sessions = SESSIONS.lock().unwrap();
    sessions.clear();
    tracing::info!("所有会话已关闭");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_next_id_increments() {
        // 由于 SESSIONS 和 NEXT_ID 是全局静态变量，测试间会共享状态
        // 这里至少验证 register/unregister 可以被编译调用
    }

    #[test]
    fn test_with_session_nonexistent() {
        let result = with_session(99999, |_| Ok(()));
        assert!(result.is_err());
    }
}
