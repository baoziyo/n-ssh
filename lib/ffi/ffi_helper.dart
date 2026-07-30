import 'dart:ffi';
import 'dart:convert';
import 'package:ffi/ffi.dart';
import 'native_library.dart';

// ========== C 函数签名类型 ==========

typedef NsshConnectNative = Uint32 Function(
  Pointer<Utf8> host, Uint16 port, Pointer<Utf8> user, Uint8 authType,
  Pointer<Utf8> credential, Uint32 timeoutSecs,
);
typedef NsshConnectDart = int Function(
  Pointer<Utf8> host, int port, Pointer<Utf8> user, int authType,
  Pointer<Utf8> credential, int timeoutSecs,
);

typedef NsshDisconnectNative = Uint8 Function(Uint32 sessionId);
typedef NsshDisconnectDart = int Function(int sessionId);

typedef NsshExecNative = Uint8 Function(
  Uint32 sessionId, Pointer<Utf8> command, Pointer<Int32> exitCode,
  Pointer<Pointer<Utf8>> stdoutBuf, Pointer<Uint32> stdoutLen,
  Pointer<Pointer<Utf8>> stderrBuf, Pointer<Uint32> stderrLen,
);
typedef NsshExecDart = int Function(
  int sessionId, Pointer<Utf8> command, Pointer<Int32> exitCode,
  Pointer<Pointer<Utf8>> stdoutBuf, Pointer<Uint32> stdoutLen,
  Pointer<Pointer<Utf8>> stderrBuf, Pointer<Uint32> stderrLen,
);

typedef NsshShellOpenNative = Uint8 Function(Uint32 sessionId, Uint16 rows, Uint16 cols, Pointer<Void> dataCb);
typedef NsshShellOpenDart = int Function(int sessionId, int rows, int cols, Pointer<Void> dataCb);

typedef NsshShellWriteNative = Uint8 Function(Uint32 sessionId, Pointer<Uint8> data, Uint32 len);
typedef NsshShellWriteDart = int Function(int sessionId, Pointer<Uint8> data, int len);

typedef NsshShellResizeNative = Uint8 Function(Uint32 sessionId, Uint16 rows, Uint16 cols);
typedef NsshShellResizeDart = int Function(int sessionId, int rows, int cols);

typedef NsshLastErrorNative = Uint32 Function(Pointer<Utf8> buf, Uint32 bufSize);
typedef NsshLastErrorDart = int Function(Pointer<Utf8> buf, int bufSize);

typedef NsshFreeStringNative = Void Function(Pointer<Utf8> ptr);
typedef NsshFreeStringDart = void Function(Pointer<Utf8> ptr);

typedef NsshConfigLoadNative = Pointer<Utf8> Function();
typedef NsshConfigLoadDart = Pointer<Utf8> Function();

typedef NsshConfigSaveNative = Uint8 Function(Pointer<Utf8> json);
typedef NsshConfigSaveDart = int Function(Pointer<Utf8> json);

typedef NsshKeyringSetNative = Uint8 Function(Pointer<Utf8> host, Uint16 port, Pointer<Utf8> user, Pointer<Utf8> password);
typedef NsshKeyringSetDart = int Function(Pointer<Utf8> host, int port, Pointer<Utf8> user, Pointer<Utf8> password);

typedef NsshKeyringGetNative = Pointer<Utf8> Function(Pointer<Utf8> host, Uint16 port, Pointer<Utf8> user);
typedef NsshKeyringGetDart = Pointer<Utf8> Function(Pointer<Utf8> host, int port, Pointer<Utf8> user);

typedef NsshKeyringDeleteNative = Uint8 Function(Pointer<Utf8> host, Uint16 port, Pointer<Utf8> user);
typedef NsshKeyringDeleteDart = int Function(Pointer<Utf8> host, int port, Pointer<Utf8> user);

typedef NsshScpUploadNative = Uint8 Function(Uint32 sessionId, Pointer<Utf8> local, Pointer<Utf8> remote, Pointer<Void> progressCb);
typedef NsshScpUploadDart = int Function(int sessionId, Pointer<Utf8> local, Pointer<Utf8> remote, Pointer<Void> progressCb);

typedef NsshScpDownloadNative = Uint8 Function(Uint32 sessionId, Pointer<Utf8> remote, Pointer<Utf8> local, Pointer<Void> progressCb);
typedef NsshScpDownloadDart = int Function(int sessionId, Pointer<Utf8> remote, Pointer<Utf8> local, Pointer<Void> progressCb);

// SCP 进度回调类型（NativeCallable.listener 要求 Void 返回）
typedef ProgressCallbackNative = Void Function(Uint32, Pointer<Utf8>, Uint64, Uint64);
typedef ProgressCallbackDart = void Function(int, Pointer<Utf8>, int, int);

