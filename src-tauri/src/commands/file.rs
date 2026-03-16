//! File Commands
//! 
//! Handles file operations including reading, writing, searching,
//! and applying AI-generated edits to files.

use serde::{Deserialize, Serialize};
use tauri::State;
use tracing::{debug, error, info, warn};
use std::path::PathBuf;

use crate::commands::ApiResponse;
use crate::TauriAppState;
use crate::workspace::file_utils;

/// File information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub path: String,
    pub name: String,
    pub is_directory: bool,
    pub size: u64,
    pub modified_at: Option<chrono::DateTime<chrono::Utc>>,
    pub extension: Option<String>,
}

/// Directory entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryEntry {
    pub files: Vec<FileInfo>,
    pub path: String,
}

/// Read file contents
#[tauri::command]
pub async fn read_file(
    state: State<'_, TauriAppState>,
    path: String,
) -> Result<ApiResponse<String>, String> {
    debug!("Reading file: {}", path);

    // Security check: ensure path is within workspace
    let workspace = state.workspace.read().await;
    let full_path = workspace.resolve_path(&path).map_err(|e| e.to_string())?;

    match tokio::fs::read_to_string(&full_path).await {
        Ok(content) => {
            info!("Successfully read file: {}", path);
            Ok(ApiResponse::success(content))
        }
        Err(e) => {
            error!("Failed to read file {}: {}", path, e);
            Ok(ApiResponse::error(format!("Failed to read file: {}", e)))
        }
    }
}

/// Write file contents
#[tauri::command]
pub async fn write_file(
    state: State<'_, TauriAppState>,
    path: String,
    content: String,
) -> Result<ApiResponse<bool>, String> {
    debug!("Writing file: {}", path);

    let workspace = state.workspace.read().await;
    let full_path = workspace.resolve_path(&path).map_err(|e| e.to_string())?;

    // Ensure parent directory exists
    if let Some(parent) = full_path.parent() {
        if let Err(e) = tokio::fs::create_dir_all(parent).await {
            error!("Failed to create directory: {}", e);
            return Ok(ApiResponse::error(format!("Failed to create directory: {}", e)));
        }
    }

    match tokio::fs::write(&full_path, content).await {
        Ok(_) => {
            info!("Successfully wrote file: {}", path);
            // Trigger workspace re-index
            drop(workspace);
            let workspace = state.workspace.read().await;
            if let Err(e) = workspace.file_changed(&path).await {
                warn!("Failed to update index: {}", e);
            }
            Ok(ApiResponse::success(true))
        }
        Err(e) => {
            error!("Failed to write file {}: {}", path, e);
            Ok(ApiResponse::error(format!("Failed to write file: {}", e)))
        }
    }
}

/// List directory contents
#[tauri::command]
pub async fn list_directory(
    state: State<'_, TauriAppState>,
    path: String,
) -> Result<ApiResponse<DirectoryEntry>, String> {
    debug!("Listing directory: {}", path);

    let workspace = state.workspace.read().await;
    let full_path = workspace.resolve_path(&path).map_err(|e| e.to_string())?;

    match tokio::fs::read_dir(&full_path).await {
        Ok(mut entries) => {
            let mut files = Vec::new();
            
            while let Some(entry) = entries.next_entry().await.transpose() {
                match entry {
                    Ok(entry) => {
                        let metadata = match entry.metadata().await {
                            Ok(m) => m,
                            Err(_) => continue,
                        };

                        let name = entry.file_name().to_string_lossy().to_string();
                        let path_str = entry.path().to_string_lossy().to_string();
                        let extension = entry.path()
                            .extension()
                            .map(|e| e.to_string_lossy().to_string());

                        files.push(FileInfo {
                            path: path_str,
                            name,
                            is_directory: metadata.is_dir(),
                            size: metadata.len(),
                            modified_at: metadata.modified()
                                .ok()
                                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                                .map(|d| chrono::DateTime::from_timestamp(d.as_secs() as i64, 0))
                                .flatten(),
                            extension,
                        });
                    }
                    Err(e) => {
                        warn!("Error reading directory entry: {}", e);
                        continue;
                    }
                }
            }

            // Sort: directories first, then alphabetically
            files.sort_by(|a, b| {
                match (a.is_directory, b.is_directory) {
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                }
            });

            Ok(ApiResponse::success(DirectoryEntry {
                files,
                path: full_path.to_string_lossy().to_string(),
            }))
        }
        Err(e) => {
            error!("Failed to list directory {}: {}", path, e);
            Ok(ApiResponse::error(format!("Failed to list directory: {}", e)))
        }
    }
}

