//! Chat Commands
//! 
//! Handles AI chat functionality including streaming responses,
//! chat history management, and conversation context.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tauri::{Emitter, State};
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};
use uuid::Uuid;

use crate::commands::{ApiResponse, StreamEvent};
use crate::models::chat::{Chat, ChatMessage, MessageRole};
use crate::providers::{ChatRequest, ChatMessage as ProviderMessage, MessageRole as ProviderRole};
use crate::TauriAppState;

/// Active stream cancellation flags
static ACTIVE_STREAMS: once_cell::sync::Lazy<Arc<RwlLock<std::collections::HashMap<String, Arc<AtomicBool>>>>> =
    once_cell::sync::Lazy::new(|| Arc::new(RwLock::new(std::collections::HashMap::new())));

/// Send a message and get a non-streaming response
#[tauri::command]
pub async fn send_message(
    state: State<'_, TauriAppState>,
    chat_id: String,
    content: String,
    model: Option<String>,
) -> Result<ApiResponse<ChatMessage>, String> {
    debug!("Sending message to chat {}", chat_id);

    // Get or create chat
    let chat = if chat_id.is_empty() {
        let new_chat = Chat::new("New Chat".to_string());
        state.db.create_chat(&new_chat).await.map_err(|e| e.to_string())?;
        new_chat
    } else {
        state.db.get_chat(&chat_id).await
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "Chat not found".to_string())?
    };

    // Create user message
    let user_message = ChatMessage {
        id: Uuid::new_v4().to_string(),
        chat_id: chat.id.clone(),
        role: MessageRole::User,
        content: content.clone(),
        model: None,
        created_at: chrono::Utc::now(),
        tokens: None,
    };
    state.db.create_message(&user_message).await.map_err(|e| e.to_string())?;

    // Build conversation context
    let messages = build_conversation_context(&state, &chat.id, &content
    ).await.map_err(|e| e.to_string())?;

    // Get provider and send request
    let provider_id = model.unwrap_or_else(|| "claude".to_string());
    let providers = state.providers.read().await;
    let provider = providers.get(&provider_id)
        .ok_or_else(|| format!("Provider {} not found", provider_id))?;

    let request = ChatRequest {
        model: provider.default_model(),
        messages,
        stream: false,
        temperature: Some(0.7),
        max_tokens: Some(4096),
    };

    match provider.chat(request).await {
        Ok(response) => {
            let assistant_message = ChatMessage {
                id: Uuid::new_v4().to_string(),
                chat_id: chat.id,
                role: MessageRole::Assistant,
                content: response.content.clone(),
                model: Some(provider_id),
                created_at: chrono::Utc::now(),
                tokens: response.usage.map(|u| u.total_tokens),
            };
            state.db.create_message(&assistant_message).await.map_err(|e| e.to_string())?;
            
            Ok(ApiResponse::success(assistant_message))
        }
        Err(e) => {
            error!("Provider error: {}", e);
            Ok(ApiResponse::error(e.to_string()))
        }
    }
}

/// Send a message and stream the response
#[tauri::command]
pub async fn send_message_stream(
    window: tauri::Window,
    state: State<'_, TauriAppState>,
    chat_id: String,
    content: String,
    model: Option<String>,
) -> Result<ApiResponse<String>, String> {
    let stream_id = Uuid::new_v4().to_string();
    info!("Starting message stream {}", stream_id);

    // Create cancellation flag
    let cancel_flag = Arc::new(AtomicBool::new(false));
    {
        let mut streams = ACTIVE_STREAMS.write().await;
        streams.insert(stream_id.clone(), cancel_flag.clone());
    }

    // Get or create chat
    let chat = if chat_id.is_empty() {
        let new_chat = Chat::new("New Chat".to_string());
        state.db.create_chat(&new_chat).await.map_err(|e| e.to_string())?;
        new_chat
    } else {
        state.db.get_chat(&chat_id).await
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "Chat not found".to_string())?
    };

    // Create user message
    let user_message = ChatMessage {
        id: Uuid::new_v4().to_string(),
        chat_id: chat.id.clone(),
        role: MessageRole::User,
        content: content.clone(),
        model: None,
        created_at: chrono::Utc::now(),
        tokens: None,
    };
    state.db.create_message(&user_message).await.map_err(|e| e.to_string())?;

    // Build conversation context
    let messages = build_conversation_context(&state, &chat.id, &content
    ).await.map_err(|e| e.to_string())?;

    // Get provider
    let provider_id = model.unwrap_or_else(|| "claude".to_string());
    let providers = state.providers.read().await;
    let provider = providers.get(&provider_id)
        .ok_or_else(|| format!("Provider {} not found", provider_id))?;

    let request = ChatRequest {
        model: provider.default_model(),
        messages,
        stream: true,
        temperature: Some(0.7),
        max_tokens: Some(4096),
    };

    // Clone values for the spawned task
    let window_clone = window.clone();
    let stream_id_clone = stream_id.clone();
    let db = state.db.clone();
    let chat_id_clone = chat.id.clone();
    let provider_model = provider.default_model();

    // Start streaming in background
    tauri::async_runtime::spawn(async move {
        let mut full_content = String::new();
        
        match provider.stream_chat(request).await {
            Ok(mut stream) => {
                while let Some(chunk) = stream.recv().await {
                    // Check cancellation
                    if cancel_flag.load(Ordering::Relaxed) {
                        warn!("Stream {} cancelled", stream_id_clone);
                        let _ = window_clone.emit(&format!("stream-{}", stream_id_clone), 
                            StreamEvent::Error("Cancelled".to_string()));
                        break;
                    }

                    match chunk {
                        Ok(text) => {
                            full_content.push_str(&text);
                            let _ = window_clone.emit(
                                &format!("stream-{}", stream_id_clone),
                                StreamEvent::Chunk(text)
                            );
                        }
                        Err(e) => {
                            error!("Stream error: {}", e);
                            let _ = window_clone.emit(
                                &format!("stream-{}", stream_id_clone),
                                StreamEvent::Error(e.to_string())
                            );
                            break;
                        }
                    }
                }

                // Save assistant message
                if !full_content.is_empty() {
                    let assistant_message = ChatMessage {
                        id: Uuid::new_v4().to_string(),
                        chat_id: chat_id_clone,
                        role: MessageRole::Assistant,
                        content: full_content,
                        model: Some(provider_model),
                        created_at: chrono::Utc::now(),
                        tokens: None,
                    };
                    if let Err(e) = db.create_message(&assistant_message).await {
                        error!("Failed to save message: {}", e);
                    }
                }

                let _ = window_clone.emit(
                    &format!("stream-{}", stream_id_clone),
                    StreamEvent::Done
                );
            }
            Err(e) => {
                error!("Failed to start stream: {}", e);
                let _ = window_clone.emit(
                    &format!("stream-{}", stream_id_clone),
                    StreamEvent::Error(e.to_string())
                );
            }
        }

        // Cleanup
        let mut streams = ACTIVE_STREAMS.write().await;
        streams.remove(&stream_id_clone);
    });

    Ok(ApiResponse::success(stream_id))
}

