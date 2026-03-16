# CodePilotX 数据库 Schema 设计

## 1. 概述

CodePilotX 使用 SQLite 作为本地数据库，通过 SQLx 进行类型安全的异步操作。数据库采用 WAL (Write-Ahead Logging) 模式以支持高并发读写。

### 1.1 设计原则

- **类型安全**: 使用 SQLx 的编译时查询检查
- **迁移管理**: 使用 SQLx Migrate 管理数据库版本
- **关系清晰**: 外键约束确保数据一致性
- **索引优化**: 针对查询模式设计索引

### 1.2 数据目录

- **开发模式**: `./data/codepilotx.db`
- **生产模式**: `~/.codepilot/codepilotx.db`

## 2. 实体关系图

```
┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐
│   settings      │     │ chat_sessions   │     │   messages      │
├─────────────────┤     ├─────────────────┤     ├─────────────────┤
│ key (PK)        │     │ id (PK)         │◄────┤ session_id (FK) │
│ value           │     │ title           │     │ id (PK)         │
│ updated_at      │     │ mode            │     │ role            │
└─────────────────┘     │ provider_id     │────►│ content         │
                        │ model           │     │ tokens_used     │
┌─────────────────┐     │ working_dir     │     │ cost            │
│  providers      │     │ created_at      │     │ created_at      │
├─────────────────┤     │ updated_at      │     │ parent_id (FK)  │
│ id (PK)         │◄────┘ archived        │     └─────────────────┘
│ name            │     │ metadata (JSON) │
│ type            │     └─────────────────┘
│ api_key         │              │
│ endpoint        │              │
│ config (JSON)   │              │
│ is_default      │     ┌────────┴────────┐
│ created_at      │     │                 │
└─────────────────┘     ▼                 ▼
                  ┌──────────┐      ┌──────────┐
                  │  tasks   │      │ artifacts│
                  └──────────┘      └──────────┘
```

## 3. 表结构定义

### 3.1 应用设置 (settings)

```sql
CREATE TABLE settings (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- 常用设置键
-- theme: "dark" | "light" | "system"
-- language: "zh-CN" | "en-US"
-- default_provider_id: UUID
-- default_model: string
-- workspace_path: string
-- bridge_enabled: boolean
-- auto_start_bridge: boolean
```

### 3.2 AI Provider (providers)

```sql
CREATE TABLE providers (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    type TEXT NOT NULL CHECK (type IN ('anthropic', 'openai', 'openrouter', 'bedrock', 'vertex', 'custom')),
    api_key TEXT,
    endpoint TEXT,
    config JSON NOT NULL DEFAULT '{}',
    is_default BOOLEAN NOT NULL DEFAULT 0,
    is_enabled BOOLEAN NOT NULL DEFAULT 1,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_providers_type ON providers(type);
CREATE INDEX idx_providers_default ON providers(is_default) WHERE is_default = 1;
```

**config JSON 结构:**
```json
{
  "region": "us-east-1",
  "project_id": "gcp-project-id",
  "organization_id": "org-id",
  "extra_headers": {},
  "timeout_seconds": 60
}
```

### 3.3 聊天会话 (chat_sessions)

```sql
CREATE TABLE chat_sessions (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL DEFAULT 'New Chat',
    mode TEXT NOT NULL DEFAULT 'code' CHECK (mode IN ('code', 'plan', 'ask')),
    provider_id TEXT REFERENCES providers(id) ON DELETE SET NULL,
    model TEXT,
    working_dir TEXT,
    system_prompt TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    archived BOOLEAN NOT NULL DEFAULT 0,
    metadata JSON NOT NULL DEFAULT '{}'
);

CREATE INDEX idx_chat_sessions_archived ON chat_sessions(archived);
CREATE INDEX idx_chat_sessions_updated ON chat_sessions(updated_at DESC);
CREATE INDEX idx_chat_sessions_provider ON chat_sessions(provider_id);
```

