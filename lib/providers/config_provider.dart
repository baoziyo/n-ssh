import 'dart:convert';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../ffi/isolate_bridge.dart';
import '../models/group.dart';
import '../models/connection.dart';
import 'package:uuid/uuid.dart';

class ConfigNotifier extends StateNotifier<List<ConnectionGroup>> {
  final IsolateBridge _bridge;
  final _uuid = const Uuid();

  ConfigNotifier(this._bridge) : super([]);

  Future<void> load() async {
    final json = await _bridge.configLoad();
    if (json != null && json.isNotEmpty) {
      try {
        final map = jsonDecode(json) as Map<String, dynamic>;
        final groups = (map['groups'] as List<dynamic>?)
                ?.map((g) => ConnectionGroup.fromJson(g as Map<String, dynamic>))
                .toList() ??
            [];
        state = groups;
      } catch (_) {
        state = [ConnectionGroup(id: _uuid.v4(), name: '默认分组')];
      }
    } else {
      state = [ConnectionGroup(id: _uuid.v4(), name: '默认分组')];
    }
  }

  Future<void> save() async {
    final config = {
      'version': 1,
      'groups': state.map((g) => g.toJson()).toList(),
    };
    await _bridge.configSave(jsonEncode(config));
  }

  void addGroup(String name) {
    state = [...state, ConnectionGroup(id: _uuid.v4(), name: name)];
    save();
  }

  void deleteGroup(String groupId) {
    state = state.where((g) => g.id != groupId).toList();
    save();
  }

  void addConnection(String groupId, Connection conn) {
    state = state.map((g) {
      if (g.id == groupId) {
        return ConnectionGroup(
          id: g.id,
          name: g.name,
          expanded: g.expanded,
          children: [...g.children, conn],
        );
      }
      return g;
    }).toList();
    save();
  }

  void updateConnection(String groupId, Connection conn) {
    state = state.map((g) {
      if (g.id == groupId) {
        return ConnectionGroup(
          id: g.id,
          name: g.name,
          expanded: g.expanded,
          children: g.children.map((c) => c.id == conn.id ? conn : c).toList(),
        );
      }
      return g;
    }).toList();
    save();
  }

  void deleteConnection(String groupId, String connId) {
    state = state.map((g) {
      if (g.id == groupId) {
        return ConnectionGroup(
          id: g.id,
          name: g.name,
          expanded: g.expanded,
          children: g.children.where((c) => c.id != connId).toList(),
        );
      }
      return g;
    }).toList();
    save();
  }
}

final configProvider = StateNotifierProvider<ConfigNotifier, List<ConnectionGroup>>((ref) {
  final bridge = ref.watch(isolateBridgeProvider);
  return ConfigNotifier(bridge);
});
