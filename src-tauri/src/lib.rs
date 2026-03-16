//! CodePilotX Rust Core Library
//! 
//! This library provides the core functionality for CodePilotX:
//! - AI Provider abstractions (Claude, OpenAI, Gemini, Ollama)
//! - MCP (Model Context Protocol) client implementation
//! - Skills system for extensible commands
//! - Bridge for remote control (Telegram, Discord, Webhook)
//! - Workspace management and indexing
//! - Database layer with SQLx

#![warn(clippy::all, clippy::pedantic)]
#![allow(clippy::module_name_repetitions)]

pub mod commands;
pub mod providers;
pub mod mcp;
pub mod skills;
pub mod bridge;
pub mod workspace;
pub mod db;
pub mod models;

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, debug};

use crate::db::Database;
use crate::providers::ProviderRegistry;
use crate::mcp::McpClientManager;
use crate::skills::SkillRegistry;
use crate::bridge::BridgeManager;
use crate::workspace::WorkspaceManager;

/// Application state shared across Tauri commands
pub struct AppState {
    /// Database connection pool
    pub db: Arc<Database>,
    /// AI Provider registry
    pub providers: Arc<RwLock<ProviderRegistry>>,
    /// MCP client manager
    pub mcp_manager: Arc<RwLock<McpClientManager>>,
    /// Skills registry
    pub skills: Arc<RwLock<SkillRegistry>>,
    /// Bridge manager for remote control
    pub bridge: Arc<RwLock<BridgeManager>>,
    /// Workspace manager
    pub workspace: Arc<RwLock<WorkspaceManager>>,
}

impl AppState {
    /// Create a new application state
    pub async fn new(app_dir: &std::path::Path) -> anyhow::Result<Self> {
        info!("Initializing CodePilotX Core...");

        // Initialize database
        let db_path = app_dir.join("codepilotx.db");
        let db = Arc::new(Database::new(&db_path).await?);
        debug!("Database initialized at {:?}", db_path);

        // Initialize provider registry
        let providers = Arc::new(RwLock::new(ProviderRegistry::new()));
        debug!("Provider registry initialized");

        // Initialize MCP client manager
        let mcp_manager = Arc::new(RwLock::new(McpClientManager::new()));
        debug!("MCP manager initialized");

        // Initialize skills registry
        let skills = Arc::new(RwLock::new(SkillRegistry::new()));
        debug!("Skills registry initialized");

        // Initialize bridge manager
        let bridge = Arc::new(RwLock::new(BridgeManager::new()));
        debug!("Bridge manager initialized");

        // Initialize workspace manager
        let workspace = Arc::new(RwLock::new(WorkspaceManager::new(app_dir)?));
        debug!("Workspace manager initialized");

        info!("CodePilotX Core initialized successfully");

        Ok(Self {
            db,
            providers,
            mcp_manager,
            skills,
            bridge,
            workspace,
        })
    }

    /// Shutdown all components gracefully
    pub async fn shutdown(&self) {
        info!("Shutting down CodePilotX Core...");
        
        if let Err(e) = self.bridge.write().await.shutdown().await {
            tracing::error!("Bridge shutdown error: {}", e);
        }
        
        if let Err(e) = self.mcp_manager.write().await.shutdown().await {
            tracing::error!("MCP manager shutdown error: {}", e);
        }
        
        info!("CodePilotX Core shutdown complete");
    }
}

/// Error types for CodePilotX
#[derive(thiserror::Error, Debug)]
pub enum CodePilotXError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("Provider error: {0}")]
    Provider(String),
    
    #[error("MCP error: {0}")]
    Mcp(String),
    
    #[error("Skill error: {0}")]
    Skill(String),
    
    #[error("Bridge error: {0}")]
    Bridge(String),
    
    #[error("Workspace error: {0}")]
    Workspace(String),
    
    #[error("Configuration error: {0}")]
    Config(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    
    #[error("Unknown error: {0}")]
    Unknown(String),
}

pub type Result<T> = std::result::Result<T, CodePilotXError>;

/// Run database migrations
pub async fn run_migrations(db: &Database) -> anyhow::Result<()> {
    db.run_migrations().await?;
    Ok(())
}
