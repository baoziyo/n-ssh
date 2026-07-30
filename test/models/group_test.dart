import 'package:n_ssh/models/group.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('group equality', () {
    final a = ConnectionGroup(id: 'g1', name: 'prod');
    final b = ConnectionGroup(id: 'g1', name: 'prod');
    expect(a, equals(b));
  });
}
