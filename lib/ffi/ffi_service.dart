import 'dart:async';
import 'dart:ffi';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'ffi_helper.dart';
import '../providers/terminal_provider.dart';

/// FFI 服务 — 封装所有 Rust FFI 调用。
/// 不再使用 Isolate.spawn（NsshFFI 不能跨 Isolate），阻塞操作短（秒级），主线程可承受。
class FfiService {
  final NsshFFI _ffi;
  final TerminalProvider _terminal;

  FfiService(this._ffi, this._terminal);

  NsshFFI get ffi => _ffi;

  // ===== 连接 =====
  Future<int> connect({
    required String host, required int port, required String user,
    required int authType, required String credential, int timeout = 10,
  }) async {
    return _ffi.connect(host: host, port: port, user: user,
        authType: authType, credential: credential, timeoutSecs: timeout);
  }

  Future<void> disconnect(int sessionId) async {
    _ffi.disconnect(sessionId);
    _terminal.remove(sessionId);
  }

  Future<(int, String, String)> exec(int sessionId, String command) async {
    return _ffi.exec(sessionId, command);
  }

  // ===== Shell =====
  void shellOpen(int sessionId, int rows, int cols, Pointer<Void> cb) {
    _ffi.shellOpen(sessionId, rows, cols, cb);
  }
  void shellWrite(int sessionId, List<int> data) => _ffi.shellWrite(sessionId, data);
  void shellResize(int sessionId, int rows, int cols) => _ffi.shellResize(sessionId, rows, cols);
  void shellClose(int sessionId) => _ffi.disconnect(sessionId);

  // ===== SCP =====
  Future<void> scpUpload(int sessionId, String local, String remote, Pointer<Void> cb) async {
    _ffi.scpUpload(sessionId, local, remote, cb);
  }
  Future<void> scpDownload(int sessionId, String remote, String local, Pointer<Void> cb) async {
    _ffi.scpDownload(sessionId, remote, local, cb);
  }

  // ===== Config =====
  Future<String?> configLoad() async => _ffi.configLoad();
  Future<void> configSave(String json) async => _ffi.configSave(json);

  // ===== Keyring =====
  Future<String?> keyringGet(String host, int port, String user) async =>
      _ffi.keyringGet(host, port, user);
  Future<void> keyringSet(String host, int port, String user, String pwd) async =>
      _ffi.keyringSet(host, port, user, pwd);
  Future<void> keyringDelete(String host, int port, String user) async =>
      _ffi.keyringDelete(host, port, user);
}

final ffiServiceProvider = Provider<FfiService>((ref) {
  throw UnimplementedError('需要在 main() 中 override');
});
