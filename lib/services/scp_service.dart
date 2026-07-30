import 'dart:async';
import 'dart:ffi';
import 'package:ffi/ffi.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../ffi/ffi_service.dart';
import '../ffi/ffi_helper.dart';

/// SCP 传输进度
class ScpProgress {
  final int percent;
  final int bytesSent;
  final int totalBytes;
  const ScpProgress(this.percent, this.bytesSent, this.totalBytes);
}

/// SCP 文件传输 Facade
class ScpService {
  final FfiService _ffi;
  ScpService(this._ffi);

  /// 上传文件，支持进度回调
  Future<void> upload(
    int sessionId,
    String local,
    String remote, {
    void Function(ScpProgress)? onProgress,
  }) async {
    final cb = NativeCallable<ProgressCallbackNative>.listener(
      (int sid, Pointer<Utf8> name, int sent, int total) {
        final pct = total > 0 ? ((sent / total) * 100).round() : 0;
        onProgress?.call(ScpProgress(pct, sent, total));
      },
    );
    await _ffi.scpUpload(sessionId, local, remote, cb.nativeFunction.cast());
    cb.close();
  }

  /// 下载文件，支持进度回调
  Future<void> download(
    int sessionId,
    String remote,
    String local, {
    void Function(ScpProgress)? onProgress,
  }) async {
    final cb = NativeCallable<ProgressCallbackNative>.listener(
      (int sid, Pointer<Utf8> name, int sent, int total) {
        final pct = total > 0 ? ((sent / total) * 100).round() : 0;
        onProgress?.call(ScpProgress(pct, sent, total));
      },
    );
    await _ffi.scpDownload(sessionId, remote, local, cb.nativeFunction.cast());
    cb.close();
  }
}

/// Riverpod Provider（需要在 main() 中 override）
final scpServiceProvider = Provider<ScpService>((ref) {
  throw UnimplementedError('需要在 main() 中 override');
});
