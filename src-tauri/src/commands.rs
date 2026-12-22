use crate::chrome;
use crate::cloud;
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
    let mut outcomes = tauri::async_runtime::spawn_blocking(move || {
        chrome::import_profiles(&db, &profiles_root, &user_data, &dir_names)
    })
    .await
    .map_err(|e| format!("Impor gagal dijalankan: {}", e))?;
    let imported_ids: Vec<String> = outcomes
        .iter()
        .filter_map(|outcome| outcome.profile_id.clone())
        .collect();
    if !imported_ids.is_empty() && cloud::cloud_ready(&state).unwrap_or(false) {
        if let Err(error) = cloud::cloud_migrate_local_internal(&state, Some(imported_ids)).await {
            for outcome in outcomes.iter_mut() {
                if outcome.profile_id.is_some() {
                    outcome.warnings.push(format!(
                        "Profil diimpor lokal tetapi belum tersinkron ke cloud: {error}"
                    ));
                }
            }
        }
    }
    Ok(outcomes)
}

#[tauri::command]
pub async fn create_profile(
    state: State<'_, AppState>,
    name: String,
    email: Option<String>,
) -> Result<ProfileSummary, String> {
    let db = state.db.clone();
    let profiles_root = state.profiles_root.clone();
    let email_value = email.clone();
    let profile = tauri::async_runtime::spawn_blocking(move || {
        chrome::create_profile(&db, &profiles_root, &name, email_value.as_deref())
    })
    .await
    .map_err(|e| format!("Pembuatan profil gagal dijalankan: {}", e))??;
    if cloud::cloud_ready(&state).unwrap_or(false) {
        let _ = cloud::cloud_migrate_local_internal(&state, Some(vec![profile.id.clone()])).await;
        let conn = lock(&state)?;
        if let Some(updated) = db::get_profile_summary(&conn, &profile.id)? {
            return Ok(updated);
        }
    }
    Ok(profile)
}

#[tauri::command]
pub async fn list_profiles(
    state: State<'_, AppState>,
    filter: ProfileFilter,
) -> Result<Vec<ProfileSummary>, String> {
    let changed = {
        let conn = lock(&state)?;
        chrome::sync_all_profile_metadata(&conn, &state.data_root).unwrap_or(false)
    };
    if changed {
        let _ = cloud::flush_pending_profile_metadata(&state).await;
    }
    let conn = lock(&state)?;
    db::list_profiles(&conn, &filter)
}

#[tauri::command]
pub async fn get_profile(state: State<'_, AppState>, id: String) -> Result<ProfileDetail, String> {
    let changed = {
        let conn = lock(&state)?;
        chrome::sync_profile_metadata(&conn, &state.data_root, &id).unwrap_or(false)
    };
    if changed {
        let _ = cloud::flush_pending_profile_metadata(&state).await;
    }
    let conn = lock(&state)?;
    let mut detail = db::get_profile(&conn, &id)?;
    // Fixed fields are rendered separately in the UI; hide legacy builtin dyn fields.
    detail
        .fields
        .retain(|field| field.builtin_key.as_deref() != Some("pengelola"));
    detail
        .channel_fields
        .retain(|field| field.builtin_key.as_deref() != Some("channel_name"));
    let channel_field_ids: std::collections::HashSet<i64> =
        detail.channel_fields.iter().map(|field| field.id).collect();
    for row in detail.channel_rows.iter_mut() {
        row.attributes
            .retain(|cell| channel_field_ids.contains(&cell.field_id));
    }
    Ok(detail)
}

