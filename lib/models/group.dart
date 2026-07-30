import 'connection.dart';

class ConnectionGroup {
  final String id;
  final String name;
  bool expanded;
  List<Connection> children;

  ConnectionGroup({
    required this.id,
    required this.name,
    this.expanded = true,
    this.children = const [],
  });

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