typedef NsshInitLoggingNative = Void Function();
typedef NsshInitLoggingDart = void Function();

// ========== NsshFFI 封装 ==========

class NsshException implements Exception {
  final int code;
  final String message;
  const NsshException({required this.code, required this.message});
  @override
  String toString() => 'NsshError[$code]: $message';
}

class NsshFFI {
  late final DynamicLibrary _lib;

  // 函数指针
  late final NsshConnectDart connectFn;
  late final NsshDisconnectDart disconnectFn;
  late final NsshExecDart execFn;
  late final NsshShellOpenDart shellOpenFn;
  late final NsshShellWriteDart shellWriteFn;
  late final NsshShellResizeDart shellResizeFn;
  late final NsshLastErrorDart lastErrorFn;
  late final NsshFreeStringDart freeStringFn;
  late final NsshConfigLoadDart configLoadFn;
  late final NsshConfigSaveDart configSaveFn;
  late final NsshKeyringSetDart keyringSetFn;
  late final NsshKeyringGetDart keyringGetFn;
  late final NsshKeyringDeleteDart keyringDeleteFn;
  late final NsshScpUploadDart scpUploadFn;
  late final NsshScpDownloadDart scpDownloadFn;
  late final NsshInitLoggingDart initLoggingFn;

  NsshFFI() {
    _lib = loadNativeLibrary();
    connectFn = _lib.lookupFunction<NsshConnectNative, NsshConnectDart>('nssh_connect');
    disconnectFn = _lib.lookupFunction<NsshDisconnectNative, NsshDisconnectDart>('nssh_disconnect');
    execFn = _lib.lookupFunction<NsshExecNative, NsshExecDart>('nssh_exec');
    shellOpenFn = _lib.lookupFunction<NsshShellOpenNative, NsshShellOpenDart>('nssh_shell_open');
    shellWriteFn = _lib.lookupFunction<NsshShellWriteNative, NsshShellWriteDart>('nssh_shell_write');
    shellResizeFn = _lib.lookupFunction<NsshShellResizeNative, NsshShellResizeDart>('nssh_shell_resize');
    lastErrorFn = _lib.lookupFunction<NsshLastErrorNative, NsshLastErrorDart>('nssh_last_error');
    freeStringFn = _lib.lookupFunction<NsshFreeStringNative, NsshFreeStringDart>('nssh_free_string');
    configLoadFn = _lib.lookupFunction<NsshConfigLoadNative, NsshConfigLoadDart>('nssh_config_load');
    configSaveFn = _lib.lookupFunction<NsshConfigSaveNative, NsshConfigSaveDart>('nssh_config_save');
    keyringSetFn = _lib.lookupFunction<NsshKeyringSetNative, NsshKeyringSetDart>('nssh_keyring_set');
    keyringGetFn = _lib.lookupFunction<NsshKeyringGetNative, NsshKeyringGetDart>('nssh_keyring_get');
    keyringDeleteFn = _lib.lookupFunction<NsshKeyringDeleteNative, NsshKeyringDeleteDart>('nssh_keyring_delete');
    scpUploadFn = _lib.lookupFunction<NsshScpUploadNative, NsshScpUploadDart>('nssh_scp_upload');
    scpDownloadFn = _lib.lookupFunction<NsshScpDownloadNative, NsshScpDownloadDart>('nssh_scp_download');
    initLoggingFn = _lib.lookupFunction<NsshInitLoggingNative, NsshInitLoggingDart>('nssh_init_logging');
  }

  // ========== 封装方法 ==========

  int connect({
    required String host,
    required int port,
    required String user,
    required int authType,
    required String credential,
    int timeoutSecs = 10,
  }) {
    final hostPtr = host.toNativeUtf8();
    final userPtr = user.toNativeUtf8();
    final credPtr = credential.toNativeUtf8();
    try {
      final id = connectFn(hostPtr, port, userPtr, authType, credPtr, timeoutSecs);
      if (id == 0) throw _lastError();
      return id;
    } finally {
      calloc.free(hostPtr);
      calloc.free(userPtr);
      calloc.free(credPtr);
    }
  }

