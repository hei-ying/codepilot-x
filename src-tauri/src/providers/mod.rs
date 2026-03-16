//! AI Provider Module
//! 
//! Provides unified interface for different AI providers:
//! - Claude (Anthropic)
//! - OpenAI (GPT models)
//! - Gemini (Google)
//! - Ollama (local models)

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub mod claude;
pub mod openai;
pub mod gemini;
pub mod ollama;

pub use claude::ClaudeProvider;
pub use openai::OpenAIProvider;
pub use gemini::GeminiProvider;
pub use ollama::OllamaProvider;

/// Message role for chat
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MessageRole {
    System,
    User,
    Assistant,
}

/// Chat message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: MessageRole,
    pub content: String,
}

/// Chat request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub stream: bool,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
}

/// Token usage information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// Chat response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub content: String,
    pub model: String,
    pub usage: Option<TokenUsage>,
}

/// AI Provider trait
#[async_trait]
pub trait AIProvider: Send + Sync {
    /// Get provider name
    fn name(&self) -> &str;
    
    /// Get available models
    fn available_models(&self) -> Vec<String>;
    
    /// Get default model
    fn default_model(&self) -> String;
    
    /// Send a chat request (non-streaming)
    async fn chat(&self,
        request: ChatRequest,
    ) -> crate::Result<ChatResponse>;
    
    /// Send a chat request (streaming)
    async fn stream_chat(&self,
        request: ChatRequest,
    ) -> crate::Result<tokio::sync::mpsc::Receiver<crate::Result<String>>>;
}

/// Provider configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub id: String,
    pub name: String,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub enabled: bool,
}

/// Registry of AI providers
pub struct ProviderRegistry {
    providers: HashMap<String, Box<dyn AIProvider>>,
}

impl Default for ProviderRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ProviderRegistry {
    /// Create a new provider registry with default providers
    pub fn new() -> Self {
        let mut registry = Self {
            providers: HashMap::new(),
        };

        // Register default providers
        registry.register(Box::new(ClaudeProvider::default()));
        registry.register(Box::new(OpenAIProvider::default()));
        registry.register(Box::new(GeminiProvider::default()));
        registry.register(Box::new(OllamaProvider::default()));

        registry
    }

    /// Register a provider
    pub fn register(&mut self,
        provider: Box<dyn AIProvider>,
    ) {
        let id = provider.name().to_lowercase().replace(' ', "_");
        self.providers.insert(id, provider);
    }

    /// Get a provider by ID
    pub fn get(&self, id: &str) -> Option<&dyn AIProvider> {
        self.providers.get(id).map(|p| p.as_ref())
    }

    /// Get all provider IDs
    pub fn list(&self) -> Vec<String> {
        self.providers.keys().cloned().collect()
    }

    /// Remove a provider
    pub fn remove(&mut self, id: &str) -> Option<Box<dyn AIProvider>> {
        self.providers.remove(id)
    }
}
