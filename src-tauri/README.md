# CodePilotX Rust Core

AI-powered coding assistant Tauri backend with comprehensive features.

## Project Structure

```
src-tauri/
├── Cargo.toml              # Rust dependencies and config
├── build.rs                # Build script
├── tauri.conf.json         # Tauri configuration
└── src/
    ├── main.rs             # Application entry point
    ├── lib.rs              # Library exports
    ├── commands/           # Tauri invoke commands
    │   ├── mod.rs          # Common types and utilities
    │   ├── chat.rs         # Chat commands (streaming, history)
    │   ├── file.rs         # File operations (read, write, search)
    │   ├── mcp.rs          # MCP server management
    │   └── system.rs       # System info and settings
    ├── providers/          # AI Provider implementations
    │   ├── mod.rs          # Provider trait and registry
    │   ├── claude.rs       # Anthropic Claude
    │   ├── openai.rs       # OpenAI GPT
    │   ├── gemini.rs       # Google Gemini
    │   └── ollama.rs       # Local Ollama
    ├── mcp/                # MCP (Model Context Protocol)
    │   ├── mod.rs          # MCP client manager
    │   ├── transport.rs    # WebSocket/HTTP transport
    │   └── protocol.rs     # MCP message types
    ├── skills/             # Slash command skills
    │   ├── mod.rs          # Skill registry
    │   └── builtin.rs      # Built-in skills (/doc, /test, etc.)
    ├── bridge/             # Remote control bridges
    │   ├── mod.rs          # Bridge manager
    │   ├── telegram.rs     # Telegram bot
    │   ├── discord.rs      # Discord bot
    │   └── webhook.rs      # HTTP webhooks
    ├── workspace/          # Workspace management
    │   ├── mod.rs          # Workspace manager
    │   ├── file_utils.rs   # File utilities
    │   └── indexer.rs      # Tantivy full-text search
    ├── db/                 # Database layer
    │   ├── mod.rs          # Database operations
    │   ├── models.rs       # SQLx models
    │   └── migrations.rs   # Schema migrations
    └── models/             # Data models
        ├── mod.rs
        └── chat.rs
```

## Features

### 1. AI Providers
- **Claude** (Anthropic) - Streaming support
- **OpenAI** (GPT) - Streaming support
- **Gemini** (Google) - Streaming support
- **Ollama** (Local) - Streaming support

### 2. Chat System
- Streaming AI responses
- Chat history persistence
- Multiple conversation threads
- Token tracking
- Cancelable streams

### 3. File Operations
- Read/write files
- Directory listing
- File search
- AI-generated edit application
- Workspace path validation

### 4. MCP (Model Context Protocol)
- Connect to MCP servers
- Tool discovery
- Tool execution
- Multiple transport types (HTTP/WebSocket)

### 5. Skills System
- Extensible slash commands
- Built-in skills:
  - `/doc` - Generate documentation
  - `/test` - Generate tests
  - `/explain` - Explain code
  - `/refactor` - Refactor code
  - `/search` - Search workspace

### 6. Bridge (Remote Control)
- **Telegram Bot** - Message polling
- **Discord Bot** - Gateway integration
- **Webhook** - HTTP endpoints

### 7. Workspace Management
- File indexing with Tantivy
- Full-text search
- File watching
- Context building for AI

### 8. Database (SQLite + SQLx)
- Chat persistence
- Message history
- Settings storage
- MCP server configs
- Provider configs

## Key Dependencies

```toml
# Tauri Framework
tauri = "2.0"

# Async Runtime
tokio = { version = "1.35", features = ["full"] }

# Database
sqlx = { version = "0.7", features = ["sqlite", "migrate"] }

# HTTP Client
reqwest = { version = "0.12", features = ["json", "stream"] }

# Search
tantivy = "0.21"

# Serialization
serde = { version = "1.0", features = ["derive"] }
```

## API Commands

### Chat
- `send_message` - Non-streaming chat
- `send_message_stream` - Streaming chat
- `get_chat_history` - Get messages
- `create_chat` - New conversation
- `delete_chat` - Remove conversation
- `get_chats` - List conversations
- `cancel_stream` - Cancel active stream

### Files
- `read_file` - Read file content
- `write_file` - Write file content
- `list_directory` - List directory
- `search_files` - Search workspace
- `get_file_info` - File metadata
- `apply_edit` - Apply AI edit

### MCP
- `list_servers` - List MCP servers
- `add_server` - Add server config
- `remove_server` - Remove server
- `connect_server` - Connect to server
- `disconnect_server` - Disconnect
- `list_tools` - List available tools
- `call_tool` - Execute tool

### System
- `get_system_info` - System info
- `get_settings` - Load settings
- `update_settings` - Save settings
- `get_providers` - List providers
- `test_provider` - Test connection
- `index_workspace` - Start indexing
- `get_indexing_status` - Index status

## Environment Variables

```bash
# API Keys
ANTHROPIC_API_KEY=...
OPENAI_API_KEY=...
GOOGLE_API_KEY=...
OLLAMA_HOST=http://localhost:11434

# Bridge Tokens
TELEGRAM_BOT_TOKEN=...
DISCORD_BOT_TOKEN=...
WEBHOOK_SIGNATURE=...
```

## Development

```bash
# Install dependencies
cargo build

# Run in development
cargo tauri dev

# Build release
cargo tauri build
```

## License

MIT
