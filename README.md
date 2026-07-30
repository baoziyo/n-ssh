# n-ssh

跨平台 SSH 连接管理工具，支持 SCP 文件传输、终端模拟、密码安全存储。

<p align="center">
  <strong>macOS</strong> · <strong>Windows</strong> · <strong>Linux</strong>
</p>

## 特性

- **SSH 连接管理** — 分组管理连接，双击即连
- **终端模拟** — 基于 xterm.dart，支持完整 PTY 交互
- **SCP 文件传输** — 上传/下载 + 进度显示
- **安全凭据存储** — macOS Keychain / Windows Credential Manager / Linux Secret Service
- **SSH Key 认证** — 自动检测 `~/.ssh/id_ed25519`、`~/.ssh/id_rsa`
- **TOFU 主机密钥** — 首次连接指纹确认
- **亮/暗主题** — Catppuccin 风格配色

## 架构

```
 Flutter UI (xterm.dart + Riverpod)
        │  dart:ffi
        ▼
 Rust Core (cdylib)
   ├── ssh2-rs    → SSH / PTY
   ├── ssh2-rs    → SCP
   ├── keyring    → macOS Keychain / Windows Credential Manager / Linux Secret Service
   └── serde_json → connections.json
```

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
git clone <repo-url>
cd n-ssh

# 安装 Flutter 依赖
fvm flutter pub get

# 构建
make build        # 编译 Rust + 生成 C header

# 运行 (macOS)
make run

# 测试
make test         # Rust 单元测试 + Flutter analyze
```

## 项目结构

```
n-ssh/
├── lib/                          # Flutter/Dart 源码
│   ├── main.dart                 # 入口 + ProviderScope
│   ├── ffi/
│   │   ├── native_library.dart   # DynamicLibrary 跨平台加载
│   │   ├── ffi_helper.dart       # FFI 类型安全封装
│   │   └── isolate_bridge.dart   # Isolate 异步桥接
│   ├── models/
│   │   ├── connection.dart       # Connection 数据模型
│   │   ├── group.dart            # ConnectionGroup 模型
│   │   ├── session.dart          # Session 活跃会话模型
│   │   └── scp_task.dart         # SCP 传输任务模型
│   ├── providers/                # Riverpod 状态管理
│   │   ├── config_provider.dart
│   │   ├── session_provider.dart
│   │   ├── terminal_provider.dart
│   │   ├── scp_provider.dart
│   │   └── theme_provider.dart
│   ├── ui/
│   │   ├── pages/home_page.dart
│   │   ├── theme/app_theme.dart
│   │   └── widgets/
│   │       ├── sidebar.dart
│   │       ├── connection_tree.dart
│   │       ├── terminal_panel.dart
│   │       ├── scp_panel.dart
│   │       ├── connection_form.dart
│   │       └── hostkey_confirm_dialog.dart
│   └── utils/
│       └── error_messages.dart
├── rust/                         # Rust 核心引擎
│   ├── Cargo.toml
│   ├── cbindgen.toml
│   └── src/
│       ├── lib.rs
│       ├── error.rs              # ErrorCode + NsshError
│       ├── logging.rs            # tracing 日志
│       ├── session.rs            # 会话管理器
│       ├── ssh/
│       │   ├── connect.rs        # TCP + 握手 + 认证
│       │   ├── auth.rs           # 密码/公钥认证
│       │   ├── hostkey.rs        # TOFU 主机密钥
│       │   ├── exec.rs           # Exec 命令
│       │   ├── shell.rs          # PTY + Shell 通道
│       │   └── keepalive.rs      # KeepAlive 心跳
│       ├── scp/
│       │   ├── upload.rs         # SCP 上传
│       │   └── download.rs       # SCP 下载
│       ├── config/               # connections.json 读写
│       ├── keyring/              # 系统钥匙串封装
│       └── ffi/                  # 16 个 extern "C" 函数
├── macos/                        # macOS 平台配置
├── windows/                      # Windows 平台配置
├── linux/                        # Linux 平台配置
├── Makefile                      # 构建脚本
└── docs/superpowers/specs/       # 设计文档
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

Rust Core 通过 C ABI 暴露 16 个函数：

| 分类 | 函数 |
|------|------|
| 连接 | `nssh_connect`, `nssh_disconnect` |
| Exec | `nssh_exec` |
| Shell | `nssh_shell_open`, `nssh_shell_write`, `nssh_shell_resize` |
| SCP | `nssh_scp_upload`, `nssh_scp_download` |
| 配置 | `nssh_config_load`, `nssh_config_save` |
| Keyring | `nssh_keyring_set`, `nssh_keyring_get`, `nssh_keyring_delete` |
| 其他 | `nssh_last_error`, `nssh_free_string`, `nssh_init_logging` |

## 路线图

| 版本 | 内容 |
|------|------|
| **v1.0** | SSH 连接、终端、SCP、Keyring（当前） |
| **v2.0** | SFTP 文件浏览、多标签、SSH Config 导入 |
| **v3.0** | Port Forward、ProxyJump、Docker/K8s Exec |
| **v4.0** | AI 命令解释/补全、MCP Server、会话录制 |

详见 [完整设计文档](docs/superpowers/specs/2026-07-30-n-ssh-design.md)

## 技术栈

- **UI**: Flutter + xterm.dart + Riverpod + window_manager
- **引擎**: Rust (cdylib) + ssh2-rs + keyring
- **FFI**: dart:ffi + cbindgen
- **平台**: macOS (Keychain) · Windows (Credential Manager) · Linux (Secret Service)
