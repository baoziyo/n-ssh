import 'dart:async';

/// SCP 传输任务状态
enum ScpTaskStatus { transferring, completed, cancelled, error }

/// SCP 文件传输任务
class ScpTask {
  final String id;
  final String filename;
  final String localPath;
  final String remotePath;
  final bool isUpload;
  ScpTaskStatus status;
  double progress;
  int bytesTransferred;
  int totalBytes;
  String? errorMessage;
  final Completer<void>? _completer;

  ScpTask({
    required this.id,
    required this.filename,
    required this.localPath,
    required this.remotePath,
    required this.isUpload,
    this.status = ScpTaskStatus.transferring,
    this.progress = 0,
    this.bytesTransferred = 0,
    this.totalBytes = 0,
    this.errorMessage,
  }) : _completer = Completer<void>();

  Future<void> get done => _completer?.future ?? Future.value();

  void complete() {
    status = ScpTaskStatus.completed;
    _completer?.complete();
  }

  void fail(String msg) {
    status = ScpTaskStatus.error;
    errorMessage = msg;
    _completer?.completeError(msg);
  }

  void cancel() {
    status = ScpTaskStatus.cancelled;
    _completer?.complete();
  }
}
