# CodePilotX 组件结构设计

## 1. 概述

CodePilotX 采用分层组件架构，结合 Rust 后端服务和 React 前端 UI。本文档描述各模块的详细组件结构和职责。

## 2. Rust 后端组件

### 2.1 核心层 (core)

```
src-tauri/src/core/
├── mod.rs              # 模块导出
├── config.rs           # 配置管理
├── state.rs            # 应用状态
├── events.rs           # 事件系统
└── error.rs            # 错误定义
```

#### config.rs
```rust
pub struct ConfigManager {
    config_dir: PathBuf,
    data_dir: PathBuf,
    cache: RwLock<HashMap<String, Value>>,
}

impl ConfigManager {
    pub fn new() -> Result<Self>;
    pub fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>>;
    pub fn set<T: Serialize>(&self, key: &str, value: T) -> Result<()>;
    pub fn get_data_dir(&self) -> &Path;
    pub fn get_config_dir(&self) -> &Path;
}
```

#### state.rs
```rust
pub struct AppState {
    pub db: DatabasePool,
    pub config: Arc<ConfigManager>,
    pub ai_service: Arc<AIService>,
    pub mcp_service: Arc<MCPService>,
    pub bridge_service: Arc<BridgeService>,
    pub skill_service: Arc<SkillService>,
    pub workspace_service: Arc<WorkspaceService>,
    pub event_bus: EventBus,
}

impl AppState {
    pub async fn new() -> Result<Self>;
}
```

#### events.rs
```rust
pub struct EventBus {
    sender: broadcast::Sender<AppEvent>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "event_type")]
pub enum AppEvent {
    MessageStream(MessageStreamEvent),
    BridgeMessage(BridgeMessageEvent),
    FileSystem(FileSystemEvent),
    SessionUpdate(SessionUpdateEvent),
}

impl EventBus {
    pub fn subscribe(&self) -> broadcast::Receiver<AppEvent>;
    pub fn emit(&self, event: AppEvent);
}
```

### 2.2 AI 模块 (ai)

```
src-tauri/src/ai/
├── mod.rs
├── provider.rs           # Provider Trait 定义
├── conversation.rs       # 对话管理
├── stream.rs             # 流处理
└── providers/
    ├── mod.rs
    ├── anthropic.rs      # Anthropic Provider
    ├── openai.rs         # OpenAI Provider
    ├── openrouter.rs     # OpenRouter Provider
    └── bedrock.rs        # AWS Bedrock Provider
```

#### provider.rs
```rust
#[async_trait]
pub trait AIProvider: Send + Sync {
    fn name(&self) -> &str;
    fn supports_streaming(&self) -> bool;
    fn supports_tools(&self) -> bool;
    fn supports_vision(&self) -> bool;
    
    async fn chat(
        &self,
        request: ChatRequest,
    ) -> Result<ChatStream>;
    
    async fn models(&self,
    ) -> Result<Vec<Model>>;
}

pub struct ChatRequest {
    pub messages: Vec<Message>,
    pub model: String,
    pub temperature: Option<f32>,
    pub max_tokens: Option<i32>,
    pub tools: Option<Vec<Tool>>,
    pub stream: bool,
}

pub type ChatStream = Pin<Box<dyn Stream<Item = Result<ChatChunk>> + Send>>;

pub struct ChatChunk {
    pub content: Option<String>,
    pub tool_calls: Option<Vec<ToolCall>>,
    pub usage: Option<TokenUsage>,
    pub is_finished: bool,
}
```

#### conversation.rs
```rust
pub struct ConversationManager {
    db: DatabasePool,
    active_streams: Arc<DashMap<String, AbortHandle>>,
}

impl ConversationManager {
    pub async fn create_conversation(
        &self,
        config: ConversationConfig,
    ) -> Result<Conversation>;
    
    pub async fn send_message(
        &self,
        conversation_id: &str,
        content: MessageContent,
        event_bus: &EventBus,
    ) -> Result<Message>;
    
    pub async fn rewind_to_checkpoint(
        &self,
        conversation_id: &str,
        message_id: &str,
    ) -> Result<Conversation>;
    
    pub async fn stop_stream(
        &self,
        stream_id: &str,
    ) -> Result<()>;
}
```