/// Cancel an active stream
#[tauri::command]
pub async fn cancel_stream(stream_id: String) -> Result<ApiResponse<bool>, String> {
    let streams = ACTIVE_STREAMS.read().await;
    if let Some(flag) = streams.get(&stream_id) {
        flag.store(true, Ordering::Relaxed);
        Ok(ApiResponse::success(true))
    } else {
        Ok(ApiResponse::error("Stream not found"))
    }
}

/// Get chat history
#[tauri::command]
pub async fn get_chat_history(
    state: State<'_, TauriAppState>,
    chat_id: String,
    limit: Option<i64>,
) -> Result<ApiResponse<Vec<ChatMessage>>, String> {
    match state.db.get_messages(&chat_id, limit.unwrap_or(100)
    ).await {
        Ok(messages) => Ok(ApiResponse::success(messages)),
        Err(e) => Ok(ApiResponse::error(e.to_string())),
    }
}

/// Create a new chat
#[tauri::command]
pub async fn create_chat(
    state: State<'_, TauriAppState>,
    title: Option<String>,
) -> Result<ApiResponse<Chat>, String> {
    let chat = Chat::new(title.unwrap_or_else(|| "New Chat".to_string()));
    match state.db.create_chat(&chat).await {
        Ok(_) => Ok(ApiResponse::success(chat)),
        Err(e) => Ok(ApiResponse::error(e.to_string())),
    }
}

/// Delete a chat
#[tauri::command]
pub async fn delete_chat(
    state: State<'_, TauriAppState>,
    chat_id: String,
) -> Result<ApiResponse<bool>, String> {
    match state.db.delete_chat(&chat_id).await {
        Ok(_) => Ok(ApiResponse::success(true)),
        Err(e) => Ok(ApiResponse::error(e.to_string())),
    }
}

/// Get all chats
#[tauri::command]
pub async fn get_chats(
    state: State<'_, TauriAppState>,
    limit: Option<i64>,
) -> Result<ApiResponse<Vec<Chat>>, String> {
    match state.db.get_chats(limit.unwrap_or(100)
    ).await {
        Ok(chats) => Ok(ApiResponse::success(chats)),
        Err(e) => Ok(ApiResponse::error(e.to_string())),
    }
}

/// Build conversation context for AI provider
async fn build_conversation_context(
    state: &TauriAppState,
    chat_id: &str,
    new_message: &str,
) -> crate::Result<Vec<ProviderMessage>> {
    let history = state.db.get_messages(chat_id, 20).await?;
    
    let mut messages: Vec<ProviderMessage> = history
        .into_iter()
        .map(|msg| ProviderMessage {
            role: match msg.role {
                MessageRole::User => ProviderRole::User,
                MessageRole::Assistant => ProviderRole::Assistant,
                MessageRole::System => ProviderRole::System,
            },
            content: msg.content,
        })
        .collect();

    // Add system context
    if messages.is_empty() {
        messages.insert(0, ProviderMessage {
            role: ProviderRole::System,
            content: "You are CodePilotX, an AI coding assistant. Help users with programming tasks, code review, and software development.".to_string(),
        });
    }

    // Add workspace context if available
    let workspace_ctx = state.workspace.read().await.get_context_string().await;
    if !workspace_ctx.is_empty() {
        messages.insert(1, ProviderMessage {
            role: ProviderRole::System,
            content: format!("Workspace context: {}", workspace_ctx),
        });
    }

    Ok(messages)
}
