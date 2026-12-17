use crate::db;
use crate::models::{ChromeProfileCandidate, ImportOutcome, ProfileSummary};
use rusqlite::{Connection, OptionalExtension};
use serde_json::{json, Map, Value};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

pub const CACHE_DIR_NAMES: &[&str] = &[
    "Cache",
    "Code Cache",
    "GPUCache",
    "DawnCache",
    "DawnGraphiteCache",
    "DawnWebGPUCache",
    "GrShaderCache",
    "ShaderCache",
    "GraphiteDawnCache",
];

pub const LOCK_FILE_NAMES: &[&str] = &[
    "SingletonLock",
    "SingletonCookie",
    "SingletonSocket",
    "LOCK",
    "LOG",
];

pub fn chrome_user_data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("Google")
                .join("Chrome")
        })
    }
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("LOCALAPPDATA").map(|local| {
            PathBuf::from(local)
                .join("Google")
                .join("Chrome")
                .join("User Data")
        })
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join(".config")
                .join("google-chrome")
        })
    }
}

pub fn chrome_executable() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    #[cfg(target_os = "macos")]
    {
        candidates.push(PathBuf::from(
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        ));
        if let Some(home) = std::env::var_os("HOME") {
            candidates.push(
                PathBuf::from(home)
                    .join("Applications")
                    .join("Google Chrome.app")
                    .join("Contents")
                    .join("MacOS")
                    .join("Google Chrome"),
            );
        }
    }

    #[cfg(target_os = "windows")]
    {
        for var in ["PROGRAMFILES", "PROGRAMFILES(X86)", "LOCALAPPDATA"] {
            if let Some(base) = std::env::var_os(var) {
                candidates.push(
                    PathBuf::from(base)
                        .join("Google")
                        .join("Chrome")
                        .join("Application")
                        .join("chrome.exe"),
                );
            }
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        candidates.extend(
            [
                "/usr/bin/google-chrome",
                "/usr/bin/google-chrome-stable",
                "/usr/bin/chromium",
            ]
            .map(PathBuf::from),
        );
    }

    candidates.into_iter().find(|path| path.exists())
}

fn read_json(path: &Path) -> Option<Value> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn non_empty_str(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
}

