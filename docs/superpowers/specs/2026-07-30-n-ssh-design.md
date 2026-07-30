# n-ssh 跨平台 SSH 工具 — 产品设计规格

**日期**: 2026-07-30  
**状态**: 已确认  
**作者**: ogg  

---

## 1. 项目概述

n-ssh 是一款跨平台（macOS / Windows / Linux）的 SSH 连接管理工具，支持 SCP 文件传输、终端模拟、凭据安全存储，并计划在后续阶段引入 AI 辅助和生态集成能力。

### 1.1 核心目标

- 统一跨平台 SSH 使用体验
- 安全凭据存储（macOS Keychain / Windows Credential Manager / Linux Secret Service）
- 高性能终端渲染（xterm.dart）
- 可视化文件传输（SCP / SFTP）
- 可扩展架构（Rust Core + Flutter UI，FFI 解耦）

### 1.2 技术栈

| 层 | 技术 | 说明 |
|----|------|------|
| UI 框架 | Flutter | 真正跨平台，UI 一致，后续可扩展 iOS/Android |
| 终端渲染 | xterm.dart | 成熟终端 UI 组件 |
| 核心引擎 | Rust (cdylib) | SSH/SCP/SFTP/Keyring，通过 FFI 暴露 |
| SSH 库 | ssh2-rs (libssh2) | 成熟 SSH/SCP/SFTP 实现 |
| 凭据存储 | keyring crate | 统一 macOS/Windows/Linux 钥匙链 |
| 配置存储 | serde_json | JSON 文件，`~/.n-ssh/connections.json` |
| FFI 生成 | ffigen | 自动生成 Dart FFI 绑定 |

### 1.3 架构总览

```
┌─────────────────────────────────────────────────┐
│                  Flutter UI                      │
│  ┌──────────┐ ┌──────────┐ ┌──────────────────┐ │
│  │ 连接管理  │ │ xterm.dart│ │  设置/文件浏览    │ │
│  │ (侧边栏)  │ │ (终端)    │ │  (SCP/SFTP)      │ │
│  └──────────┘ └──────────┘ └──────────────────┘ │
│                    │ FFI (dart:ffi)              │
├────────────────────┼────────────────────────────┤
│              Rust Core (cdylib)                  │
│  ┌──────────┐ ┌──────────┐ ┌──────────────────┐ │
│  │SSH Engine│ │SCP/SFTP  │ │  Keyring          │ │
│  │(ssh2-rs) │ │(ssh2-rs) │ │  (keyring crate)  │ │
│  └──────────┘ └──────────┘ └──────────────────┘ │
│  ┌──────────┐ ┌──────────┐ ┌──────────────────┐ │
│  │Config Mgr│ │PTY Stream│ │  Port Forward     │ │
│  │(JSON)    │ │          │ │  (后续阶段)        │ │
│  └──────────┘ └──────────┘ └──────────────────┘ │
└─────────────────────────────────────────────────┘
```

### 1.4 核心设计原则

- **配置与凭据分离**：连接信息存 JSON 文件，密码存系统钥匙串
- **Rust Core 无 UI 依赖**：纯 FFI 接口，可被 Flutter、Tauri、CLI 等多个前端复用
- **线程安全**：每个 SSH 连接运行在独立线程，通过 channel 与 FFI 层通信
- **错误统一**：Rust 侧统一错误码，Dart 侧解析为用户可读信息

---

## 2. 第一阶段 — 核心连接与终端（v1.0）

**目标**：可用的 SSH 工具，能连、能传文件、能敲命令、密码安全存储。

### 2.1 Rust Core — 基础框架

- **Crate 类型**: `cdylib`（动态库）
- **FFI 接口清单**:
  - `nssh_connect(host, port, user, auth_type, credential, timeout) -> session_id`
  - `nssh_exec(session_id, command) -> exit_code + stdout + stderr`
  - `nssh_shell(session_id, rows, cols) -> channel`（返回数据通道句柄）
  - `nssh_shell_read(session_id) -> bytes`（读取终端输出）
  - `nssh_shell_write(session_id, bytes)`（发送终端输入，含控制序列）
  - `nssh_resize(session_id, rows, cols)`
  - `nssh_disconnect(session_id)`