### 2.3 MCP 模块 (mcp)

```
src-tauri/src/mcp/
├── mod.rs
├── client.rs             # MCP Client
├── server.rs             # Server 管理
├── tools.rs              # 工具管理
└── transport.rs          # 传输层实现
```

#### client.rs
```rust
pub struct MCPClient {
    servers: Arc<RwLock<HashMap<String, ServerConnection>>>,
    tool_registry: Arc<ToolRegistry>,
}

pub struct ServerConnection {
    pub id: String,
    pub config: MCPServerConfig,
    pub transport: Box<dyn Transport>,
    pub client: Option<rmcp::Client>,
    pub status: ConnectionStatus,
    pub tools: Vec<Tool>,
}

impl MCPClient {
    pub async fn connect(
        &self,
        config: MCPServerConfig,
    ) -> Result<ServerConnection>;
    
    pub async fn disconnect(
        &self,
        server_id: &str,
    ) -> Result<()>;
    
    pub async fn list_tools(
        &self,
        server_id: Option<&str>,
    ) -> Result<Vec<Tool>>;
    
    pub async fn call_tool(
        &self,
        server_id: &str,
        tool_name: &str,
        arguments: Value,
    ) -> Result<ToolResult>;
}
```

#### transport.rs
```rust
#[async_trait]
pub trait Transport: Send + Sync {
    async fn connect(&mut self,
    ) -> Result<()>;
    
    async fn disconnect(&mut self,
    ) -> Result<()>;
    
    async fn send(
        &self,
        message: JsonRpcMessage,
    ) -> Result<()>;
    
    fn receive(
        &self,
    ) -> mpsc::Receiver<JsonRpcMessage>;
    
    fn is_connected(&self,
    ) -> bool;
}

pub struct StdioTransport {
    process: Child,
    stdin: ChildStdin,
    receiver: mpsc::Receiver<JsonRpcMessage>,
}

pub struct SseTransport {
    client: reqwest::Client,
    url: String,
    event_source: Option<EventSource>,
}
```

### 2.4 Bridge 模块 (bridge)

```
src-tauri/src/bridge/
├── mod.rs
├── manager.rs            # Bridge 管理器
├── router.rs             # 消息路由
├── session.rs            # 会话绑定
├── delivery.rs           # 消息投递
└── adapters/
    ├── mod.rs            # 适配器 Trait
    ├── telegram.rs       # Telegram 适配器
    ├── discord.rs        # Discord 适配器
    ├── feishu.rs         # 飞书适配器
    └── qq.rs             # QQ 适配器
```

#### manager.rs
```rust
pub struct BridgeManager {
    config: BridgeConfig,
    adapters: HashMap<Platform, Box<dyn BridgeAdapter>>,
    bindings: Arc<RwLock<HashMap<String, SessionBinding>>>,
    is_running: AtomicBool,
}

impl BridgeManager {
    pub async fn start(
        &mut self,
    ) -> Result<()>;
    
    pub async fn stop(
        &mut self,
    ) -> Result<()>;
    
    pub fn status(&self,
    ) -> BridgeStatus;
    
    pub async fn create_binding(
        &self,
        platform: Platform,
        channel_id: String,
        session_id: Option<String>,
    ) -> Result<SessionBinding>;
}
```

