import 'package:flutter/material.dart';
import '../../models/group.dart';
import '../../models/connection.dart';
import 'connection_tree.dart';

class Sidebar extends StatelessWidget {
  final Function(Connection, ConnectionGroup) onConnect;
  final Function(Connection, ConnectionGroup)? onEdit;
  final Function(Connection, ConnectionGroup)? onDelete;
  final VoidCallback? onAddConnection;
  final VoidCallback? onAddGroup;

  const Sidebar({
    super.key,
    required this.onConnect,
    this.onEdit,
    this.onDelete,
    this.onAddConnection,
    this.onAddGroup,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      width: 260,
      color: Theme.of(context).colorScheme.surface,
      child: Column(
        children: [
          // 搜索栏
          Padding(
            padding: const EdgeInsets.all(8),
            child: Row(
              children: [
                Expanded(
                  child: TextField(
                    style: const TextStyle(fontSize: 13),
                    decoration: InputDecoration(
                      hintText: '搜索连接...',
                      hintStyle: const TextStyle(fontSize: 13),
                      prefixIcon: const Icon(Icons.search, size: 18),
                      isDense: true,
                      contentPadding: const EdgeInsets.symmetric(horizontal: 8, vertical: 8),
                    ),
                  ),
                ),
                if (onAddConnection != null)
                  IconButton(icon: const Icon(Icons.add, size: 18), onPressed: onAddConnection, tooltip: '添加连接'),
              ],
            ),
          ),
          const Divider(height: 1),
          // 连接列表
          Expanded(
            child: ConnectionTree(
              onConnect: onConnect,
              onEdit: onEdit,
              onDelete: onDelete,
            ),
          ),
        ],
      ),
    );
  }
}
