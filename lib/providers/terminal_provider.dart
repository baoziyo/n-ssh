import 'dart:async';
import 'dart:typed_data';

/// 每会话终端数据流，供 xterm.dart 订阅
class TerminalProvider {
  final Map<int, StreamController<Uint8List>> _controllers = {};

  /// 获取指定会话的终端输入流
  Stream<Uint8List> output(int sessionId) {
    _controllers.putIfAbsent(sessionId, () => StreamController<Uint8List>.broadcast());
    return _controllers[sessionId]!.stream;
  }

  /// Rust 回调 → 写入流
  void write(int sessionId, Uint8List data) {
    _controllers[sessionId]?.add(data);
  }

  /// Shell 输入（来自 xterm.dart 的 onOutput）→ Rust
  void Function(Uint8List)? _onInput;

  void setInputHandler(void Function(Uint8List) handler) {
    _onInput = handler;
  }

  void sendInput(int sessionId, Uint8List data) {
    _onInput?.call(data);
  }

  /// 清理会话
  void remove(int sessionId) {
    _controllers[sessionId]?.close();
    _controllers.remove(sessionId);
  }
}

final terminalProvider = TerminalProvider();
