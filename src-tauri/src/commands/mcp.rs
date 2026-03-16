//! MCP (Model Context Protocol) Commands
//! 
//! Handles MCP server management, tool discovery, and tool execution.

use serde::{Deserialize, Serialize};
use tauri::State;
use tracing::{debug, error, info, warn};

use crate::commands::ApiResponse;
use crate::mcp::{McpServerConfig, McpTool, McpToolCall};
use crate::TauriAppState;

/// MCP server information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInfo {
    pub id: String,
    pub name: String,
    pub url: String,
    pub status: ServerStatus,
    pub tools_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ServerStatus {
    Connected,
    Disconnected,
    Error(String),
}

/// List all MCP servers
#[tauri::command]
pub async fn list_servers(
    state: State<'_, TauriAppState>,
) -> Result<ApiResponse<Vec<ServerInfo>>, String> {
    debug!("Listing MCP servers");

    let manager = state.mcp_manager.read().await;
    let configs = state.db.get_mcp_configs().await.map_err(|e| e.to_string())?;
    
    let servers: Vec<ServerInfo> = configs
        .into_iter()
        .map(|config| {
            let status = if manager.is_connected(&config.id) {
                ServerStatus::Connected
            } else {
                ServerStatus::Disconnected
            };

            ServerInfo {
                id: config.id.clone(),
                name: config.name.clone(),
                url: config.url.clone(),
                status,
                tools_count: manager.get_tools_count(&config.id),
            }
        })
        .collect();

    Ok(ApiResponse::success(servers))
}

/// Add a new MCP server
#[tauri::command]
pub async fn add_server(
    state: State<'_, TauriAppState>,
    name: String,
    url: String,
    api_key: Option<String>,
) -> Result<ApiResponse<McpServerConfig>, String> {
    info!("Adding MCP server: {}", name);

    let config = McpServerConfig {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        url,
        api_key,
        enabled: true,
        created_at: chrono::Utc::now(),
    };

    match state.db.create_mcp_config(&config).await {
        Ok(_) => Ok(ApiResponse::success(config)),
        Err(e) => {
            error!("Failed to add MCP server: {}", e);
            Ok(ApiResponse::error(format!("Failed to add server: {}", e)))
        }
    }
}

/// Remove an MCP server
#[tauri::command]
pub async fn remove_server(
    state: State<'_, TauriAppState>,
    server_id: String,
) -> Result<ApiResponse<bool>, String> {
    info!("Removing MCP server: {}", server_id);

    // Disconnect first if connected
    {
        let mut manager = state.mcp_manager.write().await;
        if let Err(e) = manager.disconnect(&server_id).await {
            warn!("Error disconnecting server: {}", e);
        }
    }

    match state.db.delete_mcp_config(&server_id).await {
        Ok(_) => Ok(ApiResponse::success(true)),
        Err(e) => {
            error!("Failed to remove MCP server: {}", e);
            Ok(ApiResponse::error(format!("Failed to remove server: {}", e)))
        }
    }
}

/// Connect to an MCP server
#[tauri::command]
pub async fn connect_server(
    state: State<'_, TauriAppState>,
    server_id: String,
) -> Result<ApiResponse<bool>, String> {
    info!("Connecting to MCP server: {}", server_id);

    // Get server config
    let config = state.db.get_mcp_config(&server_id)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Server not found".to_string())?;

    let mut manager = state.mcp_manager.write().await;
    
    match manager.connect(config).await {
        Ok(_) => {
            info!("Successfully connected to MCP server: {}", server_id);
            Ok(ApiResponse::success(true))
        }
        Err(e) => {
            error!("Failed to connect to MCP server {}: {}", server_id, e);
            Ok(ApiResponse::error(format!("Connection failed: {}", e)))
        }
    }
}

/// Disconnect from an MCP server
#[tauri::command]
pub async fn disconnect_server(
    state: State<'_, TauriAppState>,
    server_id: String,
) -> Result<ApiResponse<bool>, String> {
    info!("Disconnecting from MCP server: {}", server_id);

    let mut manager = state.mcp_manager.write().await;
    
    match manager.disconnect(&server_id).await {
        Ok(_) => {
            info!("Successfully disconnected from MCP server: {}", server_id);
            Ok(ApiResponse::success(true))
        }
        Err(e) => {
            error!("Failed to disconnect from MCP server {}: {}", server_id, e);
            Ok(ApiResponse::error(format!("Disconnection failed: {}", e)))
        }
    }
}

/// List tools available from a server
#[tauri::command]
pub async fn list_tools(
    state: State<'_, TauriAppState>,
    server_id: String,
) -> Result<ApiResponse<Vec<McpTool>>, String> {
    debug!("Listing tools for server: {}", server_id);

    let manager = state.mcp_manager.read().await;
    
    match manager.get_tools(&server_id).await {
        Ok(tools) => Ok(ApiResponse::success(tools)),
        Err(e) => {
            error!("Failed to list tools: {}", e);
            Ok(ApiResponse::error(format!("Failed to list tools: {}", e)))
        }
    }
}

/// Call an MCP tool
#[tauri::command]
pub async fn call_tool(
    state: State<'_, TauriAppState>,
    server_id: String,
    tool_name: String,
    arguments: serde_json::Value,
) -> Result<ApiResponse<serde_json::Value>, String> {
    info!("Calling tool {} on server {}", tool_name, server_id);

    let manager = state.mcp_manager.read().await;
    
    let tool_call = McpToolCall {
        tool_name,
        arguments,
    };
    
    match manager.call_tool(&server_id, tool_call).await {
        Ok(result) => Ok(ApiResponse::success(result)),
        Err(e) => {
            error!("Tool call failed: {}", e);
            Ok(ApiResponse::error(format!("Tool call failed: {}", e)))
        }
    }
}

/// Get server status
#[tauri::command]
pub async fn get_server_status(
    state: State<'_, TauriAppState>,
    server_id: String,
) -> Result<ApiResponse<ServerInfo>, String> {
    debug!("Getting server status: {}", server_id);

    let config = state.db.get_mcp_config(&server_id)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Server not found".to_string())?;

    let manager = state.mcp_manager.read().await;
    
    let status = if manager.is_connected(&server_id) {
        ServerStatus::Connected
    } else {
        ServerStatus::Disconnected
    };

    Ok(ApiResponse::success(ServerInfo {
        id: config.id,
        name: config.name,
        url: config.url,
        status,
        tools_count: manager.get_tools_count(&server_id),
    }))
}