**metadata JSON 结构:**
```json
{
  "temperature": 0.7,
  "max_tokens": 4096,
  "reasoning_effort": "medium",
  "skills_enabled": ["skill-id-1", "skill-id-2"],
  "mcp_servers": ["server-id-1"]
}
```

### 3.4 消息 (messages)

```sql
CREATE TABLE messages (
    id TEXT PRIMARY KEY NOT NULL,
    session_id TEXT NOT NULL REFERENCES chat_sessions(id) ON DELETE CASCADE,
    parent_id TEXT REFERENCES messages(id) ON DELETE SET NULL,
    role TEXT NOT NULL CHECK (role IN ('user', 'assistant', 'system', 'tool')),
    content JSON NOT NULL, -- 统一使用 JSON 格式存储
    tokens_used INTEGER,
    cost REAL,
    model TEXT,
    provider_id TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    checkpoint BOOLEAN NOT NULL DEFAULT 0,
    metadata JSON NOT NULL DEFAULT '{}'
);

CREATE INDEX idx_messages_session ON messages(session_id, created_at);
CREATE INDEX idx_messages_parent ON messages(parent_id);
CREATE INDEX idx_messages_checkpoint ON messages(session_id, checkpoint) WHERE checkpoint = 1;
```

**content JSON 结构:**
```json
// 文本消息
{
  "type": "text",
  "text": "Hello, world!"
}

// 多模态消息
{
  "type": "multipart",
  "parts": [
    {"type": "text", "text": "Check this image:"},
    {"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": "..."}}
  ]
}

// 工具调用
{
  "type": "tool_call",
  "tool_calls": [
    {
      "id": "tool_123",
      "type": "function",
      "function": {
        "name": "read_file",
        "arguments": "{\"path\": \"/tmp/test.txt\"}"
      }
    }
  ]
}

// 工具结果
{
  "type": "tool_result",
  "tool_call_id": "tool_123",
  "content": "File contents here..."
}
```

### 3.5 MCP 服务器 (mcp_servers)

```sql
CREATE TABLE mcp_servers (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    transport_type TEXT NOT NULL CHECK (transport_type IN ('stdio', 'sse', 'http')),
    command TEXT, -- for stdio
    args JSON, -- for stdio ["arg1", "arg2"]
    url TEXT, -- for sse/http
    env_vars JSON, -- {"KEY": "value"}
    headers JSON, -- for sse/http {"Authorization": "Bearer token"}
    is_enabled BOOLEAN NOT NULL DEFAULT 1,
    status TEXT DEFAULT 'disconnected' CHECK (status IN ('connected', 'disconnected', 'error')),
    status_message TEXT,
    tools JSON, -- 缓存的工具列表
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_mcp_servers_enabled ON mcp_servers(is_enabled);
```

### 3.6 任务 (tasks)

用于存储 AI 生成的待办事项

```sql
CREATE TABLE tasks (
    id TEXT PRIMARY KEY NOT NULL,
    session_id TEXT NOT NULL REFERENCES chat_sessions(id) ON DELETE CASCADE,
    message_id TEXT REFERENCES messages(id) ON DELETE SET NULL,
    content TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'in_progress', 'completed', 'cancelled')),
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    completed_at DATETIME
);

CREATE INDEX idx_tasks_session ON tasks(session_id, status);
```

### 3.7 生成媒体 (media_generations)

```sql
CREATE TABLE media_generations (
    id TEXT PRIMARY KEY NOT NULL,
    prompt TEXT NOT NULL,
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    file_path TEXT NOT NULL,
    file_type TEXT NOT NULL,
    file_size INTEGER,
    width INTEGER,
    height INTEGER,
    seed INTEGER,
    negative_prompt TEXT,
    metadata JSON,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_media_created ON media_generations(created_at DESC);
```

### 3.8 媒体标签 (media_tags)

```sql
CREATE TABLE media_tags (
    media_id TEXT NOT NULL REFERENCES media_generations(id) ON DELETE CASCADE,
    tag TEXT NOT NULL,
    PRIMARY KEY (media_id, tag)
);

CREATE INDEX idx_media_tags_tag ON media_tags(tag);
```

