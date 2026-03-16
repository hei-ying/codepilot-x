//! Claude (Anthropic) Provider

use async_trait::async_trait;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::mpsc;
use tracing::{debug, error, info};

use crate::providers::{AIProvider, ChatMessage, ChatRequest, ChatResponse, MessageRole, TokenUsage};
use crate::Result;

const DEFAULT_MODEL: &str = "claude-3-sonnet-20240229";
const API_BASE: &str = "https://api.anthropic.com/v1";

/// Claude API request body
#[derive(Debug, Serialize)]
struct ClaudeRequest {
    model: String,
    messages: Vec<ClaudeMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
    max_tokens: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    stream: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct ClaudeMessage {
    role: String,
    content: String,
}

/// Claude API response
#[derive(Debug, Deserialize)]
struct ClaudeResponse {
    id: String,
    content: Vec<ContentBlock>,
    model: String,
    usage: Usage,
}

#[derive(Debug, Deserialize)]
struct ContentBlock {
    #[serde(rename = "type")]
    content_type: String,
    text: String,
}

#[derive(Debug, Deserialize)]
struct Usage {
    input_tokens: u32,
    output_tokens: u32,
}

/// Streaming response chunk
#[derive(Debug, Deserialize)]
struct StreamChunk {
    #[serde(rename = "type")]
    chunk_type: String,
    delta: Option<Delta>,
}

#[derive(Debug, Deserialize)]
struct Delta {
    #[serde(rename = "type")]
    delta_type: Option<String>,
    text: Option<String>,
}

/// Claude Provider
pub struct ClaudeProvider {
    api_key: Option<String>,
    base_url: String,
}

impl Default for ClaudeProvider {
    fn default() -> Self {
        Self {
            api_key: std::env::var("ANTHROPIC_API_KEY").ok(),
            base_url: API_BASE.to_string(),
        }
    }
}

impl ClaudeProvider {
    pub fn with_api_key(api_key: String) -> Self {
        Self {
            api_key: Some(api_key),
            base_url: API_BASE.to_string(),
        }
    }

    fn headers(&self) -> Result<HeaderMap> {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        headers.insert("anthropic-version", HeaderValue::from_static("2023-06-01"));
        
        if let Some(key) = &self.api_key {
            headers.insert(
                AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {}", key))
                    .map_err(|e| crate::CodePilotXError::Provider(e.to_string()))?,
            );
        } else {
            return Err(crate::CodePilotXError::Provider(
                "ANTHROPIC_API_KEY not set".to_string()
            ));
        }
        
        Ok(headers)
    }
}

#[async_trait]
impl AIProvider for ClaudeProvider {
    fn name(&self) -> &str {
        "Claude"
    }

    fn available_models(&self) -> Vec<String> {
        vec![
            "claude-3-opus-20240229".to_string(),
            "claude-3-sonnet-20240229".to_string(),
            "claude-3-haiku-20240307".to_string(),
        ]
    }

    fn default_model(&self) -> String {
        DEFAULT_MODEL.to_string()
    }

    async fn chat(&self,
        request: ChatRequest,
    ) -> Result<ChatResponse> {
        info!("Sending chat request to Claude");
        debug!("Request model: {}", request.model);

        let client = reqwest::Client::new();
        let url = format!("{}/messages", self.base_url);

        // Extract system message if present
        let mut system_msg: Option<String> = None;
        let messages: Vec<ClaudeMessage> = request.messages
            .into_iter()
            .filter_map(|msg| {
                if msg.role == MessageRole::System {
                    system_msg = Some(msg.content);
                    None
                } else {
                    Some(ClaudeMessage {
                        role: match msg.role {
                            MessageRole::User => "user",
                            MessageRole::Assistant => "assistant",
                            _ => "user",
                        }.to_string(),
                        content: msg.content,
                    })
                }
            })
            .collect();

        let body = ClaudeRequest {
            model: request.model,
            messages,
            system: system_msg,
            max_tokens: request.max_tokens.unwrap_or(4096),
            temperature: request.temperature,
            stream: false,
        };

        let response = client
            .post(&url)
            .headers(self.headers()?)
            .json(&body)
            .send()
            .await
            .map_err(|e| crate::CodePilotXError::Provider(e.to_string()))?;

        if !response.status().is_success() {
            let error_text = response.text().await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(crate::CodePilotXError::Provider(error_text));
        }

        let claude_response: ClaudeResponse = response.json().await
            .map_err(|e| crate::CodePilotXError::Provider(e.to_string()))?;

        let content = claude_response.content
            .into_iter()
            .filter(|c| c.content_type == "text")
            .map(|c| c.text)
            .collect::<Vec<_>>()
            .join("");

        Ok(ChatResponse {
            content,
            model: claude_response.model,
            usage: Some(TokenUsage {
                prompt_tokens: claude_response.usage.input_tokens,
                completion_tokens: claude_response.usage.output_tokens,
                total_tokens: claude_response.usage.input_tokens + claude_response.usage.output_tokens,
            }),
        })
    }

    async fn stream_chat(&self,
        request: ChatRequest,
    ) -> Result<mpsc::Receiver<Result<String>>> {
        info!("Starting streaming chat with Claude");

        let (tx, rx) = mpsc::channel(100);
        let client = reqwest::Client::new();
        let url = format!("{}/messages", self.base_url);
        let headers = self.headers()?;

        // Extract system message if present
        let mut system_msg: Option<String> = None;
        let messages: Vec<ClaudeMessage> = request.messages
            .into_iter()
            .filter_map(|msg| {
                if msg.role == MessageRole::System {
                    system_msg = Some(msg.content);
                    None
                } else {
                    Some(ClaudeMessage {
                        role: match msg.role {
                            MessageRole::User => "user",
                            MessageRole::Assistant => "assistant",
                            _ => "user",
                        }.to_string(),
                        content: msg.content,
                    })
                }
            })
            .collect();

        let body = ClaudeRequest {
            model: request.model,
            messages,
            system: system_msg,
            max_tokens: request.max_tokens.unwrap_or(4096),
            temperature: request.temperature,
            stream: true,
        };

        tokio::spawn(async move {
            let response = match client
                .post(&url)
                .headers(headers)
                .json(&body)
                .send()
                .await
            {
                Ok(resp) => resp,
                Err(e) => {
                    let _ = tx.send(Err(crate::CodePilotXError::Provider(e.to_string()))).await;
                    return;
                }
            };

            if !response.status().is_success() {
                let error_text = response.text().await
                    .unwrap_or_else(|_| "Unknown error".to_string());
                let _ = tx.send(Err(crate::CodePilotXError::Provider(error_text))).await;
                return;
            }

            let mut stream = response.bytes_stream();
            
            while let Some(chunk_result) = stream.next().await {
                match chunk_result {
                    Ok(bytes) => {
                        let text = String::from_utf8_lossy(&bytes);
                        for line in text.lines() {
                            if line.starts_with("data: ") {
                                let data = &line[6..];
                                if data == "[DONE]" {
                                    continue;
                                }
                                
                                match serde_json::from_str::<StreamChunk>(data) {
                                    Ok(chunk) => {
                                        if chunk.chunk_type == "content_block_delta" {
                                            if let Some(delta) = chunk.delta {
                                                if let Some(text) = delta.text {
                                                    let _ = tx.send(Ok(text)).await;
                                                }
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        debug!("Failed to parse stream chunk: {}", e);
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        error!("Stream error: {}", e);
                        let _ = tx.send(Err(crate::CodePilotXError::Provider(e.to_string()))).await;
                        break;
                    }
                }
            }
        });

        Ok(rx)
    }
}

use futures::StreamExt;
