import 'package:flutter_test/flutter_test.dart';
import 'package:n_ssh/services/ssh_service.dart';

void main() {
  test('HostKeyException', () {
    final e = HostKeyException('test finger');
    expect(e.message, contains('test'));
    expect(e.toString(), contains('HostKeyException'));
  });
}
