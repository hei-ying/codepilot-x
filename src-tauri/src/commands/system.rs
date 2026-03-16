//! System Commands
//! 
//! Handles system information, settings, provider management,
//! and workspace indexing operations.

use serde::{Deserialize, Serialize};
use tauri::State;
use tracing::{debug, error, info, warn};

use crate::commands::ApiResponse;
use crate::TauriAppState;

/// System information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub version: String,
    pub os: String,
    pub arch: String,
    pub workspace_path: String,
    pub indexed_files: usize,
    pub total_files: usize,
}

/// Provider information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderInfo {
    pub id: String,
    pub name: String,
    pub models: Vec<String>,
    pub default_model: String,
    pub enabled: bool,
}

/// Settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub theme: String,
    pub language: String,
    pub default_provider: String,
    pub auto_index: bool,
    pub max_tokens: u32,
    pub temperature: f32,
    pub enable_bridge: bool,
    pub bridge_telegram: bool,
    pub bridge_discord: bool,
    pub bridge_webhook: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            language: "en".to_string(),
            default_provider: "claude".to_string(),
            auto_index: true,
            max_tokens: 4096,
            temperature: 0.7,
            enable_bridge: false,
            bridge_telegram: false,
            bridge_discord: false,
            bridge_webhook: false,
        }
    }
}

/// Indexing status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexingStatus {
    pub is_indexing: bool,
    pub total_files: usize,
    pub processed_files: usize,
    pub current_file: Option<String>,
    pub last_indexed: Option<chrono::DateTime<chrono::Utc>>,
}

/// Get system information
#[tauri::command]
pub async fn get_system_info(
    state: State<'_, TauriAppState>,
) -> Result<ApiResponse<SystemInfo>, String> {
    debug!("Getting system info");

    let workspace = state.workspace.read().await;
    let (indexed, total) = workspace.get_index_stats().await;

    let info = SystemInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        workspace_path: workspace.root_path().to_string_lossy().to_string(),
        indexed_files: indexed,
        total_files: total,
    };

    Ok(ApiResponse::success(info))
}

/// Get settings
#[tauri::command]
pub async fn get_settings(
    state: State<'_, TauriAppState>,
) -> Result<ApiResponse<Settings>, String> {
    debug!("Getting settings");

    match state.db.get_settings().await {
        Ok(Some(settings)) => {
            // Parse stored settings
            let settings: Settings = serde_json::from_str(&settings)
                .unwrap_or_default();
            Ok(ApiResponse::success(settings))
        }
        _ => Ok(ApiResponse::success(Settings::default())),
    }
}

/// Update settings
#[tauri::command]
pub async fn update_settings(
    state: State<'_, TauriAppState>,
    settings: Settings,
) -> Result<ApiResponse<bool>, String> {
    info!("Updating settings");

    let settings_json = serde_json::to_string(&settings)
        .map_err(|e| e.to_string())?;

    match state.db.save_settings(&settings_json).await {
        Ok(_) => {
            // Update bridge configuration
            let mut bridge = state.bridge.write().await;
            if settings.enable_bridge {
                if let Err(e) = bridge.enable(settings.bridge_telegram, settings.bridge_discord, settings.bridge_webhook).await {
                    warn!("Failed to enable bridge: {}", e);
                }
            } else {
                if let Err(e) = bridge.disable().await {
                    warn!("Failed to disable bridge: {}", e);
                }
            }

            Ok(ApiResponse::success(true))
        }
        Err(e) => {
            error!("Failed to save settings: {}", e);
            Ok(ApiResponse::error(format!("Failed to save settings: {}", e)))
        }
    }
}

/// Get available providers
#[tauri::command]
pub async fn get_providers(
    state: State<'_, TauriAppState>,
) -> Result<ApiResponse<Vec<ProviderInfo>>, String> {
    debug!("Getting providers");

    let providers = state.providers.read().await;
    let configs = state.db.get_provider_configs().await
        .map_err(|e| e.to_string())?;

    let provider_infos: Vec<ProviderInfo> = configs
        .into_iter()
        .filter_map(|config| {
            providers.get(&config.id).map(|provider| ProviderInfo {
                id: config.id.clone(),
                name: config.name.clone(),
                models: provider.available_models(),
                default_model: provider.default_model(),
                enabled: config.enabled,
            })
        })
        .collect();

    Ok(ApiResponse::success(provider_infos))
}

/// Test a provider connection
#[tauri::command]
pub async fn test_provider(
    state: State<'_, TauriAppState>,
    provider_id: String,
    api_key: Option<String>,
) -> Result<ApiResponse<bool>, String> {
    info!("Testing provider: {}", provider_id);

    let providers = state.providers.read().await;
    
    match providers.get(&provider_id) {
        Some(provider) => {
            // Test with a simple request
            use crate::providers::{ChatRequest, ChatMessage, MessageRole};
            
            let request = ChatRequest {
                model: provider.default_model(),
                messages: vec![ChatMessage {
                    role: MessageRole::User,
                    content: "Hi".to_string(),
                }],
                stream: false,
                temperature: Some(0.0),
                max_tokens: Some(10),
            };

            match provider.chat(request).await {
                Ok(_) => Ok(ApiResponse::success(true)),
                Err(e) => {
                    error!("Provider test failed: {}", e);
                    Ok(ApiResponse::error(format!("Test failed: {}", e)))
                }
            }
        }
        None => Ok(ApiResponse::error("Provider not found")),
    }
}

/// Start workspace indexing
#[tauri::command]
pub async fn index_workspace(
    state: State<'_, TauriAppState>,
) -> Result<ApiResponse<bool>, String> {
    info!("Starting workspace indexing");

    let workspace = state.workspace.read().await;
    
    match workspace.start_indexing().await {
        Ok(_) => Ok(ApiResponse::success(true)),
        Err(e) => {
            error!("Failed to start indexing: {}", e);
            Ok(ApiResponse::error(format!("Indexing failed: {}", e)))
        }
    }
}

/// Get indexing status
#[tauri::command]
pub async fn get_indexing_status(
    state: State<'_, TauriAppState>,
) -> Result<ApiResponse<IndexingStatus>, String> {
    let workspace = state.workspace.read().await;
    let status = workspace.get_indexing_status().await;

    Ok(ApiResponse::success(IndexingStatus {
        is_indexing: status.is_indexing,
        total_files: status.total_files,
        processed_files: status.processed_files,
        current_file: status.current_file,
        last_indexed: status.last_indexed,
    }))
}
