import 'dart:ffi';
import 'dart:io';

/// 按平台加载 Rust 动态库
DynamicLibrary loadNativeLibrary() {
  if (Platform.isMacOS) {
    return DynamicLibrary.open('rust/target/release/libnssh_core.dylib');
  } else if (Platform.isLinux) {
    return DynamicLibrary.open('libnssh_core.so');
  } else if (Platform.isWindows) {
    return DynamicLibrary.open('nssh_core.dll');
  }
  throw UnsupportedError('不支持的平台: ${Platform.operatingSystem}');
}
