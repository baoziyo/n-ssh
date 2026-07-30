use ssh2::Session;
use std::fmt;
use std::net::TcpStream;
use std::time::Duration;
use crate::error::{ErrorCode, NsshError};
use crate::ssh::auth::AuthStrategy;
use crate::ssh::hostkey::{self, HostKeyStatus};

pub struct ConnectParams {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub timeout: Duration,
    pub keepalive_secs: u32,
    pub hostkey_auto_accept: bool,
}

#[derive(Default)]
pub struct ConnectParamsBuilder {
    host: Option<String>,
    port: Option<u16>,
    user: Option<String>,
    timeout: Option<Duration>,
    keepalive_secs: Option<u32>,
    hostkey_auto_accept: Option<bool>,
}

impl ConnectParamsBuilder {
    pub fn new() -> Self { Self::default() }
    pub fn host(mut self, h: impl Into<String>) -> Self { self.host = Some(h.into()); self }
    pub fn port(mut self, p: u16) -> Self { self.port = Some(p); self }
    pub fn user(mut self, u: impl Into<String>) -> Self { self.user = Some(u.into()); self }
    pub fn timeout(mut self, d: Duration) -> Self { self.timeout = Some(d); self }
    pub fn keepalive(mut self, s: u32) -> Self { self.keepalive_secs = Some(s); self }
    pub fn auto_accept_hostkey(mut self, b: bool) -> Self { self.hostkey_auto_accept = Some(b); self }
    pub fn build(self) -> Result<ConnectParams, NsshError> {
        Ok(ConnectParams {
            host: self.host.ok_or_else(|| NsshError::new(ErrorCode::Unknown, "host is required"))?,
            port: self.port.unwrap_or(22),
            user: self.user.unwrap_or_else(|| "root".into()),
            timeout: self.timeout.unwrap_or(Duration::from_secs(10)),
            keepalive_secs: self.keepalive_secs.unwrap_or(30),
            hostkey_auto_accept: self.hostkey_auto_accept.unwrap_or(true),
        })
    }
}

/// SshConnection — only Session (TcpStream lives inside Session, no redundant copy)
pub struct SshConnection {
    pub session: Session,
    pub host: String,
    pub port: u16,
}

impl fmt::Debug for SshConnection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SshConnection")
            .field("host", &self.host)
            .field("port", &self.port)
            .finish()
    }
}

/// Establish SSH connection with the given auth strategy
pub fn connect(params: ConnectParams, auth: &dyn AuthStrategy) -> Result<SshConnection, NsshError> {
    let addr = format!("{}:{}", params.host, params.port);
    let tcp = TcpStream::connect_timeout(
        &addr.parse().map_err(|e: std::net::AddrParseError| NsshError::new(ErrorCode::NetworkError, e.to_string()))?,
        params.timeout,
    ).map_err(|e| {
        if e.kind() == std::io::ErrorKind::TimedOut {
            NsshError::new(ErrorCode::Timeout, format!("Connection to {} timed out ({:?})", addr, params.timeout))
        } else {
            NsshError::new(ErrorCode::NetworkError, format!("Cannot connect {}: {}", addr, e))
        }
    })?;

    let mut session = Session::new()
        .map_err(|e| NsshError::new(ErrorCode::Unknown, e.to_string()))?;
    session.set_tcp_stream(tcp);
    session.handshake()
        .map_err(|e| NsshError::new(ErrorCode::NetworkError, format!("SSH handshake failed: {}", e)))?;

    // Host key check
    match hostkey::check_host_key(&session, &params.host, params.port)? {
        HostKeyStatus::Known => {}
        HostKeyStatus::New { fingerprint, .. } => {
            if params.hostkey_auto_accept {
                hostkey::save_host_key(&params.host, params.port, &fingerprint)?;
            } else {
                return Err(NsshError::new(ErrorCode::HostKeyMismatch,
                    format!("New host fingerprint: {}", fingerprint)));
            }
        }
        HostKeyStatus::Mismatched { expected_fingerprint, actual_fingerprint, .. } => {
            return Err(NsshError::new(ErrorCode::HostKeyMismatch,
                format!("Host key mismatch!\nExpected: {}\nActual: {}", expected_fingerprint, actual_fingerprint)));
        }
    }

    auth.authenticate(&session, &params.user)?;

    tracing::info!("Connected to {}:{} as {}", params.host, params.port, params.user);

    Ok(SshConnection {
        session,
        host: params.host,
        port: params.port,
    })
}
// NO #[cfg(test)]
