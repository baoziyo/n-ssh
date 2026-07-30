# n-ssh

跨平台 SSH 连接管理工具，支持 SCP 文件传输、终端模拟、密码安全存储。

<p align="center">
  <strong>macOS</strong> · <strong>Windows</strong> · <strong>Linux</strong>
</p>

## 特性

- **SSH 连接管理** — 分组管理连接，双击即连
- **终端模拟** — 基于 xterm.dart，支持完整 PTY 交互，Shell 打开/关闭生命周期
- **SCP 文件传输** — 上传/下载 + 实时进度回调
- **安全凭据存储** — macOS Keychain / Windows Credential Manager / Linux Secret Service
- **SSH Key 认证** — 自动检测 `~/.ssh/id_ed25519`、`~/.ssh/id_rsa`
- **TOFU 主机密钥** — 首次连接指纹确认，SHA256 base64 编码
- **Hostkey 确认弹窗** — 接受并保存 / 仅此一次 / 拒绝
- **亮/暗主题** — Catppuccin 风格配色
- **中文错误提示** — ErrorCode → 用户可读中文消息

## 架构

```
 Flutter UI (xterm.dart + Riverpod)
        │
   Services (Facade)
   ├── SshService     → 连接/Shell/Exec
   ├── ScpService     → 文件传输 + 进度流
   ├── ConfigService  → 配置 CRUD
   └── KeyringService → 密码存取
        │
   FfiService (dart:ffi 封装)
        │
 Rust Core (cdylib) — 16 个 extern "C" 函数
   ├── ssh2-rs    → SSH / PTY
   ├── ssh2-rs    → SCP
   ├── keyring    → macOS Keychain / Windows Credential Manager / Linux Secret Service
   └── serde_json → connections.json
```

## 设计模式

| 层 | 模式 | 说明 |
|----|------|------|
| Rust | **Builder** | `ConnectParams::builder()` 构建连接参数 |
| Rust | **Strategy** | `AuthStrategy` trait，可扩展 agent/keyboard-interactive |
| Rust | **State** (简化) | `SessionHandle` + `ShellHandle` 生命周期管理 |
| Rust | **RAII Guard** | `Drop` 自动 join 线程、停止 keepalive |
| Rust | **Observer/select!** | `crossbeam-channel::select!` 替代 busy-wait |
| Rust | **Repository** | `CredentialRepository` trait，mock 替换 keyring |
| Dart | **Facade** | `SshService` 等 4 个 Service 封装 FFI 调用 |
| Dart | **Observer** | `StreamController` 广播终端输出 + SCP 进度 |
| Dart | **State** | Dart 3 `sealed class SessionStatus` |
| Dart | **DI** | Riverpod 注入 Service → Provider → Widget |

## 开发环境

| 依赖 | 版本 | 用途 |
|------|------|------|
| Flutter | ≥3.22 | UI 框架 |
| Rust | ≥1.80 | 核心引擎 |
| fvm | 可选 | Flutter 版本管理 |

### 安装依赖

```bash
# Rust（如果未安装）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Flutter（推荐用 fvm）
brew install fvm
fvm install stable
fvm use stable

# cbindgen（生成 C header，仅开发时需要）
cargo install cbindgen
```

## 快速开始

```bash
# 克隆
git clone git@github.com:baoziyo/n-ssh.git
cd n-ssh

# 安装 Flutter 依赖
fvm flutter pub get

# 构建
make build        # 编译 Rust + 生成 C header

# 运行 (macOS)
make run

# 测试
make test         # Rust test (23) + Flutter analyze + Flutter test (14)
```

## 项目结构

