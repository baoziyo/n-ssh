import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../ffi/ffi_service.dart';

/// 密钥环 Facade — 操作系统安全存储读写
class KeyringService {
  final FfiService _ffi;
  KeyringService(this._ffi);

  /// 获取保存的密码
  Future<String?> getPassword(String host, int port, String user) =>
      _ffi.keyringGet(host, port, user);

  /// 保存密码到密钥环
  Future<void> setPassword(
          String host, int port, String user, String password) =>
      _ffi.keyringSet(host, port, user, password);

  /// 从密钥环删除密码
  Future<void> deletePassword(String host, int port, String user) =>
      _ffi.keyringDelete(host, port, user);
}

/// Riverpod Provider（需要在 main() 中 override）
final keyringServiceProvider = Provider<KeyringService>((ref) {
  throw UnimplementedError('需要在 main() 中 override');
});
