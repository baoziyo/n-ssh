sealed class SessionStatus { const SessionStatus(); }
class SessionConnecting extends SessionStatus { const SessionConnecting(); }
class SessionConnected extends SessionStatus { final int id; const SessionConnected(this.id); }
class SessionDisconnected extends SessionStatus { const SessionDisconnected(); }
class SessionError extends SessionStatus { final String message; const SessionError(this.message); }

class Session {
  final String host;
  final int port;
  final String user;
  SessionStatus status;

  Session({
    required this.host,
    required this.port,
    required this.user,
    this.status = const SessionConnecting(),
  });

  /// 方便获取已连接 Session 的 ID，未连接时返回 null
  int? get id => switch (status) {
    SessionConnected(id: final id) => id,
    _ => null,
  };

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is Session && host == other.host && port == other.port
          && user == other.user && status.runtimeType == other.status.runtimeType;

  @override
  int get hashCode => Object.hash(host, port, user, status.runtimeType);
}
