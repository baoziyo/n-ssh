import 'dart:async';
import 'dart:ffi';
import 'dart:isolate';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'ffi_helper.dart';

/// 将阻塞 FFI 调用放到独立 Isolate 执行，保持 UI 线程 60fps
class IsolateBridge {
  NsshFFI? _ffi;

  Future<void> initialize() async {
    _ffi = NsshFFI();
    _ffi!.initLogging();
  }

  bool get initialized => _ffi != null;

  NsshFFI get ffi => _ffi!;

  // ========== 连接管理 ==========

  Future<int> connect({
    required String host,
    required int port,
    required String user,
    required int authType,
    required String credential,
    int timeoutSecs = 10,
  }) async {
    return _runInIsolate(() => _ffi!.connect(
          host: host,
          port: port,
          user: user,
          authType: authType,
          credential: credential,
          timeoutSecs: timeoutSecs,
        ));
  }

  Future<void> disconnect(int sessionId) async {
    await _runInIsolate(() => _ffi!.disconnect(sessionId));
  }

  // ========== Exec ==========

  Future<(int, String, String)> exec(int sessionId, String command) async {
    return _runInIsolate(() => _ffi!.exec(sessionId, command));
  }

  // ========== Shell（在主线程执行，xterm.dart 非线程安全）==========

  void shellOpen(int sessionId, int rows, int cols, Pointer<Void> dataCb) {
    _ffi!.shellOpen(sessionId, rows, cols, dataCb);
  }

  void shellWrite(int sessionId, List<int> data) {
    _ffi!.shellWrite(sessionId, data);
  }

  void shellResize(int sessionId, int rows, int cols) {
    _ffi!.shellResize(sessionId, rows, cols);
  }

  // ========== SCP ==========

  Future<void> scpUpload(int sessionId, String local, String remote, Pointer<Void> cb) async {
    await _runInIsolate(() => _ffi!.scpUpload(sessionId, local, remote, cb));
  }

  Future<void> scpDownload(int sessionId, String remote, String local, Pointer<Void> cb) async {
    await _runInIsolate(() => _ffi!.scpDownload(sessionId, remote, local, cb));
  }

  // ========== 配置 ==========

  Future<String?> configLoad() async {
    return _runInIsolate(() => _ffi!.configLoad());
  }

  Future<void> configSave(String json) async {
    await _runInIsolate(() => _ffi!.configSave(json));
  }

  // ========== Keyring ==========

  Future<void> keyringSet(String host, int port, String user, String password) async {
    await _runInIsolate(() => _ffi!.keyringSet(host, port, user, password));
  }

  Future<String?> keyringGet(String host, int port, String user) async {
    return _runInIsolate(() => _ffi!.keyringGet(host, port, user));
  }

  Future<void> keyringDelete(String host, int port, String user) async {
    await _runInIsolate(() => _ffi!.keyringDelete(host, port, user));
  }

  // ========== Isolate 通信 ==========

  Future<T> _runInIsolate<T>(T Function() fn) async {
    // 简化版：直接在 receiver port 中执行
    // 对于真正的阻塞操作，应该 spawn 一个新 isolate
    final receivePort = ReceivePort();
    await Isolate.spawn((SendPort sendPort) {
      final result = fn();
      sendPort.send(result);
    }, receivePort.sendPort);

    final result = await receivePort.first;
    receivePort.close();

    if (result is Exception) throw result;
    return result as T;
  }

  void dispose() {
    _ffi = null;
  }
}

final isolateBridgeProvider = Provider<IsolateBridge>((ref) {
  throw UnimplementedError('需要在 main() 中 override');
});