pub fn extract_metadata(
    dir_name: &str,
    info: Option<&Value>,
    prefs: Option<&Value>,
) -> (String, Option<String>) {
    let info_name = non_empty_str(info.and_then(|v| v.get("name")));
    let prefs_name = non_empty_str(prefs.and_then(|v| v.pointer("/profile/name")));
    let name = info_name
        .or(prefs_name)
        .unwrap_or_else(|| dir_name.to_string());

    let info_email = non_empty_str(info.and_then(|v| v.get("user_name")))
        .filter(|email| email.contains('@'));
    let prefs_email = prefs
        .and_then(|v| v.get("account_info"))
        .and_then(Value::as_array)
        .and_then(|arr| {
            arr.iter()
                .find_map(|item| non_empty_str(item.get("email")))
                .filter(|email| email.contains('@'))
        });
    let prefs_profile_email = prefs
        .and_then(|v| v.pointer("/profile/name"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| value.contains('@'))
        .map(ToString::to_string);

    let email = info_email.or(prefs_email).or(prefs_profile_email);
    (name, email)
}

fn extract_sync_metadata(
    info: Option<&Value>,
    prefs: Option<&Value>,
) -> (Option<String>, Option<String>) {
    let name = non_empty_str(info.and_then(|v| v.get("name")))
        .or_else(|| non_empty_str(prefs.and_then(|v| v.pointer("/profile/name"))));

    let prefs_email = prefs
        .and_then(|v| v.get("account_info"))
        .and_then(Value::as_array)
        .and_then(|arr| {
            arr.iter()
                .find_map(|item| non_empty_str(item.get("email")))
                .filter(|email| email.contains('@'))
        });
    let info_email = non_empty_str(info.and_then(|v| v.get("user_name")))
        .filter(|email| email.contains('@'));
    let prefs_profile_email = prefs
        .and_then(|v| v.pointer("/profile/name"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| value.contains('@'))
        .map(ToString::to_string);

    let email = prefs_email.or(info_email).or(prefs_profile_email);
    (name, email)
}

pub fn sync_profile_metadata(
    conn: &Connection,
    data_root: &Path,
    profile_id: &str,
) -> Result<bool, String> {
    let data_dir: Option<String> = conn
        .query_row(
            "SELECT data_dir FROM profiles WHERE id = ?1",
            [profile_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    let Some(data_dir) = data_dir else {
        return Ok(false);
    };
    let profile_dir = data_root.join(&data_dir);
    let local_state = read_json(&profile_dir.join("Local State"));
    let info = local_state
        .as_ref()
        .and_then(|v| v.pointer("/profile/info_cache"))
        .and_then(|v| v.get("Default"));
    let prefs = read_json(&profile_dir.join("Default").join("Preferences"));
    let (name, email) = extract_sync_metadata(info, prefs.as_ref());
    if name.is_none() && email.is_none() {
        return Ok(false);
    }
    db::update_profile_metadata(conn, profile_id, name.as_deref(), email.as_deref())
}

pub fn sync_all_profile_metadata(
    conn: &Connection,
    data_root: &Path,
) -> Result<(), String> {
    let ids: Vec<String> = {
        let mut stmt = conn.prepare("SELECT id FROM profiles").map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        out
    };
    for id in ids {
        let _ = sync_profile_metadata(conn, data_root, &id);
    }
    Ok(())
}

fn chrome_read_error(path: &Path, error: &std::io::Error) -> String {
    let base = format!(
        "Tidak dapat membaca data Chrome {}: {}",
        path.display(),
        error
    );
    #[cfg(target_os = "macos")]
    {
        if matches!(error.kind(), std::io::ErrorKind::PermissionDenied)
            || error.raw_os_error() == Some(1)
            || error.raw_os_error() == Some(13)
        {
            return format!(
                "{}.\n\nmacOS membatasi akses ke data Chrome. Buka System Settings → Privacy & Security → Full Disk Access, aktifkan Terminal / VS Code / Command Code (atau Swaloka Profiles.app jika menjalankan hasil build), lalu keluar dan jalankan ulang aplikasi.",
                base
            );
        }
    }
    base
}

fn metadata_for_dir(
    user_data_dir: &Path,
    dir_name: &str,
) -> Result<(String, Option<String>), String> {
    let dir = user_data_dir.join(dir_name);
    match fs::metadata(&dir) {
        Ok(metadata) if metadata.is_dir() => {}
        Ok(_) => {
            return Err(format!(
                "Folder profil Chrome tidak ditemukan: {}",
                dir.display()
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(format!(
                "Folder profil Chrome tidak ditemukan: {}",
                dir.display()
            ));
        }
        Err(error) => return Err(chrome_read_error(&dir, &error)),
    }
    let local_state = read_json(&user_data_dir.join("Local State"));
    let prefs = read_json(&dir.join("Preferences"));
    let info = local_state
        .as_ref()
        .and_then(|v| v.pointer("/profile/info_cache"))
        .and_then(|v| v.get(dir_name));
    Ok(extract_metadata(dir_name, info, prefs.as_ref()))
}

fn profile_sort_key(dir_name: &str) -> (u8, u32, String) {
    if dir_name.eq_ignore_ascii_case("Default") {
        (0, 0, String::new())
    } else if let Some(rest) = dir_name.strip_prefix("Profile ") {
        match rest.trim().parse::<u32>() {
            Ok(number) => (1, number, String::new()),
            Err(_) => (2, 0, dir_name.to_lowercase()),
        }
    } else {
        (2, 0, dir_name.to_lowercase())
    }
}

pub fn detect_profiles_in(user_data_dir: &Path) -> Result<Vec<ChromeProfileCandidate>, String> {
    if !user_data_dir.exists() {
        return Err(format!(
            "Direktori data Chrome tidak ditemukan: {}",
            user_data_dir.display()
        ));
    }
    let local_state = read_json(&user_data_dir.join("Local State"));
    let info_cache = local_state
        .as_ref()
        .and_then(|v| v.pointer("/profile/info_cache"))
        .and_then(Value::as_object);

    let entries = fs::read_dir(user_data_dir).map_err(|e| chrome_read_error(user_data_dir, &e))?;

    let mut candidates = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let dir_name = entry.file_name().to_string_lossy().to_string();
        if dir_name == "System Profile" || dir_name == "Guest Profile" {
            continue;
        }
        if !path.join("Preferences").exists() {
            continue;
        }
        let prefs = read_json(&path.join("Preferences"));
        let info = info_cache.and_then(|cache| cache.get(&dir_name));
        let (name, email) = extract_metadata(&dir_name, info, prefs.as_ref());
        candidates.push(ChromeProfileCandidate {
            dir_name,
            name,
            email,
            path: path.to_string_lossy().to_string(),
        });
    }

    candidates.sort_by(|a, b| profile_sort_key(&a.dir_name).cmp(&profile_sort_key(&b.dir_name)));
    Ok(candidates)
}

pub fn build_local_state(
    source_local_state: Option<&Value>,
    source_dir: &str,
    fallback_name: &str,
    fallback_email: Option<&str>,
) -> Value {
    let source_info = source_local_state
        .and_then(|v| v.pointer("/profile/info_cache"))
        .and_then(|v| v.get(source_dir))
        .cloned();

    let mut info_map = match source_info {
        Some(Value::Object(map)) => map,
        _ => Map::new(),
    };

    let has_name = info_map
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .map(|name| !name.is_empty())
        .unwrap_or(false);
    if !has_name {
        info_map.insert("name".to_string(), Value::String(fallback_name.to_string()));
    }
    if let Some(email) = fallback_email {
        let has_email = info_map
            .get("user_name")
            .and_then(Value::as_str)
            .map(str::trim)
            .map(|value| !value.is_empty())
            .unwrap_or(false);
        if !has_email {
            info_map.insert("user_name".to_string(), Value::String(email.to_string()));
        }
    }

    let mut root = match source_local_state {
        Some(Value::Object(map)) => Value::Object(map.clone()),
        _ => json!({}),
    };
    let root_obj = root.as_object_mut().expect("root local state object");
    let profile_value = root_obj
        .entry("profile".to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    if !profile_value.is_object() {
        *profile_value = Value::Object(Map::new());
    }
    let profile_map = profile_value
        .as_object_mut()
        .expect("profile local state object");

    let mut info_cache = Map::new();
    info_cache.insert("Default".to_string(), Value::Object(info_map));
    profile_map.insert("info_cache".to_string(), Value::Object(info_cache));
    profile_map.insert("last_used".to_string(), Value::String("Default".to_string()));
    profile_map.insert("last_active_profiles".to_string(), json!(["Default"]));
    profile_map.remove("profiles_order");
    root
}

fn copy_entries(
    src: &Path,
    dest: &Path,
    top_level: bool,
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    if let Err(e) = fs::create_dir_all(dest) {
        warnings.push(format!(
            "Gagal membuat folder {}: {}",
            dest.display(),
            e
        ));
        return Ok(());
    }
    let entries = match fs::read_dir(src) {
        Ok(entries) => entries,
        Err(e) => {
            if top_level {
                return Err(chrome_read_error(src, &e));
            }
            warnings.push(format!("Gagal membaca folder {}: {}", src.display(), e));
            return Ok(());
        }
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                warnings.push(format!("Gagal membaca entri di {}: {}", src.display(), e));
                continue;
            }
        };
        let file_name = entry.file_name();
        let name = file_name.to_string_lossy();
        if top_level && CACHE_DIR_NAMES.iter().any(|cache| *cache == name.as_ref()) {
            continue;
        }
        if LOCK_FILE_NAMES.iter().any(|lock| *lock == name.as_ref()) {
            continue;
        }
        let src_path = entry.path();
        let dest_path = dest.join(&file_name);
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(e) => {
                warnings.push(format!("Gagal membaca tipe {}: {}", src_path.display(), e));
                continue;
            }
        };
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            copy_entries(&src_path, &dest_path, false, warnings)?;
        } else if file_type.is_file() {
            if let Err(e) = fs::copy(&src_path, &dest_path) {
                let _ = fs::remove_file(&dest_path);
                warnings.push(format!("Gagal menyalin {}: {}", src_path.display(), e));
            }
        }
    }
    Ok(())
}

pub fn copy_profile_dir(src: &Path, dest: &Path) -> Result<Vec<String>, String> {
    match fs::metadata(src) {
        Ok(metadata) if metadata.is_dir() => {}
        Ok(_) => {
            return Err(format!(
                "Folder profil sumber tidak ditemukan: {}",
                src.display()
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(format!(
                "Folder profil sumber tidak ditemukan: {}",
                src.display()
            ));
        }
        Err(error) => return Err(chrome_read_error(src, &error)),
    }
    fs::create_dir_all(dest)
        .map_err(|e| format!("Gagal membuat folder profile: {}", e))?;
    let mut warnings = Vec::new();
    copy_entries(src, dest, true, &mut warnings)?;
    Ok(warnings)
}

fn import_one(
    db: &Arc<Mutex<Connection>>,
    profiles_root: &Path,
    user_data_dir: &Path,
    dir_name: &str,
) -> ImportOutcome {
    let mut outcome = ImportOutcome {
        source_dir: dir_name.to_string(),
        profile_id: None,
        name: None,
        email: None,
        warnings: Vec::new(),
        error: None,
    };

    if dir_name.is_empty()
        || dir_name == "."
        || dir_name == ".."
        || dir_name.contains('/')
        || dir_name.contains('\\')
    {
        outcome.error = Some("Nama direktori profil tidak valid".to_string());
        return outcome;
    }

    let (name, email) = match metadata_for_dir(user_data_dir, dir_name) {
        Ok(metadata) => metadata,
        Err(e) => {
            outcome.error = Some(e);
            return outcome;
        }
    };
    outcome.name = Some(name.clone());
    outcome.email = email.clone();

    let id = Uuid::new_v4().to_string();
    let profile_dir = profiles_root.join(&id);

    if let Err(e) = fs::create_dir_all(profiles_root) {
        outcome.error = Some(format!("Gagal membuat direktori profil: {}", e));
        return outcome;
    }
    if let Err(e) = fs::create_dir_all(&profile_dir) {
        outcome.error = Some(format!("Gagal membuat direktori profil: {}", e));
        return outcome;
    }

    let result = (|| -> Result<(), String> {
        let dest_default = profile_dir.join("Default");
        let warnings = copy_profile_dir(&user_data_dir.join(dir_name), &dest_default)?;
        outcome.warnings.extend(warnings);

        let source_local_state = read_json(&user_data_dir.join("Local State"));
        let local_state =
            build_local_state(source_local_state.as_ref(), dir_name, &name, email.as_deref());
        let content = serde_json::to_string_pretty(&local_state)
            .map_err(|e| format!("Gagal menyusun Local State: {}", e))?;
        fs::write(profile_dir.join("Local State"), content)
            .map_err(|e| format!("Gagal menulis Local State: {}", e))?;
        let _ = fs::write(profile_dir.join("First Run"), "");

        let data_dir = format!("profiles/{}", id);
        let conn = db
            .lock()
            .map_err(|_| "Database sedang sibuk".to_string())?;
        db::insert_profile(
            &conn,
            &id,
            &name,
            email.as_deref(),
            Some(dir_name),
            &data_dir,
        )?;
        Ok(())
    })();

    match result {
        Ok(()) => {
            outcome.profile_id = Some(id);
            outcome
        }
        Err(e) => {
            let _ = fs::remove_dir_all(&profile_dir);
            outcome.error = Some(e);
            outcome
        }
    }
}

pub fn import_profiles(
    db: &Arc<Mutex<Connection>>,
    profiles_root: &Path,
    user_data_dir: &Path,
    dir_names: &[String],
) -> Vec<ImportOutcome> {
    dir_names
        .iter()
        .map(|dir_name| import_one(db, profiles_root, user_data_dir, dir_name))
        .collect()
}

pub fn create_profile(
    db: &Arc<Mutex<Connection>>,
    profiles_root: &Path,
    name: &str,
    email: Option<&str>,
) -> Result<ProfileSummary, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Nama profil tidak boleh kosong".to_string());
    }
    let email = email.map(str::trim).filter(|value| !value.is_empty());

    let id = Uuid::new_v4().to_string();
    let profile_dir = profiles_root.join(&id);

    let result = (|| -> Result<ProfileSummary, String> {
        fs::create_dir_all(&profile_dir)
            .map_err(|e| format!("Gagal membuat direktori profil: {}", e))?;
        fs::create_dir_all(profile_dir.join("Default"))
            .map_err(|e| format!("Gagal membuat direktori profil: {}", e))?;

        let local_state = build_local_state(None, "Default", name, email);
        let content = serde_json::to_string_pretty(&local_state)
            .map_err(|e| format!("Gagal menyusun Local State: {}", e))?;
        fs::write(profile_dir.join("Local State"), content)
            .map_err(|e| format!("Gagal menulis Local State: {}", e))?;
        let _ = fs::write(profile_dir.join("First Run"), "");

        let data_dir = format!("profiles/{}", id);
        let conn = db
            .lock()
            .map_err(|_| "Database sedang sibuk".to_string())?;
        db::insert_profile(&conn, &id, name, email, None, &data_dir)?;
        db::get_profile_summary(&conn, &id)?
            .ok_or_else(|| "Profil tidak ditemukan".to_string())
    })();

    match result {
        Ok(profile) => Ok(profile),
        Err(error) => {
            let _ = fs::remove_dir_all(&profile_dir);
            Err(error)
        }
    }
}

pub fn launch_chrome(executable: &Path, user_data_dir: &Path) -> Result<(), String> {
    if !user_data_dir.exists() {
        return Err(format!(
            "Direktori data profil tidak ditemukan: {}",
            user_data_dir.display()
        ));
    }
    let mut arg = OsString::from("--user-data-dir=");
    arg.push(user_data_dir.as_os_str());
    Command::new(executable)
        .arg(arg)
        .spawn()
        .map_err(|e| format!("Gagal menjalankan Chrome: {}", e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::ProfileFilter;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> Self {
            let path = std::env::temp_dir().join(format!("swaloka-test-{}-{}", tag, Uuid::new_v4()));
            fs::create_dir_all(&path).unwrap();
            TempDir(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn write_file(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }

    fn make_chrome_user_data(base: &Path) {
        let local_state = json!({
            "os_crypt": { "encrypted_key": "abc123" },
            "profile": {
                "info_cache": {
                    "Default": { "name": "Personal", "user_name": "personal@gmail.com" },
                    "Profile 1": {
                        "name": "Work",
                        "user_name": "work@gmail.com",
                        "gaia_id": "12345"
                    }
                },
                "last_used": "Profile 1"
            }
        });
        write_file(
            &base.join("Local State"),
            &serde_json::to_string_pretty(&local_state).unwrap(),
        );

        write_file(
            &base.join("Default").join("Preferences"),
            &json!({ "profile": { "name": "Personal" } }).to_string(),
        );
        write_file(
            &base.join("Profile 1").join("Preferences"),
            &json!({
                "profile": { "name": "Work" },
                "account_info": [{ "email": "work@gmail.com" }]
            })
            .to_string(),
        );
        write_file(
            &base.join("Profile 1").join("Cookies"),
            "cookie-data",
        );
        write_file(
            &base.join("Profile 1").join("Cache").join("data_0"),
            "cache-data",
        );
        write_file(
            &base.join("Profile 1").join("Code Cache").join("data_0"),
            "code-cache",
        );
        write_file(
            &base.join("Profile 1").join("GPUCache").join("data_0"),
            "gpu-cache",
        );
        write_file(&base.join("Profile 1").join("LOCK"), "lock");
        write_file(
            &base.join("Profile 1")
                .join("Extensions")
                .join("ext1")
                .join("manifest.json"),
            "{}",
        );

        write_file(
            &base.join("Guest Profile").join("Preferences"),
            "{}",
        );
        write_file(
            &base.join("System Profile").join("Preferences"),
            "{}",
        );
        fs::create_dir_all(base.join("Crashpad")).unwrap();
    }

    #[test]
    fn metadata_uses_fallbacks_in_priority_order() {
        let prefs = json!({
            "profile": { "name": "Fallback Name" },
            "account_info": [{ "email": "acc@gmail.com" }]
        });
        let (name, email) = extract_metadata("Profile 2", None, Some(&prefs));
        assert_eq!(name, "Fallback Name");
        assert_eq!(email.as_deref(), Some("acc@gmail.com"));

        let info = json!({ "name": "Info Name", "user_name": "info@gmail.com" });
        let (name, email) = extract_metadata("Profile 2", Some(&info), Some(&prefs));
        assert_eq!(name, "Info Name");
        assert_eq!(email.as_deref(), Some("info@gmail.com"));

        let (name, email) = extract_metadata("Profile 2", None, None);
        assert_eq!(name, "Profile 2");
        assert_eq!(email, None);

        let prefs_profile_email = json!({ "profile": { "name": "solo@gmail.com" } });
        let (name, email) = extract_metadata("Profile 2", None, Some(&prefs_profile_email));
        assert_eq!(name, "solo@gmail.com");
        assert_eq!(email.as_deref(), Some("solo@gmail.com"));
    }

    #[test]
    fn local_state_is_isolated_and_keeps_os_crypt() {
        let source = json!({
            "os_crypt": { "encrypted_key": "abc123" },
            "browser": { "some": "value" },
            "profile": {
                "info_cache": {
                    "Default": { "name": "Personal", "user_name": "personal@gmail.com" },
                    "Profile 1": {
                        "name": "Work",
                        "user_name": "work@gmail.com",
                        "gaia_id": "12345"
                    }
                },
                "last_used": "Profile 1",
                "last_active_profiles": ["Default", "Profile 1"],
                "profiles_order": ["Default", "Profile 1"]
            }
        });
        let built = build_local_state(Some(&source), "Profile 1", "Fallback", None);
        let cache = built.pointer("/profile/info_cache").unwrap().as_object().unwrap();
        assert_eq!(cache.len(), 1);
        let entry = cache.get("Default").unwrap();
        assert_eq!(entry.get("name").unwrap(), "Work");
        assert_eq!(entry.get("user_name").unwrap(), "work@gmail.com");
        assert_eq!(entry.get("gaia_id").unwrap(), "12345");
        assert_eq!(built.pointer("/profile/last_used").unwrap(), "Default");
        assert_eq!(
            built.pointer("/profile/last_active_profiles").unwrap(),
            &json!(["Default"])
        );
        assert!(built.pointer("/profile/profiles_order").is_none());
        assert_eq!(
            built.pointer("/os_crypt/encrypted_key").unwrap(),
            "abc123"
        );
        assert_eq!(built.pointer("/browser/some").unwrap(), "value");
        // source is untouched
        assert_eq!(
            source
                .pointer("/profile/info_cache")
                .unwrap()
                .as_object()
                .unwrap()
                .len(),
            2
        );

        let minimal = build_local_state(None, "Profile 1", "Fallback Name", Some("a@gmail.com"));
        let cache = minimal.pointer("/profile/info_cache").unwrap().as_object().unwrap();
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.get("Default").unwrap().get("name").unwrap(), "Fallback Name");
        assert_eq!(
            cache.get("Default").unwrap().get("user_name").unwrap(),
            "a@gmail.com"
        );
        assert_eq!(minimal.pointer("/profile/last_used").unwrap(), "Default");
    }

    #[test]
    fn create_fresh_profile_sets_up_isolated_directory() {
        let temp = TempDir::new("create-profile");
        let profiles_root = temp.path().join("profiles");
        let conn = Connection::open_in_memory().unwrap();
        db::init_schema(&conn).unwrap();
        let db = Arc::new(Mutex::new(conn));

        let summary =
            create_profile(&db, &profiles_root, "  Kerja Baru  ", Some(" kerja@gmail.com "))
                .unwrap();
        assert_eq!(summary.name, "Kerja Baru");
        assert_eq!(summary.email.as_deref(), Some("kerja@gmail.com"));
        assert_eq!(summary.data_dir, format!("profiles/{}", summary.id));
        assert!(summary.source_dir.is_none());

        let profile_dir = profiles_root.join(&summary.id);
        assert!(profile_dir.join("Default").is_dir());
        assert!(profile_dir.join("First Run").exists());
        let local_state: Value =
            serde_json::from_str(&fs::read_to_string(profile_dir.join("Local State")).unwrap())
                .unwrap();
        let cache = local_state
            .pointer("/profile/info_cache")
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(cache.len(), 1);
        let entry = cache.get("Default").unwrap();
        assert_eq!(entry.get("name").unwrap(), "Kerja Baru");
        assert_eq!(entry.get("user_name").unwrap(), "kerja@gmail.com");
        assert_eq!(
            local_state.pointer("/profile/last_used").unwrap(),
            "Default"
        );

        {
            let conn = db.lock().unwrap();
            let detail = db::get_profile(&conn, &summary.id).unwrap();
            assert_eq!(detail.profile.name, "Kerja Baru");
        }

        let second = create_profile(&db, &profiles_root, "Tanpa Email", None).unwrap();
        assert!(second.email.is_none());
        assert!(profiles_root.join(&second.id).join("Default").is_dir());

        assert!(create_profile(&db, &profiles_root, "   ", Some("x@gmail.com")).is_err());
        let count = fs::read_dir(&profiles_root).unwrap().count();
        assert_eq!(count, 2);
    }

    #[test]
    fn permission_error_includes_macos_guidance() {
        let path = Path::new("/contoh/Chrome");
        let error = std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "Operation not permitted",
        );
        let message = chrome_read_error(path, &error);
        assert!(message.contains("/contoh/Chrome"));
        #[cfg(target_os = "macos")]
        assert!(message.contains("Full Disk Access"));
    }

    #[test]
    fn detects_profiles_and_skips_system_dirs() {
        let temp = TempDir::new("detect");
        make_chrome_user_data(temp.path());

        let found = detect_profiles_in(temp.path()).unwrap();
        let dir_names: Vec<&str> = found.iter().map(|p| p.dir_name.as_str()).collect();
        assert_eq!(dir_names, vec!["Default", "Profile 1"]);
        assert_eq!(found[0].name, "Personal");
        assert_eq!(found[0].email.as_deref(), Some("personal@gmail.com"));
        assert_eq!(found[1].name, "Work");
        assert_eq!(found[1].email.as_deref(), Some("work@gmail.com"));

        let missing = temp.path().join("does-not-exist");
        assert!(detect_profiles_in(&missing).is_err());
    }

    #[test]
    fn copy_excludes_caches_locks_and_keeps_other_files() {
        let temp = TempDir::new("copy");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        write_file(&src.join("Preferences"), "{}");
        write_file(&src.join("Cookies"), "cookie");
        write_file(&src.join("Cache").join("data"), "cache");
        write_file(&src.join("GPUCache").join("data"), "cache");
        write_file(&src.join("LOCK"), "lock");
        write_file(&src.join("Local Storage").join("leveldb").join("000003.log"), "ls");
        write_file(&src.join("Nested").join("Cache").join("keep.txt"), "keep");

        let warnings = copy_profile_dir(&src, &dest).unwrap();
        assert!(warnings.is_empty());
        assert!(dest.join("Preferences").exists());
        assert!(dest.join("Cookies").exists());
        assert!(dest.join("Local Storage").join("leveldb").join("000003.log").exists());
        assert!(dest.join("Nested").join("Cache").join("keep.txt").exists());
        assert!(!dest.join("Cache").exists());
        assert!(!dest.join("GPUCache").exists());
        assert!(!dest.join("LOCK").exists());
    }

    #[test]
    fn import_creates_isolated_profile_and_metadata() {
        let temp = TempDir::new("import");
        let user_data = temp.path().join("chrome");
        make_chrome_user_data(&user_data);
        let data_root = temp.path().join("app-data");
        let profiles_root = data_root.join("profiles");

        let conn = Connection::open_in_memory().unwrap();
        db::init_schema(&conn).unwrap();
        let db = Arc::new(Mutex::new(conn));

        let outcomes = import_profiles(
            &db,
            &profiles_root,
            &user_data,
            &["Profile 1".to_string(), "../evil".to_string()],
        );
        assert_eq!(outcomes.len(), 2);
        let first = &outcomes[0];
        assert_eq!(first.error, None);
        assert!(first.warnings.is_empty());
        assert_eq!(first.name.as_deref(), Some("Work"));
        assert_eq!(first.email.as_deref(), Some("work@gmail.com"));
        let id = first.profile_id.clone().unwrap();

        let second = &outcomes[1];
        assert!(second.error.is_some());
        assert!(second.profile_id.is_none());

        let profile_dir = profiles_root.join(&id);
        let default_dir = profile_dir.join("Default");
        assert!(default_dir.join("Preferences").exists());
        assert!(default_dir.join("Cookies").exists());
        assert!(default_dir
            .join("Extensions")
            .join("ext1")
            .join("manifest.json")
            .exists());
        assert!(!default_dir.join("Cache").exists());
        assert!(!default_dir.join("Code Cache").exists());
        assert!(!default_dir.join("GPUCache").exists());
        assert!(!default_dir.join("LOCK").exists());

        let local_state: Value =
            serde_json::from_str(&fs::read_to_string(profile_dir.join("Local State")).unwrap())
                .unwrap();
        let cache = local_state
            .pointer("/profile/info_cache")
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(cache.len(), 1);
        assert_eq!(
            cache
                .get("Default")
                .unwrap()
                .get("user_name")
                .unwrap()
                .as_str()
                .unwrap(),
            "work@gmail.com"
        );
        assert_eq!(
            local_state
                .pointer("/os_crypt/encrypted_key")
                .unwrap()
                .as_str()
                .unwrap(),
            "abc123"
        );
        assert_eq!(
            local_state.pointer("/profile/last_used").unwrap(),
            "Default"
        );
        assert_eq!(
            local_state.pointer("/profile/last_active_profiles").unwrap(),
            &json!(["Default"])
        );

        // source stays intact
        let source_local_state = read_json(&user_data.join("Local State")).unwrap();
        assert_eq!(
            source_local_state
                .pointer("/profile/info_cache")
                .unwrap()
                .as_object()
                .unwrap()
                .len(),
            2
        );
        assert!(user_data.join("Profile 1").join("Cache").exists());

        // metadata persisted
        let conn = db.lock().unwrap();
        let profiles = db::list_profiles(&conn, &ProfileFilter::default()).unwrap();
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].id, id);
        assert_eq!(profiles[0].email.as_deref(), Some("work@gmail.com"));
        let detail = db::get_profile(&conn, &id).unwrap();
        assert_eq!(detail.profile.name, "Work");
    }
    #[test]
    fn sync_profile_metadata_only_updates_present_non_empty_values() {
        let temp = TempDir::new("sync-metadata");
        let profiles_root = temp.path().join("profiles");
        let conn = Connection::open_in_memory().unwrap();
        db::init_schema(&conn).unwrap();
        let db = Arc::new(Mutex::new(conn));
        let created = create_profile(
            &db,
            &profiles_root,
            "Nama Awal",
            Some("random@example.com"),
        )
        .unwrap();
        let profile_dir = temp.path().join(&created.data_dir);

        let conn = db.lock().unwrap();
        let mut local_state: Value = serde_json::from_str(
            &fs::read_to_string(profile_dir.join("Local State")).unwrap(),
        )
        .unwrap();
        local_state["profile"]["info_cache"]["Default"]["name"] = json!("");
        local_state["profile"]["info_cache"]["Default"]["user_name"] = json!("");
        fs::write(
            profile_dir.join("Local State"),
            serde_json::to_string(&local_state).unwrap(),
        )
        .unwrap();
        fs::write(
            profile_dir.join("Default").join("Preferences"),
            json!({ "profile": { "name": "" }, "account_info": [] }).to_string(),
        )
        .unwrap();

        assert!(!sync_profile_metadata(&conn, temp.path(), &created.id).unwrap());
        let detail = db::get_profile(&conn, &created.id).unwrap();
        assert_eq!(detail.profile.name, "Nama Awal");
        assert_eq!(detail.profile.email.as_deref(), Some("random@example.com"));

        local_state["profile"]["info_cache"]["Default"]["name"] = json!("Chrome Baru");
        fs::write(
            profile_dir.join("Local State"),
            serde_json::to_string(&local_state).unwrap(),
        )
        .unwrap();
        fs::write(
            profile_dir.join("Default").join("Preferences"),
            json!({ "account_info": [{ "email": "real@gmail.com" }] }).to_string(),
        )
        .unwrap();
        assert!(sync_profile_metadata(&conn, temp.path(), &created.id).unwrap());
        let detail = db::get_profile(&conn, &created.id).unwrap();
        assert_eq!(detail.profile.name, "Chrome Baru");
        assert_eq!(detail.profile.email.as_deref(), Some("real@gmail.com"));

        fs::write(
            profile_dir.join("Default").join("Preferences"),
            json!({ "profile": { "name": "" }, "account_info": [] }).to_string(),
        )
        .unwrap();
        local_state["profile"]["info_cache"]["Default"]["name"] = json!("");
        local_state["profile"]["info_cache"]["Default"]["user_name"] = json!("");
        fs::write(
            profile_dir.join("Local State"),
            serde_json::to_string(&local_state).unwrap(),
        )
        .unwrap();
        assert!(!sync_profile_metadata(&conn, temp.path(), &created.id).unwrap());
        let detail = db::get_profile(&conn, &created.id).unwrap();
        assert_eq!(detail.profile.name, "Chrome Baru");
        assert_eq!(detail.profile.email.as_deref(), Some("real@gmail.com"));
    }

}
