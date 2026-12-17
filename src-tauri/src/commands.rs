use crate::chrome;
use crate::db;
use crate::models::*;
use rusqlite::Connection;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::State;

pub struct AppState {
    pub db: Arc<Mutex<Connection>>,
    pub data_root: PathBuf,
    pub profiles_root: PathBuf,
    pub db_path: PathBuf,
}

fn lock(state: &AppState) -> Result<MutexGuard<'_, Connection>, String> {
    state
        .db
        .lock()
        .map_err(|_| "Database sedang sibuk".to_string())
}

#[tauri::command]
pub fn get_app_info(state: State<'_, AppState>) -> AppInfo {
    AppInfo {
        data_dir: state.data_root.to_string_lossy().to_string(),
        profiles_dir: state.profiles_root.to_string_lossy().to_string(),
        db_path: state.db_path.to_string_lossy().to_string(),
        chrome_user_data_dir: chrome::chrome_user_data_dir()
            .map(|path| path.to_string_lossy().to_string()),
        chrome_executable: chrome::chrome_executable()
            .map(|path| path.to_string_lossy().to_string()),
    }
}

#[tauri::command]
pub fn list_detected_chrome_profiles() -> Result<Vec<ChromeProfileCandidate>, String> {
    let dir = chrome::chrome_user_data_dir().ok_or_else(|| {
        "Direktori data Chrome tidak dapat ditentukan di sistem ini".to_string()
    })?;
    chrome::detect_profiles_in(&dir)
}

#[tauri::command]
pub async fn import_chrome_profiles(
    state: State<'_, AppState>,
    dir_names: Vec<String>,
) -> Result<Vec<ImportOutcome>, String> {
    let db = state.db.clone();
    let profiles_root = state.profiles_root.clone();
    let user_data = chrome::chrome_user_data_dir().ok_or_else(|| {
        "Direktori data Chrome tidak dapat ditentukan di sistem ini".to_string()
    })?;
    if !user_data.exists() {
        return Err(format!(
            "Direktori data Chrome tidak ditemukan: {}",
            user_data.display()
        ));
    }
    tauri::async_runtime::spawn_blocking(move || {
        chrome::import_profiles(&db, &profiles_root, &user_data, &dir_names)
    })
    .await
    .map_err(|e| format!("Impor gagal dijalankan: {}", e))
}

#[tauri::command]
pub fn create_profile(
    state: State<'_, AppState>,
    name: String,
    email: Option<String>,
) -> Result<ProfileSummary, String> {
    chrome::create_profile(&state.db, &state.profiles_root, &name, email.as_deref())
}

#[tauri::command]
pub fn list_profiles(
    state: State<'_, AppState>,
    filter: ProfileFilter,
) -> Result<Vec<ProfileSummary>, String> {
    let conn = lock(&state)?;
    let _ = chrome::sync_all_profile_metadata(&conn, &state.data_root);
    db::list_profiles(&conn, &filter)
}

#[tauri::command]
pub fn get_profile(state: State<'_, AppState>, id: String) -> Result<ProfileDetail, String> {
    let conn = lock(&state)?;
    let _ = chrome::sync_profile_metadata(&conn, &state.data_root, &id);
    db::get_profile(&conn, &id)
}

#[tauri::command]
pub fn launch_profile(state: State<'_, AppState>, id: String) -> Result<LaunchResult, String> {
    let profile = {
        let conn = lock(&state)?;
        db::get_profile_summary(&conn, &id)?
            .ok_or_else(|| "Profil tidak ditemukan".to_string())?
    };
    let profile_dir = state.data_root.join(&profile.data_dir);
    if !profile_dir.join("Default").is_dir() {
        return Err(format!(
            "Data profil tidak ditemukan di {}",
            profile_dir.display()
        ));
    }
    let executable = chrome::chrome_executable()
        .ok_or_else(|| "Google Chrome tidak ditemukan di sistem ini".to_string())?;
    chrome::launch_chrome(&executable, &profile_dir)?;
    {
        let conn = lock(&state)?;
        db::mark_launched(&conn, &id)?;
    }
    Ok(LaunchResult {
        launched: true,
        message: None,
    })
}

