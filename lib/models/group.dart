import 'package:collection/collection.dart';

import 'connection.dart';

class ConnectionGroup {
  final String id;
  final String name;
  final bool expanded;
  final List<Connection> children;

  const ConnectionGroup({
    required this.id,
    this.name = '',
    this.expanded = true,
    this.children = const [],
  });

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ConnectionGroup &&
          id == other.id &&
          name == other.name &&
          expanded == other.expanded &&
          const ListEquality<Connection>().equals(children, other.children);

  @override
  int get hashCode => Object.hash(id, name, expanded, Object.hashAll(children));

  Map<String, dynamic> toJson() => {
        'id': id,
        'name': name,
        'expanded': expanded,
        'children': children.map((c) => c.toJson()).toList(),
      };

  factory ConnectionGroup.fromJson(Map<String, dynamic> json) => ConnectionGroup(
        id: json['id'] as String,
        name: json['name'] as String,
        expanded: json['expanded'] as bool? ?? true,
        children: (json['children'] as List<dynamic>?)
                ?.map((e) => Connection.fromJson(e as Map<String, dynamic>))
                .toList() ??
            [],
      );
}
