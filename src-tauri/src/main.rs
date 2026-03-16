//! CodePilotX Tauri Application Entry Point

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;
use tauri::{Manager, State};
use tracing::{info, error};

use codepilot_x_lib::{
    AppState, 
    commands::{chat, file, mcp, system},
    run_migrations,
};

/// Shared application state wrapper for Tauri
pub struct TauriAppState(pub Arc<AppState>);

impl std::ops::Deref for TauriAppState {
    type Target = AppState;
    
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[tokio::main]
async fn main() {
    // Initialize tracing subscriber
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env()
            .add_directive(tracing::Level::INFO.into()))
        .init();

    info!("Starting CodePilotX...");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_http::init())
        .setup(|app| {
            let handle = app.handle();
            
            // Get app data directory
            let app_dir = handle.path().app_data_dir()
                .expect("Failed to get app data directory");
            
            std::fs::create_dir_all(&app_dir)
                .expect("Failed to create app data directory");

            // Initialize app state in background
            tauri::async_runtime::spawn(async move {
                match AppState::new(&app_dir).await {
                    Ok(state) => {
                        // Run migrations
                        if let Err(e) = run_migrations(&state.db).await {
                            error!("Failed to run migrations: {}", e);
                            return;
                        }
                        
                        // Store state in app handle
                        handle.manage(TauriAppState(Arc::new(state)));
                        info!("CodePilotX initialized successfully");
                    }
                    Err(e) => {
                        error!("Failed to initialize CodePilotX: {}", e);
                    }
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::Destroyed = event {
                // Graceful shutdown
                if let Some(state) = window.app_handle().try_state::<TauriAppState>() {
                    tauri::async_runtime::block_on(async {
                        state.shutdown().await;
                    });
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            // Chat commands
            chat::send_message,
            chat::send_message_stream,
            chat::get_chat_history,
            chat::create_chat,
            chat::delete_chat,
            chat::get_chats,
            chat::cancel_stream,
            
            // File commands
            file::read_file,
            file::write_file,
            file::list_directory,
            file::search_files,
            file::get_file_info,
            file::apply_edit,
            
            // MCP commands
            mcp::list_servers,
            mcp::add_server,
            mcp::remove_server,
            mcp::connect_server,
            mcp::disconnect_server,
            mcp::list_tools,
            mcp::call_tool,
            mcp::get_server_status,
            
            // System commands
            system::get_system_info,
            system::get_settings,
            system::update_settings,
            system::get_providers,
            system::test_provider,
            system::index_workspace,
            system::get_indexing_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

use std::ops::Deref;
