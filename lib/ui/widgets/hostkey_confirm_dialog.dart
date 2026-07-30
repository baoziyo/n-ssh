import 'package:flutter/material.dart';

/// 主机密钥确认返回值
enum HostKeyChoice { acceptAndSave, acceptOnce, reject }

/// 主机密钥确认弹窗（TOFU）
Future<HostKeyChoice?> showHostKeyDialog(
  BuildContext context, {
  required String host,
  required String fingerprint,
}) {
  return showDialog<HostKeyChoice>(
    context: context,
    barrierDismissible: false,
    builder: (ctx) => AlertDialog(
      title: const Row(
        children: [
          Icon(Icons.fingerprint, color: Colors.orange),
          SizedBox(width: 8),
          Text('主机密钥确认'),
        ],
      ),
      content: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('首次连接到 $host，请确认主机指纹：'),
          const SizedBox(height: 12),
          Container(
            padding: const EdgeInsets.all(12),
            decoration: BoxDecoration(
              color: Theme.of(ctx).colorScheme.surface,
              borderRadius: BorderRadius.circular(8),
            ),
            child: SelectableText(
              fingerprint,
              style: const TextStyle(fontFamily: 'monospace', fontSize: 11),
            ),
          ),
          const SizedBox(height: 12),
          const Text('如果指纹不匹配，可能存在中间人攻击。', style: TextStyle(fontSize: 12, color: Colors.red)),
        ],
      ),
      actions: [
        TextButton(onPressed: () => Navigator.pop(ctx, HostKeyChoice.reject), child: const Text('拒绝')),
        TextButton(onPressed: () => Navigator.pop(ctx, HostKeyChoice.acceptOnce), child: const Text('仅此一次')),
        ElevatedButton(onPressed: () => Navigator.pop(ctx, HostKeyChoice.acceptAndSave), child: const Text('接受并保存')),
      ],
    ),
  );
}
