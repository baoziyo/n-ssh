import 'package:n_ssh/utils/error_messages.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  for (var code = 0; code <= 6; code++) {
    test('errorMessage($code) is non-empty', () {
      expect(errorMessage(code).isNotEmpty, isTrue);
    });
  }
}