#### adapters/mod.rs
```rust
#[async_trait]
pub trait BridgeAdapter: Send + Sync {
    fn platform(&self,
    ) -> Platform;
    
    async fn start(
        &mut self,
        event_tx: mpsc::Sender<BridgeEvent>,
    ) -> Result<()>;
    
    async fn stop(
        &mut self,
    ) -> Result<()>;
    
    async fn send_message(
        &self,
        channel_id: &str,
        message: OutgoingMessage,
    ) -> Result<()>;
    
    fn is_connected(&self,
    ) -> bool;
}

pub struct IncomingMessage {
    pub platform: Platform,
    pub channel_id: String,
    pub channel_type: ChannelType,
    pub sender_id: String,
    pub sender_name: String,
    pub content: String,
    pub attachments: Vec<Attachment>,
    pub timestamp: DateTime<Utc>,
}

pub struct OutgoingMessage {
    pub content: String,
    pub format: MessageFormat,
    pub buttons: Option<Vec<Button>>,
}
```

### 2.5 Skills 模块 (skills)

```
src-tauri/src/skills/
├── mod.rs
├── engine.rs             # 技能引擎
├── registry.rs           # 技能注册表
├── types.rs              # 类型定义
└── loader.rs             # 技能加载器
```

#### engine.rs
```rust
pub struct SkillEngine {
    registry: Arc<SkillRegistry>,
    template_engine: Handlebars<'>static>,
}

impl SkillEngine {
    pub async fn invoke(
        &self,
        skill_id: &str,
        parameters: HashMap<String, Value>,
        context: SkillContext,
    ) -> Result<String> {
        let skill = self.registry.get(skill_id).await?;
        let rendered = self.template_engine.render_template(
            &skill.prompt_template,
            &parameters,
        )?;
        Ok(rendered)
    }
    
    pub async fn list_available_skills(
        &self,
        context: &SkillContext,
    ) -> Result<Vec<Skill>> {
        // 根据上下文筛选可用技能
    }
}
```

#### registry.rs
```rust
pub struct SkillRegistry {
    db: DatabasePool,
    skills: Arc<RwLock<HashMap<String, Skill>>>,
    builtin_skills: Vec<Skill>,
}

impl SkillRegistry {
    pub async fn load_builtin_skills(
        &self,
    ) -> Result<()>;
    
    pub async fn load_from_marketplace(
        &self,
        skill_id: &str,
    ) -> Result<Skill>;
    
    pub async fn load_from_file(
        &self,
        path: &Path,
    ) -> Result<Skill>;
    
    pub async fn enable_skill(
        &self,
        skill_id: &str,
    ) -> Result<()>;
    
    pub async fn disable_skill(
        &self,
        skill_id: &str,
    ) -> Result<()>;
}
```

### 2.6 数据库模块 (db)

```
src-tauri/src/db/
├── mod.rs
├── connection.rs         # 连接管理
├── migrations.rs         # 迁移脚本
└── repositories/
    ├── mod.rs
    ├── chat.rs           # 会话仓库
    ├── message.rs        # 消息仓库
    └── settings.rs       # 设置仓库
```

#### repositories/chat.rs
```rust
pub struct ChatRepository {
    pool: DatabasePool,
}

impl ChatRepository {
    pub async fn create(
        &self,
        session: &ChatSession,
    ) -> Result<()>;
    
    pub async fn find_by_id(
        &self,
        id: &str,
    ) -> Result<Option<ChatSession>>;
    
    pub async fn list(
        &self,
        filter: SessionFilter,
    ) -> Result<Vec<ChatSession>>;
    
    pub async fn update(
        &self,
        id: &str,
        updates: SessionUpdates,
    ) -> Result<()>;
    
    pub async fn delete(
        &self,
        id: &str,
    ) -> Result<()>;
}
```

### 2.7 工作区模块 (workspace)

```
src-tauri/src/workspace/
├── mod.rs
├── manager.rs            # 工作区管理
├── files.rs              # 文件操作
└── watcher.rs            # 文件监听
```

## 3. 前端组件

### 3.1 组件层次结构

