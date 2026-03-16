//! Telegram Bridge Implementation

use async_trait::async_trait;
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};

use crate::bridge::{Bridge, BridgeMessage, BridgeResponse, BridgeSource};

/// Telegram Bridge
pub struct TelegramBridge {
    token: String,
    message_tx: mpsc::Sender<BridgeMessage>,
    running: bool,
    client: Option<reqwest::Client>,
    offset: Option<i64>,
}

impl TelegramBridge {
    /// Create a new Telegram bridge
    pub fn new(token: String, message_tx: mpsc::Sender<BridgeMessage>) -> Self {
        Self {
            token,
            message_tx,
            running: false,
            client: None,
            offset: None,
        }
    }

    /// Get bot API URL
    fn api_url(&self, method: &str) -> String {
        format!("https://api.telegram.org/bot{}/{}", self.token, method)
    }

    /// Poll for updates
    async fn poll_updates(&mut self,
    ) {
        let client = match &self.client {
            Some(c) => c.clone(),
            None => {
                error!("Telegram client not initialized");
                return;
            }
        };

        #[derive(serde::Deserialize)]
        struct Update {
            update_id: i64,
            message: Option<Message>,
        }

        #[derive(serde::Deserialize)]
        struct Message {
            message_id: i64,
            from: Option<User>,
            chat: Chat,
            text: Option<String>,
            date: i64,
        }

        #[derive(serde::Deserialize)]
        struct User {
            id: i64,
            username: Option<String>,
            first_name: Option<String>,
        }

        #[derive(serde::Deserialize)]
        struct Chat {
            id: i64,
        }

        #[derive(serde::Deserialize)]
        struct UpdateResponse {
            ok: bool,
            result: Vec<Update>,
        }

        while self.running {
            let mut params = vec![
                ("limit", "100".to_string()),
                ("timeout", "30".to_string()),
            ];

            if let Some(offset) = self.offset {
                params.push(("offset", (offset + 1).to_string()));
            }

            let url = self.api_url("getUpdates");
            
            match client.post(&url)
                .form(&params)
                .send()
                .await
            {
                Ok(response) => {
                    match response.json::<UpdateResponse>().await {
                        Ok(data) if data.ok => {
                            for update in data.result {
                                // Update offset
                                if self.offset.map_or(true, |o| update.update_id > o) {
                                    self.offset = Some(update.update_id);
                                }

                                // Process message
                                if let Some(msg) = update.message {
                                    if let Some(text) = msg.text {
                                        let user_name = msg.from.as_ref()
                                            .and_then(|u| u.username.clone())
                                            .or_else(|| msg.from.as_ref()
                                                .and_then(|u| u.first_name.clone()))
                                            .unwrap_or_else(|| "Unknown".to_string());

                                        let user_id = msg.from
                                            .map(|u| u.id.to_string())
                                            .unwrap_or_default();

                                        let bridge_msg = BridgeMessage {
                                            id: format!("tg_{}_{}", msg.chat.id, msg.message_id),
                                            source: BridgeSource::Telegram,
                                            user_id,
                                            user_name,
                                            content: text,
                                            chat_id: msg.chat.id.to_string(),
                                            timestamp: chrono::DateTime::from_timestamp(msg.date, 0)
                                                .unwrap_or_else(|| chrono::Utc::now()),
                                        };

                                        if let Err(e) = self.message_tx.send(bridge_msg).await {
                                            error!("Failed to send message: {}", e);
                                        }
                                    }
                                }
                            }
                        }
                        Ok(_) => {
                            warn!("Telegram API returned not OK");
                        }
                        Err(e) => {
                            error!("Failed to parse Telegram response: {}", e);
                        }
                    }
                }
                Err(e) => {
                    error!("Telegram API request failed: {}", e);
                    tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
                }
            }
        }
    }
}

#[async_trait]
impl Bridge for TelegramBridge {
    fn name(&self) -> &str {
        "telegram"
    }

    async fn start(&mut self) -> crate::Result<()> {
        info!("Starting Telegram bridge");
        
        self.client = Some(reqwest::Client::new());
        self.running = true;

        // Start polling in background
        let mut poll_self = Self {
            token: self.token.clone(),
            message_tx: self.message_tx.clone(),
            running: true,
            client: self.client.clone(),
            offset: self.offset,
        };

        tokio::spawn(async move {
            poll_self.poll_updates().await;
        });

        Ok(())
    }

    async fn stop(&mut self) -> crate::Result<()> {
        info!("Stopping Telegram bridge");
        self.running = false;
        Ok(())
    }

    fn is_running(&self) -> bool {
        self.running
    }

    async fn send_response(
        &self,
        chat_id: &str,
        response: BridgeResponse,
    ) -> crate::Result<()> {
        let client = self.client.as_ref()
            .ok_or_else(|| crate::CodePilotXError::Bridge("Client not initialized".to_string()))?;

        let url = self.api_url("sendMessage");

        // Split long messages
        const MAX_LENGTH: usize = 4096;
        let content = response.content;

        for chunk in content.chars().collect::<Vec<_>>().chunks(MAX_LENGTH) {
            let text: String = chunk.iter().collect();
            
            let params = [
                ("chat_id", chat_id),
                ("text", &text),
                ("parse_mode", "HTML"),
            ];

            match client.post(&url).form(&params).send().await {
                Ok(resp) if resp.status().is_success() => {
                    debug!("Message sent successfully");
                }
                Ok(resp) => {
                    let text = resp.text().await.unwrap_or_default();
                    error!("Failed to send message: {}", text);
                }
                Err(e) => {
                    error!("Request failed: {}", e);
                }
            }
        }

        Ok(())
    }

    fn message_channel(&self) -> Option<mpsc::Receiver<BridgeMessage>> {
        None // Messages are sent via tx
    }
}
