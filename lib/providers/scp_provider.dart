import 'dart:async';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:uuid/uuid.dart';
import '../models/scp_task.dart';
import '../services/scp_service.dart';

class ScpNotifier extends StateNotifier<List<ScpTask>> {
  final ScpService _scp;

  ScpNotifier(this._scp) : super([]);

  Future<void> upload(int sessionId, String localPath, String remotePath) async {
    final task = ScpTask(
      id: const Uuid().v4(),
      filename: localPath.split('/').last,
      localPath: localPath,
      remotePath: remotePath,
      isUpload: true,
    );
    state = [...state, task];

    try {
      await _scp.upload(sessionId, localPath, remotePath, onProgress: (progress) {
        final idx = state.indexWhere((t) => t.id == task.id);
        if (idx >= 0) {
          state[idx].progress = progress.percent / 100.0;
          state[idx].bytesTransferred = progress.bytesSent;
          state[idx].totalBytes = progress.totalBytes;
          state = [...state];
        }
      });
      task.complete();
    } catch (e) {
      task.fail(e.toString());
    }
    state = [...state];
  }

  Future<void> download(int sessionId, String remotePath, String localPath) async {
    final task = ScpTask(
      id: const Uuid().v4(),
      filename: remotePath.split('/').last,
      localPath: localPath,
      remotePath: remotePath,
      isUpload: false,
    );
    state = [...state, task];

    try {
      await _scp.download(sessionId, remotePath, localPath, onProgress: (progress) {
        final idx = state.indexWhere((t) => t.id == task.id);
        if (idx >= 0) {
          state[idx].progress = progress.percent / 100.0;
          state[idx].bytesTransferred = progress.bytesSent;
          state[idx].totalBytes = progress.totalBytes;
          state = [...state];
        }
      });
      task.complete();
    } catch (e) {
      task.fail(e.toString());
    }
    state = [...state];
  }

  void cancelTask(String taskId) {
    state = state.map((t) {
      if (t.id == taskId) t.cancel();
      return t;
    }).toList();
  }

  void removeTask(String taskId) {
    state = state.where((t) => t.id != taskId).toList();
  }
}

final scpProvider = StateNotifierProvider<ScpNotifier, List<ScpTask>>((ref) {
  return ScpNotifier(ref.watch(scpServiceProvider));
});