  (int, String, String) exec(int sessionId, String command) {
    final cmdPtr = command.toNativeUtf8();
    final exitCodePtr = calloc<Int32>();
    final stdoutBufPtr = calloc<Pointer<Utf8>>();
    final stdoutLenPtr = calloc<Uint32>();
    final stderrBufPtr = calloc<Pointer<Utf8>>();
    final stderrLenPtr = calloc<Uint32>();

    try {
      final err = execFn(
        sessionId, cmdPtr, exitCodePtr,
        stdoutBufPtr, stdoutLenPtr, stderrBufPtr, stderrLenPtr,
      );
      if (err != 0) throw _lastError();

      final stdoutStr = stdoutBufPtr.value.toDartString();
      final stderrStr = stderrBufPtr.value.toDartString();
      freeStringFn(stdoutBufPtr.value);
      freeStringFn(stderrBufPtr.value);

      return (exitCodePtr.value, stdoutStr, stderrStr);
    } finally {
      calloc.free(cmdPtr);
      calloc.free(exitCodePtr);
      calloc.free(stdoutBufPtr);
      calloc.free(stdoutLenPtr);
      calloc.free(stderrBufPtr);
      calloc.free(stderrLenPtr);
    }
  }

  void shellOpen(int sessionId, int rows, int cols, Pointer<Void> dataCb) {
    final err = shellOpenFn(sessionId, rows, cols, dataCb);
    if (err != 0) throw _lastError();
  }

  void shellWrite(int sessionId, List<int> data) {
    final ptr = calloc<Uint8>(data.length);
    for (var i = 0; i < data.length; i++) {
      ptr[i] = data[i];
    }
    try {
      final err = shellWriteFn(sessionId, ptr, data.length);
      if (err != 0) throw _lastError();
    } finally {
      calloc.free(ptr);
    }
  }

  void shellResize(int sessionId, int rows, int cols) {
    final err = shellResizeFn(sessionId, rows, cols);
    if (err != 0) throw _lastError();
  }

  void disconnect(int sessionId) {
    disconnectFn(sessionId);
  }

  String? configLoad() {
    final ptr = configLoadFn();
    if (ptr == nullptr) return null;
    final json = ptr.toDartString();
    freeStringFn(ptr);
    return json;
  }

  void configSave(String json) {
    final jPtr = json.toNativeUtf8();
    try {
      final err = configSaveFn(jPtr);
      if (err != 0) throw _lastError();
    } finally {
      calloc.free(jPtr);
    }
  }

  void keyringSet(String host, int port, String user, String password) {
    final hPtr = host.toNativeUtf8();
    final uPtr = user.toNativeUtf8();
    final pPtr = password.toNativeUtf8();
    try {
      final err = keyringSetFn(hPtr, port, uPtr, pPtr);
      if (err != 0) throw _lastError();
    } finally {
      calloc.free(hPtr);
      calloc.free(uPtr);
      calloc.free(pPtr);
    }
  }

  String? keyringGet(String host, int port, String user) {
    final hPtr = host.toNativeUtf8();
    final uPtr = user.toNativeUtf8();
    try {
      final ptr = keyringGetFn(hPtr, port, uPtr);
      if (ptr == nullptr) return null;
      final pwd = ptr.toDartString();
      freeStringFn(ptr);
      return pwd;
    } finally {
      calloc.free(hPtr);
      calloc.free(uPtr);
    }
  }

  void keyringDelete(String host, int port, String user) {
    final hPtr = host.toNativeUtf8();
    final uPtr = user.toNativeUtf8();
    try {
      final err = keyringDeleteFn(hPtr, port, uPtr);
      if (err != 0) throw _lastError();
    } finally {
      calloc.free(hPtr);
      calloc.free(uPtr);
    }
  }

  void scpUpload(int sessionId, String local, String remote, Pointer<Void> cb) {
    final lPtr = local.toNativeUtf8();
    final rPtr = remote.toNativeUtf8();
    try {
      final err = scpUploadFn(sessionId, lPtr, rPtr, cb);
      if (err != 0) throw _lastError();
    } finally {
      calloc.free(lPtr);
      calloc.free(rPtr);
    }
  }

  void scpDownload(int sessionId, String remote, String local, Pointer<Void> cb) {
    final rPtr = remote.toNativeUtf8();
    final lPtr = local.toNativeUtf8();
    try {
      final err = scpDownloadFn(sessionId, rPtr, lPtr, cb);
      if (err != 0) throw _lastError();
    } finally {
      calloc.free(rPtr);
      calloc.free(lPtr);
    }
  }

  void initLogging() => initLoggingFn();

  // ========== 错误处理 ==========

  ({int code, String message}) _lastError() {
    final buf = calloc<Uint8>(1024).cast<Utf8>();
    final len = lastErrorFn(buf, 1024);
    final msg = utf8.decode(buf.cast<Uint8>().asTypedList(len).toList());
    calloc.free(buf);
    // 解析 "code\0message"
    final code = int.tryParse(msg.split('\x00').first) ?? 6;
    return (code: code, message: msg.replaceFirst(RegExp(r'^\d+\x00'), ''));
  }
}