```
src/
├── components/
│   ├── ui/               # 基础 UI 组件
│   │   ├── Button.tsx
│   │   ├── Input.tsx
│   │   ├── Dialog.tsx
│   │   ├── Dropdown.tsx
│   │   ├── Tabs.tsx
│   │   ├── Card.tsx
│   │   ├── Avatar.tsx
│   │   └── Tooltip.tsx
│   ├── layout/           # 布局组件
│   │   ├── AppShell.tsx       # 应用外壳
│   │   ├── Sidebar.tsx        # 侧边栏
│   │   ├── Header.tsx         # 顶部栏
│   │   ├── ChatListPanel.tsx  # 会话列表面板
│   │   └── SplitPane.tsx      # 分屏容器
│   ├── chat/             # 聊天组件
│   │   ├── ChatContainer.tsx      # 聊天容器
│   │   ├── MessageList.tsx        # 消息列表
│   │   ├── MessageItem.tsx        # 单条消息
│   │   ├── MessageInput.tsx       # 消息输入
│   │   ├── CodeBlock.tsx          # 代码块
│   │   ├── ThinkingBlock.tsx      # 思考块
│   │   ├── ToolCallBlock.tsx      # 工具调用
│   │   ├── ArtifactViewer.tsx     # Artifact 查看器
│   │   └── CheckpointSelector.tsx # 检查点选择器
│   ├── settings/         # 设置组件
│   │   ├── SettingsPanel.tsx
│   │   ├── ProviderSettings.tsx
│   │   ├── MCPSettings.tsx
│   │   ├── BridgeSettings.tsx
│   │   ├── SkillSettings.tsx
│   │   └── AppearanceSettings.tsx
│   ├── mcp/              # MCP 组件
│   │   ├── MCPServerList.tsx
│   │   ├── MCPServerCard.tsx
│   │   ├── MCPToolList.tsx
│   │   └── MCPConfigEditor.tsx
│   ├── bridge/           # Bridge 组件
│   │   ├── BridgeStatus.tsx
│   │   ├── BridgeConfig.tsx
│   │   ├── BindingList.tsx
│   │   └── PlatformAdapter.tsx
│   ├── skills/           # Skills 组件
│   │   ├── SkillMarketplace.tsx
│   │   ├── SkillCard.tsx
│   │   ├── SkillEditor.tsx
│   │   └── SkillTrigger.tsx
│   ├── files/            # 文件组件
│   │   ├── FileTree.tsx
│   │   ├── FilePreview.tsx
│   │   ├── FileTabs.tsx
│   │   └── Breadcrumb.tsx
│   └── gallery/          # 画廊组件
│       ├── GalleryGrid.tsx
│       ├── GalleryItem.tsx
│       └── FilterBar.tsx
├── hooks/                # React Hooks
│   ├── useChat.ts
│   ├── useMessage.ts
│   ├── useProvider.ts
│   ├── useMCP.ts
│   ├── useBridge.ts
│   ├── useSkills.ts
│   ├── useWorkspace.ts
│   ├── useSettings.ts
│   ├── useStream.ts
│   └── useTauriEvent.ts
├── stores/               # Zustand Stores
│   ├── chatStore.ts
│   ├── providerStore.ts
│   ├── mcpStore.ts
│   ├── bridgeStore.ts
│   ├── skillStore.ts
│   ├── workspaceStore.ts
│   ├── settingsStore.ts
│   └── uiStore.ts
├── types/                # TypeScript 类型
│   ├── chat.ts
│   ├── provider.ts
│   ├── mcp.ts
│   ├── bridge.ts
│   ├── skills.ts
│   └── index.ts
└── utils/                # 工具函数
    ├── tauri.ts
    ├── markdown.ts
    ├── format.ts
    └── validation.ts
```

### 3.2 关键组件详解

#### AppShell.tsx
```typescript
interface AppShellProps {
  children: React.ReactNode;
}

export function AppShell({ children }: AppShellProps) {
  const [sidebarOpen, setSidebarOpen] = useState(true);
  const activeSession = useChatStore(state => state.activeSession);
  
  return (
    <div className="flex h-screen bg-background">
      <Sidebar 
        isOpen={sidebarOpen}
        onToggle={() => setSidebarOpen(!sidebarOpen)}
      />
      <main className="flex-1 flex flex-col min-w-0">
        <Header 
          session={activeSession}
          sidebarOpen={sidebarOpen}
        />
        <div className="flex-1 overflow-hidden">
          {children}
        </div>
      </main>
    </div>
  );
}
```