/// Search files in workspace
#[tauri::command]
pub async fn search_files(
    state: State<'_, TauriAppState>,
    query: String,
    file_pattern: Option<String>,
    max_results: Option<usize>,
) -> Result<ApiResponse<Vec<file_utils::SearchResult>>, String> {
    debug!("Searching files for: {}", query);

    let workspace = state.workspace.read().await;
    let max = max_results.unwrap_or(50);

    match workspace.search(&query, file_pattern.as_deref(), max).await {
        Ok(results) => Ok(ApiResponse::success(results)),
        Err(e) => {
            error!("Search failed: {}", e);
            Ok(ApiResponse::error(format!("Search failed: {}", e)))
        }
    }
}

/// Get file information
#[tauri::command]
pub async fn get_file_info(
    state: State<'_, TauriAppState>,
    path: String,
) -> Result<ApiResponse<FileInfo>, String> {
    debug!("Getting file info: {}", path);

    let workspace = state.workspace.read().await;
    let full_path = workspace.resolve_path(&path).map_err(|e| e.to_string())?;

    match tokio::fs::metadata(&full_path).await {
        Ok(metadata) => {
            let name = full_path.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let extension = full_path.extension()
                .map(|e| e.to_string_lossy().to_string());

            Ok(ApiResponse::success(FileInfo {
                path: full_path.to_string_lossy().to_string(),
                name,
                is_directory: metadata.is_dir(),
                size: metadata.len(),
                modified_at: metadata.modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| chrono::DateTime::from_timestamp(d.as_secs() as i64, 0))
                    .flatten(),
                extension,
            }))
        }
        Err(e) => {
            error!("Failed to get file info {}: {}", path, e);
            Ok(ApiResponse::error(format!("Failed to get file info: {}", e)))
        }
    }
}

/// Apply edit to file (AI-generated edit)
#[tauri::command]
pub async fn apply_edit(
    state: State<'_, TauriAppState>,
    path: String,
    old_text: String,
    new_text: String,
) -> Result<ApiResponse<bool>, String> {
    debug!("Applying edit to file: {}", path);

    let workspace = state.workspace.read().await;
    let full_path = workspace.resolve_path(&path).map_err(|e| e.to_string())?;

    // Read current content
    let content = match tokio::fs::read_to_string(&full_path).await {
        Ok(c) => c,
        Err(e) => return Ok(ApiResponse::error(format!("Failed to read file: {}", e))),
    };

    // Apply the edit
    if !content.contains(&old_text) {
        return Ok(ApiResponse::error("Old text not found in file"));
    }

    let new_content = content.replacen(&old_text, &new_text, 1);

    // Write back
    match tokio::fs::write(&full_path, new_content).await {
        Ok(_) => {
            info!("Successfully applied edit to file: {}", path);
            drop(workspace);
            let workspace = state.workspace.read().await;
            if let Err(e) = workspace.file_changed(&path).await {
                warn!("Failed to update index: {}", e);
            }
            Ok(ApiResponse::success(true))
        }
        Err(e) => {
            error!("Failed to write file {}: {}", path, e);
            Ok(ApiResponse::error(format!("Failed to write file: {}", e)))
        }
    }
}
