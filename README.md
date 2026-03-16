# CodePilot X

> Tauri + Rust 重构版 AI 编程助手

基于 [CodePilot](https://github.com/op7418/CodePilot) 重构，使用 Tauri + Rust 技术栈，提供更轻量、更安全、更高效的 AI 编程体验。

## ✨ 特性

- **轻量高性能** - Tauri 构建，安装包 < 10MB，内存占用 < 150MB
- **多 AI Provider** - 支持 Claude、OpenAI、Gemini、Ollama 本地模型
- **MCP 协议支持** - 标准化 Tool/Context 扩展机制
- **Skills 系统** - 可复用的 Prompt 模板和 /slash 命令
- **Bridge 远程控制** - Telegram、Discord、Webhook 远程操作
- **Workspace 记忆** - 项目级上下文持久化

## 🏗️ 技术栈

| 层级 | 技术 |
|------|------|
| 前端 | Vue 3 + TypeScript + Tailwind CSS |
| 桌面 | Tauri 2.x |
| 后端 | Rust + Tokio |
| 数据库 | SQLite + SQLx |
| 搜索 | Tantivy |

## 📁 项目结构

```
codepilot-x/
├── src/                    # Vue 3 前端
│   ├── components/        # UI 组件
│   ├── views/             # 页面视图
│   ├── stores/            # Pinia Store
│   └── services/          # API 服务
├── src-tauri/             # Rust 后端
│   ├── src/
│   │   ├── commands/      # Tauri Commands
│   │   ├── core/          # 核心业务逻辑
│   │   │   ├── ai/        # AI Provider 抽象
│   │   │   ├── mcp/       # MCP 协议实现
│   │   │   ├── skills/    # Skills 系统
│   │   │   ├── bridge/    # Bridge 远程控制
│   │   │   └── workspace/ # Workspace 管理
│   │   ├── db/            # 数据库层
│   │   └── models/        # 数据模型
│   ├── Cargo.toml
│   └── tauri.conf.json
└── docs/                  # 架构文档
```

## 🚀 快速开始

### 前置要求

- [Node.js](https://nodejs.org/) 18+
- [Rust](https://rustup.rs/) 1.70+
- [Tauri CLI](https://tauri.app/v1/guides/getting-started/prerequisites)

### 安装依赖

```bash
# 克隆仓库
git clone https://github.com/hei-ying/codepilot-x.git
cd codepilot-x

# 安装前端依赖
npm install

# 安装 Rust 依赖
cd src-tauri && cargo fetch
```

### 开发模式

```bash
# 启动开发服务器
npm run tauri:dev
```

### 构建

```bash
# 构建生产版本
npm run tauri:build
```

## 📚 文档

- [架构设计](docs/architecture/architecture.md)
- [数据库设计](docs/architecture/database-schema.md)
- [API 设计](docs/architecture/api-design.md)
- [组件结构](docs/architecture/component-structure.md)

## 🔧 配置

### AI Provider 配置

在设置面板中添加以下 Provider：

| Provider | 配置项 |
|----------|--------|
| Claude | API Key, Model (claude-3-opus/sonnet/haiku) |
| OpenAI | API Key, Model (gpt-4/gpt-3.5-turbo) |
| Gemini | API Key, Model (gemini-pro) |
| Ollama | Base URL (默认: http://localhost:11434) |

### MCP Server 配置

在 MCP 管理器中添加服务器配置：

```json
{
  "id": "filesystem",
  "name": "File System",
  "transport": "stdio",
  "config": {
    "command": "npx",
    "args": ["-y", "@modelcontextprotocol/server-filesystem", "/path/to/workspace"]
  }
}
```

## 🛠️ 核心功能

### AI 对话系统

- 多 Provider 支持
- 流式响应（SSE）
- 对话历史管理
- Token 计数与上下文控制

### MCP 系统集成

- MCP Client 实现
- 支持 stdio/sse/http 传输
- Tool 动态发现与执行
- Resource 订阅更新

### Skills 系统

内置 Skills：
- `/doc` - 生成文档
- `/test` - 生成测试
- `/explain` - 解释代码
- `/refactor` - 重构代码
- `/search` - 语义搜索

### Bridge 远程控制

支持平台：
- Telegram Bot
- Discord Bot
- HTTP Webhook

## 📄 许可证

[MIT License](LICENSE)

## 🙏 致谢

- 原项目 [CodePilot](https://github.com/op7418/CodePilot) by [@op7418](https://github.com/op7418)
- [Tauri](https://tauri.app/) - 桌面应用框架
- [Vue.js](https://vuejs.org/) - 前端框架
- [Rust](https://www.rust-lang.org/) - 系统编程语言

---

> Made with ❤️ by AI Agents Team
