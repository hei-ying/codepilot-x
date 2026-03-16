//! OpenAI Provider

use async_trait::async_trait;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use tracing::{debug, error, info};

use crate::providers::{AIProvider, ChatMessage, ChatRequest, ChatResponse, MessageRole, TokenUsage};

const DEFAULT_MODEL: &str = "gpt-4-turbo-preview";
const API_BASE: &str = "https://api.openai.com/v1";

/// OpenAI API request body
#[derive(Debug, Serialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<OpenAIMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    stream: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenAIMessage {
    role: String,
    content: String,
}

/// OpenAI API response
#[derive(Debug, Deserialize)]
struct OpenAIResponse {
    id: String,
    choices: Vec<Choice>,
    model: String,
    usage: Option<Usage>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: OpenAIMessage,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Usage {
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
}

/// Streaming response chunk
#[derive(Debug, Deserialize)]
struct StreamChunk {
    choices: Vec<StreamChoice>,
}

#[derive(Debug, Deserialize)]
struct StreamChoice {
    delta: Delta,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct Delta {
    content: Option<String>,
}

/// OpenAI Provider
pub struct OpenAIProvider {
    api_key: Option<String>,
    base_url: String,
}

impl Default for OpenAIProvider {
    fn default() -> Self {
        Self {
            api_key: std::env::var("OPENAI_API_KEY").ok(),
            base_url: API_BASE.to_string(),
        }
    }
}

impl OpenAIProvider {
    pub fn with_api_key(api_key: String) -> Self {
        Self {
            api_key: Some(api_key),
            base_url: API_BASE.to_string(),
        }
    }

    fn headers(&self) -> crate::Result<HeaderMap> {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        
        if let Some(key) = &self.api_key {
            headers.insert(
                AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {}", key))
                    .map_err(|e| crate::CodePilotXError::Provider(e.to_string()))?,
            );
        } else {
            return Err(crate::CodePilotXError::Provider(
                "OPENAI_API_KEY not set".to_string()
            ));
        }
        
        Ok(headers)
    }
}

#[async_trait]
impl AIProvider for OpenAIProvider {
    fn name(&self) -> &str {
        "OpenAI"
    }

    fn available_models(&self) -> Vec<String> {
        vec![
            "gpt-4-turbo-preview".to_string(),
            "gpt-4".to_string(),
            "gpt-3.5-turbo".to_string(),
        ]
    }

    fn default_model(&self) -> String {
        DEFAULT_MODEL.to_string()
    }

    async fn chat(&self,
        request: ChatRequest,
    ) -> crate::Result<ChatResponse> {
        info!("Sending chat request to OpenAI");

        let client = reqwest::Client::new();
        let url = format!("{}/chat/completions", self.base_url);

        let messages: Vec<OpenAIMessage> = request.messages
            .into_iter()
            .map(|msg| OpenAIMessage {
                role: match msg.role {
                    MessageRole::System => "system",
                    MessageRole::User => "user",
                    MessageRole::Assistant => "assistant",
                }.to_string(),
                content: msg.content,
            })
            .collect();

        let body = OpenAIRequest {
            model: request.model,
            messages,
            temperature: request.temperature,
            max_tokens: request.max_tokens,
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

        let openai_response: OpenAIResponse = response.json().await
            .map_err(|e| crate::CodePilotXError::Provider(e.to_string()))?;

        let content = openai_response.choices
            .first()
            .map(|c| c.message.content.clone())
            .unwrap_or_default();

        Ok(ChatResponse {
            content,
            model: openai_response.model,
            usage: openai_response.usage.map(|u| TokenUsage {
                prompt_tokens: u.prompt_tokens,
                completion_tokens: u.completion_tokens,
                total_tokens: u.total_tokens,
            }),
        })
    }

    async fn stream_chat(&self,
        request: ChatRequest,
    ) -> crate::Result<mpsc::Receiver<crate::Result<String>>> {
        info!("Starting streaming chat with OpenAI");

        let (tx, rx) = mpsc::channel(100);
        let client = reqwest::Client::new();
        let url = format!("{}/chat/completions", self.base_url);
        let headers = self.headers()?;

        let messages: Vec<OpenAIMessage> = request.messages
            .into_iter()
            .map(|msg| OpenAIMessage {
                role: match msg.role {
                    MessageRole::System => "system",
                    MessageRole::User => "user",
                    MessageRole::Assistant => "assistant",
                }.to_string(),
                content: msg.content,
            })
            .collect();

        let body = OpenAIRequest {
            model: request.model,
            messages,
            temperature: request.temperature,
            max_tokens: request.max_tokens,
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
                                        if let Some(choice) = chunk.choices.first() {
                                            if let Some(content) = &choice.delta.content {
                                                let _ = tx.send(Ok(content.clone())).await;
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