#[tauri::command]
pub fn delete_profile(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let data_dir = {
        let conn = lock(&state)?;
        db::get_profile_summary(&conn, &id)?
            .ok_or_else(|| "Profil tidak ditemukan".to_string())?
            .data_dir
    };
    let profile_dir = state.data_root.join(&data_dir);
    if !profile_dir.starts_with(&state.profiles_root) {
        return Err("Lokasi data profil tidak valid".to_string());
    }
    if profile_dir.exists() {
        fs::remove_dir_all(&profile_dir)
            .map_err(|e| format!("Gagal menghapus data profil: {}", e))?;
    }
    let conn = lock(&state)?;
    db::delete_profile(&conn, &id)
}

#[tauri::command]
pub fn list_filter_fields(
    state: State<'_, AppState>,
    scope: Option<String>,
) -> Result<Vec<KvField>, String> {
    let conn = lock(&state)?;
    db::list_kv_fields_for_scope(&conn, scope.as_deref())
}

#[tauri::command]
pub fn create_filter_field(
    state: State<'_, AppState>,
    name: String,
    field_type: String,
    scope: Option<String>,
) -> Result<KvField, String> {
    let conn = lock(&state)?;
    db::create_kv_field_scoped(
        &conn,
        &name,
        &field_type,
        scope.as_deref().unwrap_or("profile"),
    )
}

#[tauri::command]
pub fn set_filter_field_scope(
    state: State<'_, AppState>,
    id: i64,
    scope: String,
) -> Result<(), String> {
    let conn = lock(&state)?;
    db::set_kv_field_scope(&conn, id, &scope)
}

#[tauri::command]
pub fn rename_filter_field(
    state: State<'_, AppState>,
    id: i64,
    name: String,
) -> Result<(), String> {
    let conn = lock(&state)?;
    db::rename_kv_field(&conn, id, &name)
}

#[tauri::command]
pub fn set_filter_field_show_in_filter(
    state: State<'_, AppState>,
    id: i64,
    show_in_filter: bool,
) -> Result<(), String> {
    let conn = lock(&state)?;
    db::set_kv_field_show_in_filter(&conn, id, show_in_filter)
}

#[tauri::command]
pub fn set_filter_field_show_in_card(
    state: State<'_, AppState>,
    id: i64,
    show_in_card: bool,
) -> Result<(), String> {
    let conn = lock(&state)?;
    db::set_kv_field_show_in_card(&conn, id, show_in_card)
}

#[tauri::command]
pub fn delete_filter_field(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    let conn = lock(&state)?;
    db::delete_kv_field(&conn, id)
}

#[tauri::command]
pub fn create_filter_field_option(
    state: State<'_, AppState>,
    field_id: i64,
    name: String,
) -> Result<KvFieldOption, String> {
    let conn = lock(&state)?;
    db::create_kv_field_option(&conn, field_id, &name)
}

#[tauri::command]
pub fn delete_filter_field_option(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    let conn = lock(&state)?;
    db::delete_kv_field_option(&conn, id)
}

#[tauri::command]
pub fn set_profile_field_value(
    state: State<'_, AppState>,
    profile_id: String,
    field_id: i64,
    value: String,
) -> Result<(), String> {
    let conn = lock(&state)?;
    db::set_profile_field_value(&conn, &profile_id, field_id, &value)
}

#[tauri::command]
pub fn list_filter_facets(state: State<'_, AppState>) -> Result<Vec<FilterFacet>, String> {
    let conn = lock(&state)?;
    db::list_filter_facets(&conn)
}

#[tauri::command]
pub fn add_channel_row(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<ChannelRow, String> {
    let conn = lock(&state)?;
    db::add_channel_row(&conn, &profile_id)
}

#[tauri::command]
pub fn delete_channel_row(state: State<'_, AppState>, row_id: i64) -> Result<(), String> {
    let conn = lock(&state)?;
    db::delete_channel_row(&conn, row_id)
}

#[tauri::command]
pub fn set_channel_cell(
    state: State<'_, AppState>,
    row_id: i64,
    field_id: i64,
    value: String,
) -> Result<(), String> {
    let conn = lock(&state)?;
    db::set_channel_cell(&conn, row_id, field_id, &value)
}
