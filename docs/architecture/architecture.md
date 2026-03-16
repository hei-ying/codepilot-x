# CodePilotX 架构设计

## 1. 概述

CodePilotX 是 CodePilot 的重构版本，从 Electron + Next.js 迁移到 Tauri + Rust，提供更轻量级、高性能的桌面 AI 助手客户端。

### 1.1 设计目标

- **性能优化**: 使用 Tauri 替代 Electron，减少内存占用和启动时间
- **类型安全**: Rust 提供编译期内存安全和并发安全
- **模块化架构**: 清晰的层级划分，支持插件化扩展
- **跨平台**: 支持 macOS、Windows、Linux
- **MCP 原生**: 深度集成 Model Context Protocol
- **Bridge 远程控制**: 支持多平台 IM 远程控制

### 1.2 技术栈对比

| 层级 | CodePilot | CodePilotX |
|------|-----------|------------|
| 桌面外壳 | Electron 40 | Tauri 2.x |
| 前端框架 | Next.js 16 + React 19 | React 18/19 + Vite |
| 后端语言 | Node.js | Rust |
| 数据库 | better-sqlite3 | SQLite + SQLx |
| AI SDK | Claude Agent SDK | 多 Provider Trait |
| 构建工具 | electron-builder | Cargo + Tauri CLI |

## 2. 整体架构

### 2.1 架构分层

```
┌─────────────────────────────────────────────────────────────┐
│                    Frontend (React + TypeScript)             │
│  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐            │
│  │  Chat   │ │ Settings│ │  Files  │ │ Gallery │            │
│  └─────────┘ └─────────┘ └─────────┘ └─────────┘            │
└────────────────────┬────────────────────────────────────────┘
                     │ Tauri IPC (Commands + Events)
┌────────────────────┴────────────────────────────────────────┐
│                    Tauri Runtime                             │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │              Core Layer (Rust)                           │ │
│  │  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐       │ │
│  │  │ Commands│ │  State  │ │  Events │ │  Config │       │ │
│  │  └─────────┘ └─────────┘ └─────────┘ └─────────┘       │ │
│  └─────────────────────────────────────────────────────────┘ │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │              Service Layer (Rust)                        │ │
│  │  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐       │ │
│  │  │   AI    │ │   MCP   │ │ Bridge  │ │ Skills  │       │ │
│  │  │Providers│ │ Client  │ │ Service │ │ Engine  │       │ │
│  │  └─────────┘ └─────────┘ └─────────┘ └─────────┘       │ │
│  └─────────────────────────────────────────────────────────┘ │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │              Data Layer (Rust)                           │ │
│  │  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐       │ │
│  │  │  SQLite │ │  Cache  │ │ File Sys│ │  Memory │       │ │
│  │  │  SQLx   │ │  Redis  │ │   tem   │ │  Store  │       │ │
│  │  └─────────┘ └─────────┘ └─────────┘ └─────────┘       │ │
│  └─────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

### 2.2 核心模块

| 模块 | 职责 | 关键技术 |
|------|------|----------|
| `core` | 应用生命周期、配置管理、状态管理 | Tauri, Figment |
| `ai` | AI Provider 抽象、对话管理、流处理 | async-trait, tokio-stream |
| `mcp` | MCP Client 实现、工具管理 | rmcp, serde_json |
| `bridge` | IM 远程控制、消息路由 | tokio-tungstenite, reqwest |
| `skills` | 技能系统、Prompt 模板 | handlebars, serde |
| `db` | 数据持久化、迁移 | SQLx, SQLite |
| `workspace` | 项目工作区管理、文件监听 | notify, walkdir |

## 3. 项目结构

```
codepilot-x/
├── src/                          # 前端 React 代码
│   ├── components/               # UI 组件
│   │   ├── ui/                   # 基础组件 (Button, Input, etc.)
│   │   ├── chat/                 # 聊天相关组件
│   │   ├── settings/             # 设置面板
│   │   ├── files/                # 文件浏览器
│   │   └── layout/               # 布局组件
│   ├── hooks/                    # React Hooks
│   ├── stores/                   # Zustand 状态管理
│   ├── types/                    # TypeScript 类型
│   ├── utils/                    # 工具函数
│   └── App.tsx                   # 主应用入口
├── src-tauri/                    # Tauri + Rust 后端
│   ├── src/
│   │   ├── main.rs               # 应用入口
│   │   ├── lib.rs                # 库导出
│   │   ├── commands/             # Tauri Commands
│   │   │   ├── mod.rs
│   │   │   ├── chat.rs
│   │   │   ├── settings.rs
│   │   │   ├── files.rs
│   │   │   └── bridge.rs
│   │   ├── core/                 # 核心模块
│   │   │   ├── mod.rs
│   │   │   ├── config.rs         # 配置管理
│   │   │   ├── state.rs          # 应用状态
│   │   │   ├── events.rs         # 事件系统
│   │   │   └── error.rs          # 错误定义
│   │   ├── ai/                   # AI 模块
│   │   │   ├── mod.rs
│   │   │   ├── provider.rs       # Provider Trait
│   │   │   ├── conversation.rs   # 对话管理
│   │   │   ├── stream.rs         # 流处理
│   │   │   └── providers/        # 具体 Provider 实现
│   │   │       ├── mod.rs
│   │   │       ├── anthropic.rs
│   │   │       ├── openai.rs
│   │   │       ├── openrouter.rs
│   │   │       └── bedrock.rs
│   │   ├── mcp/                  # MCP 模块
│   │   │   ├── mod.rs
│   │   │   ├── client.rs         # MCP Client
│   │   │   ├── server.rs         # Server 管理
│   │   │   ├── tools.rs          # 工具管理
│   │   │   └── transport.rs      # 传输层
│   │   ├── bridge/               # Bridge 模块
│   │   │   ├── mod.rs
│   │   │   ├── manager.rs        # Bridge 管理器
│   │   │   ├── router.rs         # 消息路由
│   │   │   ├── session.rs        # 会话绑定
│   │   │   ├── adapters/         # 平台适配器
│   │   │   │   ├── mod.rs
│   │   │   │   ├── telegram.rs
│   │   │   │   ├── discord.rs
│   │   │   │   ├── feishu.rs
│   │   │   │   └── qq.rs
│   │   │   └── delivery.rs       # 消息投递
│   │   ├── skills/               # Skills 模块
│   │   │   ├── mod.rs
│   │   │   ├── engine.rs         # 技能引擎
│   │   │   ├── registry.rs       # 技能注册表
│   │   │   ├── types.rs          # 类型定义
│   │   │   └── loader.rs         # 技能加载器
│   │   ├── db/                   # 数据库模块
│   │   │   ├── mod.rs
│   │   │   ├── connection.rs     # 连接管理
│   │   │   ├── migrations.rs     # 迁移脚本
│   │   │   └── repositories/     # 数据仓库
│   │   │       ├── mod.rs
│   │   │       ├── chat.rs
│   │   │       ├── message.rs
│   │   │       └── settings.rs
│   │   └── workspace/            # 工作区模块
│   │       ├── mod.rs
│   │       ├── manager.rs        # 工作区管理
│   │       ├── files.rs          # 文件操作
│   │       └── watcher.rs        # 文件监听
│   ├── Cargo.toml
│   ├── build.rs
│   └── tauri.conf.json
├── docs/
│   └── architecture/             # 架构文档
├── Cargo.toml                    # Workspace 配置
└── package.json
```

## 4. 关键设计决策

### 4.1 为什么使用 Tauri + Rust

| 优势 | 说明 |
|------|------|
| 更小的包体积 | Tauri 应用通常 < 10MB，Electron 通常 > 100MB |
| 更低的内存占用 | Rust 运行时开销远低于 Node.js + Chromium |
| 更好的性能 | Rust 的零成本抽象和编译期优化 |
| 类型安全 | 编译期内存安全和并发安全检查 |
| 原生系统集成 | 更好的系统 API 访问能力 |

### 4.2 异步架构

- 使用 `tokio` 作为异步运行时
- 所有 I/O 操作（网络、文件、数据库）均为异步
- 使用 `tokio::sync` 进行跨任务通信
- 使用 `tokio-stream` 处理 SSE 流

### 4.3 状态管理

- **前端**: Zustand 管理 UI 状态
- **后端**: 使用 `tauri::State` 管理应用状态
- **跨进程**: 通过 Tauri Events 进行状态同步

### 4.4 错误处理

- 使用 `thiserror` 定义结构化错误
- 使用 `anyhow` 进行错误传播
- 前端通过 Result 类型处理错误

## 5. 数据流

### 5.1 对话流程

```
用户输入 → UI → Tauri Command → AI Provider → 流式响应
                                    ↓
                              调用 MCP 工具
                                    ↓
                              保存到 SQLite
                                    ↓
                              通过 Events 推送到 UI