### 3.9 Bridge 频道绑定 (bridge_bindings)

```sql
CREATE TABLE bridge_bindings (
    id TEXT PRIMARY KEY NOT NULL,
    platform TEXT NOT NULL CHECK (platform IN ('telegram', 'discord', 'feishu', 'qq')),
    channel_id TEXT NOT NULL,
    channel_type TEXT NOT NULL CHECK (channel_type IN ('dm', 'group')),
    session_id TEXT REFERENCES chat_sessions(id) ON DELETE SET NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    last_activity_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    metadata JSON NOT NULL DEFAULT '{}',
    UNIQUE(platform, channel_id)
);

CREATE INDEX idx_bridge_bindings_session ON bridge_bindings(session_id);
CREATE INDEX idx_bridge_bindings_platform ON bridge_bindings(platform, channel_id);
```

### 3.10 Bridge 配置 (bridge_config)

```sql
CREATE TABLE bridge_config (
    platform TEXT PRIMARY KEY CHECK (platform IN ('telegram', 'discord', 'feishu', 'qq')),
    is_enabled BOOLEAN NOT NULL DEFAULT 0,
    config JSON NOT NULL, -- 平台特定的配置
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);
```

**各平台 config 结构:**

```json
// Telegram
{
  "bot_token": "123456:ABC-DEF...",
  "allowed_chats": ["chat_id_1", "chat_id_2"]
}

// Discord
{
  "bot_token": "...",
  "application_id": "...",
  "public_key": "..."
}

// Feishu
{
  "app_id": "cli_...",
  "app_secret": "...",
  "encrypt_key": "..."
}

// QQ
{
  "app_id": "...",
  "token": "...",
  "secret": "..."
}
```

### 3.11 Skills (skills)

```sql
CREATE TABLE skills (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE,
    display_name TEXT NOT NULL,
    description TEXT,
    version TEXT NOT NULL DEFAULT '1.0.0',
    author TEXT,
    source TEXT CHECK (source IN ('builtin', 'marketplace', 'local')),
    file_path TEXT, -- 本地文件路径
    scope TEXT NOT NULL DEFAULT 'global' CHECK (scope IN ('global', 'project')),
    is_enabled BOOLEAN NOT NULL DEFAULT 0,
    prompt_template TEXT NOT NULL,
    parameters JSON, -- 参数定义
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_skills_scope ON skills(scope);
CREATE INDEX idx_skills_enabled ON skills(is_enabled);
```

### 3.12 工作区配置 (workspaces)

```sql
CREATE TABLE workspaces (
    id TEXT PRIMARY KEY NOT NULL,
    path TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    description TEXT,
    soul_md TEXT, -- soul.md 内容
    user_md TEXT, -- user.md 内容
    claude_md TEXT, -- claude.md 内容
    memory_md TEXT, -- memory.md 内容
    is_active BOOLEAN NOT NULL DEFAULT 0,
    onboarding_completed BOOLEAN NOT NULL DEFAULT 0,
    check_in_enabled BOOLEAN NOT NULL DEFAULT 0,
    last_check_in_at DATETIME,
    metadata JSON,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_workspaces_active ON workspaces(is_active);
```

### 3.13 会话历史检查点 (checkpoints)

```sql
CREATE TABLE checkpoints (
    id TEXT PRIMARY KEY NOT NULL,
    session_id TEXT NOT NULL REFERENCES chat_sessions(id) ON DELETE CASCADE,
    message_id TEXT NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    description TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_checkpoints_session ON checkpoints(session_id, created_at);
```

### 3.14 使用统计 (usage_stats)

