import 'dart:convert';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:uuid/uuid.dart';
import '../ffi/ffi_service.dart';
import '../models/group.dart';

/// 配置持久化 Facade — 从 Rust 侧 JSON 读写连接分组
class ConfigService {
  final FfiService _ffi;
  ConfigService(this._ffi);

  /// 加载配置，失败或空配置时返回默认分组
  Future<List<ConnectionGroup>> load() async {
    final json = await _ffi.configLoad();
    if (json == null || json.isEmpty) {
      return [ConnectionGroup(id: const Uuid().v4(), name: '默认分组')];
    }
    try {
      final map = jsonDecode(json);
      return (map['groups'] as List)
          .map((g) => ConnectionGroup.fromJson(g as Map<String, dynamic>))
          .toList();
    } catch (_) {
      return [ConnectionGroup(id: const Uuid().v4(), name: '默认分组')];
    }
  }

  /// 保存配置到 Rust 侧
  Future<void> save(List<ConnectionGroup> groups) async {
    final config = {
      'version': 1,
      'groups': groups.map((g) => g.toJson()).toList(),
    };
    await _ffi.configSave(jsonEncode(config));
  }
}

/// Riverpod Provider（需要在 main() 中 override）
final configServiceProvider = Provider<ConfigService>((ref) {
  throw UnimplementedError('需要在 main() 中 override');
});
