mod config;
mod db;
mod media_server;
mod mpris;
mod tray;

use serde::Serialize;
use std::fs;
use std::path::Path;
use std::sync::Mutex;
use tauri::{Manager, State};
use uuid::Uuid;

use config::{config_file_path, data_db_path, load_config, save_config, AppConfig, AppPaths, MediaItem};
use db::{
    create_goal, create_note, create_subject, delete_goal, delete_note, delete_subject,
    export_data, export_notes_markdown, get_stats, init_db, list_goals, list_notes,
    list_recent_sessions, list_subjects, log_session, toggle_goal, DbState, Goal, NewSessionInput,
    NoteItem, StatsSummary, StudySession, Subject,
};
use media_server::{start_media_server, MediaServerInfo};
use mpris::{get_mpris_state, send_mpris_action, MprisState};

#[derive(Serialize)]
struct MediaServerPayload {
    port: u16,
    token: String,
}

#[tauri::command]
fn get_media_server_info(state: State<'_, MediaServerInfo>) -> MediaServerPayload {
    MediaServerPayload {
        port: state.port,
        token: state.token.clone(),
    }
}

#[tauri::command]
fn get_config() -> Result<AppConfig, String> {
    load_config()
}

#[tauri::command]
fn update_config(cfg: AppConfig) -> Result<(), String> {
    save_config(&cfg)
}

#[tauri::command]
fn get_app_paths() -> Result<AppPaths, String> {
    Ok(AppPaths {
        config_path: config_file_path()?.to_string_lossy().to_string(),
        db_path: data_db_path()?.to_string_lossy().to_string(),
    })
}

#[tauri::command]
fn scan_audio_folder(folder_path: String) -> Result<Vec<MediaItem>, String> {
    let dir = Path::new(&folder_path);
    if !dir.is_dir() {
        return Err("Selected path is not a folder".into());
    }
    let allowed = ["mp3", "ogg", "opus", "flac", "wav", "m4a", "webm"];
    let mut items = Vec::new();
    let entries = fs::read_dir(dir).map_err(|e| format!("Folder unreadable: {e}"))?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() {
            if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                if allowed.contains(&ext.to_lowercase().as_str()) {
                    let name = p
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Audio")
                        .to_string();
                    items.push(MediaItem {
                        id: Uuid::new_v4().to_string(),
                        name,
                        path: p.to_string_lossy().to_string(),
                        kind: "audio".into(),
                    });
                }
            }
        }
    }
    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(items)
}

#[tauri::command]
fn cmd_list_subjects(state: State<'_, DbState>) -> Result<Vec<Subject>, String> {
    let conn = state.0.lock().map_err(|_| "DB lock error")?;
    list_subjects(&conn)
}

#[tauri::command]
fn cmd_create_subject(
    state: State<'_, DbState>,
    name: String,
    color: String,
) -> Result<Subject, String> {
    let conn = state.0.lock().map_err(|_| "DB lock error")?;
    create_subject(&conn, name, color)
}

#[tauri::command]
fn cmd_delete_subject(state: State<'_, DbState>, id: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "DB lock error")?;
    delete_subject(&conn, &id)
}

#[tauri::command]
fn cmd_list_goals(
    state: State<'_, DbState>,
    include_history: bool,
) -> Result<Vec<Goal>, String> {
    let conn = state.0.lock().map_err(|_| "DB lock error")?;
    list_goals(&conn, include_history)
}

#[tauri::command]
fn cmd_create_goal(
    state: State<'_, DbState>,
    title: String,
    subject_id: Option<String>,
) -> Result<Goal, String> {
    let conn = state.0.lock().map_err(|_| "DB lock error")?;
    create_goal(&conn, title, subject_id)
}

#[tauri::command]
fn cmd_toggle_goal(state: State<'_, DbState>, id: String) -> Result<Goal, String> {
    let conn = state.0.lock().map_err(|_| "DB lock error")?;
    toggle_goal(&conn, &id)
}

