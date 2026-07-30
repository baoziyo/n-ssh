import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../models/group.dart';
import '../../models/connection.dart';
import '../../models/session.dart';
import '../../providers/config_provider.dart';
import '../../providers/session_provider.dart';

class ConnectionTree extends ConsumerWidget {
  final Function(Connection, ConnectionGroup) onConnect;
  final Function(Connection, ConnectionGroup)? onEdit;
  final Function(Connection, ConnectionGroup)? onDelete;

  const ConnectionTree({
    super.key,
    required this.onConnect,
    this.onEdit,
    this.onDelete,
  });

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final groups = ref.watch(configProvider);
    final sessions = ref.watch(sessionProvider);

    if (groups.isEmpty) {
      return const Center(
        child: Padding(
          padding: EdgeInsets.all(16),
          child: Text('暂无连接\n点击 + 添加', textAlign: TextAlign.center),
        ),
      );
    }

    return ListView.builder(
      itemCount: groups.length,
      itemBuilder: (context, index) {
        final group = groups[index];
        return _GroupTile(
          group: group,
          sessions: sessions,
          onConnect: (conn) => onConnect(conn, group),
          onEdit: onEdit != null ? (conn) => onEdit!(conn, group) : null,
          onDelete: onDelete != null ? (conn) => onDelete!(conn, group) : null,
        );
      },
    );
  }
}

class _GroupTile extends StatefulWidget {
  final ConnectionGroup group;
  final Map<int, Session> sessions;
  final Function(Connection) onConnect;
  final Function(Connection)? onEdit;
  final Function(Connection)? onDelete;

  const _GroupTile({
    required this.group,
    required this.sessions,
    required this.onConnect,
    this.onEdit,
    this.onDelete,
  });

  @override
  State<_GroupTile> createState() => _GroupTileState();
}

class _GroupTileState extends State<_GroupTile> {
  late bool _expanded;

  @override
  void initState() {
    super.initState();
    _expanded = widget.group.expanded;
  }

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        InkWell(
          onTap: () => setState(() => _expanded = !_expanded),
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
            child: Row(
              children: [
                Icon(_expanded ? Icons.expand_more : Icons.chevron_right, size: 18),
                const SizedBox(width: 4),
                Icon(Icons.folder, size: 16, color: Theme.of(context).colorScheme.primary),
                const SizedBox(width: 6),
                Expanded(child: Text(widget.group.name, style: const TextStyle(fontWeight: FontWeight.w600, fontSize: 13))),
                Text('${widget.group.children.length}', style: TextStyle(fontSize: 11, color: Theme.of(context).dividerColor)),
              ],
            ),
          ),
        ),
        if (_expanded)
          ...widget.group.children.map((conn) {
            final isConnected = widget.sessions.values.any((s) => s.host == conn.host && s.status == SessionStatus.connected);
            return _ConnectionTile(
              connection: conn,
              isConnected: isConnected,
              onConnect: () => widget.onConnect(conn),
              onEdit: widget.onEdit != null ? () => widget.onEdit!(conn) : null,
              onDelete: widget.onDelete != null ? () => widget.onDelete!(conn) : null,
            );
          }),
      ],
    );
  }
}

class _ConnectionTile extends StatelessWidget {
  final Connection connection;
  final bool isConnected;
  final VoidCallback onConnect;
  final VoidCallback? onEdit;
  final VoidCallback? onDelete;

  const _ConnectionTile({
    required this.connection,
    required this.isConnected,
    required this.onConnect,
    this.onEdit,
    this.onDelete,
  });

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: onConnect,
      onSecondaryTap: () => _showContextMenu(context),
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
        child: Row(
          children: [
            Container(
              width: 8,
              height: 8,
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                color: isConnected ? Colors.green : Colors.grey,
              ),
            ),
            const SizedBox(width: 8),
            Icon(Icons.terminal, size: 14, color: Theme.of(context).colorScheme.secondary),
            const SizedBox(width: 6),
            Expanded(
              child: Text(
                connection.name,
                style: const TextStyle(fontSize: 13),
                overflow: TextOverflow.ellipsis,
              ),
            ),
            Text(
              '${connection.user}@${connection.host}',
              style: TextStyle(fontSize: 10, color: Theme.of(context).dividerColor),
            ),
          ],
        ),
      ),
    );
  }

  void _showContextMenu(BuildContext context) {
    showModalBottomSheet(
      context: context,
      builder: (ctx) => SafeArea(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            ListTile(leading: const Icon(Icons.play_arrow), title: const Text('连接'), onTap: () { Navigator.pop(ctx); onConnect(); }),
            if (onEdit != null) ListTile(leading: const Icon(Icons.edit), title: const Text('编辑'), onTap: () { Navigator.pop(ctx); onEdit!(); }),
            if (onDelete != null) ListTile(leading: const Icon(Icons.delete, color: Colors.red), title: const Text('删除', style: TextStyle(color: Colors.red)), onTap: () { Navigator.pop(ctx); onDelete!(); }),
          ],
        ),
      ),
    );
  }
}
