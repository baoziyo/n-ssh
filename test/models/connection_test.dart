import 'package:n_ssh/models/connection.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('connection defaults', () {
    final c = Connection(id: '1', name: 'test', host: 'h');
    expect(c.port, 22);
    expect(c.user, 'root');
    expect(c.authType, AuthType.password);
    expect(c.keepAlive, 30);
  });

  test('connection equality', () {
    final a = Connection(id: '1', name: 'n', host: 'h');
    final b = Connection(id: '1', name: 'n', host: 'h');
    expect(a, equals(b));
    expect(a.hashCode, equals(b.hashCode));
  });

  test('connection toJson fromJson roundtrip', () {
    final c = Connection(id: 'u1', name: 'Web01', host: '1.1.1.1', port: 22, user: 'root');
    final json = c.toJson();
    final parsed = Connection.fromJson(json);
    expect(parsed, equals(c));
  });
}
