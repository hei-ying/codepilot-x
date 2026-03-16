# CodePilotX API 设计

## 1. 概述

CodePilotX 使用 Tauri 的 Command 系统作为前后端通信机制。相比原 CodePilot 的 REST API，Tauri Commands 提供了：

- **类型安全**: 编译时类型检查
- **原生性能**: 直接函数调用，无 HTTP 开销
- **简化架构**: 无需独立的 API 服务器
- **事件推送**: 支持服务端主动向客户端推送事件

## 2. 通信机制

### 2.1 Commands (前端 → 后端)

前端通过 `invoke` 调用后端 Rust 函数:

```typescript
// 前端调用示例
import { invoke } from '@tauri-apps/api/core';

const session = await invoke('create_session', {
  payload: {
    title: 'New Chat',
    mode: 'code'
  }
});
```

```rust
// 后端定义示例
#[derive(Debug, Serialize, Deserialize)]
pub struct CreateSessionRequest {
    pub title: String,
    pub mode: SessionMode,
    pub provider_id: Option<String>,
}

#[tauri::command]
pub async fn create_session(
    state: State<AppState>,
    payload: CreateSessionRequest,
) -> Result<ChatSession, AppError> {
    let session = state.chat_service.create_session(payload).await?;
    Ok(session)
}
```

### 2.2 Events (后端 → 前端)

后端通过 `emit` 向前端推送事件:

```rust
// 后端发送事件
app.emit("message-stream", MessageStreamEvent {
    session_id: session_id.clone(),
    message_id: message.id.clone(),
    chunk: content,
    done: false,
});
```

```typescript
// 前端监听事件
import { listen } from '@tauri-apps/api/event';

const unlisten = await listen('message-stream', (event) => {
  const { session_id, message_id, chunk, done } = event.payload;
  // 更新 UI
});
```

## 3. Command 分类

### 3.1 会话管理 (chat)

| Command | 输入 | 输出 | 说明 |
|---------|------|------|------|
| `create_session` | `CreateSessionRequest` | `ChatSession` | 创建新会话 |
| `get_session` | `session_id: String` | `ChatSession` | 获取会话详情 |
| `list_sessions` | `ListSessionsRequest` | `Vec<ChatSession>` | 列出会话 |
| `update_session` | `UpdateSessionRequest` | `ChatSession` | 更新会话 |
| `delete_session` | `session_id: String` | `()` | 删除会话 |
| `archive_session` | `session_id: String` | `ChatSession` | 归档会话 |

#### 类型定义

```rust
#[derive(Debug, Deserialize)]
pub struct CreateSessionRequest {
    pub title: Option<String>,
    pub mode: Option<SessionMode>,
    pub provider_id: Option<String>,
    pub model: Option<String>,
    pub working_dir: Option<String>,
    pub system_prompt: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ListSessionsRequest {
    pub archived: Option<bool>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub search: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSessionRequest {
    pub id: String,
    pub title: Option<String>,
    pub mode: Option<SessionMode>,
    pub provider_id: Option<String>,
    pub model: Option<String>,
}
```

### 3.2 消息管理 (message)

| Command | 输入 | 输出 | 说明 |
|---------|------|------|------|
| `send_message` | `SendMessageRequest` | `StreamHandle` | 发送消息并获取流句柄 |
| `get_messages` | `GetMessagesRequest` | `Vec<Message>` | 获取会话消息 |
| `delete_message` | `message_id: String` | `()` | 删除消息 |
| `create_checkpoint` | `CreateCheckpointRequest` | `Checkpoint` | 创建检查点 |
| `rewind_to_checkpoint` | `checkpoint_id: String` | `ChatSession` | 回退到检查点 |

#### 类型定义

```rust
#[derive(Debug, Deserialize)]
pub struct SendMessageRequest {
    pub session_id: String,
    pub content: MessageContent,
    pub attachments: Option<Vec<Attachment>>,
    pub parent_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct StreamHandle {
    pub stream_id: String,
}

#[derive(Debug, Deserialize)]
pub struct GetMessagesRequest {
    pub session_id: String,
    pub before_id: Option<String>,
    pub limit: Option<i64>,
    pub include_tree: Option<bool>,
}
```

### 3.3 Provider 管理 (provider)

| Command | 输入 | 输出 | 说明 |
|---------|------|------|------|
| `list_providers` | `()` | `Vec<Provider>` | 列出所有 Provider |
| `get_provider` | `provider_id: String` | `Provider` | 获取 Provider |
| `create_provider` | `CreateProviderRequest` | `Provider` | 创建 Provider |
| `update_provider` | `UpdateProviderRequest` | `Provider` | 更新 Provider |
| `delete_provider` | `provider_id: String` | `()` | 删除 Provider |
| `test_provider` | `provider_id: String` | `ProviderTestResult` | 测试 Provider 连接 |
| `list_models` | `provider_id: String` | `Vec<Model>` | 列出可用模型 |

