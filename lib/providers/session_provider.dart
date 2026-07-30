import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../models/connection.dart';
import '../models/session.dart';
import '../services/ssh_service.dart';

class SessionNotifier extends StateNotifier<Map<int, Session>> {
  final SshService _ssh;

  SessionNotifier(this._ssh) : super({});

  Future<Session> connect(Connection conn, String password) async {
    final pendingId = DateTime.now().millisecondsSinceEpoch;
    state = {...state, pendingId: Session(host: conn.host, port: conn.port,
        user: conn.user, status: SessionConnecting())};

    try {
      final id = await _ssh.connect(conn, password);
      final session = Session(host: conn.host, port: conn.port,
          user: conn.user, status: SessionConnected(id));
      state = {...state, id: session};
      state.remove(pendingId);
      state = {...state};
      return session;
    } catch (e) {
      state.remove(pendingId);
      state = {...state};
      rethrow;
    }
  }

  Future<void> disconnect(int sessionId) async {
    await _ssh.disconnect(sessionId);
    state.remove(sessionId);
    state = {...state}; // direct remove, no intermediate glitch
  }
}

final sessionProvider = StateNotifierProvider<SessionNotifier, Map<int, Session>>((ref) {
  return SessionNotifier(ref.watch(sshServiceProvider));
});