#[tauri::command]
fn cmd_delete_goal(state: State<'_, DbState>, id: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "DB lock error")?;
    delete_goal(&conn, &id)
}

#[tauri::command]
fn cmd_list_notes(state: State<'_, DbState>) -> Result<Vec<NoteItem>, String> {
    let conn = state.0.lock().map_err(|_| "DB lock error")?;
    list_notes(&conn)
}

#[tauri::command]
fn cmd_create_note(
    state: State<'_, DbState>,
    content: String,
    subject_id: Option<String>,
) -> Result<NoteItem, String> {
    let conn = state.0.lock().map_err(|_| "DB lock error")?;
    create_note(&conn, content, subject_id)
}

#[tauri::command]
fn cmd_delete_note(state: State<'_, DbState>, id: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "DB lock error")?;
    delete_note(&conn, &id)
}

#[tauri::command]
fn cmd_export_notes_md(state: State<'_, DbState>, target_path: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "DB lock error")?;
    export_notes_markdown(&conn, &target_path)
}

#[tauri::command]
fn cmd_set_tray_tooltip(app: tauri::AppHandle, text: String) -> Result<(), String> {
    if let Some(tray) = app.tray_by_id("main-tray") {
        let _ = tray.set_tooltip(Some(text));
    }
    Ok(())
}

#[tauri::command]
fn cmd_log_session(
    state: State<'_, DbState>,
    input: NewSessionInput,
) -> Result<StudySession, String> {
    let conn = state.0.lock().map_err(|_| "DB lock error")?;
    log_session(&conn, input)
}

#[tauri::command]
fn cmd_list_recent_sessions(
    state: State<'_, DbState>,
    limit: i64,
) -> Result<Vec<StudySession>, String> {
    let conn = state.0.lock().map_err(|_| "DB lock error")?;
    list_recent_sessions(&conn, limit)
}

#[tauri::command]
fn cmd_get_stats(state: State<'_, DbState>, range: String) -> Result<StatsSummary, String> {
    let conn = state.0.lock().map_err(|_| "DB lock error")?;
    get_stats(&conn, &range)
}

#[tauri::command]
fn cmd_export_data(
    state: State<'_, DbState>,
    format: String,
    target_path: String,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "DB lock error")?;
    export_data(&conn, &format, &target_path)
}

#[tauri::command]
async fn cmd_mpris_get_state(preferred_player: Option<String>) -> MprisState {
    get_mpris_state(preferred_player).await
}

#[tauri::command]
async fn cmd_mpris_action(bus_name: String, action: String) -> Result<(), String> {
    send_mpris_action(&bus_name, &action).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let conn = init_db().expect("Failed to initialize SQLite database");
    let media_info = start_media_server().expect("Failed to start local media server");

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .manage(DbState(Mutex::new(conn)))
        .manage(media_info)
        .setup(|app| {
            if let Some(win) = app.get_webview_window("main") {
                if let Ok(icon) = tauri::image::Image::from_bytes(include_bytes!("../icons/128x128.png")) {
                    let _ = win.set_icon(icon);
                } else if let Some(icon) = app.default_window_icon().cloned() {
                    let _ = win.set_icon(icon);
                }
            }
            let _ = tray::setup_tray(app);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            update_config,
            get_app_paths,
            get_media_server_info,
            scan_audio_folder,
            cmd_list_subjects,
            cmd_create_subject,
            cmd_delete_subject,
            cmd_list_goals,
            cmd_create_goal,
            cmd_toggle_goal,
            cmd_delete_goal,
            cmd_list_notes,
            cmd_create_note,
            cmd_delete_note,
            cmd_export_notes_md,
            cmd_set_tray_tooltip,
            cmd_log_session,
            cmd_list_recent_sessions,
            cmd_get_stats,
            cmd_export_data,
            cmd_mpris_get_state,
            cmd_mpris_action,
        ])
        .run(tauri::generate_context!())
        .expect("error while running StudySpace");
}
