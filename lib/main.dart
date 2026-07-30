import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:window_manager/window_manager.dart';
import 'ffi/isolate_bridge.dart';
import 'ui/pages/home_page.dart';
import 'ui/theme/app_theme.dart';
import 'providers/theme_provider.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();

  // 窗口管理
  await windowManager.ensureInitialized();
  await windowManager.setMinimumSize(const Size(900, 600));
  await windowManager.setSize(const Size(1200, 800));

  // 初始化 FFI 桥接
  final bridge = IsolateBridge();
  await bridge.initialize();

  runApp(
    ProviderScope(
      overrides: [
        isolateBridgeProvider.overrideWithValue(bridge),
      ],
      child: const NsshApp(),
    ),
  );
}

class NsshApp extends ConsumerWidget {
  const NsshApp({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final themeMode = ref.watch(themeModeProvider);

    return MaterialApp(
      title: 'n-ssh',
      theme: AppTheme.light,
      darkTheme: AppTheme.dark,
      themeMode: themeMode,
      home: const HomePage(),
      debugShowCheckedModeBanner: false,
    );
  }
}
