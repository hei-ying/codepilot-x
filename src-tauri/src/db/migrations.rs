//! Database Migrations

use sqlx::{migrate::MigrateDatabase, Pool, Sqlite};
use tracing::{info, debug};

/// Run all migrations
pub async fn run(pool: &Pool<Sqlite>) -> crate::Result<()> {
    info!("Running database migrations");

    // Run each migration
    create_chats_table(pool).await?;
    create_messages_table(pool).await?;
    create_settings_table(pool).await?;
    create_mcp_configs_table(pool).await?;
    create_provider_configs_table(pool).await?;
    create_skills_table(pool).await?;
    create_file_index_table(pool).await?;

    info!("Database migrations complete");
    Ok(())
}

/// Create chats table
async fn create_chats_table(pool: &Pool<Sqlite>) -> crate::Result<()> {
    debug!("Creating chats table");
    
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS chats (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )
        "#
    )
    .execute(pool)
    .await
    .map_err(crate::CodePilotXError::Database)?;

    // Create index
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_chats_updated_at ON chats(updated_at DESC)")
        .execute(pool)
        .await
        .map_err(crate::CodePilotXError::Database)?;

    Ok(())
}

/// Create messages table
async fn create_messages_table(pool: &Pool<Sqlite>) -> crate::Result<()> {
    debug!("Creating messages table");
    
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS messages (
            id TEXT PRIMARY KEY,
            chat_id TEXT NOT NULL,
            role TEXT NOT NULL,
            content TEXT NOT NULL,
            model TEXT,
            created_at TEXT NOT NULL,
            tokens INTEGER,
            FOREIGN KEY (chat_id) REFERENCES chats(id) ON DELETE CASCADE
        )
        "#
    )
    .execute(pool)
    .await
    .map_err(crate::CodePilotXError::Database)?;

    // Create indexes
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_messages_chat_id ON messages(chat_id)")
        .execute(pool)
        .await
        .map_err(crate::CodePilotXError::Database)?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_messages_created_at ON messages(created_at)")
        .execute(pool)
        .await
        .map_err(crate::CodePilotXError::Database)?;

    Ok(())
}

/// Create settings table
async fn create_settings_table(pool: &Pool<Sqlite>) -> crate::Result<()> {
    debug!("Creating settings table");
    
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS settings (
            id TEXT PRIMARY KEY,
            data TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )
        "#
    )
    .execute(pool)
    .await
    .map_err(crate::CodePilotXError::Database)?;

    Ok(())
}

/// Create MCP configs table
async fn create_mcp_configs_table(pool: &Pool<Sqlite>) -> crate::Result<()> {
    debug!("Creating mcp_configs table");
    
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS mcp_configs (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            url TEXT NOT NULL,
            api_key TEXT,
            enabled BOOLEAN NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL
        )
        "#
    )
    .execute(pool)
    .await
    .map_err(crate::CodePilotXError::Database)?;

    Ok(())
}

/// Create provider configs table
async fn create_provider_configs_table(pool: &Pool<Sqlite>) -> crate::Result<()> {
    debug!("Creating provider_configs table");
    
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS provider_configs (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            api_key TEXT,
            base_url TEXT,
            enabled BOOLEAN NOT NULL DEFAULT 1
        )
        "#
    )
    .execute(pool)
    .await
    .map_err(crate::CodePilotXError::Database)?;

    // Insert default providers
    let defaults = vec![
        ("claude", "Claude"),
        ("openai", "OpenAI"),
        ("gemini", "Gemini"),
        ("ollama", "Ollama"),
    ];

    for (id, name) in defaults {
        sqlx::query(
            r#"
            INSERT OR IGNORE INTO provider_configs (id, name, enabled)
            VALUES (?, ?, 1)
            "#
        )
        .bind(id)
        .bind(name)
        .execute(pool)
        .await
        .map_err(crate::CodePilotXError::Database)?;
    }

    Ok(())
}

/// Create skills table
async fn create_skills_table(pool: &Pool<Sqlite>) -> crate::Result<()> {
    debug!("Creating skills table");
    
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS skills (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            command TEXT NOT NULL UNIQUE,
            description TEXT NOT NULL,
            data TEXT NOT NULL,
            enabled BOOLEAN NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL
        )
        "#
    )
    .execute(pool)
    .await
    .map_err(crate::CodePilotXError::Database)?;

    Ok(())
}

/// Create file index table
async fn create_file_index_table(pool: &Pool<Sqlite>) -> crate::Result<()> {
    debug!("Creating file_index table");
    
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS file_index (
            id TEXT PRIMARY KEY,
            path TEXT NOT NULL UNIQUE,
            content_hash TEXT NOT NULL,
            language TEXT,
            line_count INTEGER,
            indexed_at TEXT NOT NULL
        )
        "#
    )
    .execute(pool)
    .await
    .map_err(crate::CodePilotXError::Database)?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_file_index_path ON file_index(path)")
        .execute(pool)
        .await
        .map_err(crate::CodePilotXError::Database)?;

    Ok(())
}
