//! Bridge Module
//! 
//! Provides remote control capabilities for CodePilotX via:
//! - Telegram Bot
//! - Discord Bot  
//! - Webhook endpoints

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};

pub mod telegram;
pub mod discord;
pub mod webhook;

pub use telegram::TelegramBridge;
pub use discord::DiscordBridge;
pub use webhook::WebhookBridge;

/// Bridge message types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeMessage {
    pub id: String,
    pub source: BridgeSource,
    pub user_id: String,
    pub user_name: String,
    pub content: String,
    pub chat_id: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Bridge source types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BridgeSource {
    Telegram,
    Discord,
    Webhook,
}

impl std::fmt::Display for BridgeSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BridgeSource::Telegram => write!(f, "telegram"),
            BridgeSource::Discord => write!(f, "discord"),
            BridgeSource::Webhook => write!(f, "webhook"),
        }
    }
}

/// Bridge response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeResponse {
    pub message_id: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<Attachment>>,
}

/// Attachment for bridge responses
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub filename: String,
    pub content_type: String,
    pub data: Vec<u8>,
}

/// Bridge trait for different platforms
#[async_trait::async_trait]
pub trait Bridge: Send + Sync {
    /// Get bridge name
    fn name(&self) -> &str;
    
    /// Start the bridge
    async fn start(&mut self) -> crate::Result<()>;
    
    /// Stop the bridge
    async fn stop(&mut self) -> crate::Result<()>;
    
    /// Check if bridge is running
    fn is_running(&self) -> bool;
    
    /// Send a response message
    async fn send_response(
        &self,
        chat_id: &str,
        response: BridgeResponse,
    ) -> crate::Result<()>;
    
    /// Get incoming message channel
    fn message_channel(&self) -> Option<mpsc::Receiver<BridgeMessage>>;
}

/// Bridge Manager
pub struct BridgeManager {
    bridges: HashMap<String, Box<dyn Bridge>>,
    message_tx: mpsc::Sender<BridgeMessage>,
    message_rx: mpsc::Receiver<BridgeMessage>,
    enabled: bool,
    telegram_enabled: bool,
    discord_enabled: bool,
    webhook_enabled: bool,
}

impl Default for BridgeManager {
    fn default() -> Self {
        Self::new()
    }
}

impl BridgeManager {
    /// Create a new bridge manager
    pub fn new() -> Self {
        let (message_tx, message_rx) = mpsc::channel(100);
        
        Self {
            bridges: HashMap::new(),
            message_tx,
            message_rx,
            enabled: false,
            telegram_enabled: false,
            discord_enabled: false,
            webhook_enabled: false,
        }
    }

    /// Enable bridges
    pub async fn enable(
        &mut self,
        telegram: bool,
        discord: bool,
        webhook: bool,
    ) -> crate::Result<()> {
        info!("Enabling bridges: telegram={}, discord={}, webhook={}", 
            telegram, discord, webhook);

        self.telegram_enabled = telegram;
        self.discord_enabled = discord;
        self.webhook_enabled = webhook;
        self.enabled = telegram || discord || webhook;

        // Initialize and start enabled bridges
        if telegram {
            if let Ok(token) = std::env::var("TELEGRAM_BOT_TOKEN") {
                let telegram_bridge = TelegramBridge::new(token, self.message_tx.clone());
                self.bridges.insert("telegram".to_string(), Box::new(telegram_bridge));
            } else {
                warn!("TELEGRAM_BOT_TOKEN not set, skipping Telegram bridge");
            }
        }

        if discord {
            if let Ok(token) = std::env::var("DISCORD_BOT_TOKEN") {
                let discord_bridge = DiscordBridge::new(token, self.message_tx.clone());
                self.bridges.insert("discord".to_string(), Box::new(discord_bridge));
            } else {
                warn!("DISCORD_BOT_TOKEN not set, skipping Discord bridge");
            }
        }

        if webhook {
            let webhook_bridge = WebhookBridge::new(self.message_tx.clone());
            self.bridges.insert("webhook".to_string(), Box::new(webhook_bridge));
        }

        // Start all bridges
        for (name, bridge) in &mut self.bridges {
            info!("Starting {} bridge", name);
            if let Err(e) = bridge.start().await {
                error!("Failed to start {} bridge: {}", name, e);
            }
        }

        Ok(())
    }

    /// Disable all bridges
    pub async fn disable(&mut self,
    ) -> crate::Result<()> {
        info!("Disabling all bridges");

        for (name, bridge) in &mut self.bridges {
            info!("Stopping {} bridge", name);
            if let Err(e) = bridge.stop().await {
                error!("Error stopping {} bridge: {}", name, e);
            }
        }

        self.bridges.clear();
        self.enabled = false;
        self.telegram_enabled = false;
        self.discord_enabled = false;
        self.webhook_enabled = false;

        Ok(())
    }

    /// Check if any bridge is enabled
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Get a bridge by name
    pub fn get_bridge(&self,
        name: &str,
    ) -> Option<&dyn Bridge> {
        self.bridges.get(name).map(|b| b.as_ref())
    }

    /// Send response through appropriate bridge
    pub async fn send_response(
        &self,
        source: BridgeSource,
        chat_id: &str,
        response: BridgeResponse,
    ) -> crate::Result<()> {
        let bridge_name = source.to_string();
        
        if let Some(bridge) = self.bridges.get(&bridge_name) {
            bridge.send_response(chat_id, response).await?;
        } else {
            return Err(crate::CodePilotXError::Bridge(
                format!("Bridge '{}' not available", bridge_name)
            ));
        }

        Ok(())
    }

    /// Process incoming bridge messages
    pub async fn process_messages(
        &mut self,
        mut handler: impl FnMut(BridgeMessage) -> Option<BridgeResponse>,
    ) -> crate::Result<()> {
        while let Ok(message) = self.message_rx.try_recv() {
            debug!("Received bridge message from {}: {}", 
                message.source, message.user_name);

            if let Some(response) = handler(message.clone()) {
                if let Err(e) = self.send_response(message.source, &message.chat_id, response).await {
                    error!("Failed to send bridge response: {}", e);
                }
            }
        }

        Ok(())
    }

    /// Get next message (blocking)
    pub async fn next_message(&mut self,
    ) -> Option<BridgeMessage> {
        self.message_rx.recv().await
    }

    /// Shutdown all bridges
    pub async fn shutdown(&mut self) -> crate::Result<()> {
        self.disable().await
    }
}

impl std::fmt::Debug for BridgeManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BridgeManager")
            .field("enabled", &self.enabled)
            .field("bridges", &self.bridges.keys().collect::<Vec<_>>())
            .finish()
    }
}
