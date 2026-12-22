mod chrome;
mod cloud;
mod commands;
mod config;
mod db;
mod models;

use commands::AppState;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::Manager;

fn resolve_data_root(app: &tauri::App) -> Result<PathBuf, String> {
    if let Some(path) = config::parse_data_dir_from_args(std::env::args()) {
        return Ok(path);
    }
    app.path()
        .app_data_dir()
        .map_err(|e| format!("Gagal menentukan direktori data aplikasi: {}", e))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let data_root = resolve_data_root(app).map_err(std::io::Error::other)?;
            let profiles_root = data_root.join("profiles");
            std::fs::create_dir_all(&profiles_root).map_err(|e| {
                std::io::Error::other(format!(
                    "Gagal membuat direktori data {}: {}",
                    profiles_root.display(),
                    e
                ))
            })?;
            let db_path = data_root.join("metadata.db");
            let conn = Connection::open(&db_path).map_err(|e| {
                std::io::Error::other(format!(
                    "Gagal membuka database {}: {}",
                    db_path.display(),
                    e
                ))
            })?;
            db::init_schema(&conn).map_err(std::io::Error::other)?;
            db::purge_cloud_profiles_without_folder_once(&conn, &data_root)
                .map_err(std::io::Error::other)?;
            cloud::ensure_cloud_profile_folders(&conn, &data_root, &profiles_root)
                .map_err(std::io::Error::other)?;
            app.manage(AppState {
                db: Arc::new(Mutex::new(conn)),
                data_root,
                profiles_root,
                db_path,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_info,
            commands::list_detected_chrome_profiles,
            commands::import_chrome_profiles,
            commands::create_profile,
            commands::list_profiles,
            commands::get_profile,
            commands::launch_profile,
            commands::delete_profile,
            commands::list_filter_fields,
            commands::create_filter_field,
            commands::rename_filter_field,
            commands::delete_filter_field,
            commands::set_filter_field_scope,
            commands::set_filter_field_show_in_filter,
            commands::set_filter_field_show_in_card,
            commands::create_filter_field_option,
            commands::delete_filter_field_option,
            commands::set_profile_field_value,
            commands::list_filter_facets,
            commands::add_channel_row,
            commands::delete_channel_row,
            commands::set_channel_cell,
            cloud::cloud_status,
            cloud::set_cloud_settings,
            cloud::cloud_login,
            cloud::cloud_logout,
            cloud::cloud_catalog_preview,
            cloud::cloud_profile_detail,
            cloud::cloud_set_profile_field,
            cloud::cloud_set_profile_pengelola,
            cloud::cloud_set_channel_cell,
            cloud::cloud_set_channel_name,
            cloud::cloud_set_channel_url,
            cloud::cloud_add_channel_row,
            cloud::cloud_delete_channel_row,
            cloud::cloud_import,
            cloud::cloud_sync_now,
            cloud::cloud_local_migration_overview,
            cloud::cloud_profile_migration_status,
            cloud::cloud_migrate_local,
            commands::list_pengelola_options,
            commands::set_profile_pengelola,
            commands::set_channel_name,
            commands::set_channel_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