```sql
CREATE TABLE usage_stats (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    date DATE NOT NULL UNIQUE,
    provider_id TEXT,
    model TEXT,
    input_tokens INTEGER NOT NULL DEFAULT 0,
    output_tokens INTEGER NOT NULL DEFAULT 0,
    total_tokens INTEGER NOT NULL DEFAULT 0,
    cost REAL NOT NULL DEFAULT 0,
    request_count INTEGER NOT NULL DEFAULT 0,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_usage_stats_date ON usage_stats(date);
CREATE INDEX idx_usage_stats_provider ON usage_stats(provider_id, date);
```

## 4. SQLx 迁移脚本

### 4.1 初始化迁移 (migrations/20250101000001_init.sql)

```sql
-- 启用外键约束
PRAGMA foreign_keys = ON;

-- 创建 settings 表
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- 创建 providers 表
CREATE TABLE IF NOT EXISTS providers (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    type TEXT NOT NULL CHECK (type IN ('anthropic', 'openai', 'openrouter', 'bedrock', 'vertex', 'custom')),
    api_key TEXT,
    endpoint TEXT,
    config JSON NOT NULL DEFAULT '{}',
    is_default BOOLEAN NOT NULL DEFAULT 0,
    is_enabled BOOLEAN NOT NULL DEFAULT 1,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- 创建 chat_sessions 表
CREATE TABLE IF NOT EXISTS chat_sessions (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL DEFAULT 'New Chat',
    mode TEXT NOT NULL DEFAULT 'code' CHECK (mode IN ('code', 'plan', 'ask')),
    provider_id TEXT REFERENCES providers(id) ON DELETE SET NULL,
    model TEXT,
    working_dir TEXT,
    system_prompt TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    archived BOOLEAN NOT NULL DEFAULT 0,
    metadata JSON NOT NULL DEFAULT '{}'
);

-- 创建 messages 表
CREATE TABLE IF NOT EXISTS messages (
    id TEXT PRIMARY KEY NOT NULL,
    session_id TEXT NOT NULL REFERENCES chat_sessions(id) ON DELETE CASCADE,
    parent_id TEXT REFERENCES messages(id) ON DELETE SET NULL,
    role TEXT NOT NULL CHECK (role IN ('user', 'assistant', 'system', 'tool')),
    content JSON NOT NULL,
    tokens_used INTEGER,
    cost REAL,
    model TEXT,
    provider_id TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    checkpoint BOOLEAN NOT NULL DEFAULT 0,
    metadata JSON NOT NULL DEFAULT '{}'
);

-- 创建 mcp_servers 表
CREATE TABLE IF NOT EXISTS mcp_servers (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    transport_type TEXT NOT NULL CHECK (transport_type IN ('stdio', 'sse', 'http')),
    command TEXT,
    args JSON,
    url TEXT,
    env_vars JSON,
    headers JSON,
    is_enabled BOOLEAN NOT NULL DEFAULT 1,
    status TEXT DEFAULT 'disconnected',
    status_message TEXT,
    tools JSON,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- 创建索引
CREATE INDEX idx_providers_type ON providers(type);
CREATE INDEX idx_providers_default ON providers(is_default) WHERE is_default = 1;
CREATE INDEX idx_chat_sessions_archived ON chat_sessions(archived);
CREATE INDEX idx_chat_sessions_updated ON chat_sessions(updated_at DESC);
CREATE INDEX idx_messages_session ON messages(session_id, created_at);
CREATE INDEX idx_messages_parent ON messages(parent_id);
```

### 4.2 后续迁移示例

```sql
-- migrations/20250102000001_add_bridge.sql
-- 添加 Bridge 相关表

CREATE TABLE bridge_bindings (
    id TEXT PRIMARY KEY NOT NULL,
    platform TEXT NOT NULL CHECK (platform IN ('telegram', 'discord', 'feishu', 'qq')),
    channel_id TEXT NOT NULL,
    channel_type TEXT NOT NULL CHECK (channel_type IN ('dm', 'group')),
    session_id TEXT REFERENCES chat_sessions(id) ON DELETE SET NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    last_activity_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    metadata JSON NOT NULL DEFAULT '{}',
    UNIQUE(platform, channel_id)
);

CREATE TABLE bridge_config (
    platform TEXT PRIMARY KEY CHECK (platform IN ('telegram', 'discord', 'feishu', 'qq')),
    is_enabled BOOLEAN NOT NULL DEFAULT 0,
    config JSON NOT NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);
```

