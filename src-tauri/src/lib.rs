mod database;
mod ssh_service;

use database::{AppSettings, SshConnection, DatabaseService, Group};
use ssh_service::SshService;
use tauri::{Manager, State};

struct AppState {
    db: DatabaseService,
    ssh: SshService,
}

#[tauri::command]
fn settings_get(state: State<AppState>) -> Result<AppSettings, String> {
    state.db.get_settings()
}

#[tauri::command]
fn settings_save(state: State<AppState>, settings: AppSettings) -> Result<AppSettings, String> {
    state.db.save_settings(settings)
}

#[tauri::command]
fn group_list(state: State<AppState>) -> Result<Vec<Group>, String> {
    state.db.get_groups()
}

#[tauri::command]
fn group_create(state: State<AppState>, group: serde_json::Value) -> Result<Group, String> {
    let name = group["name"].as_str().unwrap_or("");
    let description = group["description"].as_str();
    state.db.create_group(name, description)
}

#[tauri::command]
fn group_delete(state: State<AppState>, id: i64) -> Result<bool, String> {
    state.db.delete_group(id)
}

#[tauri::command]
fn connection_list(state: State<AppState>) -> Result<Vec<SshConnection>, String> {
    state.db.get_connections()
}

#[tauri::command]
fn connection_create(state: State<AppState>, conn: SshConnection) -> Result<SshConnection, String> {
    state.db.create_connection(&conn)
}

#[tauri::command]
fn connection_delete(state: State<AppState>, id: i64) -> Result<bool, String> {
    state.db.delete_connection(id)
}

#[tauri::command]
fn connection_update(state: State<AppState>, id: i64, conn: SshConnection) -> Result<bool, String> {
    state.db.update_connection(id, &conn)
}

#[tauri::command]
async fn ssh_connect(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    connection_id: i64,
) -> Result<String, String> {
    let conn = state.db.get_connection_by_id(connection_id)?;
    state.ssh.connect(
        app,
        conn.host,
        conn.port as u16,
        conn.username,
        conn.password,
        conn.timeout as u64,
    ).await
}

#[tauri::command]
async fn ssh_disconnect(state: State<'_, AppState>, session_id: String) -> Result<bool, String> {
    state.ssh.disconnect(&session_id).await
}

#[tauri::command]
async fn ssh_send_data(state: State<'_, AppState>, session_id: String, data: String) -> Result<bool, String> {
    state.ssh.send_data(&session_id, &data).await
}

#[tauri::command]
async fn ssh_resize(state: State<'_, AppState>, session_id: String, cols: u32, rows: u32) -> Result<bool, String> {
    state.ssh.resize(&session_id, cols, rows).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
            std::fs::create_dir_all(&app_data_dir).map_err(|e| e.to_string())?;
            let db_path = app_data_dir.join("ssh-manager.db");
            let db = DatabaseService::new(db_path.to_str().unwrap())?;
            db.init()?;

            let ssh = SshService::new();
            app.manage(AppState { db, ssh });
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                let app_handle = window.app_handle().clone();
                tauri::async_runtime::spawn(async move {
                    let state: State<AppState> = app_handle.state();
                    state.ssh.close_all().await;
                });
            }
        })
        .invoke_handler(tauri::generate_handler![
            settings_get,
            settings_save,
            group_list,
            group_create,
            group_delete,
            connection_list,
            connection_create,
            connection_delete,
            connection_update,
            ssh_connect,
            ssh_disconnect,
            ssh_send_data,
            ssh_resize,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
