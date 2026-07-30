/// 会话状态
enum SessionStatus { connecting, connected, disconnected, error }

/// 活跃的 SSH 会话
class Session {
  final int id;
  final String host;
  final int port;
  final String user;
  SessionStatus status;
  String? errorMessage;

  Session({
    required this.id,
    required this.host,
    required this.port,
    required this.user,
    this.status = SessionStatus.connecting,
    this.errorMessage,
  });
}