#### ChatContainer.tsx
```typescript
interface ChatContainerProps {
  sessionId: string;
  splitMode?: boolean;
}

export function ChatContainer({ sessionId, splitMode }: ChatContainerProps) {
  const { session, messages, sendMessage, isStreaming } = useChat(sessionId);
  const [input, setInput] = useState('');
  
  const handleSend = async () => {
    if (!input.trim() || isStreaming) return;
    await sendMessage(input);
    setInput('');
  };
  
  return (
    <div className={cn(
      "flex flex-col h-full",
      splitMode && "border-r"
    )}>
      <ChatHeader session={session} />
      <MessageList 
        messages={messages}
        onCheckpointSelect={handleRewind}
      />
      <MessageInput
        value={input}
        onChange={setInput}
        onSend={handleSend}
        isStreaming={isStreaming}
        onStop={() => session.stopStream()}
      />
    </div>
  );
}
```

#### MessageItem.tsx
```typescript
interface MessageItemProps {
  message: Message;
  isLast: boolean;
  onBranch?: (messageId: string) => void;
}

export function MessageItem({ message, isLast, onBranch }: MessageItemProps) {
  const isUser = message.role === 'user';
  
  return (
    <div className={cn(
      "group py-4 px-4",
      isUser ? "bg-user" : "bg-assistant"
    )}>
      <div className="flex gap-4 max-w-4xl mx-auto">
        <Avatar role={message.role} />
        <div className="flex-1 min-w-0">
          <MessageHeader 
            role={message.role}
            timestamp={message.createdAt}
            model={message.model}
          />
          <MessageContent content={message.content} />
          {message.toolCalls && (
            <ToolCallList calls={message.toolCalls} />
          )}
          <MessageActions
            message={message}
            onCopy={() => copyToClipboard(message)}
            onBranch={() => onBranch?.(message.id)}
          />
        </div>
      </div>
    </div>
  );
}
```

### 3.3 Store 设计

#### chatStore.ts
```typescript
interface ChatState {
  sessions: ChatSession[];
  activeSessionId: string | null;
  messages: Record<string, Message[]>;
  isLoading: boolean;
  streamingMessageId: string | null;
  
  // Actions
  loadSessions: () => Promise<void>;
  createSession: (data: CreateSessionData) => Promise<ChatSession>;
  setActiveSession: (id: string | null) => void;
  sendMessage: (sessionId: string, content: string) => Promise<void>;
  deleteSession: (id: string) => Promise<void>;
  archiveSession: (id: string) => Promise<void>;
  rewindToCheckpoint: (messageId: string) => Promise<void>;
}

export const useChatStore = create<ChatState>((set, get) => ({
  sessions: [],
  activeSessionId: null,
  messages: {},
  isLoading: false,
  streamingMessageId: null,
  
  loadSessions: async () => {
    const sessions = await invoke<ChatSession[]>('list_sessions', {
      payload: { archived: false }
    });
    set({ sessions });
  },
  
  sendMessage: async (sessionId, content) => {
    set({ isLoading: true });
    
    // 先添加用户消息到本地
    const userMessage: Message = {
      id: nanoid(),
      sessionId,
      role: 'user',
      content: { type: 'text', text: content },
      createdAt: new Date(),
    };
    
    set(state => ({
      messages: {
        ...state.messages,
        [sessionId]: [...(state.messages[sessionId] || []), userMessage]
      }
    }));
    
    // 调用后端
    const handle = await invoke<StreamHandle>('send_message', {
      payload: { session_id: sessionId, content: userMessage.content }
    });
    
    // 监听流事件
    const unlisten = await listen('message-stream', (event) => {
      const { chunk, done, message_id } = event.payload;
      
      if (done) {
        set({ isLoading: false, streamingMessageId: null });
        unlisten();
        return;
      }
      
      set(state => {
        const messages = state.messages[sessionId] || [];
        const lastMessage = messages[messages.length - 1];
        
        if (lastMessage?.role === 'assistant' && lastMessage.id === message_id) {
          // 追加到现有消息
          lastMessage.content.text += chunk;
        } else {
          // 创建新消息
          messages.push({
            id: message_id,
            sessionId,
            role: 'assistant',
            content: { type: 'text', text: chunk },
            createdAt: new Date(),
          });
        }
        
        return {
          messages: { ...state.messages, [sessionId]: messages },
          streamingMessageId: message_id
        };
      });
    });
  },
  // ...
}));
```