```
n-ssh/
├── lib/                            # Flutter/Dart 源码
│   ├── main.dart                   # 入口 + DI 注册 (ProviderScope)
│   ├── ffi/
│   │   ├── native_library.dart     # DynamicLibrary 跨平台加载
│   │   ├── ffi_helper.dart         # 18 组 typedef + NsshFFI 封装
│   │   └── ffi_service.dart        # FfiService — 替代损坏的 isolate_bridge
│   ├── models/                     # ==/hashCode, const 构造器
│   │   ├── connection.dart
│   │   ├── group.dart
│   │   ├── session.dart            # sealed class SessionStatus
│   │   └── scp_task.dart
│   ├── services/                   # Facade 层 — 替代 Provider 直调 FFI
│   │   ├── ssh_service.dart        # 连接 + Shell + HostKeyException
│   │   ├── scp_service.dart        # 上传/下载 + ScpProgress 流
│   │   ├── config_service.dart     # JSON 配置读写
│   │   └── keyring_service.dart    # 系统钥匙串存取
│   ├── providers/                  # Riverpod 状态管理
│   │   ├── config_provider.dart    # await save() 防 fire-and-forget
│   │   ├── session_provider.dart   # 多会话 + 修复 disconnect glitch
│   │   ├── terminal_provider.dart  # Map<int, StreamController> 多会话路由
│   │   ├── scp_provider.dart
│   │   └── theme_provider.dart
│   ├── ui/
│   │   ├── pages/home_page.dart
│   │   ├── theme/app_theme.dart
│   │   └── widgets/
│   │       ├── sidebar.dart
│   │       ├── connection_tree.dart
│   │       ├── terminal_panel.dart # initState 显式 shellOpen()
│   │       ├── scp_panel.dart
│   │       ├── connection_form.dart # 保存时存密码到 Keyring
│   │       └── hostkey_confirm_dialog.dart
│   └── utils/
│       └── error_messages.dart     # ErrorCode → 中文提示
│
├── rust/                           # Rust 核心引擎
│   ├── Cargo.toml                  # base64, crossbeam-channel (删 lazy_static)
│   ├── cbindgen.toml
│   ├── src/
│   │   ├── lib.rs                  # 零 #[cfg(test)], 零死代码
│   │   ├── error.rs                # +std::error::Error, 英文消息
│   │   ├── logging.rs              # AtomicBool guard 防重复 init
│   │   ├── session.rs              # Drop + close_shell + Lazy
│   │   ├── ssh/
│   │   │   ├── connect.rs          # Builder Pattern + &dyn AuthStrategy
│   │   │   ├── auth.rs             # AuthStrategy trait + PasswordAuth/PublicKeyAuth
│   │   │   ├── hostkey.rs          # SHA256 base64 指纹（修复 hex bug）
│   │   │   ├── exec.rs             # +timeout: Duration
│   │   │   ├── shell.rs            # crossbeam select! 替代 busy-wait
│   │   │   └── keepalive.rs
│   │   ├── scp/
│   │   ├── config/                 # config_path() 支持参数覆盖
│   │   ├── keyring/                # CredentialRepository trait
│   │   └── ffi/                    # 拆为 9 文件 (mod.rs 仅 19 行)
│   │       ├── mod.rs
│   │       ├── macros.rs           # ffi_try!() / ffi_null_check!()
│   │       ├── connect.rs
│   │       ├── exec.rs
│   │       ├── shell.rs            # +nssh_shell_close
│   │       ├── scp.rs
│   │       ├── config.rs
│   │       ├── keyring.rs
│   │       ├── error.rs
│   │       ├── lifecycle.rs
│   │       ├── types.rs
│   │       └── callbacks.rs
│   └── tests/                      # 所有测试独立于此 (src/ 零 #[cfg(test)])
│       ├── error_test.rs
│       ├── logging_test.rs
│       ├── config_test.rs
│       ├── keyring_test.rs
│       ├── auth_test.rs
│       ├── hostkey_test.rs
│       ├── connect_test.rs
│       ├── session_test.rs
│       └── ffi_test.rs
│
├── test/                           # Dart 测试
│   ├── models/
│   ├── services/
│   ├── providers/
│   └── utils/
├── macos/                          # macOS 平台配置
├── windows/                        # Windows 平台配置
├── linux/                          # Linux 平台配置
├── Makefile
└── README.md
```

## 配置文件

连接配置存储在 `~/.n-ssh/connections.json`：

```json
{
  "version": 1,
  "groups": [
    {
      "id": "uuid",
      "name": "生产环境",
      "children": [
        {
          "id": "uuid",
          "name": "Web01",
          "host": "192.168.1.100",
          "port": 22,
          "user": "root",
          "authType": "password",
          "savePassword": true,
          "identityFile": null,
          "keepAlive": 30,
          "favoritePaths": []
        }
      ]
    }
  ]
}
```

> 密码不存储在配置文件中。`savePassword: true` 时密码通过系统钥匙串安全存储。

## FFI 接口

Rust Core 通过 C ABI 暴露 **16+1** 个函数：

| 分类 | 函数 |
|------|------|
| 连接 | `nssh_connect`, `nssh_disconnect` |
| Exec | `nssh_exec` |
| Shell | `nssh_shell_open`, `nssh_shell_write`, `nssh_shell_resize`, `nssh_shell_close` |
| SCP | `nssh_scp_upload`, `nssh_scp_download` |
| 配置 | `nssh_config_load`, `nssh_config_save` |
| Keyring | `nssh_keyring_set`, `nssh_keyring_get`, `nssh_keyring_delete` |
| 其他 | `nssh_last_error`, `nssh_free_string`, `nssh_init_logging` |

## 调用链

```
UI Widget (onOutput / onTap)
  → Provider (StateNotifier)
    → Service (SshService / ScpService / ...)
      → FfiService (FfiService.shellOpen / FfiService.connect / ...)
        → NsshFFI (NsshFFI.connect / NsshFFI.shellWrite / ...)
          → Rust extern "C" fn (nssh_connect / nssh_shell_write / ...)
            → Rust Core (SessionHandle / ShellHandle / ...)
```

## 路线图

| 版本 | 内容 |
|------|------|
| **v1.0** | SSH 连接、终端、SCP、Keyring（当前） |
| **v2.0** | SFTP 文件浏览、多标签、SSH Config 导入 |
| **v3.0** | Port Forward、ProxyJump、Docker/K8s Exec |
| **v4.0** | AI 命令解释/补全、MCP Server、会话录制 |

## 技术栈

- **UI**: Flutter + xterm.dart + Riverpod + window_manager
- **引擎**: Rust (cdylib) + ssh2-rs + keyring + crossbeam-channel + base64
- **FFI**: dart:ffi + NativeCallable + cbindgen
- **测试**: Rust 集成测试 (23) + Flutter test (14) + flutter analyze (0 issues)
- **平台**: macOS (Keychain) · Windows (Credential Manager) · Linux (Secret Service)
