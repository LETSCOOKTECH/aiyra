#![deny(clippy::cognitive_complexity)]
#![deny(clippy::todo)]

pub mod db;
pub mod execution;
pub mod intelligence;
pub mod kernel;
pub mod runtime;
pub mod security;
pub mod simulator;
pub mod workspace;

use runtime::event_stream::EventStream;
use tauri::{Emitter, Manager};
use workspace::manager::WorkspaceManager;
use workspace::models::WorkspaceMetadata;

#[tauri::command]
async fn create_workspace(
    name: String,
    app: tauri::AppHandle,
) -> Result<WorkspaceMetadata, String> {
    let workspace_manager = app.state::<WorkspaceManager>();
    workspace_manager
        .create(&name)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn open_workspace(
    id: String,
    session_id: String,
    app: tauri::AppHandle,
) -> Result<WorkspaceMetadata, String> {
    let workspace_manager = app.state::<WorkspaceManager>();
    workspace_manager
        .open(&id, &session_id)
        .await
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from(".aiyra"));
            std::fs::create_dir_all(&app_dir).unwrap();
            let workspaces_dir = app_dir.join("Workspaces");
            std::fs::create_dir_all(&workspaces_dir).unwrap();
            std::fs::create_dir_all(workspaces_dir.join("Templates")).unwrap();

            let db_path = app_dir.join("aiyra.db");

            let handle = app.handle().clone();

            tauri::async_runtime::spawn(async move {
                // 1. Initializing State
                let db_pool = match db::init_db(&db_path).await {
                    Ok(pool) => pool,
                    Err(e) => {
                        // Emit structured error to frontend before dying
                        handle
                            .emit(
                                "aiyra-error",
                                format!("Database initialization failed: {}", e),
                            )
                            .ok();
                        eprintln!("[AIYRA] FATAL: DB init failed: {}", e);
                        return;
                    }
                };
                let storage =
                    std::sync::Arc::new(crate::runtime::event_stream::InMemoryEventStorage::new());
                let event_stream = EventStream::new(storage);
                let workspace_manager =
                    WorkspaceManager::new(db_pool.clone(), event_stream.clone(), workspaces_dir);

                handle.manage(db_pool);
                handle.manage(event_stream.clone());
                handle.manage(workspace_manager);

                // 2. HealthCheck (Simulated for now, would verify DB integrity etc)
                // ...

                // 3. Ready
                handle.emit("runtime-ready", ()).ok();

                // 4. Event Bus Forwarder
                // EventStream::subscribe_all() returns Receiver<AiyraEvent> directly.
                // (This is distinct from SignalBus::subscribe_all which returns Result.)
                let mut rx = event_stream.subscribe_all().await;
                while let Ok(event) = rx.recv().await {
                    handle.emit("aiyra-event", event).ok();
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![create_workspace, open_workspace])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

pub mod algorithms;
pub mod brain;
pub mod missions;
