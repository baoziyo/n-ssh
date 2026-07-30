import 'dart:async';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../models/session.dart';
import '../ffi/isolate_bridge.dart';

class SessionNotifier extends StateNotifier<Map<int, Session>> {
  final IsolateBridge _bridge;

  SessionNotifier(this._bridge) : super({});

  int? get activeSessionId {
    for (final s in state.values) {
      if (s.status == SessionStatus.connected) return s.id;
    }
    return null;
  }

  Future<Session> connect({
    required String host,
    required int port,
    required String user,
    required int authType,
    required String credential,
  }) async {
    final id = await _bridge.connect(
      host: host,
      port: port,
      user: user,
      authType: authType,
      credential: credential,
      timeoutSecs: 10,
    );

    final session = Session(
      id: id,
      host: host,
      port: port,
      user: user,
      status: SessionStatus.connected,
    );

    state = {...state, id: session};
    return session;
  }

  Future<void> disconnect(int sessionId) async {
    await _bridge.disconnect(sessionId);
    state = {
      for (final s in state.entries)
        if (s.key == sessionId) s.key: Session(
              id: s.value.id,
              host: s.value.host,
              port: s.value.port,
              user: s.value.user,
              status: SessionStatus.disconnected,
            )
        else s.key: s.value,
    };
    state.remove(sessionId);
  }

  void updateStatus(int id, SessionStatus status, {String? errorMessage}) {
    if (state.containsKey(id)) {
      state = {
        ...state,
        id: Session(
          id: state[id]!.id,
          host: state[id]!.host,
          port: state[id]!.port,
          user: state[id]!.user,
          status: status,
          errorMessage: errorMessage,
        ),
      };
    }
  }
}

final sessionProvider = StateNotifierProvider<SessionNotifier, Map<int, Session>>((ref) {
  final bridge = ref.watch(isolateBridgeProvider);
  return SessionNotifier(bridge ?? IsolateBridge());
});
