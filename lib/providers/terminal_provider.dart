import 'dart:async';
import 'dart:ffi';
import 'dart:typed_data';

class TerminalProvider {
  final Map<int, StreamController<Uint8List>> _controllers = {};
  final Map<int, NativeCallable<Void Function(Int, Pointer<Uint8>, Int)>> _callbacks = {};

  Stream<Uint8List> output(int sessionId) {
    _controllers.putIfAbsent(sessionId, () => StreamController<Uint8List>.broadcast());
    return _controllers[sessionId]!.stream;
  }

  void write(int sessionId, Uint8List data) {
    _controllers[sessionId]?.add(data);
  }

  void setShellCallback(int sessionId, NativeCallable<Void Function(Int, Pointer<Uint8>, Int)> cb) {
    _callbacks[sessionId]?.close();
    _callbacks[sessionId] = cb;
  }

  void remove(int sessionId) {
    _callbacks[sessionId]?.close();
    _callbacks.remove(sessionId);
    _controllers[sessionId]?.close();
    _controllers.remove(sessionId);
  }
}

final terminalProvider = TerminalProvider();
