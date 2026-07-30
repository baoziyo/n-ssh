import 'dart:async';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../models/group.dart';
import '../../models/connection.dart';
import '../../models/session.dart';
import '../../providers/config_provider.dart';
import '../../providers/session_provider.dart';
import '../../ffi/isolate_bridge.dart';
import '../widgets/sidebar.dart';
import '../widgets/terminal_panel.dart';
import '../widgets/scp_panel.dart';
import '../widgets/connection_form.dart';

class HomePage extends ConsumerStatefulWidget {
  const HomePage({super.key});

  @override
  ConsumerState<HomePage> createState() => _HomePageState();
}

class _HomePageState extends ConsumerState<HomePage> {
  int? _activeSessionId;
  StreamSubscription<Map<int, Session>>? _sessionSub;

  @override
  void initState() {
    super.initState();
    Future.microtask(() {
      ref.read(configProvider.notifier).load();
    });
  }

  @override
  void dispose() {
    _sessionSub?.cancel();
    super.dispose();
  }

  Future<void> _connect(Connection conn, ConnectionGroup group) async {
    final bridge = ref.read(isolateBridgeProvider);

    // 获取密码
    String credential;
    if (conn.authType == AuthType.password) {
      if (conn.savePassword) {
        final saved = await bridge.keyringGet(conn.host, conn.port, conn.user);
        if (saved == null) {
          _showError('未找到保存的密码，请编辑连接输入密码');
          return;
        }
        credential = saved;
      } else {
        _showError('该连接未保存密码，请编辑连接输入密码后再连接');
        return;
      }
    } else {
      credential = conn.identityFile ?? '~/.ssh/id_rsa';
    }

    // 连接前确认
    final ctx = context;
    final confirm = await showDialog<bool>(
      // ignore: use_build_context_synchronously
      context: ctx,
      builder: (ctx) => AlertDialog(
        title: Text('连接 ${conn.name}'),
        content: Text('${conn.user}@${conn.host}:${conn.port}'),
        actions: [
          TextButton(onPressed: () => Navigator.pop(ctx, false), child: const Text('取消')),
          ElevatedButton(onPressed: () => Navigator.pop(ctx, true), child: const Text('连接')),
        ],
      ),
    );
    if (!mounted) return;
    if (confirm != true) return;

    try {
      ref.read(sessionProvider.notifier).updateStatus(0, SessionStatus.connecting);
      final session = await ref.read(sessionProvider.notifier).connect(
            host: conn.host,
            port: conn.port,
            user: conn.user,
            authType: conn.authType == AuthType.password ? 0 : 1,
            credential: credential,
          );
      setState(() => _activeSessionId = session.id);
    } catch (e) {
      _showError(e.toString());
    }
  }

  void _editConnection(Connection conn, ConnectionGroup group) async {
    final result = await Navigator.push<Connection>(
      context,
      MaterialPageRoute(builder: (_) => Scaffold(
        appBar: AppBar(title: Text('编辑 ${conn.name}')),
        body: ConnectionForm(connection: conn),
      )),
    );
    if (result != null) {
      ref.read(configProvider.notifier).updateConnection(group.id, result);
    }
  }

  void _deleteConnection(Connection conn, ConnectionGroup group) {
    final confirm = showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('确认删除'),
        content: Text('确定要删除 "${conn.name}" 吗？'),
        actions: [
          TextButton(onPressed: () => Navigator.pop(ctx, false), child: const Text('取消')),
          ElevatedButton(onPressed: () => Navigator.pop(ctx, true), child: const Text('删除')),
        ],
      ),
    );
    confirm.then((ok) {
      if (ok == true) ref.read(configProvider.notifier).deleteConnection(group.id, conn.id);
    });
  }

  void _addConnection() async {
    final result = await Navigator.push<Connection>(
      context,
      MaterialPageRoute(builder: (_) => const Scaffold(
        body: ConnectionForm(),
      )),
    );
    if (result != null) {
      final groups = ref.read(configProvider);
      if (groups.isNotEmpty) {
        ref.read(configProvider.notifier).addConnection(groups.first.id, result);
      }
    }
  }

  void _showError(String msg) {
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(msg), backgroundColor: Colors.red));
  }

  @override
  Widget build(BuildContext context) {
    final bridge = ref.watch(isolateBridgeProvider);

    return Scaffold(
      body: Row(
        children: [
          // 侧边栏
          Sidebar(
            onConnect: _connect,
            onEdit: _editConnection,
            onDelete: _deleteConnection,
            onAddConnection: _addConnection,
          ),
          const VerticalDivider(width: 1),
          // 主区域
          Expanded(
            child: _activeSessionId != null
                ? Column(
                    children: [
                      Expanded(
                        child: TerminalPanel(
                          sessionId: _activeSessionId!,
                          bridge: bridge,
                        ),
                      ),
                      Divider(height: 1),
                      ScpPanel(sessionId: _activeSessionId),
                    ],
                  )
                : const Center(child: Text('点击左侧连接开始', style: TextStyle(fontSize: 16, color: Colors.grey))),
          ),
        ],
      ),
    );
  }
}
