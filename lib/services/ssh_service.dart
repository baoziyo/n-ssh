import 'dart:async';
import 'dart:ffi';
import 'dart:typed_data';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../ffi/ffi_helper.dart';
import '../ffi/ffi_service.dart';
import '../models/connection.dart';
import '../providers/terminal_provider.dart';

/// 主机密钥验证异常
class HostKeyException implements Exception {
  final String message;
  HostKeyException(this.message);
  @override
  String toString() => 'HostKeyException: $message';
}

/// SSH 会话 Facade — 封装连接管理、Shell 交互
class SshService {
  final FfiService _ffi;
  final TerminalProvider _terminal;

  /// 保持 NativeCallable 存活，防止被 GC
  final Map<int, NativeCallable<Void Function(Int, Pointer<Uint8>, Int)>>
      _shellCallbacks = {};

  SshService(this._ffi, this._terminal);

  /// 建立 SSH 连接，遇到未知主机密钥时抛出 HostKeyException
  Future<int> connect(Connection conn, String password) async {
    try {
      return await _ffi.connect(
        host: conn.host,
        port: conn.port,
        user: conn.user,
        authType: conn.authType == AuthType.password ? 0 : 1,
        credential: conn.authType == AuthType.password
            ? password
            : conn.identityFile ?? '~/.ssh/id_rsa',
      );
    } on NsshException catch (e) {
      if (e.code == 3) throw HostKeyException(e.message);
      rethrow;
    }
  }

  /// 断开连接并清理终端
  Future<void> disconnect(int sessionId) => _ffi.disconnect(sessionId);

  /// 打开交互式 Shell，通过 NativeCallable.listener 接收数据
  void shellOpen(int sessionId, int rows, int cols) {
    final cb =
        NativeCallable<Void Function(Int, Pointer<Uint8>, Int)>.listener(
      (int sid, Pointer<Uint8> dataPtr, int len) {
        final bytes = dataPtr.asTypedList(len);
        _terminal.write(sid, Uint8List.fromList(bytes));
      },
    );
    _shellCallbacks[sessionId] = cb;
    _ffi.shellOpen(sessionId, rows, cols, cb.nativeFunction.cast());
  }

  /// 向 Shell 发送输入
  void shellWrite(int sessionId, List<int> data) =>
      _ffi.shellWrite(sessionId, data);

  /// 调整 Shell 终端尺寸
  void shellResize(int sessionId, int rows, int cols) =>
      _ffi.shellResize(sessionId, rows, cols);

  /// 关闭 Shell 并释放 NativeCallable
  void shellClose(int sessionId) {
    _ffi.shellClose(sessionId);
    _shellCallbacks.remove(sessionId)?.close();
  }
}

/// Riverpod Provider（需要在 main() 中 override）
final sshServiceProvider = Provider<SshService>((ref) {
  throw UnimplementedError('需要在 main() 中 override');
});
