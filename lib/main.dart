import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:window_manager/window_manager.dart';
import 'ffi/ffi_service.dart';
import 'ffi/ffi_helper.dart';
import 'providers/terminal_provider.dart';
import 'services/config_service.dart';
import 'services/keyring_service.dart';
import 'services/ssh_service.dart';
import 'services/scp_service.dart';
import 'ui/pages/home_page.dart';
import 'ui/theme/app_theme.dart';
import 'providers/theme_provider.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();

  // 窗口管理
  await windowManager.ensureInitialized();
  await windowManager.setMinimumSize(const Size(900, 600));
  await windowManager.setSize(const Size(1200, 800));

  // 初始化 FFI
  final ffi = NsshFFI();
  ffi.initLogging();
  final service = FfiService(ffi, terminalProvider);

  runApp(
    ProviderScope(
      overrides: [
        ffiServiceProvider.overrideWithValue(service),
        configServiceProvider.overrideWithValue(ConfigService(service)),
        keyringServiceProvider.overrideWithValue(KeyringService(service)),
        sshServiceProvider.overrideWithValue(SshService(service, terminalProvider)),
        scpServiceProvider.overrideWithValue(ScpService(service)),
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
