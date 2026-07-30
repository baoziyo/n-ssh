import 'package:collection/collection.dart';

/// 认证类型
enum AuthType { password, publicKey }

/// SSH 连接模型
class Connection {
  final String id;
  final String name;
  final String host;
  final int port;
  final String user;
  final AuthType authType;
  final bool savePassword;
  final String? identityFile;
  final int keepAlive;
  final List<String> favoritePaths;

  const Connection({
    required this.id,
    required this.name,
    required this.host,
    this.port = 22,
    this.user = 'root',
    this.authType = AuthType.password,
    this.savePassword = false,
    this.identityFile,
    this.keepAlive = 30,
    this.favoritePaths = const [],
  });

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is Connection &&
          id == other.id &&
          name == other.name &&
          host == other.host &&
          port == other.port &&
          user == other.user &&
          authType == other.authType &&
          savePassword == other.savePassword &&
          identityFile == other.identityFile &&
          keepAlive == other.keepAlive &&
          const ListEquality<String>().equals(favoritePaths, other.favoritePaths);

  @override
  int get hashCode => Object.hash(id, name, host, port, user, authType,
      savePassword, identityFile, keepAlive, Object.hashAll(favoritePaths));

  Connection copyWith({
    String? id,
    String? name,
    String? host,
    int? port,
    String? user,
    AuthType? authType,
    bool? savePassword,
    String? identityFile,
    int? keepAlive,
    List<String>? favoritePaths,
  }) {
    return Connection(
      id: id ?? this.id,
      name: name ?? this.name,
      host: host ?? this.host,
      port: port ?? this.port,
      user: user ?? this.user,
      authType: authType ?? this.authType,
      savePassword: savePassword ?? this.savePassword,
      identityFile: identityFile ?? this.identityFile,
      keepAlive: keepAlive ?? this.keepAlive,
      favoritePaths: favoritePaths ?? this.favoritePaths,
    );
  }

  Map<String, dynamic> toJson() => {
        'id': id,
        'name': name,
        'host': host,
        'port': port,
        'user': user,
        'authType': authType.name,
        'savePassword': savePassword,
        'identityFile': identityFile,
        'keepAlive': keepAlive,
        'favoritePaths': favoritePaths,
      };

  factory Connection.fromJson(Map<String, dynamic> json) => Connection(
        id: json['id'] as String,
        name: json['name'] as String,
        host: json['host'] as String,
        port: json['port'] as int? ?? 22,
        user: json['user'] as String? ?? 'root',
        authType: _parseAuthType(json['authType']),
        savePassword: json['savePassword'] as bool? ?? false,
        identityFile: json['identityFile'] as String?,
        keepAlive: json['keepAlive'] as int? ?? 30,
        favoritePaths: (json['favoritePaths'] as List<dynamic>?)
                ?.map((e) => e.toString())
                .toList() ??
            [],
      );

  static AuthType _parseAuthType(dynamic value) {
    if (value == null) return AuthType.password;
    final s = value.toString();
    return s == 'publicKey' ? AuthType.publicKey : AuthType.password;
  }
}
