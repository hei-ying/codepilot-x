//! Database Models

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Chat model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Chat {
    pub id: String,
    pub title: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Chat {
    pub fn new(title: String) -> Self {
        let now = Utc::now();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            title,
            created_at: now,
            updated_at: now,
        }
    }
}

/// Message role
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(rename_all = "snake_case")]
pub enum MessageRole {
    System,
    User,
    Assistant,
}

/// Chat message model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ChatMessage {
    pub id: String,
    pub chat_id: String,
    pub role: MessageRole,
    pub content: String,
    pub model: Option<String>,
    pub created_at: DateTime<Utc>,
    pub tokens: Option<i64>,
}

/// Settings model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Settings {
    pub id: String,
    pub data: String,
    pub updated_at: DateTime<Utc>,
}

/// MCP Server configuration model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct McpServerConfig {
    pub id: String,
    pub name: String,
    pub url: String,
    pub api_key: Option<String>,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
}

/// Provider configuration model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ProviderConfig {
    pub id: String,
    pub name: String,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub enabled: bool,
}

/// Skill configuration model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SkillConfig {
    pub id: String,
    pub name: String,
    pub command: String,
    pub description: String,
    pub data: String,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
}

/// File index entry
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct FileIndex {
    pub id: String,
    pub path: String,
    pub content_hash: String,
    pub language: Option<String>,
    pub line_count: i32,
    pub indexed_at: DateTime<Utc>,
}
