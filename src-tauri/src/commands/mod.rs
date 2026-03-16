//! Tauri Commands Module
//! 
//! This module contains all Tauri invoke commands exposed to the frontend.

pub mod chat;
pub mod file;
pub mod mcp;
pub mod system;

use serde::{Deserialize, Serialize};

/// Standard API response wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message.into()),
        }
    }
}

/// Pagination parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationParams {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
}

impl Default for PaginationParams {
    fn default() -> Self {
        Self {
            page: Some(1),
            per_page: Some(20),
        }
    }
}

/// Stream event for SSE-like streaming
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum StreamEvent {
    #[serde(rename = "chunk")]
    Chunk(String),
    #[serde(rename = "tool_call")]
    ToolCall { name: String, arguments: serde_json::Value },
    #[serde(rename = "tool_result")]
    ToolResult { name: String, result: serde_json::Value },
    #[serde(rename = "error")]
    Error(String),
    #[serde(rename = "done")]
    Done,
}