- **错误码定义**: 0=成功，1=连接超时，2=认证失败，3=主机密钥不匹配，4=网络错误，5=权限不足，6=未知错误
  - `nssh_last_error() -> error_code + message` 获取最后一次错误详情
- **日志**: 使用 `tracing` + `tracing-subscriber`，输出到 `~/.n-ssh/logs/`
- **线程模型**: 每个 session 运行在独立 OS 线程中，通过 `tokio::sync::mpsc` channel 与 FFI 层通信

### 2.2 SSH Engine

- **认证支持**: 密码认证、SSH Key 认证（`~/.ssh/id_rsa`、`~/.ssh/id_ed25519`）
- **主机密钥**: 首次连接提示指纹，用户确认后存入 `~/.n-ssh/known_hosts`
- **PTY**: `channel.request_pty("xterm-256color", rows, cols, 0, 0, None)`
- **Shell 模式**: `channel.shell()` 后异步读取 stdout/stderr 流，通过 FFI 回调发送给 Dart 侧
- **Exec 模式**: `channel.exec(command)` 阻塞等待结束，收集输出后返回
- **KeepAlive**: 默认 30 秒发送 keepalive 包，防止连接断开

### 2.3 SCP 引擎

- **上传**: `nssh_scp_upload(session_id, local_path, remote_path, progress_callback)`
- **下载**: `nssh_scp_download(session_id, remote_path, local_path, progress_callback)`
- **进度回调**: Rust 侧通过 FFI 函数指针回调进度百分比（0-100），Dart 侧在主线程更新 UI
- **文件权限**: 保留原文件权限位
- **断点续传**: 暂不支持，v1.0 不做

### 2.4 凭据存储（Keyring）

- **Rust 侧**: 使用 `keyring` crate v3+
- **存储格式**: `service = "n-ssh"`, `username = "<host>|<port>|<user>"`
- **操作**: `set_password(host, port, user, password)` / `get_password(host, port, user) -> password` / `delete_password(host, port, user)`
- **平台映射**:
  - macOS → Keychain（原生）
  - Windows → Credential Manager（原生）
  - Linux → Secret Service（需要 dbus 运行）
- **导入导出**: 提供密码导出功能（需用户授权，导出为加密文件）

### 2.5 配置管理