```

### 5.2 Bridge 流程

```
IM 消息 → Adapter → Router → Session → AI Provider
                                    ↓
                              响应 → Delivery → Adapter → IM
```

## 6. 扩展点

### 6.1 添加新的 AI Provider

实现 `AIProvider` trait:

```rust
#[async_trait]
pub trait AIProvider: Send + Sync {
    async fn chat(&self, request: ChatRequest) -> Result<ChatStream>;
    async fn models(&self) -> Result<Vec<Model>>;
    fn name(&self) -> &str;
}
```

### 6.2 添加新的 Bridge 适配器

实现 `BridgeAdapter` trait:

```rust
#[async_trait]
pub trait BridgeAdapter: Send + Sync {
    async fn start(&self) -> Result<()>;
    async fn stop(&self) -> Result<()>;
    async fn send_message(&self, message: OutgoingMessage) -> Result<()>;
    fn platform(&self) -> Platform;
}
```

### 6.3 添加新的 Skill

创建 skill 定义文件:

```yaml
# skills/my-skill.yaml
name: my-skill
description: 我的自定义技能
version: 1.0.0
prompt: |
  你是 {{role}} 专家，请帮助用户...
parameters:
  - name: role
    type: string
    default: "代码审查"
```

## 7. 构建与部署

### 7.1 开发环境

```bash
# 安装依赖
npm install
cargo build

# 开发模式
npm run tauri dev
```

### 7.2 生产构建

```bash
# 构建前端
npm run build

# 构建 Tauri 应用
cargo tauri build
```

### 7.3 跨平台构建

使用 GitHub Actions 进行多平台构建:
- macOS (x64, arm64)
- Windows (x64, arm64)
- Linux (x64, arm64)

## 8. 路线图

### Phase 1: 核心功能 (MVP)
- [x] 基础 Tauri 架构
- [ ] AI Provider 抽象与 Anthropic 实现
- [ ] 基础对话功能
- [ ] SQLite 数据库
- [ ] 基础设置管理

### Phase 2: 高级功能
- [ ] MCP Client 集成
- [ ] 多 Provider 支持 (OpenAI, OpenRouter, Bedrock)
- [ ] Bridge 系统 (Telegram, Discord)
- [ ] Skills 系统

### Phase 3: 完善与优化
- [ ] 工作区管理
- [ ] 图片生成
- [ ] 性能优化
- [ ] 插件市场

---

*最后更新: 2025-03-15*