## 4. 模块依赖图

```
┌─────────────────────────────────────────────────────────────────┐
│                          Frontend (React)                        │
│  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐             │
│  │  Chat   │  │Settings │  │  Files  │  │ Bridge  │             │
│  │ Store   │  │ Store   │  │ Store   │  │ Store   │             │
│  └────┬────┘  └────┬────┘  └────┬────┘  └────┬────┘             │
│       └─────────────┴─────────────┴─────────────┘                │
│                         │                                       │
│                    invoke/listen                                │
└─────────────────────────┬───────────────────────────────────────┘
                          │
┌─────────────────────────┼───────────────────────────────────────┐
│                         │         Backend (Rust)                │
│  ┌──────────────────────┴──────────────────────┐                │
│  │              Commands Layer                  │                │
│  └──────────────────────┬──────────────────────┘                │
│                         │                                       │
│  ┌──────────┬───────────┼───────────┬──────────┐                │
│  │          │           │           │          │                │
│  ▼          ▼           ▼           ▼          ▼                │
│ ┌────┐  ┌──────┐   ┌──────┐   ┌────────┐  ┌────────┐          │
│ │ AI │  │ MCP  │   │Bridge│   │ Skills │  │Workspace│          │
│ │Svc │  │ Svc  │   │ Svc  │   │  Svc   │  │  Svc   │          │
│ └──┬─┘  └──┬───┘   └──┬───┘   └───┬────┘  └───┬────┘          │
│    │       │          │           │           │                │
│    └───────┴──────────┴───────────┴───────────┘                │
│                        │                                        │
│  ┌─────────────────────┴─────────────────────┐                  │
│  │              Data Layer                    │                  │
│  │  ┌──────┐  ┌──────┐  ┌──────┐  ┌────────┐ │                  │
│  │  │SQLite│  │Config│  │ File │  │ Event  │ │                  │
│  │  │ SQLx │  │Manager│  │System│  │  Bus   │ │                  │
│  │  └──────┘  └──────┘  └──────┘  └────────┘ │                  │
│  └────────────────────────────────────────────┘                  │
└─────────────────────────────────────────────────────────────────┘
```

## 5. 服务初始化顺序

```rust
pub async fn initialize_app() -> Result<AppState> {
    // 1. 配置管理器
    let config = Arc::new(ConfigManager::new()?);
    
    // 2. 数据库连接
    let db = DatabasePool::connect(config.get_data_dir()).await?;
    
    // 3. 运行迁移
    sqlx::migrate!("./migrations").run(&db).await?;
    
    // 4. 事件总线
    let event_bus = EventBus::new();
    
    // 5. AI 服务
    let ai_service = Arc::new(AIService::new(db.clone()).await?);
    
    // 6. MCP 服务
    let mcp_service = Arc::new(MCPService::new(db.clone()).await?);
    
    // 7. Bridge 服务
    let bridge_service = Arc::new(BridgeService::new(db.clone()).await?);
    
    // 8. Skills 服务
    let skill_service = Arc::new(SkillService::new(db.clone()).await?);
    
    // 9. 工作区服务
    let workspace_service = Arc::new(WorkspaceService::new(db.clone()).await?);
    
    Ok(AppState {
        db,
        config,
        ai_service,
        mcp_service,
        bridge_service,
        skill_service,
        workspace_service,
        event_bus,
    })
}
```

---

*最后更新: 2025-03-15*