#### 类型定义

```rust
#[derive(Debug, Deserialize)]
pub struct CreateProviderRequest {
    pub name: String,
    pub provider_type: ProviderType,
    pub api_key: Option<String>,
    pub endpoint: Option<String>,
    pub config: Option<ProviderConfig>,
    pub is_default: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct ProviderTestResult {
    pub success: bool,
    pub message: String,
    pub latency_ms: u64,
}

#[derive(Debug, Serialize)]
pub struct Model {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub max_tokens: Option<i32>,
    pub supports_vision: bool,
    pub supports_tools: bool,
}
```

### 3.4 MCP 管理 (mcp)

| Command | 输入 | 输出 | 说明 |
|---------|------|------|------|
| `list_mcp_servers` | `()` | `Vec<MCPServer>` | 列出 MCP 服务器 |
| `create_mcp_server` | `CreateMCPServerRequest` | `MCPServer` | 创建 MCP 服务器配置 |
| `update_mcp_server` | `UpdateMCPServerRequest` | `MCPServer` | 更新配置 |
| `delete_mcp_server` | `server_id: String` | `()` | 删除服务器配置 |
| `connect_mcp_server` | `server_id: String` | `MCPServer` | 连接服务器 |
| `disconnect_mcp_server` | `server_id: String` | `MCPServer` | 断开连接 |
| `list_mcp_tools` | `server_id: String` | `Vec<MCPTool>` | 列出服务器工具 |
| `call_mcp_tool` | `CallMCPToolRequest` | `MCPToolResult` | 调用工具 |

#### 类型定义

```rust
#[derive(Debug, Deserialize)]
pub struct CreateMCPServerRequest {
    pub name: String,
    pub transport_type: TransportType,
    pub command: Option<String>,
    pub args: Option<Vec<String>>,
    pub url: Option<String>,
    pub env_vars: Option<HashMap<String, String>>,
    pub headers: Option<HashMap<String, String>>,
}

#[derive(Debug, Deserialize)]
pub struct CallMCPToolRequest {
    pub server_id: String,
    pub tool_name: String,
    pub arguments: serde_json::Value,
}

#[derive(Debug, Serialize)]
pub struct MCPTool {
    pub name: String,
    pub description: Option<String>,
    pub input_schema: serde_json::Value,
}

#[derive(Debug, Serialize)]
pub struct MCPToolResult {
    pub success: bool,
    pub content: serde_json::Value,
    pub error: Option<String>,
}
```

### 3.5 Bridge 管理 (bridge)

| Command | 输入 | 输出 | 说明 |
|---------|------|------|------|
| `get_bridge_status` | `()` | `BridgeStatus` | 获取 Bridge 状态 |
| `start_bridge` | `()` | `BridgeStatus` | 启动 Bridge 服务 |
| `stop_bridge` | `()` | `BridgeStatus` | 停止 Bridge 服务 |
| `get_bridge_config` | `platform: String` | `BridgeConfig` | 获取平台配置 |
| `update_bridge_config` | `UpdateBridgeConfigRequest` | `BridgeConfig` | 更新配置 |
| `list_bridge_bindings` | `()` | `Vec<BridgeBinding>` | 列出频道绑定 |
| `create_bridge_binding` | `CreateBindingRequest` | `BridgeBinding` | 创建绑定 |
| `delete_bridge_binding` | `binding_id: String` | `()` | 删除绑定 |

#### 类型定义

```rust
#[derive(Debug, Serialize)]
pub struct BridgeStatus {
    pub is_running: bool,
    pub adapters: Vec<AdapterStatus>,
    pub active_bindings: i32,
    pub last_message_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct AdapterStatus {
    pub platform: Platform,
    pub is_enabled: bool,
    pub is_connected: bool,
    pub error: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateBridgeConfigRequest {
    pub platform: Platform,
    pub is_enabled: bool,
    pub config: serde_json::Value,
}

#[derive(Debug, Deserialize)]
pub struct CreateBindingRequest {
    pub platform: Platform,
    pub channel_id: String,
    pub channel_type: ChannelType,
    pub session_id: Option<String>,
}
```

### 3.6 Skills 管理 (skills)