- **配置文件**: `~/.n-ssh/connections.json`
- **结构**:
```json
{
  "version": 1,
  "groups": [
    {
      "id": "uuid",
      "name": "生产环境",
      "expanded": true,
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
- **CRUD 接口**: Rust 侧提供 `load_config()` / `save_config()` / `add_connection()` / `update_connection()` / `delete_connection()` / `add_group()` / `delete_group()`
- **迁移**: 版本号驱动，自动迁移旧格式

### 2.6 Flutter UI

- **项目结构**:
  ```
  lib/
  ├── ffi/           # Dart FFI 绑定和 NativeLibrary 加载
  ├── models/        # Connection, Group, Session 等数据模型
  ├── providers/     # Riverpod providers（连接状态、终端会话等）
  ├── ui/
  │   ├── widgets/   # 侧边栏、终端面板、SCP 面板
  │   ├── pages/     # 设置页、连接编辑页
  │   └── theme/     # 主题配置（亮/暗）
  └── main.dart
  ```
- **侧边栏**: 树形分组 + 连接列表，双击/回车连接，右键菜单（编辑/删除/复制）
- **终端区域**: `xterm.dart` 渲染终端，数据源来自 Rust FFI 返回的 byte stream
- **SCP 面板**: 折叠面板形式，文件选择器 + 进度条
- **设置页**: 连接表单（host/port/user/auth/ssh key），分组管理
- **状态管理**: Riverpod（`connectionListProvider`、`activeSessionProvider`、`terminalOutputProvider`）
- **亮/暗主题**: 跟随系统，也可手动切换

### 2.7 Flutter ↔ Rust FFI 绑定

- **绑定生成**: 用 `ffigen` 从 C header 自动生成 Dart 绑定
- **异步模型**: Dart 侧在 `Isolate` 中调用 FFI 阻塞函数，通过 `Port` 传回结果
- **终端数据流**: Rust → 函数指针回调 → Dart `ReceivePort` → `xterm.dart.write()`
- **窗口 resize**: Dart 监听终端 Widget 尺寸变化 → `nssh_resize()`
- **生命周期**: 连接建立时创建 Isolate + 回调通道，断开时销毁

---

## 3. 第二阶段 — 文件管理与导入（v2.0）

**目标**：可视化文件浏览、批量传输、SSH Config 自动导入、多标签支持。

### 3.1 SFTP 文件浏览器

- **Rust 侧新增 FFI**:
  - `nssh_sftp_list(session_id, path) -> Vec<FileEntry>`
  - `nssh_sftp_stat(session_id, path) -> FileStat`
  - `nssh_sftp_mkdir(session_id, path)`
  - `nssh_sftp_rm(session_id, path)`
  - `nssh_sftp_rename(session_id, old_path, new_path)`
  - `nssh_sftp_upload(session_id, local_path, remote_path, callback)`
  - `nssh_sftp_download(session_id, remote_path, local_path, callback)`
- **Flutter 侧**: 左右分栏布局（本地 ↔ 远程）
  - 远程面板：树状目录结构 + 文件列表
  - 本地面板：本地文件系统浏览器
- **文件图标**: 按类型区分（目录/文件/符号链接），复用系统图标
- **拖拽传输**: 从一端拖到另一端触发传输，多选文件/目录批量传输
- **进度面板**: 底部统一任务队列，展示传输速度、进度、剩余时间

### 3.2 SSH Config 导入

- **Rust 侧**: 解析 `~/.ssh/config`，支持 Include 指令
- **提取字段**: Host、HostName、User、Port、IdentityFile、ProxyJump
- **重复处理**: 按 host+port+user 判断重复，导入时支持跳过/覆盖/重命名
- **Flutter 侧**: 导入向导界面 — 扫描 → 预览 → 选择 → 导入完成
- **错误处理**: 解析失败的文件逐行报错，不阻断整体导入

### 3.3 多标签终端

- **会话模型**: 每个连接打开后在标签栏新增一个标签
- **xterm.dart 复用**: 切换标签时复用终端实例池（最多保留 5 个离屏实例）
- **标签操作**: 重命名、关闭（断开连接确认）、拖拽排序、中键关闭
- **标签栏**: 顶部标签栏，支持溢出滚动，Activate 标签时自动聚焦终端
- **未保存连接关闭提示**: 弹窗"此连接尚未保存，是否保存？"

### 3.4 收藏目录

- **存储**: `connections.json` 中每个 connection 的 `favoritePaths` 数组
- **终端侧**: 下拉菜单或 `Ctrl+J` 快捷键弹出收藏列表，选择后自动 `cd`
- **文件浏览器侧**: 目录树顶部置顶显示收藏路径，点击快速跳转

### 3.5 Terminal 增强

- **快捷键**:
  - `Ctrl+D` — 关闭当前标签
  - `Ctrl+Shift+T` — 新建连接
  - `Ctrl+Tab` / `Ctrl+Shift+Tab` — 切换标签
  - `Ctrl+F` — 搜索终端文本
- **终端设置**: 字体/字号/行间距/配色主题（内置 Solarized、Dracula、Monokai 等）
- **复制粘贴**: 选中即复制，右键粘贴（类 iTerm2 行为），可配置
- **搜索**: `Ctrl+F` 在终端 buffer 中搜索，高亮匹配，Enter 跳转下一匹配
- **会话日志**: 可选记录终端输出到 `~/.n-ssh/logs/`，按连接+日期命名

---

## 4. 第三阶段 — 高级网络与容器集成（v3.0）

**目标**：Port Forward、ProxyJump/Bastion、Docker Exec、Kubernetes Pod Shell。

### 4.1 Port Forward（端口转发）

- **Rust 侧 FFI**:
  - `nssh_port_forward_local(session_id, local_port, remote_host, remote_port) -> rule_id`
  - `nssh_port_forward_remote(session_id, remote_port, local_host, local_port) -> rule_id`
  - `nssh_port_forward_dynamic(session_id, local_port) -> rule_id`（SOCKS5）
  - `nssh_port_forward_stop(session_id, rule_id)`
  - `nssh_port_forward_list(session_id) -> Vec<ForwardRule>`
- **转发模式**:
  - **Local Forward** (`-L`): 本地端口 → 远程主机
  - **Remote Forward** (`-R`): 远程端口 → 本地主机
  - **Dynamic Forward** (`-D`): SOCKS5 代理
- **Flutter 侧**: 转发规则管理面板 — 添加/编辑/删除/启停
- **状态指示**: 每条规则实时状态（绿=活跃 / 红=断开 / 灰=已停止）
- **持久化**: 转发规则存储到连接配置的 `forwardRules` 数组中

### 4.2 Jump Server / ProxyJump

- **Rust 侧**: SSH 跳板链，通过 `ssh2-rs` 的 `channel.forward_tcpip()` 实现
- **连接流程**: `Client → Jump1 → Jump2 → Target`，链式隧道
- **配置**: 连接节点新增 `jumpHostId` 字段（关联已有连接 ID）
- **Flutter 侧**: 编辑连接时可选"通过跳板机连接"，下拉选择已保存连接
- **SSH Config 导入**: 识别 `ProxyJump` 指令，自动创建跳板关联

### 4.3 Docker Exec

- **Rust 侧 FFI**:
  - `nssh_docker_list(session_id) -> Vec<ContainerInfo>`
  - `nssh_docker_exec(session_id, container_id, shell) -> channel`
- **实现**: SSH 到远程主机 → `docker ps` 获取容器列表 → `docker exec -it <container> <shell>`
- **Flutter 侧**: 连接时提供"进入容器"模式，下拉选择容器，默认 shell 为 `sh`
- **容器面板**: 显示容器名、镜像、状态、端口映射

### 4.4 Kubernetes Pod Shell

- **Rust 侧 FFI**:
  - `nssh_k8s_list_pods(session_id, namespace) -> Vec<PodInfo>`
  - `nssh_k8s_exec(session_id, pod_name, namespace, shell) -> channel`
- **实现**: SSH 到远程主机 → `kubectl get pods -n <ns>` → `kubectl exec -it <pod> -n <ns> -- <shell>`
- **Flutter 侧**: Pod 选择面板，支持命名空间切换，默认 shell 为 `sh`
- **依赖**: 远程主机需安装 `kubectl` 并配置 context

### 4.5 配置增强

- **连接模板**: 可将连接保存为模板，新建时基于模板快速创建
- **环境变量**: 每个连接可配置 env 变量，连接时自动 export
- **连接前脚本**: 可配置连接建立后自动执行的命令序列（如 `cd /data`、`source venv/bin/activate`）
- **配置导出/导入**: JSON 格式配置一键导出/导入，方便多设备同步（不含密码，密码需重新输入或用加密导出）

---

## 5. 第四阶段 — AI 辅助与生态集成（v4.0）

**目标**：AI 命令解释、自动补全、MCP Server 接入、会话录制与同步。

### 5.1 AI 命令解释

- **触发方式**: 终端内选中命令或错误输出 → 右键"AI 解释" → 弹窗显示解释
- **自然语言生成命令**: 输入需求（如"查找大于100M的文件"）→ AI 生成命令 → 一键插入或执行（需确认）
- **后端**: 支持本地（Ollama / LM Studio）和远程 API（OpenAI / Claude 兼容接口）
- **上下文**: 附带当前工作目录、OS 类型、Shell 类型
- **配置**: 设置 AI Provider、模型、API Key、温度、最大 Token

### 5.2 AI Shell 自动补全

- **触发**: 终端输入时按 Tab 触发 AI 补全（灰色字显示建议）
- **交互**: Tab 接受，Esc 拒绝，继续输入自动消失
- **上下文**: 最近 N 条命令历史 + 当前输入 + 目录上下文
- **配置**: 可配置手动/自动/关闭三种模式

### 5.3 MCP Server 接入

- **n-ssh 作为 MCP Server**: 暴露以下 tools：
  - `ssh_exec` — 远程执行命令并返回结果
  - `ssh_scp_upload` / `ssh_scp_download` — 文件传输
  - `list_connections` — 列出保存的连接
  - `list_sessions` — 列出活跃会话
- **用途**: Claude Desktop、VS Code 等 MCP Client 可直接调用 n-ssh
- **n-ssh 作为 MCP Client**: 接入外部 MCP Server（如日志分析工具），在侧边栏展示

### 5.4 SSH 会话录制

- **格式**: ASCII cast v2（兼容 asciinema）
- **存储**: `~/.n-ssh/recordings/<host>_<timestamp>.cast`
- **回放**: 内嵌播放器，支持暂停、倍速、跳转
- **录制策略**: 自动录制 / 手动录制 / 关闭，可配置
- **隐私**: 密码输入行自动脱敏（检测到 password prompt 时暂停录制）

### 5.5 命令历史同步

- **存储**: `~/.n-ssh/history/` 下按 host+user 分文件
- **搜索**: `Ctrl+R` 搜索历史，模糊匹配，支持时间范围过滤
- **常用命令收藏**: 标记后可在收藏面板中快速选取
- **同步**: 可选 iCloud / Dropbox / 自定义路径，实现跨设备历史同步

### 5.6 插件系统（预留接口）

- **插件协议**: 插件可注册自定义面板、自定义菜单项、自定义命令
- **脚本语言**: 初期支持 Lua（mlua），后续考虑 JavaScript（deno_core）
- **生命周期**: load / enable / disable / unload
- **插件市场**: 预留 API 和 UI 入口，后续阶段实现

---

## 6. 非功能需求

### 6.1 性能

- 终端延迟: 输入到回显 < 50ms（局域网环境）
- 文件传输: SCP/SFTP 吞吐量不低于原生 scp 命令的 90%
- 内存: 空闲时 < 100MB，单个活跃连接 < 150MB，10 个标签 < 400MB

### 6.2 安全

- 密码仅存储在系统钥匙串，配置文件不含密码
- 主机密钥首次信任确认（TOFU 模型）
- SSH Key 支持加密私钥（提示输入 passphrase）
- Rust 侧 `unsafe` 代码集中管理，内存安全由 Rust 编译器保证

### 6.3 错误处理

- Rust Core 所有 FFI 函数返回错误码（0=成功，非零=错误，详见 2.1 错误码定义）
- 最后一个错误信息可通过 `nssh_last_error()` 获取详细消息
- Dart 侧将所有错误翻译为用户可读的中文提示
- 网络中断时自动尝试重连（可配置重试次数和间隔）

### 6.4 本地化

- 默认中文（简体），预留 i18n 框架（`flutter_localizations`）
- v1.0 仅中文，后续版本加入英文

---

## 7. 关键风险与缓解

| 风险 | 影响 | 缓解措施 |
|------|------|----------|
| Flutter Desktop Windows 稳定性 | 中 | 三平台同步推进但 Windows 允许更多磨合期 |
| Rust FFI 调试困难 | 中 | 集成测试覆盖关键路径，Rust 侧输出详细日志到文件 |
| ssh2-rs 不支持某些 SSH 服务端 | 低 | libssh2 兼容 OpenSSH 全版本，边缘情况提供兼容模式 |
| Linux Secret Service 依赖 dbus | 中 | 检测 dbus 可用性，不可用时回退到加密文件存储 |
| xterm.dart 性能瓶颈 | 低 | 虚拟化渲染，仅渲染可见部分 |
| 三平台打包分发复杂 | 中 | CI/CD 自动化构建（GitHub Actions），各平台签名流程文档化 |

---

## 8. 版本路线图

| 版本 | 范围 | 预估工期 |
|------|------|----------|
| v0.1 | Rust Core 基础框架 + SSH 连接 + 密码认证 | 2 周 |
| v0.2 | Flutter UI 骨架 + 侧边栏 + 终端 | 2 周 |
| v0.3 | SCP + Keyring + 配置 CRUD | 2 周 |
| v1.0 | 完整第一阶段（三平台打包发布） | 2 周 |
| v2.0 | SFTP + 多标签 + SSH Config 导入 | 4 周 |
| v3.0 | Port Forward + ProxyJump + Docker/K8s | 4 周 |
| v4.0 | AI + MCP + 会话录制 + 插件预留 | 6 周 |

---

## 9. 术语表

| 术语 | 定义 |
|------|------|
| Session | 一个活跃的 SSH 连接 |
| Channel | SSH 协议层的数据通道（对应 ssh2-rs 的 Channel） |
| PTY | 伪终端（Pseudo Terminal），为远程 shell 提供终端环境 |
| FFI | 外部函数接口，Dart 调用 Rust 代码的桥梁 |
| TOFU | Trust On First Use，首次连接信任主机密钥 |
| SOCKS5 | 动态端口转发使用的代理协议 |
