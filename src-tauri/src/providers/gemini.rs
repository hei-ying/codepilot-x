//! Google Gemini Provider

use async_trait::async_trait;
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::mpsc;
use tracing::{debug, error, info};

use crate::providers::{AIProvider, ChatMessage, ChatRequest, ChatResponse, MessageRole, TokenUsage};

const DEFAULT_MODEL: &str = "gemini-1.5-pro-latest";
const API_BASE: &str = "https://generativelanguage.googleapis.com/v1beta";

/// Gemini API request
#[derive(Debug, Serialize)]
struct GeminiRequest {
    contents: Vec<Content>,
    #[serde(skip_serializing_if = "Option::is_none")]
    generation_config: Option<GenerationConfig>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Content {
    role: String,
    parts: Vec<Part>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Part {
    text: String,
}

#[derive(Debug, Serialize)]
struct GenerationConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_output_tokens: Option<u32>,
}

/// Gemini API response
#[derive(Debug, Deserialize)]
struct GeminiResponse {
    candidates: Vec<Candidate>,
    #[serde(rename = "usageMetadata")]
    usage_metadata: Option<UsageMetadata>,
}

#[derive(Debug, Deserialize)]
struct Candidate {
    content: Content,
    #[serde(rename = "finishReason")]
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UsageMetadata {
    #[serde(rename = "promptTokenCount")]
    prompt_token_count: u32,
    #[serde(rename = "candidatesTokenCount")]
    candidates_token_count: u32,
    #[serde(rename = "totalTokenCount")]
    total_token_count: u32,
}

/// Streaming chunk
#[derive(Debug, Deserialize)]
struct StreamChunk {
    candidates: Vec<Candidate>,
}

/// Gemini Provider
pub struct GeminiProvider {
    api_key: Option<String>,
    base_url: String,
}

impl Default for GeminiProvider {
    fn default() -> Self {
        Self {
            api_key: std::env::var("GOOGLE_API_KEY").ok(),
            base_url: API_BASE.to_string(),
        }
    }
}

impl GeminiProvider {
    pub fn with_api_key(api_key: String) -> Self {
        Self {
            api_key: Some(api_key),
            base_url: API_BASE.to_string(),
        }
    }

    fn headers(&self) -> crate::Result<HeaderMap> {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        Ok(headers)
    }

    fn get_api_key(&self) -> crate::Result<String> {
        self.api_key.clone().ok_or_else(|| {
            crate::CodePilotXError::Provider("GOOGLE_API_KEY not set".to_string())
        })
    }

    fn convert_role(role: &MessageRole) -> String {
        match role {
            MessageRole::System => "user".to_string(), // Gemini doesn't have system role
            MessageRole::User => "user".to_string(),
            MessageRole::Assistant => "model".to_string(),
        }
    }
}

#[async_trait]
impl AIProvider for GeminiProvider {
    fn name(&self) -> &str {
        "Gemini"
    }

    fn available_models(&self) -> Vec<String> {
        vec![
            "gemini-1.5-pro-latest".to_string(),
            "gemini-1.5-flash-latest".to_string(),
            "gemini-1.0-pro".to_string(),
        ]
    }

    fn default_model(&self) -> String {
        DEFAULT_MODEL.to_string()
    }

    async fn chat(&self,
        request: ChatRequest,
    ) -> crate::Result<ChatResponse> {
        info!("Sending chat request to Gemini");

        let client = reqwest::Client::new();
        let api_key = self.get_api_key()?;
        let url = format!(
            "{}/models/{}:generateContent?key={}",
            self.base_url,
            request.model,
            api_key
        );

        let contents: Vec<Content> = request.messages
            .into_iter()
            .map(|msg| Content {
                role: Self::convert_role(&msg.role),
                parts: vec![Part { text: msg.content }],
            })
            .collect();

        let body = GeminiRequest {
            contents,
            generation_config: Some(GenerationConfig {
                temperature: request.temperature,
                max_output_tokens: request.max_tokens,
            }),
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

        let gemini_response: GeminiResponse = response.json().await
            .map_err(|e| crate::CodePilotXError::Provider(e.to_string()))?;

        let content = gemini_response.candidates
            .first()
            .and_then(|c| c.content.parts.first())
            .map(|p| p.text.clone())
            .unwrap_or_default();

        Ok(ChatResponse {
            content,
            model: request.model,
            usage: gemini_response.usage_metadata.map(|u| TokenUsage {
                prompt_tokens: u.prompt_token_count,
                completion_tokens: u.candidates_token_count,
                total_tokens: u.total_token_count,
            }),
        })
    }

    async fn stream_chat(&self,
        request: ChatRequest,
    ) -> crate::Result<mpsc::Receiver<crate::Result<String>>> {
        info!("Starting streaming chat with Gemini");

        let (tx, rx) = mpsc::channel(100);
        let client = reqwest::Client::new();
        let api_key = self.get_api_key()?;
        let url = format!(
            "{}/models/{}:streamGenerateContent?alt=sse&key={}",
            self.base_url,
            request.model,
            api_key
        );
        let headers = self.headers()?;

        let contents: Vec<Content> = request.messages
            .into_iter()
            .map(|msg| Content {
                role: Self::convert_role(&msg.role),
                parts: vec![Part { text: msg.content }],
            })
            .collect();

        let body = GeminiRequest {
            contents,
            generation_config: Some(GenerationConfig {
                temperature: request.temperature,
                max_output_tokens: request.max_tokens,
            }),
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
                                
                                match serde_json::from_str::<StreamChunk>(data) {
                                    Ok(chunk) => {
                                        if let Some(candidate) = chunk.candidates.first() {
                                            if let Some(part) = candidate.content.parts.first() {
                                                let _ = tx.send(Ok(part.text.clone())).await;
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
