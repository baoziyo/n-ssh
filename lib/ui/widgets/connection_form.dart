import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:uuid/uuid.dart';
import '../../models/connection.dart';
import '../../services/keyring_service.dart';

class ConnectionForm extends ConsumerStatefulWidget {
  final Connection? connection;

  const ConnectionForm({super.key, this.connection});

  @override
  ConsumerState<ConnectionForm> createState() => _ConnectionFormState();
}

class _ConnectionFormState extends ConsumerState<ConnectionForm> {
  final _formKey = GlobalKey<FormState>();
  late final TextEditingController _nameCtrl;
  late final TextEditingController _hostCtrl;
  late final TextEditingController _portCtrl;
  late final TextEditingController _userCtrl;
  late final TextEditingController _passwordCtrl;
  late final TextEditingController _identityFileCtrl;
  late final TextEditingController _keepAliveCtrl;
  late AuthType _authType;
  late bool _savePassword;

  @override
  void initState() {
    super.initState();
    final c = widget.connection;
    _nameCtrl = TextEditingController(text: c?.name ?? '');
    _hostCtrl = TextEditingController(text: c?.host ?? '');
    _portCtrl = TextEditingController(text: (c?.port ?? 22).toString());
    _userCtrl = TextEditingController(text: c?.user ?? 'root');
    _passwordCtrl = TextEditingController();
    _identityFileCtrl = TextEditingController(text: c?.identityFile ?? '');
    _keepAliveCtrl = TextEditingController(text: (c?.keepAlive ?? 30).toString());
    _authType = c?.authType ?? AuthType.password;
    _savePassword = c?.savePassword ?? false;
  }

  @override
  void dispose() {
    _nameCtrl.dispose();
    _hostCtrl.dispose();
    _portCtrl.dispose();
    _userCtrl.dispose();
    _passwordCtrl.dispose();
    _identityFileCtrl.dispose();
    _keepAliveCtrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Form(
      key: _formKey,
      child: SingleChildScrollView(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            TextFormField(
              controller: _nameCtrl,
              decoration: const InputDecoration(labelText: '名称', hintText: 'My Server'),
              validator: (v) => (v == null || v.isEmpty) ? '请输入连接名称' : null,
            ),
            const SizedBox(height: 12),
            Row(
              children: [
                Expanded(
                  flex: 3,
                  child: TextFormField(
                    controller: _hostCtrl,
                    decoration: const InputDecoration(labelText: '主机'),
                    validator: (v) => (v == null || v.isEmpty) ? '请输入主机地址' : null,
                  ),
                ),
                const SizedBox(width: 12),
                Expanded(
                  flex: 1,
                  child: TextFormField(
                    controller: _portCtrl,
                    decoration: const InputDecoration(labelText: '端口'),
                    keyboardType: TextInputType.number,
                    validator: (v) {
                      final p = int.tryParse(v ?? '');
                      if (p == null || p < 1 || p > 65535) return '无效端口';
                      return null;
                    },
                  ),
                ),
              ],
            ),
            const SizedBox(height: 12),
            TextFormField(
              controller: _userCtrl,
              decoration: const InputDecoration(labelText: '用户名'),
            ),
            const SizedBox(height: 12),
            DropdownButtonFormField<AuthType>(
              initialValue: _authType,
              decoration: const InputDecoration(labelText: '认证方式'),
              items: const [
                DropdownMenuItem(value: AuthType.password, child: Text('密码')),
                DropdownMenuItem(value: AuthType.publicKey, child: Text('SSH 密钥')),
              ],
              onChanged: (v) => setState(() => _authType = v ?? AuthType.password),
            ),
            const SizedBox(height: 12),
            if (_authType == AuthType.password) ...[
              TextFormField(
                controller: _passwordCtrl,
                decoration: const InputDecoration(labelText: '密码'),
                obscureText: true,
              ),
              CheckboxListTile(
                title: const Text('保存密码到钥匙串'),
                value: _savePassword,
                onChanged: (v) => setState(() => _savePassword = v ?? false),
                controlAffinity: ListTileControlAffinity.leading,
                contentPadding: EdgeInsets.zero,
              ),
            ],
            if (_authType == AuthType.publicKey)
              TextFormField(
                controller: _identityFileCtrl,
                decoration: const InputDecoration(labelText: '密钥文件路径', hintText: '~/.ssh/id_ed25519'),
              ),
            const SizedBox(height: 12),
            TextFormField(
              controller: _keepAliveCtrl,
              decoration: const InputDecoration(labelText: 'KeepAlive (秒)'),
              keyboardType: TextInputType.number,
            ),
            const SizedBox(height: 24),
            SizedBox(
              width: double.infinity,
              child: ElevatedButton(
                onPressed: _onSave,
                child: const Text('保存'),
              ),
            ),
          ],
        ),
      ),
    );
  }

  void _onSave() {
    if (!_formKey.currentState!.validate()) return;

    // 如果填了密码，保存到 keyring
    if (_passwordCtrl.text.isNotEmpty) {
      ref.read(keyringServiceProvider).setPassword(
        _hostCtrl.text, int.parse(_portCtrl.text), _userCtrl.text, _passwordCtrl.text,
      );
    }

    final conn = Connection(
      id: widget.connection?.id ?? const Uuid().v4(),
      name: _nameCtrl.text,
      host: _hostCtrl.text,
      port: int.parse(_portCtrl.text),
      user: _userCtrl.text,
      authType: _authType,
      savePassword: _savePassword || _passwordCtrl.text.isNotEmpty,
      identityFile: _authType == AuthType.publicKey ? _identityFileCtrl.text : null,
      keepAlive: int.tryParse(_keepAliveCtrl.text) ?? 30,
    );
    Navigator.of(context).pop(conn);
  }
}