| Command | 输入 | 输出 | 说明 |
|---------|------|------|------|
| `list_skills` | `ListSkillsRequest` | `Vec<Skill>` | 列出技能 |
| `get_skill` | `skill_id: String` | `Skill` | 获取技能详情 |
| `create_skill` | `CreateSkillRequest` | `Skill` | 创建技能 |
| `update_skill` | `UpdateSkillRequest` | `Skill` | 更新技能 |
| `delete_skill` | `skill_id: String` | `()` | 删除技能 |
| `enable_skill` | `EnableSkillRequest` | `Skill` | 启用/禁用技能 |
| `invoke_skill` | `InvokeSkillRequest` | `String` | 调用技能生成 Prompt |

#### 类型定义

```rust
#[derive(Debug, Deserialize)]
pub struct ListSkillsRequest {
    pub scope: Option<SkillScope>,
    pub enabled_only: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSkillRequest {
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
    pub scope: SkillScope,
    pub prompt_template: String,
    pub parameters: Option<Vec<SkillParameter>>,
}

#[derive(Debug, Deserialize)]
pub struct InvokeSkillRequest {
    pub skill_id: String,
    pub parameters: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct SkillParameter {
    pub name: String,
    pub param_type: String,
    pub description: Option<String>,
    pub default: Option<serde_json::Value>,
    pub required: bool,
}
```

### 3.7 工作区管理 (workspace)

| Command | 输入 | 输出 | 说明 |
|---------|------|------|------|
| `list_workspaces` | `()` | `Vec<Workspace>` | 列出工作区 |
| `get_workspace` | `workspace_id: String` | `Workspace` | 获取工作区 |
| `create_workspace` | `CreateWorkspaceRequest` | `Workspace` | 创建工作区 |
| `update_workspace` | `UpdateWorkspaceRequest` | `Workspace` | 更新工作区 |
| `delete_workspace` | `workspace_id: String` | `()` | 删除工作区 |
| `set_active_workspace` | `workspace_id: String` | `Workspace` | 设置活跃工作区 |
| `get_workspace_files` | `GetFilesRequest` | `FileTree` | 获取文件列表 |
| `read_file` | `path: String` | `FileContent` | 读取文件 |
| `write_file` | `WriteFileRequest` | `FileContent` | 写入文件 |

#### 类型定义

```rust
#[derive(Debug, Deserialize)]
pub struct CreateWorkspaceRequest {
    pub path: String,
    pub name: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct FileTree {
    pub path: String,
    pub name: String,
    pub is_directory: bool,
    pub children: Option<Vec<FileTree>>,
}

#[derive(Debug, Serialize)]
pub struct FileContent {
    pub path: String,
    pub content: String,
    pub encoding: String,
    pub size: i64,
    pub modified_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct WriteFileRequest {
    pub path: String,
    pub content: String,
    pub encoding: Option<String>,
}
```

### 3.8 设置管理 (settings)

| Command | 输入 | 输出 | 说明 |
|---------|------|------|------|
| `get_settings` | `()` | `Settings` | 获取所有设置 |
| `get_setting` | `key: String` | `Option<String>` | 获取单个设置 |
| `set_setting` | `SetSettingRequest` | `()` | 设置配置项 |
| `reset_settings` | `()` | `()` | 重置所有设置 |

#### 类型定义

```rust
#[derive(Debug, Serialize)]
pub struct Settings {
    pub theme: String,
    pub language: String,
    pub default_provider_id: Option<String>,
    pub default_model: Option<String>,
    pub workspace_path: Option<String>,
    pub bridge_enabled: bool,
    pub auto_start_bridge: bool,
    pub custom: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct SetSettingRequest {
    pub key: String,
    pub value: serde_json::Value,
}
```

### 3.9 媒体生成 (media)

| Command | 输入 | 输出 | 说明 |
|---------|------|------|------|
| `generate_image` | `GenerateImageRequest` | `MediaGeneration` | 生成图片 |
| `create_image_job` | `CreateImageJobRequest` | `ImageJob` | 创建批量任务 |
| `list_generations` | `ListGenerationsRequest` | `Vec<MediaGeneration>` | 列出生成记录 |
| `delete_generation` | `generation_id: String` | `()` | 删除生成记录 |
| `tag_generation` | `TagGenerationRequest` | `MediaGeneration` | 添加标签 |

#### 类型定义

```rust
#[derive(Debug, Deserialize)]
pub struct GenerateImageRequest {
    pub prompt: String,
    pub provider: String,
    pub model: Option<String>,
    pub negative_prompt: Option<String>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub seed: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct MediaGeneration {
    pub id: String,
    pub prompt: String,
    pub provider: String,
    pub model: String,
    pub file_path: String,
    pub file_type: String,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub created_at: DateTime<Utc>,
}
```

