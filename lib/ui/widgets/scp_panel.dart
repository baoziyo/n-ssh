import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:file_picker/file_picker.dart';
import '../../models/scp_task.dart';
import '../../providers/scp_provider.dart';

class ScpPanel extends ConsumerStatefulWidget {
  final int? sessionId;

  const ScpPanel({super.key, this.sessionId});

  @override
  ConsumerState<ScpPanel> createState() => _ScpPanelState();
}

class _ScpPanelState extends ConsumerState<ScpPanel> {
  final _remotePathController = TextEditingController();

  @override
  void dispose() {
    _remotePathController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final tasks = ref.watch(scpProvider);

    return Container(
      constraints: const BoxConstraints(maxHeight: 200),
      child: ExpansionTile(
        title: const Text('文件传输', style: TextStyle(fontSize: 13)),
        initiallyExpanded: false,
        children: [
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 16),
            child: Column(
              children: [
                // 上传
                Row(
                  children: [
                    Expanded(
                      child: ElevatedButton.icon(
                        icon: const Icon(Icons.upload, size: 16),
                        label: const Text('上传文件'),
                        style: ElevatedButton.styleFrom(
                          padding: const EdgeInsets.symmetric(vertical: 8),
                          textStyle: const TextStyle(fontSize: 12),
                        ),
                        onPressed: widget.sessionId == null ? null : _onUpload,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 8),
                // 远程路径
                TextField(
                  controller: _remotePathController,
                  style: const TextStyle(fontSize: 13),
                  decoration: InputDecoration(
                    hintText: '/root/remote_path',
                    hintStyle: const TextStyle(fontSize: 13),
                    prefixIcon: const Icon(Icons.folder, size: 16),
                    isDense: true,
                    contentPadding: const EdgeInsets.symmetric(horizontal: 8, vertical: 8),
                  ),
                ),
                const SizedBox(height: 8),
                // 下载
                Row(
                  children: [
                    Expanded(
                      child: ElevatedButton.icon(
                        icon: const Icon(Icons.download, size: 16),
                        label: const Text('下载文件'),
                        style: ElevatedButton.styleFrom(
                          padding: const EdgeInsets.symmetric(vertical: 8),
                          textStyle: const TextStyle(fontSize: 12),
                        ),
                        onPressed: widget.sessionId == null ? null : _onDownload,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 12),
                // 传输任务列表
                if (tasks.isNotEmpty)
                  SizedBox(
                    height: 80,
                    child: ListView.builder(
                      itemCount: tasks.length,
                      itemBuilder: (context, index) {
                        final task = tasks[index];
                        return _TransferTile(task: task);
                      },
                    ),
                  ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Future<void> _onUpload() async {
    final result = await FilePicker.platform.pickFiles();
    if (result?.files.single.path == null) return;
    final localPath = result!.files.single.path!;
    final remotePath = _remotePathController.text;
    if (remotePath.isEmpty) return;

    ref.read(scpProvider.notifier).upload(widget.sessionId!, localPath, remotePath);
  }

  Future<void> _onDownload() async {
    final remotePath = _remotePathController.text;
    if (remotePath.isEmpty) return;
    final dir = await FilePicker.platform.getDirectoryPath();
    if (dir == null) return;
    final fileName = remotePath.split('/').last;
    final localPath = '$dir/$fileName';

    ref.read(scpProvider.notifier).download(widget.sessionId!, remotePath, localPath);
  }
}

class _TransferTile extends StatelessWidget {
  final ScpTask task;

  const _TransferTile({required this.task});

  @override
  Widget build(BuildContext context) {
    final statusIcon = switch (task.status) {
      ScpTaskStatus.transferring => const Icon(Icons.sync, size: 14),
      ScpTaskStatus.completed => const Icon(Icons.check, size: 14, color: Colors.green),
      ScpTaskStatus.cancelled => const Icon(Icons.cancel, size: 14),
      ScpTaskStatus.error => const Icon(Icons.error, size: 14, color: Colors.red),
    };

    return ListTile(
      dense: true,
      leading: statusIcon,
      title: Text(task.filename, style: const TextStyle(fontSize: 12)),
      subtitle: task.totalBytes > 0
          ? LinearProgressIndicator(value: task.progress, minHeight: 3)
          : null,
      trailing: task.status == ScpTaskStatus.transferring
          ? Text('${(task.progress * 100).toInt()}%', style: const TextStyle(fontSize: 11))
          : null,
    );
  }
}
