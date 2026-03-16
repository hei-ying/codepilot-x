//! Discord Bridge Implementation

use async_trait::async_trait;
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};

use crate::bridge::{Bridge, BridgeMessage, BridgeResponse, BridgeSource};

/// Discord Bridge
pub struct DiscordBridge {
    token: String,
    message_tx: mpsc::Sender<BridgeMessage>,
    running: bool,
    client: Option<reqwest::Client>,
}

impl DiscordBridge {
    /// Create a new Discord bridge
    pub fn new(token: String, message_tx: mpsc::Sender<BridgeMessage>) -> Self {
        Self {
            token,
            message_tx,
            running: false,
            client: None,
        }
    }

    /// Get Discord API base URL
    fn api_base() -> String {
        "https://discord.com/api/v10".to_string()
    }

    /// Poll for gateway events
    async fn poll_gateway(&mut self,
    ) {
        // Discord requires WebSocket connection for real-time events
        // For simplicity, we use HTTP polling via "Get Channel Messages"
        // In production, use serenity or twilight for proper WebSocket handling
        
        let client = match &self.client {
            Some(c) => c.clone(),
            None => {
                error!("Discord client not initialized");
                return;
            }
        };

        // Get bot user info
        let me = match self.get_me().await {
            Some(me) => me,
            None => {
                error!("Failed to get bot info");
                return;
            }
        };

        debug!("Discord bot connected: {}", me.username);

        // Track last message IDs per channel
        let mut last_messages: std::collections::HashMap<String, String> = std::collections::HashMap::new();

        while self.running {
            // Get bot guilds
            match self.get_guilds().await {
                Some(guilds) => {
                    for guild in guilds {
                        // Get channels in guild
                        if let Some(channels) = self.get_guild_channels(&guild.id).await {
                            for channel in channels {
                                if channel.channel_type == 0 { // Text channel
                                    // Get recent messages
                                    match self.get_messages(&channel.id, last_messages.get(&channel.id)).await {
                                        Some(messages) => {
                                            for msg in messages.iter().rev() {
                                                // Skip bot's own messages
                                                if msg.author.id == me.id {
                                                    continue;
                                                }

                                                // Track last message
                                                last_messages.insert(channel.id.clone(), msg.id.clone());

                                                let bridge_msg = BridgeMessage {
                                                    id: format!("dc_{}_{}", channel.id, msg.id),
                                                    source: BridgeSource::Discord,
                                                    user_id: msg.author.id.clone(),
                                                    user_name: msg.author.username.clone(),
                                                    content: msg.content.clone(),
                                                    chat_id: channel.id.clone(),
                                                    timestamp: chrono::DateTime::parse_from_rfc3339(&msg.timestamp
                                                    ).ok()
                                                        .map(|dt| dt.with_timezone(&chrono::Utc))
                                                        .unwrap_or_else(|| chrono::Utc::now()),
                                                };

                                                if let Err(e) = self.message_tx.send(bridge_msg).await {
                                                    error!("Failed to send message: {}", e);
                                                }
                                            }
                                        }
                                        None => continue,
                                    }
                                }
                            }
                        }
                    }
                }
                None => {
                    warn!("Failed to get guilds");
                }
            }

            // Poll every 5 seconds
            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
        }
    }

    /// Get bot user info
    async fn get_me(&self,
    ) -> Option<User> {
        let client = self.client.as_ref()?;
        let url = format!("{}/users/@me", Self::api_base());

        match client.get(&url)
            .header("Authorization", format!("Bot {}", self.token))
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => {
                resp.json::<User>().await.ok()
            }
            _ => None,
        }
    }

    /// Get bot guilds
    async fn get_guilds(&self,
    ) -> Option<Vec<Guild>> {
        let client = self.client.as_ref()?;
        let url = format!("{}/users/@me/guilds", Self::api_base());

        match client.get(&url)
            .header("Authorization", format!("Bot {}", self.token))
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => {
                resp.json::<Vec<Guild>>().await.ok()
            }
            _ => None,
        }
    }

    /// Get guild channels
    async fn get_guild_channels(&self,
        guild_id: &str,
    ) -> Option<Vec<Channel>> {
        let client = self.client.as_ref()?;
        let url = format!("{}/guilds/{}/channels", Self::api_base(), guild_id);

        match client.get(&url)
            .header("Authorization", format!("Bot {}", self.token))
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => {
                resp.json::<Vec<Channel>>().await.ok()
            }
            _ => None,
        }
    }

    /// Get channel messages
    async fn get_messages(&self,
        channel_id: &str,
        after: Option<&String>,
    ) -> Option<Vec<Message>> {
        let client = self.client.as_ref()?;
        let mut url = format!("{}/channels/{}/messages?limit=10", Self::api_base(), channel_id);

        if let Some(after_id) = after {
            url.push_str(&format!("&after={}", after_id));
        }

        match client.get(&url)
            .header("Authorization", format!("Bot {}", self.token))
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => {
                resp.json::<Vec<Message>>().await.ok()
            }
            _ => None,
        }
    }
}

#[async_trait]
impl Bridge for DiscordBridge {
    fn name(&self) -> &str {
        "discord"
    }

    async fn start(&mut self) -> crate::Result<()> {
        info!("Starting Discord bridge");

        self.client = Some(reqwest::Client::new());
        self.running = true;

        // Start polling in background
        let mut poll_self = Self {
            token: self.token.clone(),
            message_tx: self.message_tx.clone(),
            running: true,
            client: self.client.clone(),
        };

        tokio::spawn(async move {
            poll_self.poll_gateway().await;
        });

        Ok(())
    }

    async fn stop(&mut self) -> crate::Result<()> {
        info!("Stopping Discord bridge");
        self.running = false;
        Ok(())
    }

    fn is_running(&self) -> bool {
        self.running
    }

    async fn send_response(
        &self,
        channel_id: &str,
        response: BridgeResponse,
    ) -> crate::Result<()> {
        let client = self.client.as_ref()
            .ok_or_else(|| crate::CodePilotXError::Bridge("Client not initialized".to_string()))?;

        let url = format!("{}/channels/{}/messages", Self::api_base(), channel_id);

        // Split long messages (Discord limit is 2000)
        const MAX_LENGTH: usize = 2000;
        let content = response.content;

        for chunk in content.chars().collect::<Vec<_>>().chunks(MAX_LENGTH) {
            let text: String = chunk.iter().collect();

            let body = serde_json::json!({
                "content": text,
            });

            match client.post(&url)
                .header("Authorization", format!("Bot {}", self.token))
                .header("Content-Type", "application/json")
                .json(&body)
                .send()
                .await
            {
                Ok(resp) if resp.status().is_success() => {
                    debug!("Discord message sent successfully");
                }
                Ok(resp) => {
                    let text = resp.text().await.unwrap_or_default();
                    error!("Failed to send Discord message: {}", text);
                }
                Err(e) => {
                    error!("Discord request failed: {}", e);
                }
            }
        }

        Ok(())
    }

    fn message_channel(&self) -> Option<mpsc::Receiver<BridgeMessage>> {
        None
    }
}

// Discord API types
#[derive(Debug, serde::Deserialize)]
struct User {
    id: String,
    username: String,
}

#[derive(Debug, serde::Deserialize)]
struct Guild {
    id: String,
    name: String,
}

#[derive(Debug, serde::Deserialize)]
struct Channel {
    id: String,
    name: String,
    #[serde(rename = "type")]
    channel_type: i32,
}

#[derive(Debug, serde::Deserialize)]
struct Message {
    id: String,
    author: User,
    content: String,
    timestamp: String,
}
