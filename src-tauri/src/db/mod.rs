//! Database Module
//! 
//! SQLx-based database layer for persisting:
//! - Chat history
//! - Settings
//! - MCP server configs
//! - Provider configs
//! - Skill data

use sqlx::{sqlite::SqlitePoolOptions, Pool, Sqlite};
use tracing::{debug, error, info};

pub mod models;
pub mod migrations;

pub use models::*;

/// Database connection pool wrapper
pub struct Database {
    pool: Pool<Sqlite>,
}

impl Database {
    /// Create a new database connection
    pub async fn new(db_path: &std::path::Path) -> crate::Result<Self> {
        let db_url = format!("sqlite:{}", db_path.display());
        
        info!("Connecting to database at {:?}", db_path);

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect(&db_url)
            .await
            .map_err(crate::CodePilotXError::Database)?;

        // Enable WAL mode for better concurrency
        sqlx::query("PRAGMA journal_mode = WAL")
            .execute(&pool)
            .await
            .map_err(crate::CodePilotXError::Database)?;

        sqlx::query("PRAGMA foreign_keys = ON")
            .execute(&pool)
            .await
            .map_err(crate::CodePilotXError::Database)?;

        debug!("Database connection established");

        Ok(Self { pool })
    }

    /// Run database migrations
    pub async fn run_migrations(&self,
    ) -> crate::Result<()> {
        info!("Running database migrations");
        migrations::run(&self.pool).await?;
        Ok(())
    }

    /// Get the connection pool
    pub fn pool(&self) -> &Pool<Sqlite> {
        &self.pool
    }
}

// Re-export query functions
impl Database {
    // Chat operations
    pub async fn create_chat(
        &self,
        chat: &Chat,
    ) -> crate::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO chats (id, title, created_at, updated_at)
            VALUES (?, ?, ?, ?)
            "#
        )
        .bind(&chat.id)
        .bind(&chat.title)
        .bind(chat.created_at)
        .bind(chat.updated_at)
        .execute(&self.pool)
        .await
        .map_err(crate::CodePilotXError::Database)?;

        Ok(())
    }

    pub async fn get_chat(
        &self,
        id: &str,
    ) -> crate::Result<Option<Chat>> {
        let chat = sqlx::query_as::<_, Chat>(
            r#"
            SELECT id, title, created_at, updated_at
            FROM chats
            WHERE id = ?
            "#
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(crate::CodePilotXError::Database)?;

        Ok(chat)
    }

    pub async fn get_chats(
        &self,
        limit: i64,
    ) -> crate::Result<Vec<Chat>> {
        let chats = sqlx::query_as::<_, Chat>(
            r#"
            SELECT id, title, created_at, updated_at
            FROM chats
            ORDER BY updated_at DESC
            LIMIT ?
            "#
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(crate::CodePilotXError::Database)?;

        Ok(chats)
    }

    pub async fn delete_chat(
        &self,
        id: &str,
    ) -> crate::Result<()> {
        // Delete messages first (cascade)
        sqlx::query("DELETE FROM messages WHERE chat_id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(crate::CodePilotXError::Database)?;

        sqlx::query("DELETE FROM chats WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(crate::CodePilotXError::Database)?;

        Ok(())
    }

    // Message operations
    pub async fn create_message(
        &self,
        message: &ChatMessage,
    ) -> crate::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO messages (id, chat_id, role, content, model, created_at, tokens)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&message.id)
        .bind(&message.chat_id)
        .bind(&message.role)
        .bind(&message.content)
        .bind(&message.model)
        .bind(message.created_at)
        .bind(message.tokens)
        .execute(&self.pool)
        .await
        .map_err(crate::CodePilotXError::Database)?;

        // Update chat's updated_at
        sqlx::query("UPDATE chats SET updated_at = ? WHERE id = ?")
            .bind(chrono::Utc::now())
            .bind(&message.chat_id)
            .execute(&self.pool)
            .await
            .map_err(crate::CodePilotXError::Database)?;

        Ok(())
    }

    pub async fn get_messages(
        &self,
        chat_id: &str,
        limit: i64,
    ) -> crate::Result<Vec<ChatMessage>> {
        let messages = sqlx::query_as::<_, ChatMessage>(
            r#"
            SELECT id, chat_id, role, content, model, created_at, tokens
            FROM messages
            WHERE chat_id = ?
            ORDER BY created_at ASC
            LIMIT ?
            "#
        )
        .bind(chat_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(crate::CodePilotXError::Database)?;

        Ok(messages)
    }

    // Settings operations
    pub async fn get_settings(&self,
    ) -> crate::Result<Option<String>> {
        let settings = sqlx::query_scalar::<_, String>(
            "SELECT data FROM settings WHERE id = 'main'"
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(crate::CodePilotXError::Database)?;

        Ok(settings)
    }

    pub async fn save_settings(
        &self,
        data: &str,
    ) -> crate::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO settings (id, data, updated_at)
            VALUES ('main', ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                data = excluded.data,
                updated_at = excluded.updated_at
            "#
        )
        .bind(data)
        .bind(chrono::Utc::now())
        .execute(&self.pool)
        .await
        .map_err(crate::CodePilotXError::Database)?;

        Ok(())
    }

    // MCP config operations
    pub async fn create_mcp_config(
        &self,
        config: &crate::mcp::McpServerConfig,
    ) -> crate::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO mcp_configs (id, name, url, api_key, enabled, created_at)
            VALUES (?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&config.id)
        .bind(&config.name)
        .bind(&config.url)
        .bind(&config.api_key)
        .bind(config.enabled)
        .bind(config.created_at)
        .execute(&self.pool)
        .await
        .map_err(crate::CodePilotXError::Database)?;

        Ok(())
    }

    pub async fn get_mcp_configs(
        &self,
    ) -> crate::Result<Vec<crate::mcp::McpServerConfig>> {
        let configs = sqlx::query_as::
            ::<_, crate::mcp::McpServerConfig>(
            r#"
            SELECT id, name, url, api_key, enabled, created_at
            FROM mcp_configs
            ORDER BY created_at DESC
            "#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(crate::CodePilotXError::Database)?;

        Ok(configs)
    }

    pub async fn get_mcp_config(
        &self,
        id: &str,
    ) -> crate::Result<Option<crate::mcp::McpServerConfig>> {
        let config = sqlx::query_as::
            ::<_, crate::mcp::McpServerConfig>(
            r#"
            SELECT id, name, url, api_key, enabled, created_at
            FROM mcp_configs
            WHERE id = ?
            "#
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(crate::CodePilotXError::Database)?;

        Ok(config)
    }

    pub async fn delete_mcp_config(
        &self,
        id: &str,
    ) -> crate::Result<()> {
        sqlx::query("DELETE FROM mcp_configs WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(crate::CodePilotXError::Database)?;

        Ok(())
    }

    // Provider config operations
    pub async fn get_provider_configs(
        &self,
    ) -> crate::Result<Vec<ProviderConfig>> {
        let configs = sqlx::query_as::<_, ProviderConfig>(
            r#"
            SELECT id, name, api_key, base_url, enabled
            FROM provider_configs
            ORDER BY id
            "#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(crate::CodePilotXError::Database)?;

        Ok(configs)
    }
}

/// Provider configuration DB model
#[derive(Debug, sqlx::FromRow)]
pub struct ProviderConfig {
    pub id: String,
    pub name: String,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub enabled: bool,
}
