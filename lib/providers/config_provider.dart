import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:uuid/uuid.dart';
import '../models/group.dart';
import '../models/connection.dart';
import '../services/config_service.dart';

class ConfigNotifier extends StateNotifier<List<ConnectionGroup>> {
  final ConfigService _config;
  final _uuid = const Uuid();

  ConfigNotifier(this._config) : super([]);

  Future<void> load() async {
    state = await _config.load();
  }

  Future<void> save() async {
    await _config.save(state);
  }

  void addGroup(String name) {
    state = [...state, ConnectionGroup(id: _uuid.v4(), name: name)];
    save();
  }

  void deleteGroup(String groupId) {
    state = [...state.where((g) => g.id != groupId)];
    save();
  }

  void addConnection(String groupId, Connection conn) {
    state = [...state.map((g) {
      if (g.id == groupId) {
        return ConnectionGroup(id: g.id, name: g.name,
            expanded: g.expanded, children: [...g.children, conn]);
      }
      return g;
    })];
    save();
  }

  void updateConnection(String groupId, Connection conn) {
    state = [...state.map((g) {
      if (g.id == groupId) {
        return ConnectionGroup(id: g.id, name: g.name, expanded: g.expanded,
            children: [...g.children.map((c) => c.id == conn.id ? conn : c)]);
      }
      return g;
    })];
    save();
  }

  void deleteConnection(String groupId, String connId) {
    state = [...state.map((g) {
      if (g.id == groupId) {
        return ConnectionGroup(id: g.id, name: g.name, expanded: g.expanded,
            children: [...g.children.where((c) => c.id != connId)]);
      }
      return g;
    })];
    save();
  }
}

final configProvider = StateNotifierProvider<ConfigNotifier, List<ConnectionGroup>>((ref) {
  return ConfigNotifier(ref.watch(configServiceProvider));
});
