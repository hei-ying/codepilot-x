//! MCP (Model Context Protocol) Client Module
//! 
//! Implements the MCP protocol for connecting to MCP servers,
//! discovering tools, and executing tool calls.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use tracing::{debug, error, info, warn};

pub mod transport;
pub mod protocol;

pub use transport::{McpTransport, WebSocketTransport, HttpTransport};
pub use protocol::{McpMessage, McpRequest, McpResponse, McpNotification};

/// MCP Server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerConfig {
    pub id: String,
    pub name: String,
    pub url: String,
    pub api_key: Option<String>,
    pub enabled: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// MCP Tool definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpTool {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

/// MCP Tool call
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpToolCall {
    pub tool_name: String,
    pub arguments: Value,
}

/// MCP Connection state
#[derive(Debug, Clone)]
pub struct McpConnection {
    pub config: McpServerConfig,
    pub transport: Box<dyn McpTransport>,
    pub tools: Vec<McpTool>,
    pub connected: bool,
}

/// MCP Client Manager
pub struct McpClientManager {
    connections: HashMap<String, McpConnection>,
}

impl Default for McpClientManager {
    fn default() -> Self {
        Self::new()
    }
}

impl McpClientManager {
    /// Create a new MCP client manager
    pub fn new() -> Self {
        Self {
            connections: HashMap::new(),
        }
    }

    /// Connect to an MCP server
    pub async fn connect(&mut self,
        config: McpServerConfig,
    ) -> crate::Result<()> {
        info!("Connecting to MCP server: {}", config.name);

        // Determine transport type based on URL
        let transport: Box<dyn McpTransport> = if config.url.starts_with("ws://") || config.url.starts_with("wss://") {
            Box::new(WebSocketTransport::new(&config.url, config.api_key.as_deref())?)
        } else {
            Box::new(HttpTransport::new(&config.url, config.api_key.as_deref())?)
        };

        let mut connection = McpConnection {
            config: config.clone(),
            transport,
            tools: Vec::new(),
            connected: false,
        };

        // Perform handshake
        let init_request = McpRequest::Initialize {
            protocol_version: "2024-11-05".to_string(),
            capabilities: serde_json::json!({
                "tools": {},
                "resources": {},
            }),
        };

        match connection.transport.send_request(init_request).await {
            Ok(McpResponse::Initialize { capabilities, .. }) => {
                debug!("MCP handshake successful. Capabilities: {:?}", capabilities);
                connection.connected = true;

                // Discover tools
                match self.discover_tools(&mut connection).await {
                    Ok(tools) => {
                        connection.tools = tools;
                        info!("Discovered {} tools from {}", connection.tools.len(), config.name);
                    }
                    Err(e) => {
                        warn!("Failed to discover tools: {}", e);
                    }
                }

                self.connections.insert(config.id.clone(), connection);
                Ok(())
            }
            Ok(response) => {
                Err(crate::CodePilotXError::Mcp(format!(
                    "Unexpected response: {:?}", response
                )))
            }
            Err(e) => {
                Err(crate::CodePilotXError::Mcp(format!(
                    "Handshake failed: {}", e
                )))
            }
        }
    }

    /// Disconnect from an MCP server
    pub async fn disconnect(&mut self,
        server_id: &str,
    ) -> crate::Result<()> {
        info!("Disconnecting from MCP server: {}", server_id);

        if let Some(mut connection) = self.connections.remove(server_id) {
            connection.connected = false;
            connection.transport.close().await?;
        }

        Ok(())
    }

    /// Check if connected to a server
    pub fn is_connected(&self,
        server_id: &str,
    ) -> bool {
        self.connections
            .get(server_id)
            .map(|c| c.connected)
            .unwrap_or(false)
    }

    /// Get tools from a server
    pub async fn get_tools(
        &self,
        server_id: &str,
    ) -> crate::Result<Vec<McpTool>> {
        let connection = self.connections
            .get(server_id)
            .ok_or_else(|| crate::CodePilotXError::Mcp("Server not connected".to_string()))?;

        Ok(connection.tools.clone())
    }

    /// Get tools count
    pub fn get_tools_count(&self, server_id: &str) -> usize {
        self.connections
            .get(server_id)
            .map(|c| c.tools.len())
            .unwrap_or(0)
    }

    /// Call a tool on a server
    pub async fn call_tool(
        &self,
        server_id: &str,
        tool_call: McpToolCall,
    ) -> crate::Result<Value> {
        let connection = self.connections
            .get(server_id)
            .ok_or_else(|| crate::CodePilotXError::Mcp("Server not connected".to_string()))?;

        if !connection.connected {
            return Err(crate::CodePilotXError::Mcp("Server disconnected".to_string()));
        }

        let request = McpRequest::ToolCall {
            name: tool_call.tool_name,
            arguments: tool_call.arguments,
        };

        match connection.transport.send_request(request).await {
            Ok(McpResponse::ToolResult { result, .. }) => {
                Ok(result)
            }
            Ok(McpResponse::Error { message, .. }) => {
                Err(crate::CodePilotXError::Mcp(format!("Tool error: {}", message)))
            }
            Ok(response) => {
                Err(crate::CodePilotXError::Mcp(format!(
                    "Unexpected response: {:?}", response
                )))
            }
            Err(e) => {
                Err(crate::CodePilotXError::Mcp(format!("Request failed: {}", e)))
            }
        }
    }

    /// Discover tools from a server
    async fn discover_tools(
        &self,
        connection: &mut McpConnection,
    ) -> crate::Result<Vec<McpTool>> {
        let request = McpRequest::ListTools;

        match connection.transport.send_request(request).await {
            Ok(McpResponse::ToolsList { tools }) => {
                Ok(tools.into_iter().map(|t| McpTool {
                    name: t.name,
                    description: t.description,
                    parameters: t.parameters,
                }).collect())
            }
            Ok(_) => Ok(Vec::new()),
            Err(e) => Err(e.into()),
        }
    }

    /// Shutdown all connections
    pub async fn shutdown(&mut self) -> crate::Result<()> {
        info!("Shutting down MCP manager");

        for (id, mut connection) in self.connections.drain() {
            info!("Disconnecting from {}", id);
            let _ = connection.transport.close().await;
        }

        Ok(())
    }
}

impl std::fmt::Debug for McpClientManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("McpClientManager")
            .field("connections", &self.connections.keys().collect::<Vec<_>>())
            .finish()
    }
}
