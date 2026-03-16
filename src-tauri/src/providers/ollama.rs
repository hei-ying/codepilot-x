//! Ollama Provider (Local Models)

use async_trait::async_trait;
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};

use crate::providers::{AIProvider, ChatMessage, ChatRequest, ChatResponse, MessageRole, TokenUsage};

const DEFAULT_MODEL: &str = "llama2";
const DEFAULT_BASE_URL: &str = "http://localhost:11434";

/// Ollama API request
#[derive(Debug, Serialize)]
struct OllamaRequest {
    model: String,
    messages: Vec<OllamaMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    options: Option<Options>,
    stream: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct OllamaMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct Options {
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    num_predict: Option<u32>,
}

/// Ollama API response
#[derive(Debug, Deserialize)]
struct OllamaResponse {
    message: OllamaMessage,
    #[serde(rename = "eval_count")]
    eval_count: Option<u32>,
    #[serde(rename = "prompt_eval_count")]
    prompt_eval_count: Option<u32>,
    #[serde(rename = "total_duration")]
    total_duration: Option<u64>,
    done: bool,
}

/// Streaming response chunk
#[derive(Debug, Deserialize)]
struct StreamChunk {
    message: Option<OllamaMessage>,
    done: bool,
}

/// Ollama Provider
pub struct OllamaProvider {
    base_url: String,
}

impl Default for OllamaProvider {
    fn default() -> Self {
        Self {
            base_url: std::env::var("OLLAMA_HOST")
                .unwrap_or_else(|_| DEFAULT_BASE_URL.to_string()),
        }
    }
}

impl OllamaProvider {
    pub fn with_base_url(base_url: String) -> Self {
        Self { base_url }
    }

    fn headers(&self) -> crate::Result<HeaderMap> {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        Ok(headers)
    }

    fn convert_role(role: &MessageRole) -> String {
        match role {
            MessageRole::System => "system".to_string(),
            MessageRole::User => "user".to_string(),
            MessageRole::Assistant => "assistant".to_string(),
        }
    }

    /// List available models
    pub async fn list_models(&self) -> crate::Result<Vec<String>> {
        let client = reqwest::Client::new();
        let url = format!("{}/api/tags", self.base_url);

        let response = client
            .get(&url)
            .send()
            .await
            .map_err(|e| crate::CodePilotXError::Provider(e.to_string()))?;

        if !response.status().is_success() {
            return Ok(vec![]);
        }

        #[derive(Deserialize)]
        struct TagResponse {
            models: Vec<Model>,
        }

        #[derive(Deserialize)]
        struct Model {
            name: String,
        }

        let tags: TagResponse = response.json().await
            .map_err(|e| crate::CodePilotXError::Provider(e.to_string()))?;

        Ok(tags.models.into_iter().map(|m| m.name).collect())
    }
}

#[async_trait]
impl AIProvider for OllamaProvider {
    fn name(&self) -> &str {
        "Ollama"
    }

    fn available_models(&self) -> Vec<String> {
        // Return common models, actual list requires async call
        vec![
            "llama2".to_string(),
            "llama3".to_string(),
            "llama3.1".to_string(),
            "codellama".to_string(),
            "mistral".to_string(),
            "mixtral".to_string(),
            "phi3".to_string(),
            "gemma".to_string(),
            "gemma2".to_string(),
        ]
    }

    fn default_model(&self) -> String {
        DEFAULT_MODEL.to_string()
    }

    async fn chat(&self,
        request: ChatRequest,
    ) -> crate::Result<ChatResponse> {
        info!("Sending chat request to Ollama");

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(120))
            .build()
            .map_err(|e| crate::CodePilotXError::Provider(e.to_string()))?;

        let url = format!("{}/api/chat", self.base_url);

        let messages: Vec<OllamaMessage> = request.messages
            .into_iter()
            .map(|msg| OllamaMessage {
                role: Self::convert_role(&msg.role),
                content: msg.content,
            })
            .collect();

        let body = OllamaRequest {
            model: request.model,
            messages,
            options: Some(Options {
                temperature: request.temperature,
                num_predict: request.max_tokens,
            }),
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

        let ollama_response: OllamaResponse = response.json().await
            .map_err(|e| crate::CodePilotXError::Provider(e.to_string()))?;

        let content = ollama_response.message.content;
        let total_tokens = ollama_response.prompt_eval_count.unwrap_or(0)
            + ollama_response.eval_count.unwrap_or(0);

        Ok(ChatResponse {
            content,
            model: request.model,
            usage: Some(TokenUsage {
                prompt_tokens: ollama_response.prompt_eval_count.unwrap_or(0),
                completion_tokens: ollama_response.eval_count.unwrap_or(0),
                total_tokens,
            }),
        })
    }

    async fn stream_chat(&self,
        request: ChatRequest,
    ) -> crate::Result<mpsc::Receiver<crate::Result<String>>> {
        info!("Starting streaming chat with Ollama");

        let (tx, rx) = mpsc::channel(100);
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(300))
            .build()
            .map_err(|e| crate::CodePilotXError::Provider(e.to_string()))?;

        let url = format!("{}/api/chat", self.base_url);
        let headers = self.headers()?;

        let messages: Vec<OllamaMessage> = request.messages
            .into_iter()
            .map(|msg| OllamaMessage {
                role: Self::convert_role(&msg.role),
                content: msg.content,
            })
            .collect();

        let body = OllamaRequest {
            model: request.model,
            messages,
            options: Some(Options {
                temperature: request.temperature,
                num_predict: request.max_tokens,
            }),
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
                            if line.trim().is_empty() {
                                continue;
                            }
                            
                            match serde_json::from_str::<StreamChunk>(line) {
                                Ok(chunk) => {
                                    if chunk.done {
                                        break;
                                    }
                                    if let Some(message) = chunk.message {
                                        let _ = tx.send(Ok(message.content)).await;
                                    }
                                }
                                Err(e) => {
                                    debug!("Failed to parse stream chunk: {} - raw: {}", e, line);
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