## 4. Event 定义

### 4.1 消息流事件

```rust
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "payload")]
pub enum MessageEvent {
    #[serde(rename = "stream")]
    Stream {
        session_id: String,
        message_id: String,
        chunk: String,
        done: bool,
    },
    #[serde(rename = "tool_call")]
    ToolCall {
        session_id: String,
        message_id: String,
        tool_call: ToolCall,
    },
    #[serde(rename = "tool_result")]
    ToolResult {
        session_id: String,
        message_id: String,
        tool_call_id: String,
        result: serde_json::Value,
    },
    #[serde(rename = "error")]
    Error {
        session_id: String,
        error: String,
    },
}
```

### 4.2 Bridge 事件

```rust
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "payload")]
pub enum BridgeEvent {
    #[serde(rename = "message")]
    Message {
        platform: Platform,
        channel_id: String,
        content: String,
        sender: SenderInfo,
    },
    #[serde(rename = "status_change")]
    StatusChange {
        platform: Platform,
        is_connected: bool,
    },
    #[serde(rename = "binding_created")]
    BindingCreated {
        binding: BridgeBinding,
    },
}
```

### 4.3 文件系统事件

```rust
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "payload")]
pub enum FileSystemEvent {
    #[serde(rename = "created")]
    Created { path: String, is_directory: bool },
    #[serde(rename = "modified")]
    Modified { path: String },
    #[serde(rename = "deleted")]
    Deleted { path: String },
    #[serde(rename = "renamed")]
    Renamed { old_path: String, new_path: String },
}
```

## 5. 错误处理

### 5.1 错误类型定义

```rust
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("AI Provider error: {0}")]
    AIProvider(String),
    
    #[error("MCP error: {0}")]
    MCP(String),
    
    #[error("Bridge error: {0}")]
    Bridge(String),
    
    #[error("Validation error: {0}")]
    Validation(String),
    
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Unknown error: {0}")]
    Unknown(String),
}

impl Serialize for AppError {
    fn serialize<S>(&self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("AppError", 2)?;
        state.serialize_field("code", &self.code())?;
        state.serialize_field("message", &self.to_string())?;
        state.end()
    }
}
```

### 5.2 前端错误处理

```typescript
// 前端错误类型
type AppError = {
  code: string;
  message: string;
};

// 调用包装器
async function invokeCommand<T>(cmd: string, args?: unknown): Promise<T> {
  try {
    return await invoke<T>(cmd, args);
  } catch (error) {
    const appError = error as AppError;
    // 统一错误处理
    console.error(`Command ${cmd} failed:`, appError);
    throw appError;
  }
}
```

## 6. 前端 Hook 封装

### 6.1 使用示例

```typescript
// hooks/useChat.ts
import { useCallback, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export function useChat() {
  const [sessions, setSessions] = useState<ChatSession[]>([]);
  
  const createSession = useCallback(async (data: CreateSessionData) => {
    const session = await invoke<ChatSession>('create_session', { payload: data });
    setSessions(prev => [session, ...prev]);
    return session;
  }, []);
  
  const sendMessage = useCallback(async (sessionId: string, content: string) => {
    const handle = await invoke<StreamHandle>('send_message', {
      payload: { session_id: sessionId, content: { type: 'text', text: content } }
    });
    
    // 监听流事件
    const unlisten = await listen('message-stream', (event) => {
      const { chunk, done } = event.payload;
      // 更新消息内容
      if (done) {
        unlisten();
      }
    });
    
    return handle;
  }, []);
  
  return { sessions, createSession, sendMessage };
}
```

## 7. Command 注册

```rust
// main.rs
fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            // Chat
            commands::chat::create_session,
            commands::chat::get_session,
            commands::chat::list_sessions,
            commands::chat::update_session,
            commands::chat::delete_session,
            
            // Message
            commands::message::send_message,
            commands::message::get_messages,
            commands::message::delete_message,
            
            // Provider
            commands::provider::list_providers,
            commands::provider::create_provider,
            commands::provider::test_provider,
            commands::provider::list_models,
            
            // MCP
            commands::mcp::list_mcp_servers,
            commands::mcp::create_mcp_server,
            commands::mcp::call_mcp_tool,
            
            // Bridge
            commands::bridge::get_bridge_status,
            commands::bridge::start_bridge,
            commands::bridge::stop_bridge,
            
            // Skills
            commands::skills::list_skills,
            commands::skills::invoke_skill,
            
            // Workspace
            commands::workspace::list_workspaces,
            commands::workspace::read_file,
            
            // Settings
            commands::settings::get_settings,
            commands::settings::set_setting,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

---

*最后更新: 2025-03-15*