#[tauri::command]
pub fn launch_profile(state: State<'_, AppState>, id: String) -> Result<LaunchResult, String> {
    let profile = {
        let conn = lock(&state)?;
        db::get_profile_summary(&conn, &id)?
            .ok_or_else(|| "Profil tidak ditemukan".to_string())?
    };
    if profile.data_dir.trim().is_empty() {
        return Err(
            "Profil ini hanya metadata cloud dan belum memiliki folder Chrome lokal.".to_string(),
        );
    }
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
        let summary = db::get_profile_summary(&conn, &id)?
            .ok_or_else(|| "Profil tidak ditemukan".to_string())?;
        summary.data_dir
    };
    if !data_dir.trim().is_empty() {
        let profile_dir = state.data_root.join(&data_dir);
        if !profile_dir.starts_with(&state.profiles_root) {
            return Err("Lokasi data profil tidak valid".to_string());
        }
        if profile_dir.exists() {
            fs::remove_dir_all(&profile_dir)
                .map_err(|e| format!("Gagal menghapus data profil: {}", e))?;
        }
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
pub async fn create_filter_field(
    state: State<'_, AppState>,
    name: String,
    field_type: String,
    scope: Option<String>,
) -> Result<KvField, String> {
    cloud::remote_create_attribute(
        &state,
        &name,
        &field_type,
        scope.as_deref().unwrap_or("profile"),
    )
    .await
}

#[tauri::command]
pub async fn set_filter_field_scope(
    state: State<'_, AppState>,
    id: i64,
    scope: String,
) -> Result<(), String> {
    cloud::remote_update_attribute(&state, id, serde_json::json!({ "scope": scope })).await
}

#[tauri::command]
pub async fn rename_filter_field(
    state: State<'_, AppState>,
    id: i64,
    name: String,
) -> Result<(), String> {
    cloud::remote_update_attribute(&state, id, serde_json::json!({ "name": name })).await
}

#[tauri::command]
pub async fn set_filter_field_show_in_filter(
    state: State<'_, AppState>,
    id: i64,
    show_in_filter: bool,
) -> Result<(), String> {
    cloud::remote_update_attribute(
        &state,
        id,
        serde_json::json!({ "show_in_filter": show_in_filter }),
    )
    .await
}

#[tauri::command]
pub async fn set_filter_field_show_in_card(
    state: State<'_, AppState>,
    id: i64,
    show_in_card: bool,
) -> Result<(), String> {
    cloud::remote_update_attribute(
        &state,
        id,
        serde_json::json!({ "show_in_card": show_in_card }),
    )
    .await
}

#[tauri::command]
pub async fn delete_filter_field(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    cloud::remote_delete_attribute(&state, id).await
}

#[tauri::command]
pub async fn create_filter_field_option(
    state: State<'_, AppState>,
    field_id: i64,
    name: String,
) -> Result<KvFieldOption, String> {
    cloud::remote_create_attribute_option(&state, field_id, &name).await
}

#[tauri::command]
pub async fn delete_filter_field_option(
    state: State<'_, AppState>,
    id: i64,
) -> Result<(), String> {
    cloud::remote_delete_attribute_option(&state, id).await
}

#[tauri::command]
pub async fn set_profile_field_value(
    state: State<'_, AppState>,
    profile_id: String,
    field_id: i64,
    value: String,
) -> Result<(), String> {
    cloud::remote_set_profile_value(&state, &profile_id, field_id, &value).await
}

#[tauri::command]
pub async fn list_pengelola_options(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    cloud::list_cloud_pengelola_options(&state).await
}

#[tauri::command]
pub async fn set_profile_pengelola(
    state: State<'_, AppState>,
    profile_id: String,
    pengelola: Vec<String>,
) -> Result<(), String> {
    cloud::remote_set_profile_pengelola(&state, &profile_id, pengelola).await
}

#[tauri::command]
pub fn list_filter_facets(state: State<'_, AppState>) -> Result<Vec<FilterFacet>, String> {
    let conn = lock(&state)?;
    let mut facets = db::list_filter_facets(&conn)?;
    // Hide legacy builtin dynamic fields except fixed Pengelola, which is filterable.
    let hidden_builtin_ids: std::collections::HashSet<i64> = {
        let fields = db::list_kv_fields_for_scope(&conn, None)?;
        fields
            .into_iter()
            .filter(|field| {
                field.builtin_key.is_some() && field.builtin_key.as_deref() != Some("pengelola")
            })
            .map(|field| field.id)
            .collect()
    };
    facets.retain(|facet| !hidden_builtin_ids.contains(&facet.field_id));
    Ok(facets)
}

#[tauri::command]
pub async fn add_channel_row(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<ChannelRow, String> {
    cloud::remote_add_channel_row(&state, &profile_id).await
}

#[tauri::command]
pub async fn delete_channel_row(state: State<'_, AppState>, row_id: i64) -> Result<(), String> {
    cloud::remote_delete_channel_row(&state, row_id).await
}

#[tauri::command]
pub async fn set_channel_cell(
    state: State<'_, AppState>,
    row_id: i64,
    field_id: i64,
    value: String,
) -> Result<(), String> {
    cloud::remote_set_channel_cell(&state, row_id, field_id, &value).await
}


#[tauri::command]
pub async fn set_channel_name(
    state: State<'_, AppState>,
    row_id: i64,
    value: String,
) -> Result<(), String> {
    cloud::remote_set_channel_name(&state, row_id, &value).await
}

#[tauri::command]
pub async fn set_channel_url(
    state: State<'_, AppState>,
    row_id: i64,
    value: String,
) -> Result<(), String> {
    cloud::remote_set_channel_url(&state, row_id, &value).await
}