## 5. Rust SQLx 模型定义

### 5.1 Provider 模型

```rust
use sqlx::FromRow;
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub provider_type: String,
    pub api_key: Option<String>,
    pub endpoint: Option<String>,
    pub config: serde_json::Value,
    pub is_default: bool,
    pub is_enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct ProviderConfig {
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub project_id: Option<String>,
    #[serde(default)]
    pub timeout_seconds: u64,
    #[serde(default)]
    pub extra_headers: std::collections::HashMap<String, String>,
}
```

### 5.2 ChatSession 模型

```rust
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct ChatSession {
    pub id: String,
    pub title: String,
    pub mode: SessionMode,
    pub provider_id: Option<String>,
    pub model: Option<String>,
    pub working_dir: Option<String>,
    pub system_prompt: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub archived: bool,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(rename_all = "snake_case")]
pub enum SessionMode {
    Code,
    Plan,
    Ask,
}
```

### 5.3 Message 模型

```rust
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub session_id: String,
    pub parent_id: Option<String>,
    pub role: MessageRole,
    pub content: serde_json::Value,
    pub tokens_used: Option<i32>,
    pub cost: Option<f64>,
    pub model: Option<String>,
    pub provider_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub checkpoint: bool,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(rename_all = "snake_case")]
pub enum MessageRole {
    User,
    Assistant,
    System,
    Tool,
}
```

## 6. 查询示例

### 6.1 获取会话消息列表

```rust
let messages = sqlx::query_as::<_, Message>(
    r#"
    SELECT * FROM messages 
    WHERE session_id = ? 
    ORDER BY created_at ASC
    "#
)
.bind(session_id)
.fetch_all(&pool)
.await?;
```

### 6.2 获取会话树形结构

```rust
let messages = sqlx::query_as::<_, Message>(
    r#"
    WITH RECURSIVE message_tree AS (
        -- 获取根消息
        SELECT *, 0 as depth
        FROM messages
        WHERE session_id = ? AND parent_id IS NULL
        
        UNION ALL
        
        -- 递归获取子消息
        SELECT m.*, mt.depth + 1
        FROM messages m
        INNER JOIN message_tree mt ON m.parent_id = mt.id
    )
    SELECT * FROM message_tree
    ORDER BY created_at ASC
    "#
)
.bind(session_id)
.fetch_all(&pool)
.await?;
```

### 6.3 更新消息成本

```rust
sqlx::query(
    r#"
    UPDATE messages 
    SET tokens_used = ?, cost = ?, metadata = json_set(metadata, '$.updated', true)
    WHERE id = ?
    "#
)
.bind(tokens)
.bind(cost)
.bind(message_id)
.execute(&pool)
.await?;
```

## 7. 性能优化

### 7.1 索引策略

- 高频查询字段: `session_id`, `created_at`, `updated_at`
- 外键字段: 自动创建索引
- 条件查询: `is_enabled`, `archived`, `status`
- 文本搜索: 使用 SQLite FTS5 扩展

### 7.2 WAL 模式配置

```rust
// 在连接初始化时设置
sqlx::query("PRAGMA journal_mode = WAL").execute(&pool).await?;
sqlx::query("PRAGMA synchronous = NORMAL").execute(&pool).await?;
sqlx::query("PRAGMA cache_size = -64000").execute(&pool).await?; // 64MB cache
```

### 7.3 批量操作

```rust
// 使用事务批量插入
let mut tx = pool.begin().await?;

for message in messages {
    sqlx::query("INSERT INTO messages ...")
        .bind(&message.id)
        .bind(&message.session_id)
        // ...
        .execute(&mut *tx)
        .await?;
}

tx.commit().await?;
```

---

*最后更新: 2025-03-15*
