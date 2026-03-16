//! MCP Transport Layer
//! 
//! Implements transport protocols for MCP communication:
//! - WebSocket for real-time bidirectional communication
//! - HTTP for simple request-response

use async_trait::async_trait;
use serde_json::Value;
use tracing::{debug, error, info, warn};

use crate::mcp::protocol::{McpMessage, McpRequest, McpResponse};

/// MCP Transport trait
#[async_trait]
pub trait McpTransport: Send + Sync {
    /// Send a request and wait for response
    async fn send_request(
        &self,
        request: McpRequest,
    ) -> crate::Result<McpResponse>;

    /// Send a notification (no response expected)
    async fn send_notification(
        &self,
        notification: crate::mcp::protocol::McpNotification,
    ) -> crate::Result<()>;

    /// Close the transport
    async fn close(&mut self) -> crate::Result<()>;

    /// Check if connected
    fn is_connected(&self) -> bool;
}

/// WebSocket transport implementation
pub struct WebSocketTransport {
    url: String,
    api_key: Option<String>,
}

impl WebSocketTransport {
    pub fn new(url: &str, api_key: Option&str>) -> crate::Result<Self> {
        Ok(Self {
            url: url.to_string(),
            api_key: api_key.map(|s| s.to_string()),
        })
    }
}

#[async_trait]
impl McpTransport for WebSocketTransport {
    async fn send_request(
        &self,
        request: McpRequest,
    ) -> crate::Result<McpResponse> {
        // For now, use HTTP fallback for WebSocket URLs
        // Full WebSocket implementation would use tokio-tungstenite
        let http_url = self.url.replace("ws://", "http://").replace("wss://", "https://");
        
        let client = reqwest::Client::new();
        let mut req_builder = client.post(&http_url);

        if let Some(key) = &self.api_key {
            req_builder = req_builder.header("Authorization", format!("Bearer {}", key));
        }

        let message = McpMessage::Request {
            id: uuid::Uuid::new_v4().to_string(),
            request,
        };

        let response = req_builder
            .json(&message)
            .send()
            .await
            .map_err(|e| crate::CodePilotXError::Mcp(e.to_string()))?;

        if !response.status().is_success() {
            let error_text = response.text().await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(crate::CodePilotXError::Mcp(error_text));
        }

        let message: McpMessage = response.json().await
            .map_err(|e| crate::CodePilotXError::Mcp(e.to_string()))?;

        match message {
            McpMessage::Response { response, .. } => Ok(response),
            McpMessage::Error { error, .. } => {
                Err(crate::CodePilotXError::Mcp(error.message))
            }
            _ => Err(crate::CodePilotXError::Mcp("Unexpected message type".to_string())),
        }
    }

    async fn send_notification(
        &self,
        notification: crate::mcp::protocol::McpNotification,
    ) -> crate::Result<()> {
        let http_url = self.url.replace("ws://", "http://").replace("wss://", "https://");
        
        let client = reqwest::Client::new();
        let mut req_builder = client.post(&http_url);

        if let Some(key) = &self.api_key {
            req_builder = req_builder.header("Authorization", format!("Bearer {}", key));
        }

        let message = McpMessage::Notification { notification };

        let _ = req_builder
            .json(&message)
            .send()
            .await
            .map_err(|e| crate::CodePilotXError::Mcp(e.to_string()))?;

        Ok(())
    }

    async fn close(&mut self) -> crate::Result<()> {
        // WebSocket close would go here
        Ok(())
    }

    fn is_connected(&self) -> bool {
        true // Simplified for now
    }
}

/// HTTP transport implementation
pub struct HttpTransport {
    url: String,
    api_key: Option<String>,
    client: reqwest::Client,
}

impl HttpTransport {
    pub fn new(url: &str, api_key: Option&str>) -> crate::Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()
            .map_err(|e| crate::CodePilotXError::Mcp(e.to_string()))?;

        Ok(Self {
            url: url.to_string(),
            api_key: api_key.map(|s| s.to_string()),
            client,
        })
    }
}

#[async_trait]
impl McpTransport for HttpTransport {
    async fn send_request(
        &self,
        request: McpRequest,
    ) -> crate::Result<McpResponse> {
        let mut req_builder = self.client.post(&self.url);

        if let Some(key) = &self.api_key {
            req_builder = req_builder.header("Authorization", format!("Bearer {}", key));
        }

        let message = McpMessage::Request {
            id: uuid::Uuid::new_v4().to_string(),
            request,
        };

        debug!("Sending MCP request to {}", self.url);

        let response = req_builder
            .json(&message)
            .send()
            .await
            .map_err(|e| crate::CodePilotXError::Mcp(e.to_string()))?;

        let status = response.status();
        
        if !status.is_success() {
            let error_text = response.text().await
                .unwrap_or_else(|_| format!("HTTP {}", status));
            return Err(crate::CodePilotXError::Mcp(error_text));
        }

        let message: McpMessage = response.json().await
            .map_err(|e| crate::CodePilotXError::Mcp(e.to_string()))?;

        match message {
            McpMessage::Response { response, .. } => Ok(response),
            McpMessage::Error { error, .. } => {
                Err(crate::CodePilotXError::Mcp(error.message))
            }
            _ => Err(crate::CodePilotXError::Mcp("Unexpected message type".to_string())),
        }
    }

    async fn send_notification(
        &self,
        notification: crate::mcp::protocol::McpNotification,
    ) -> crate::Result<()> {
        let mut req_builder = self.client.post(&self.url);

        if let Some(key) = &self.api_key {
            req_builder = req_builder.header("Authorization", format!("Bearer {}", key));
        }

        let message = McpMessage::Notification { notification };

        let _ = req_builder
            .json(&message)
            .send()
            .await
            .map_err(|e| crate::CodePilotXError::Mcp(e.to_string()))?;

        Ok(())
    }

    async fn close(&mut self) -> crate::Result<()> {
        // HTTP is stateless, nothing to close
        Ok(())
    }

    fn is_connected(&self) -> bool {
        true // HTTP is stateless
    }
}
