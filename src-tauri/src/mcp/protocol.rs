//! MCP Protocol Definitions
//! 
//! Defines the message types and protocol structures for MCP communication.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// MCP Protocol version
pub const MCP_VERSION: &str = "2024-11-05";

/// MCP Message types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum McpMessage {
    /// Request message
    Request {
        id: String,
        #[serde(flatten)]
        request: McpRequest,
    },
    /// Response message
    Response {
        id: String,
        #[serde(flatten)]
        response: McpResponse,
    },
    /// Notification message (no response expected)
    Notification {
        #[serde(flatten)]
        notification: McpNotification,
    },
    /// Error message
    Error {
        id: Option<String>,
        error: McpError,
    },
}

/// MCP Request types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "method", rename_all = "snake_case")]
pub enum McpRequest {
    /// Initialize connection
    #[serde(rename = "initialize")]
    Initialize {
        protocol_version: String,
        capabilities: Value,
    },
    /// List available tools
    #[serde(rename = "tools/list")]
    ListTools,
    /// Call a tool
    #[serde(rename = "tools/call")]
    ToolCall {
        name: String,
        arguments: Value,
    },
    /// List available resources
    #[serde(rename = "resources/list")]
    ListResources,
    /// Read a resource
    #[serde(rename = "resources/read")]
    ReadResource {
        uri: String,
    },
    /// List available prompts
    #[serde(rename = "prompts/list")]
    ListPrompts,
    /// Get a prompt
    #[serde(rename = "prompts/get")]
    GetPrompt {
        name: String,
        arguments: Option<Value>,
    },
    /// Complete/completion request
    #[serde(rename = "completion/complete")]
    Complete {
        reference: CompletionReference,
        argument: CompletionArgument,
    },
    /// Set logging level
    #[serde(rename = "logging/setLevel")]
    SetLogLevel {
        level: LogLevel,
    },
}

/// MCP Response types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "method", rename_all = "snake_case")]
pub enum McpResponse {
    /// Initialize response
    #[serde(rename = "initialize")]
    Initialize {
        protocol_version: String,
        capabilities: Value,
        server_info: ServerInfo,
    },
    /// Tools list response
    #[serde(rename = "tools/list")]
    ToolsList {
        tools: Vec<ToolDefinition>,
    },
    /// Tool call response
    #[serde(rename = "tools/call")]
    ToolResult {
        result: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        is_error: Option<bool>,
    },
    /// Resources list response
    #[serde(rename = "resources/list")]
    ResourcesList {
        resources: Vec<Resource>,
    },
    /// Resource read response
    #[serde(rename = "resources/read")]
    ResourceContent {
        contents: Vec<ResourceContents>,
    },
    /// Prompts list response
    #[serde(rename = "prompts/list")]
    PromptsList {
        prompts: Vec<Prompt>,
    },
    /// Prompt get response
    #[serde(rename = "prompts/get")]
    PromptMessage {
        description: Option<String>,
        messages: Vec<PromptMessage>,
    },
    /// Error response
    #[serde(rename = "error")]
    Error {
        code: i32,
        message: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        data: Option<Value>,
    },
}

/// MCP Notification types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "method", rename_all = "snake_case")]
pub enum McpNotification {
    /// Progress update
    #[serde(rename = "notifications/progress")]
    Progress {
        progress_token: String,
        progress: f64,
        #[serde(skip_serializing_if = "Option::is_none")]
        total: Option<f64>,
    },
    /// Cancelled notification
    #[serde(rename = "notifications/cancelled")]
    Cancelled {
        request_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    /// Logging message
    #[serde(rename = "notifications/message")]
    LogMessage {
        level: LogLevel,
        logger: Option<String>,
        data: Value,
    },
    /// Resource updated
    #[serde(rename = "notifications/resources/updated")]
    ResourceUpdated {
        uri: String,
    },
    /// Resource list changed
    #[serde(rename = "notifications/resources/list_changed")]
    ResourcesListChanged,
    /// Tool list changed
    #[serde(rename = "notifications/tools/list_changed")]
    ToolsListChanged,
    /// Prompt list changed
    #[serde(rename = "notifications/prompts/list_changed")]
    PromptsListChanged,
}

/// MCP Error structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpError {
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

/// Server information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInfo {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// Tool definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub parameters: Value,
}

/// Resource structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    pub uri: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "mimeType", skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
}

/// Resource contents
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceContents {
    pub uri: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blob: Option<String>,
}

/// Prompt structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prompt {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<Vec<PromptArgument>>,
}

/// Prompt argument
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptArgument {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}

/// Prompt message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptMessage {
    pub role: String,
    pub content: PromptContent,
}

/// Prompt content
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PromptContent {
    Text { text: String },
    Image { data: String, mime_type: String },
    Resource { resource: ResourceContents },
}

/// Completion reference
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CompletionReference {
    Ref { name: String },
}

/// Completion argument
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionArgument {
    pub name: String,
    pub value: String,
}

/// Log levels
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Debug,
    Info,
    Notice,
    Warning,
    Error,
    Critical,
    Alert,
    Emergency,
}
