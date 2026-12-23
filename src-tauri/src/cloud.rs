use crate::chrome;
use crate::commands::AppState;
use crate::db;
use crate::models::{
    ChannelCell, ChannelRow, CloudCatalogChannelRow, CloudCatalogPreview, CloudCatalogProfile,
    CloudImportResult, CloudMigrationResult, CloudSelector, CloudStatus, CloudSyncResult, KvField, KvFieldOption,
    LocalMigrationOverview, LocalProfileMigrationItem, ProfileCardField, ProfileDetail,
    ProfileFieldValue, ProfileSummary,
};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use rand::RngCore;
use reqwest::{Client, Method, StatusCode};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::io::{ErrorKind, Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::State;
use url::Url;
use uuid::Uuid;

const CLIENT_ID: &str = "swaloka-profiles-desktop";
const REDIRECT_URI: &str = "http://127.0.0.1:53682/callback";
const CALLBACK_PORT: u16 = 53682;

// Serialize cloud PATCH/PULL operations so an older pull response cannot overwrite newer edits.
static CLOUD_OP_LOCK: tauri::async_runtime::Mutex<()> = tauri::async_runtime::Mutex::const_new(());

const KEYCHAIN_SERVICE: &str = "com.swaloka.profiles";

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn lock_db(state: &AppState) -> Result<MutexGuard<'_, Connection>, String> {
    state
        .db
        .lock()
        .map_err(|_| "Database sedang sibuk".to_string())
}

fn normalize_name(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn normalize_email(value: &str) -> String {
    value.trim().to_lowercase()
}

fn account_key_for(gmail: &str) -> String {
    let email = normalize_email(gmail);
    if !email.is_empty() {
        return format!("email:{email}");
    }
    String::new()
}

fn value_as_str<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn json_value_to_local_string(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        Value::Array(_) | Value::Object(_) => serde_json::to_string(value).unwrap_or_default(),
        Value::Bool(flag) => flag.to_string(),
        Value::Number(number) => number.to_string(),
    }
}

// ---- keychain & device identity -----------------------------------------

/// Per-process cache: polling/sync reads tokens/device frequently. Avoid hitting the OS
/// keychain (and its ACL prompt) on every request; only read once per app session.
static KEYCHAIN_CACHE: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();

fn keychain_cache() -> &'static Mutex<HashMap<String, Option<String>>> {
    KEYCHAIN_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn kc_get(account: &str) -> Option<String> {
    {
        let cache = keychain_cache().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(value) = cache.get(account) {
            return value.clone();
        }
    }
    let value = keyring::Entry::new(KEYCHAIN_SERVICE, account)
        .ok()
        .and_then(|entry| entry.get_password().ok());
    let mut cache = keychain_cache().lock().unwrap_or_else(|e| e.into_inner());
    cache.insert(account.to_string(), value.clone());
    value
}

fn kc_set(account: &str, value: &str) -> Result<(), String> {
    keyring::Entry::new(KEYCHAIN_SERVICE, account)
        .map_err(|e| format!("Keychain tidak tersedia: {e}"))?
        .set_password(value)
        .map_err(|e| format!("Gagal menyimpan ke keychain: {e}"))?;
    let mut cache = keychain_cache().lock().unwrap_or_else(|e| e.into_inner());
    cache.insert(account.to_string(), Some(value.to_string()));
    Ok(())
}

fn kc_delete(account: &str) {
    if let Ok(entry) = keyring::Entry::new(KEYCHAIN_SERVICE, account) {
        let _ = entry.delete_credential();
    }
    let mut cache = keychain_cache().lock().unwrap_or_else(|e| e.into_inner());
    cache.insert(account.to_string(), None);
}

fn machine_id() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("ioreg")
            .args(["-rd1", "-c", "IOPlatformExpertDevice"])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            if line.contains("IOPlatformUUID") {
                if let Some((_, value)) = line.split_once('=') {
                    let cleaned = value.trim().trim_matches('"');
                    if !cleaned.is_empty() {
                        return Some(cleaned.to_string());
                    }
                }
            }
        }
        None
    }
    #[cfg(target_os = "windows")]
    {
        let output = std::process::Command::new("reg")
            .args([
                "query",
                r"HKLM\SOFTWARE\Microsoft\Cryptography",
                "/v",
                "MachineGuid",
            ])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            if line.contains("MachineGuid") {
                if let Some(value) = line.split_whitespace().last() {
                    let cleaned = value.trim();
                    if !cleaned.is_empty() {
                        return Some(cleaned.to_string());
                    }
                }
            }
        }
        None
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        for path in ["/etc/machine-id", "/var/lib/dbus/machine-id"] {
            if let Ok(text) = std::fs::read_to_string(path) {
                let cleaned = text.trim();
                if !cleaned.is_empty() {
                    return Some(cleaned.to_string());
                }
            }
        }
        None
    }
}

pub fn derive_device_id_from_machine_id(machine_id: &str) -> String {
    Uuid::new_v5(&Uuid::NAMESPACE_OID, machine_id.trim().as_bytes()).to_string()
}

fn hostname() -> String {
    #[cfg(target_os = "windows")]
    {
        if let Ok(name) = std::env::var("COMPUTERNAME") {
            if !name.trim().is_empty() {
                return name;
            }
        }
    }
    if let Ok(output) = std::process::Command::new("hostname").output() {
        let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !name.is_empty() {
            return name;
        }
    }
    if let Ok(name) = std::env::var("HOSTNAME") {
        if !name.trim().is_empty() {
            return name;
        }
    }
    "Komputer".to_string()
}

fn resolve_device_id(conn: &Connection) -> String {
    if let Some(value) = kc_get("device_id") {
        if Uuid::parse_str(value.trim()).is_ok() {
            let _ = set_stored_device_id(conn, value.trim());
            return value.trim().to_string();
        }
    }
    if let Some(value) = stored_device_id(conn) {
        if Uuid::parse_str(&value).is_ok() {
            let _ = kc_set("device_id", &value);
            return value;
        }
    }
    let value = machine_id()
        .map(|mid| derive_device_id_from_machine_id(&mid))
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let _ = kc_set("device_id", &value);
    let _ = set_stored_device_id(conn, &value);
    value
}

// ---- sync metadata ------------------------------------------------------

#[derive(Debug, Clone)]
struct SyncMeta {
    server_url: String,
    studio_email: Option<String>,
    operator_label: String,
    last_revision: i64,
    write_revision: i64,
    last_sync_at: Option<i64>,
    definitions_revision: i64,
}

fn ensure_meta(conn: &Connection) -> Result<(), String> {
    conn.execute("INSERT OR IGNORE INTO sync_meta (id) VALUES (1)", [])
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn stored_device_id(conn: &Connection) -> Option<String> {
    let value: Option<String> = conn
        .query_row("SELECT device_id FROM sync_meta WHERE id = 1", [], |row| {
            row.get(0)
        })
        .optional()
        .ok()
        .flatten();
    value.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

fn set_stored_device_id(conn: &Connection, device_id: &str) -> Result<(), String> {
    ensure_meta(conn)?;
    conn.execute(
        "UPDATE sync_meta SET device_id = ?1 WHERE id = 1",
        params![device_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn load_meta(conn: &Connection) -> Result<SyncMeta, String> {
    ensure_meta(conn)?;
    conn.query_row(
        "SELECT server_url, studio_email, operator_label, last_revision, last_sync_at,
                definitions_revision, write_revision
         FROM sync_meta WHERE id = 1",
        [],
        |row| {
            Ok(SyncMeta {
                server_url: row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                studio_email: row.get(1)?,
                operator_label: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                last_revision: row.get::<_, Option<i64>>(3)?.unwrap_or(0),
                last_sync_at: row.get(4)?,
                definitions_revision: row.get::<_, Option<i64>>(5)?.unwrap_or(0),
                write_revision: row.get::<_, Option<i64>>(6)?.unwrap_or(0),
            })
        },
    )
    .map_err(|e| e.to_string())
}

fn write_base_revision(meta: &SyncMeta) -> i64 {
    meta.last_revision.max(meta.write_revision)
}

fn response_revision(response: &Value) -> Option<i64> {
    response
        .get("revision")
        .and_then(Value::as_i64)
        .or_else(|| {
            response
                .get("revision")
                .and_then(Value::as_str)
                .and_then(|raw| raw.parse::<i64>().ok())
        })
}

fn record_write_response(conn: &Connection, response: &Value) -> Result<(), String> {
    let Some(revision) = response_revision(response) else {
        return Ok(());
    };
    ensure_meta(conn)?;
    conn.execute(
        "UPDATE sync_meta
         SET write_revision = CASE
             WHEN write_revision < ?1 THEN ?1
             ELSE write_revision
         END
         WHERE id = 1",
        params![revision],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn update_meta(conn: &Connection, sql: &str, params: &[&dyn rusqlite::ToSql]) -> Result<(), String> {
    ensure_meta(conn)?;
    conn.execute(sql, params).map_err(|e| e.to_string())?;
    Ok(())
}

fn normalize_server_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    let parsed = Url::parse(trimmed).map_err(|_| "URL server tidak valid.".to_string())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err("URL server harus memakai http atau https.".to_string());
    }
    Ok(trimmed.to_string())
}

fn access_token() -> Result<String, String> {
    kc_get("oauth_access_token")
        .filter(|token| !token.trim().is_empty())
        .ok_or_else(|| "Belum login SSO ke server studio.".to_string())
}

fn build_status(conn: &Connection) -> Result<CloudStatus, String> {
    let meta = load_meta(conn)?;
    let device_id = resolve_device_id(conn);
    let logged_in = !access_token().unwrap_or_default().is_empty();
    Ok(CloudStatus {
        configured: !meta.server_url.trim().is_empty(),
        logged_in,
        server_url: meta.server_url,
        email: meta.studio_email,
        device_id,
        operator_label: meta.operator_label,
        last_revision: meta.last_revision,
        last_sync_at: meta.last_sync_at,
    })
}


pub fn cloud_ready(state: &AppState) -> Result<bool, String> {
    let conn = lock_db(state)?;
    let meta = load_meta(&conn)?;
    Ok(!meta.server_url.trim().is_empty() && access_token().is_ok())
}

#[tauri::command]
pub fn cloud_status(state: State<'_, AppState>) -> Result<CloudStatus, String> {
    let conn = lock_db(&state)?;
    build_status(&conn)
}

#[tauri::command]
pub fn set_cloud_settings(
    state: State<'_, AppState>,
    server_url: String,
    operator_label: String,
) -> Result<CloudStatus, String> {
    let normalized = normalize_server_url(&server_url)?;
    let conn = lock_db(&state)?;
    update_meta(
        &conn,
        "UPDATE sync_meta SET server_url = ?1, operator_label = ?2 WHERE id = 1",
        &[&normalized, &operator_label.trim()],
    )?;
    build_status(&conn)
}

// ---- OAuth PKCE login ---------------------------------------------------

fn pkce_pair() -> (String, String) {
    let mut verifier_bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut verifier_bytes);
    let verifier = URL_SAFE_NO_PAD.encode(verifier_bytes);
    let mut hasher = Sha256::new();
    hasher.update(verifier.as_bytes());
    let challenge = URL_SAFE_NO_PAD.encode(hasher.finalize());
    (verifier, challenge)
}

fn random_state() -> String {
    let mut bytes = [0u8; 24];
    rand::thread_rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn build_authorize_url(
    base: &str,
    client_id: &str,
    redirect_uri: &str,
    state: &str,
    challenge: &str,
) -> Result<String, String> {
    let mut url = Url::parse(&format!("{}/o/authorize/", base.trim_end_matches('/')))
        .map_err(|e| format!("URL authorize tidak valid: {e}"))?;
    url.query_pairs_mut()
        .append_pair("response_type", "code")
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("scope", "studio_sync")
        .append_pair("state", state)
        .append_pair("code_challenge", challenge)
        .append_pair("code_challenge_method", "S256");
    Ok(url.to_string())
}

fn wait_for_callback(listener: TcpListener, expected_state: &str) -> Result<String, String> {
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("Gagal menyiapkan callback server: {e}"))?;
    let deadline = Instant::now() + Duration::from_secs(180);
    loop {
        if Instant::now() > deadline {
            return Err("Waktu login SSO habis. Silakan coba lagi.".to_string());
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                let mut buffer = [0u8; 8192];
                let read = stream.read(&mut buffer).unwrap_or(0);
                let request = String::from_utf8_lossy(&buffer[..read]);
                let path = request
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("/");
                let parsed = Url::parse(&format!("http://127.0.0.1{path}"))
                    .map_err(|_| "Callback OAuth tidak valid.".to_string())?;
                let mut code: Option<String> = None;
                let mut state: Option<String> = None;
                let mut error: Option<String> = None;
                for (key, value) in parsed.query_pairs() {
                    match key.as_ref() {
                        "code" => code = Some(value.to_string()),
                        "state" => state = Some(value.to_string()),
                        "error" => error = Some(value.to_string()),
                        _ => {}
                    }
                }
                let (title, message) = if error.is_some() {
                    ("Login gagal", "Server menolak login SSO. Tutup tab ini dan coba lagi.")
                } else if state.as_deref() != Some(expected_state) || code.is_none() {
                    ("Login gagal", "Callback login tidak valid. Tutup tab ini dan coba lagi.")
                } else {
                    ("Login berhasil", "Anda dapat menutup tab ini dan kembali ke aplikasi.")
                };
                let body = format!(
                    "<!doctype html><html lang=\"id\"><head><meta charset=\"utf-8\"><title>{title}</title></head><body style=\"font-family:sans-serif;padding:32px\"><h2>{title}</h2><p>{message}</p></body></html>"
                );
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(response.as_bytes());
                let _ = stream.flush();
                if let Some(err) = error {
                    return Err(format!("Login SSO ditolak server: {err}"));
                }
                if state.as_deref() != Some(expected_state) {
                    return Err("State OAuth tidak cocok.".to_string());
                }
                return code.ok_or_else(|| "Callback tidak memuat authorization code.".to_string());
            }
            Err(err) if err.kind() == ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(60));
            }
            Err(err) => return Err(format!("Callback server gagal: {err}")),
        }
    }
}

fn http_client() -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(40))
        .build()
        .map_err(|e| format!("Gagal menyiapkan HTTP client: {e}"))
}

fn api_error_message(status: StatusCode, json: &Value, fallback: &str) -> String {
    if let Some(message) = json
        .get("error")
        .and_then(|value| value.get("message"))
        .and_then(Value::as_str)
    {
        return message.to_string();
    }
    if let Some(message) = json
        .get("error")
        .and_then(Value::as_str)
        .or_else(|| json.get("error_description").and_then(Value::as_str))
    {
        return format!("{message} (HTTP {})", status.as_u16());
    }
    let text = fallback.trim();
    if !text.is_empty() {
        format!("Permintaan cloud gagal (HTTP {})", status.as_u16())
    } else {
        format!("Permintaan cloud gagal (HTTP {})", status.as_u16())
    }
}

fn append_query(base: &str, path: &str, query: &[(String, String)]) -> Result<String, String> {
    let mut url = Url::parse(&format!("{}{}", base.trim_end_matches('/'), path))
        .map_err(|e| format!("URL server tidak valid: {e}"))?;
    if !query.is_empty() {
        let mut pairs = url.query_pairs_mut();
        for (key, value) in query {
            if !value.trim().is_empty() {
                pairs.append_pair(key, value);
            }
        }
    }
    Ok(url.to_string())
}

async fn refresh_access_token(base: &str) -> Result<String, String> {
    let refresh = kc_get("oauth_refresh_token")
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| "Sesi login habis. Silakan login SSO lagi.".to_string())?;
    let client = http_client()?;
    let response = client
        .post(format!("{}/o/token/", base.trim_end_matches('/')))
        .form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh.as_str()),
            ("client_id", CLIENT_ID),
        ])
        .send()
        .await
        .map_err(|e| format!("Server cloud tidak dapat dihubungi: {e}"))?;
    let status = response.status();
    let text = response.text().await.unwrap_or_default();
    let json: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if !status.is_success() {
        return Err(format!(
            "Sesi login perlu diperbarui: {}",
            api_error_message(status, &json, &text)
        ));
    }
    let access = value_as_str(&json, "access_token")
        .ok_or_else(|| "Server tidak mengembalikan access token.".to_string())?
        .to_string();
    kc_set("oauth_access_token", &access)?;
    if let Some(refresh_new) = value_as_str(&json, "refresh_token") {
        kc_set("oauth_refresh_token", refresh_new)?;
    }
    Ok(access)
}

async fn send_api_once(
    base: &str,
    device_id: &str,
    method: Method,
    path: &str,
    query: &[(String, String)],
    body: Option<&Value>,
    require_device: bool,
    token: &str,
) -> Result<(StatusCode, Value, String), String> {
    send_api_once_with_headers(
        base,
        device_id,
        method,
        path,
        query,
        body,
        require_device,
        token,
        &[],
    )
    .await
}

async fn send_api_once_with_headers(
    base: &str,
    device_id: &str,
    method: Method,
    path: &str,
    query: &[(String, String)],
    body: Option<&Value>,
    require_device: bool,
    token: &str,
    extra_headers: &[(&str, &str)],
) -> Result<(StatusCode, Value, String), String> {
    let url = append_query(base, path, query)?;
    let client = http_client()?;
    let mut request = client.request(method, &url).bearer_auth(token);
    if require_device {
        request = request.header("X-Device-Id", device_id);
    }
    for (name, value) in extra_headers {
        request = request.header(*name, *value);
    }
    if let Some(payload) = body {
        request = request.json(payload);
    }
    let response = request
        .send()
        .await
        .map_err(|e| format!("Server cloud tidak dapat dihubungi: {e}"))?;
    let status = response.status();
    let text = response.text().await.unwrap_or_default();
    let json: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    Ok((status, json, text))
}

#[derive(Debug)]
enum RevisionCheck {
    Unchanged,
    Changed,
    Unsupported,
}

fn classify_revision_response(
    status: StatusCode,
    json: &Value,
    text: &str,
    local_revision: i64,
    local_definitions_revision: i64,
) -> Result<RevisionCheck, String> {
    if status == StatusCode::NOT_MODIFIED {
        return Ok(RevisionCheck::Unchanged);
    }
    if status == StatusCode::NOT_FOUND {
        return Ok(RevisionCheck::Unsupported);
    }
    if !status.is_success() {
        return Err(api_error_message(status, json, text));
    }
    let server_revision = json
        .get("revision")
        .and_then(Value::as_i64)
        .unwrap_or(local_revision);
    let server_definitions_revision = json
        .get("definitions_revision")
        .and_then(Value::as_i64)
        .unwrap_or(local_definitions_revision);
    if server_revision == local_revision
        && server_definitions_revision == local_definitions_revision
    {
        return Ok(RevisionCheck::Unchanged);
    }
    Ok(RevisionCheck::Changed)
}

async fn fetch_remote_revision(
    base: &str,
    device_id: &str,
    local_revision: i64,
    local_definitions_revision: i64,
) -> Result<RevisionCheck, String> {
    let mut access = access_token()?;
    let etag = format!("\"{local_revision}-{local_definitions_revision}\"");
    for attempt in 0..2 {
        let (status, json, text) = send_api_once_with_headers(
            base,
            device_id,
            Method::GET,
            "/api/v1/studio-sync/revision/",
            &[],
            None,
            true,
            &access,
            &[("If-None-Match", etag.as_str())],
        )
        .await?;
        if status == StatusCode::UNAUTHORIZED && attempt == 0 {
            access = refresh_access_token(base).await?;
            continue;
        }
        return classify_revision_response(
            status,
            &json,
            &text,
            local_revision,
            local_definitions_revision,
        );
    }
    Err("Sesi login tidak valid. Silakan login SSO lagi.".to_string())
}

async fn api_request(
    base: &str,
    device_id: &str,
    method: Method,
    path: &str,
    query: &[(String, String)],
    body: Option<&Value>,
    require_device: bool,
) -> Result<Value, String> {
    let mut access = access_token()?;
    for attempt in 0..2 {
        let (status, json, text) = send_api_once(
            base,
            device_id,
            method.clone(),
            path,
            query,
            body,
            require_device,
            &access,
        )
        .await?;
        if status == StatusCode::UNAUTHORIZED && attempt == 0 {
            access = refresh_access_token(base).await?;
            continue;
        }
        if status.is_success() {
            return Ok(json);
        }
        return Err(api_error_message(status, &json, &text));
    }
    Err("Sesi login tidak valid. Silakan login SSO lagi.".to_string())
}

async fn register_desktop_device(
    base: &str,
    access: &str,
    device_id: &str,
) -> Result<(), String> {
    let client = http_client()?;
    let response = client
        .post(format!("{}/api/v1/studio-sync/devices/", base.trim_end_matches('/')))
        .bearer_auth(access)
        .json(&json!({
            "device_id": device_id,
            "name": hostname(),
            "platform": std::env::consts::OS,
            "app_version": env!("CARGO_PKG_VERSION"),
        }))
        .send()
        .await
        .map_err(|e| format!("Server cloud tidak dapat dihubungi: {e}"))?;
    let status = response.status();
    let text = response.text().await.unwrap_or_default();
    if !status.is_success() {
        let json: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        return Err(api_error_message(status, &json, &text));
    }
    Ok(())
}

#[tauri::command]
pub async fn cloud_login(
    state: State<'_, AppState>,
    server_url: Option<String>,
) -> Result<CloudStatus, String> {
    let (base, device_id) = {
        let conn = lock_db(&state)?;
        if let Some(raw) = server_url {
            if !raw.trim().is_empty() {
                let normalized = normalize_server_url(&raw)?;
                update_meta(
                    &conn,
                    "UPDATE sync_meta SET server_url = ?1 WHERE id = 1",
                    &[&normalized],
                )?;
            }
        }
        let meta = load_meta(&conn)?;
        let device_id = resolve_device_id(&conn);
        (meta.server_url, device_id)
    };
    if base.trim().is_empty() {
        return Err("Isi URL server studio terlebih dahulu.".to_string());
    }
    let listener = TcpListener::bind(("127.0.0.1", CALLBACK_PORT))
        .map_err(|e| format!("Port callback {CALLBACK_PORT} tidak dapat dipakai: {e}"))?;
    let (verifier, challenge) = pkce_pair();
    let state_token = random_state();
    let authorize_url = build_authorize_url(
        &base,
        CLIENT_ID,
        REDIRECT_URI,
        &state_token,
        &challenge,
    )?;
    open::that(&authorize_url).map_err(|e| format!("Gagal membuka browser: {e}"))?;
    let expected_state = state_token.clone();
    let code = tauri::async_runtime::spawn_blocking(move || {
        wait_for_callback(listener, &expected_state)
    })
    .await
    .map_err(|e| format!("Proses callback login gagal: {e}"))??;

    let client = http_client()?;
    let token_response = client
        .post(format!("{}/o/token/", base.trim_end_matches('/')))
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("redirect_uri", REDIRECT_URI),
            ("client_id", CLIENT_ID),
            ("code_verifier", verifier.as_str()),
        ])
        .send()
        .await
        .map_err(|e| format!("Server cloud tidak dapat dihubungi: {e}"))?;
    let token_status = token_response.status();
    let token_text = token_response.text().await.unwrap_or_default();
    let token_json: Value = serde_json::from_str(&token_text).unwrap_or(Value::Null);
    if !token_status.is_success() {
        return Err(format!(
            "Login OAuth gagal: {}",
            api_error_message(token_status, &token_json, &token_text)
        ));
    }
    let access = value_as_str(&token_json, "access_token")
        .ok_or_else(|| "Server tidak mengembalikan access token.".to_string())?
        .to_string();
    let refresh = value_as_str(&token_json, "refresh_token")
        .ok_or_else(|| "Server tidak mengembalikan refresh token.".to_string())?
        .to_string();
    register_desktop_device(&base, &access, &device_id).await?;
    kc_set("oauth_access_token", &access)?;
    kc_set("oauth_refresh_token", &refresh)?;

    let email = match api_request(
        &base,
        &device_id,
        Method::GET,
        "/api/v1/studio-sync/status/",
        &[],
        None,
        true,
    )
    .await
    {
        Ok(status_json) => value_as_str(&status_json, "email").map(str::to_string),
        Err(_) => None,
    };
    {
        let conn = lock_db(&state)?;
        update_meta(
            &conn,
            "UPDATE sync_meta SET studio_email = ?1 WHERE id = 1",
            &[&email],
        )?;
    }
    let _ = pull_cache_delta(&state, 0, true).await;
    let conn = lock_db(&state)?;
    build_status(&conn)
}

#[tauri::command]
pub async fn cloud_logout(state: State<'_, AppState>) -> Result<CloudStatus, String> {
    let (base, token) = {
        let conn = lock_db(&state)?;
        (load_meta(&conn)?.server_url, access_token().ok())
    };
    if let Some(token) = token {
        if !base.trim().is_empty() {
            if let Ok(client) = http_client() {
                let _ = client
                    .post(format!("{}/o/revoke_token/", base.trim_end_matches('/')))
                    .form(&[("token", token.as_str()), ("client_id", CLIENT_ID)])
                    .send()
                    .await;
            }
        }
    }
    kc_delete("oauth_access_token");
    kc_delete("oauth_refresh_token");
    let conn = lock_db(&state)?;
    update_meta(
        &conn,
        "UPDATE sync_meta SET studio_email = NULL WHERE id = 1",
        &[],
    )?;
    build_status(&conn)
}

// ---- local mapping helpers ---------------------------------------------

fn mapped_field_id(conn: &Connection, cloud_id: &str) -> Option<i64> {
    conn.query_row(
        "SELECT field_id FROM sync_field_map WHERE cloud_id = ?1",
        params![cloud_id],
        |row| row.get(0),
    )
    .optional()
    .ok()
    .flatten()
}

fn map_field_to_cloud(conn: &Connection, field_id: i64, cloud_id: &str) -> Result<(), String> {
    conn.execute(
        "DELETE FROM sync_field_map WHERE cloud_id = ?1 AND field_id <> ?2",
        params![cloud_id, field_id],
    )
    .map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO sync_field_map (field_id, cloud_id, synced_revision)
         VALUES (?1, ?2, 0)
         ON CONFLICT(field_id) DO UPDATE SET cloud_id = excluded.cloud_id,
             synced_revision = excluded.synced_revision",
        params![field_id, cloud_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn find_local_field_by_scope_name(
    conn: &Connection,
    scope: &str,
    name: &str,
) -> Result<Option<i64>, String> {
    let target = normalize_name(name);
    if target.is_empty() {
        return Ok(None);
    }
    let builtin_key = if scope == "profile" && target == "pengelola" {
        Some("pengelola")
    } else if scope == "channel"
        && matches!(target.as_str(), "nama channel" | "channel_name" | "channel name")
    {
        Some("channel_name")
    } else {
        None
    };
    if let Some(builtin_key) = builtin_key {
        let found: Option<i64> = conn
            .query_row(
                "SELECT id FROM kv_fields WHERE builtin_key = ?1 LIMIT 1",
                params![builtin_key],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        if found.is_some() {
            return Ok(found);
        }
    }
    let mut stmt = conn
        .prepare("SELECT id, name, scope FROM kv_fields ORDER BY id")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .map_err(|e| e.to_string())?;
    for row in rows {
        let (id, field_name, field_scope) = row.map_err(|e| e.to_string())?;
        if field_scope == scope && normalize_name(&field_name) == target {
            return Ok(Some(id));
        }
    }
    Ok(None)
}

fn local_field_options(conn: &Connection, field_id: i64) -> Result<Vec<String>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT name FROM kv_field_options WHERE field_id = ?1 ORDER BY position, id",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![field_id], |row| row.get::<_, String>(0))
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

fn local_text_is_empty(value: &str) -> bool {
    matches!(value.trim(), "" | "[]" | "{}" | "null")
}

fn ensure_local_field_from_server(
    conn: &Connection,
    attribute: &Value,
    overwrite_dirty: bool,
) -> Result<i64, String> {
    let cloud_id = value_as_str(attribute, "cloud_id")
        .ok_or_else(|| "Definisi atribut server tidak memuat cloud_id.".to_string())?;
    let scope = value_as_str(attribute, "scope").unwrap_or("profile");
    let scope = if scope == "channel" { "channel" } else { "profile" };
    let name = value_as_str(attribute, "name")
        .or_else(|| value_as_str(attribute, "normalized_name"))
        .unwrap_or("Atribut");
    let name = name.trim();
    if name.is_empty() {
        return Err("Definisi atribut server tidak memuat nama.".to_string());
    }
    let allowed_types = ["str", "password", "angka", "date", "datetime", "option", "multioption", "tags", "label"];
    let field_type = value_as_str(attribute, "field_type").unwrap_or("str");
    let field_type = if allowed_types.contains(&field_type) {
        field_type
    } else {
        "str"
    };
    let options: Vec<String> = attribute
        .get("options")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|item| match item {
                    Value::String(text) => text.trim().to_string(),
                    other => json_value_to_local_string(other).trim().to_string(),
                })
                .filter(|text| !text.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let show_in_filter = attribute.get("show_in_filter").and_then(Value::as_bool).unwrap_or(false);
    let show_in_card = attribute.get("show_in_card").and_then(Value::as_bool).unwrap_or(false);
    let position = attribute.get("position").and_then(Value::as_i64).unwrap_or(0);

    let mut field_id = mapped_field_id(conn, cloud_id);
    let mut created = false;
    if field_id.is_none() {
        field_id = find_local_field_by_scope_name(conn, scope, name)?;
    }
    if let Some(id) = field_id {
        map_field_to_cloud(conn, id, cloud_id)?;
    } else {
        let builtin_key = if scope == "profile" && normalize_name(name) == "pengelola" {
            Some("pengelola")
        } else if scope == "channel"
            && matches!(
                normalize_name(name).as_str(),
                "nama channel" | "channel_name" | "channel name"
            )
        {
            Some("channel_name")
        } else {
            None
        };
        conn.execute(
            "INSERT INTO kv_fields (name, field_type, position, builtin_key, show_in_filter,
                                    show_in_card, scope, sync_state)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'synced')",
            params![
                name,
                field_type,
                position,
                builtin_key,
                if show_in_filter { 1 } else { 0 },
                if show_in_card { 1 } else { 0 },
                scope
            ],
        )
        .map_err(|e| format!("Gagal membuat atribut lokal '{name}': {e}"))?;
        let id = conn.last_insert_rowid();
        map_field_to_cloud(conn, id, cloud_id)?;
        created = true;
        field_id = Some(id);
    }
    let id = field_id.ok_or_else(|| "Gagal memetakan atribut server.".to_string())?;
    let state: Option<String> = conn
        .query_row(
            "SELECT sync_state FROM kv_fields WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    let should_update = created
        || overwrite_dirty
        || !matches!(state.as_deref(), Some("cloud_dirty") | Some("conflict"));
    if should_update {
        conn.execute(
            "UPDATE kv_fields SET name = ?2, field_type = ?3, position = ?4, show_in_filter = ?5,
                    show_in_card = ?6, scope = ?7, sync_state = 'synced' WHERE id = ?1",
            params![
                id,
                name,
                field_type,
                position,
                if show_in_filter { 1 } else { 0 },
                if show_in_card { 1 } else { 0 },
                scope
            ],
        )
        .map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM kv_field_options WHERE field_id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        for (index, option) in options.iter().enumerate() {
            conn.execute(
                "INSERT INTO kv_field_options (field_id, name, position) VALUES (?1, ?2, ?3)",
                params![id, option, index as i64],
            )
            .map_err(|e| e.to_string())?;
        }
    }
    Ok(id)
}

fn builtin_key_of(conn: &Connection, field_id: i64) -> Result<Option<String>, String> {
    conn.query_row(
        "SELECT builtin_key FROM kv_fields WHERE id = ?1",
        params![field_id],
        |row| row.get(0),
    )
    .optional()
    .map_err(|e| e.to_string())
    .map(Option::flatten)
}

fn mapped_fields_for_scope(conn: &Connection, scope: &str) -> Result<HashMap<String, i64>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT m.cloud_id, m.field_id
             FROM sync_field_map m
             JOIN kv_fields f ON f.id = m.field_id
             WHERE f.scope = ?1",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![scope], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })
        .map_err(|e| e.to_string())?;
    let mut out = HashMap::new();
    for row in rows {
        let (cloud_id, field_id) = row.map_err(|e| e.to_string())?;
        out.insert(cloud_id, field_id);
    }
    Ok(out)
}

fn find_local_profile_for_server(
    conn: &Connection,
    profile: &Value,
) -> Result<Option<(String, String, String)>, String> {
    let cloud_id = value_as_str(profile, "cloud_id").unwrap_or("");
    let account_key = value_as_str(profile, "account_key").unwrap_or("");
    let email = value_as_str(profile, "gmail")
        .filter(|v| !v.trim().is_empty())
        .or_else(|| value_as_str(profile, "normalized_email"))
        .unwrap_or("");
    if !cloud_id.is_empty() {
        let found = conn
            .query_row(
                "SELECT id, data_dir, sync_state FROM profiles WHERE cloud_profile_id = ?1 LIMIT 1",
                params![cloud_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| e.to_string())?;
        if found.is_some() {
            return Ok(found);
        }
    }
    if !account_key.is_empty() {
        let found = conn
            .query_row(
                "SELECT id, data_dir, sync_state FROM profiles WHERE account_key = ?1 LIMIT 1",
                params![account_key],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| e.to_string())?;
        if found.is_some() {
            return Ok(found);
        }
    }
    let email_norm = normalize_email(email);
    if !email_norm.is_empty() {
        let mut stmt = conn
            .prepare("SELECT id, data_dir, sync_state, email FROM profiles ORDER BY created_at, id")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (id, data_dir, state, row_email) = row.map_err(|e| e.to_string())?;
            if let Some(row_email) = row_email {
                if normalize_email(&row_email) == email_norm {
                    return Ok(Some((id, data_dir, state)));
                }
            }
        }
    }
    Ok(None)
}

fn apply_profile_values_from_server(
    conn: &Connection,
    profile_id: &str,
    server_values: &Map<String, Value>,
) -> Result<(), String> {
    let mapped = mapped_fields_for_scope(conn, "profile")?;
    for (cloud_id, field_id) in mapped {
        let text = server_values
            .get(&cloud_id)
            .map(json_value_to_local_string)
            .unwrap_or_default();
        if local_text_is_empty(&text) {
            conn.execute(
                "DELETE FROM profile_field_values WHERE profile_id = ?1 AND field_id = ?2",
                params![profile_id, field_id],
            )
            .map_err(|e| e.to_string())?;
        } else {
            conn.execute(
                "INSERT INTO profile_field_values (profile_id, field_id, value)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(profile_id, field_id) DO UPDATE SET value = excluded.value",
                params![profile_id, field_id, text],
            )
            .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn find_local_row_by_name(
    conn: &Connection,
    profile_id: &str,
    channel_name: &str,
) -> Result<Option<i64>, String> {
    let target = normalize_name(channel_name);
    if target.is_empty() {
        return Ok(None);
    }
    conn.query_row(
        "SELECT id FROM channel_rows
         WHERE profile_id = ?1 AND LOWER(TRIM(name)) = ?2
         ORDER BY position, id LIMIT 1",
        params![profile_id, target],
        |row| row.get(0),
    )
    .optional()
    .map_err(|e| e.to_string())
}

fn apply_channel_rows_from_server(
    conn: &Connection,
    profile_id: &str,
    cloud_profile_id: &str,
    server_rows: &[Value],
    _force: bool,
) -> Result<usize, String> {
    let mapped = mapped_fields_for_scope(conn, "channel")?;
    let mut applied_rows = 0usize;
    for row in server_rows {
        let cloud_row_id = value_as_str(row, "cloud_id").unwrap_or("");
        if cloud_row_id.is_empty() {
            continue;
        }
        let position = row.get("position").and_then(Value::as_i64).unwrap_or(0);
        let name = value_as_str(row, "name").unwrap_or("").trim().to_string();
        let url = value_as_str(row, "url").unwrap_or("").trim().to_string();

        let mapped_row_id: Option<i64> = conn
            .query_row(
                "SELECT row_id FROM sync_channel_row_map WHERE cloud_row_id = ?1",
                params![cloud_row_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let mut row_id = mapped_row_id;
        if row_id.is_none() && !name.is_empty() {
            row_id = find_local_row_by_name(conn, profile_id, &name)?;
        }
        let Some(row_id) = row_id else {
            conn.execute(
                "INSERT INTO channel_rows (profile_id, position, name, url, sync_state)
                 VALUES (?1, ?2, ?3, ?4, 'synced')",
                params![profile_id, position, name, url],
            )
            .map_err(|e| e.to_string())?;
            let new_id = conn.last_insert_rowid();
            conn.execute(
                "INSERT INTO sync_channel_row_map (row_id, cloud_row_id, cloud_profile_id, synced_revision)
                 VALUES (?1, ?2, ?3, 0)
                 ON CONFLICT(row_id) DO UPDATE SET cloud_row_id = excluded.cloud_row_id,
                     cloud_profile_id = excluded.cloud_profile_id",
                params![new_id, cloud_row_id, cloud_profile_id],
            )
            .map_err(|e| e.to_string())?;
            apply_row_attributes_from_server(conn, new_id, row, &mapped)?;
            applied_rows += 1;
            continue;
        };
        conn.execute(
            "INSERT INTO sync_channel_row_map (row_id, cloud_row_id, cloud_profile_id, synced_revision)
             VALUES (?1, ?2, ?3, 0)
             ON CONFLICT(row_id) DO UPDATE SET cloud_row_id = excluded.cloud_row_id,
                 cloud_profile_id = excluded.cloud_profile_id",
            params![row_id, cloud_row_id, cloud_profile_id],
        )
        .map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE channel_rows SET position = ?2, name = ?3, url = ?4, sync_state = 'synced' WHERE id = ?1",
            params![row_id, position, name, url],
        )
        .map_err(|e| e.to_string())?;
        apply_row_attributes_from_server(conn, row_id, row, &mapped)?;
        applied_rows += 1;
    }
    Ok(applied_rows)
}

fn apply_row_attributes_from_server(
    conn: &Connection,
    row_id: i64,
    row: &Value,
    mapped: &HashMap<String, i64>,
) -> Result<(), String> {
    let server_attrs = row.get("attributes").and_then(Value::as_object);
    for (cloud_id, field_id) in mapped {
        let text = server_attrs
            .and_then(|attributes| attributes.get(cloud_id))
            .map(json_value_to_local_string)
            .unwrap_or_default();
        if local_text_is_empty(&text) {
            conn.execute(
                "DELETE FROM channel_row_values WHERE row_id = ?1 AND field_id = ?2",
                params![row_id, field_id],
            )
            .map_err(|e| e.to_string())?;
        } else {
            conn.execute(
                "INSERT INTO channel_row_values (row_id, field_id, value)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(row_id, field_id) DO UPDATE SET value = excluded.value",
                params![row_id, field_id, text],
            )
            .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn server_pengelola_names(profile: &Value) -> Vec<String> {
    profile
        .get("pengelola")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(|value| value.trim().to_string()))
                .filter(|value| !value.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn cached_pengelola_options(conn: &Connection) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = {
        let mut stmt = conn
            .prepare("SELECT name FROM cloud_employees WHERE active = 1 ORDER BY name COLLATE NOCASE")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        out
    };
    if names.is_empty() {
        let mut stmt = conn
            .prepare(
                "SELECT o.name FROM kv_field_options o
                 JOIN kv_fields f ON f.id = o.field_id
                 WHERE f.builtin_key = 'pengelola' AND f.scope = 'profile'
                 ORDER BY o.position, o.name COLLATE NOCASE",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        for row in rows {
            names.push(row.map_err(|e| e.to_string())?);
        }
    }
    let mut seen = HashSet::new();
    names.retain(|name| {
        let key = normalize_name(name);
        !key.is_empty() && seen.insert(key)
    });
    Ok(names)
}

fn replace_cloud_employees(conn: &Connection, names: &[String]) -> Result<(), String> {
    let tx = conn
        .unchecked_transaction()
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM cloud_employees", [])
        .map_err(|e| e.to_string())?;
    let synced_at = now_unix();
    for name in names {
        tx.execute(
            "INSERT OR IGNORE INTO cloud_employees (name, active, synced_at) VALUES (?1, 1, ?2)",
            params![name, synced_at],
        )
        .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn list_cloud_pengelola_options(state: &AppState) -> Result<Vec<String>, String> {
    let _cloud_guard = CLOUD_OP_LOCK.lock().await;
    let (base, device_id, logged_in) = {
        let conn = lock_db(state)?;
        let meta = load_meta(&conn)?;
        let logged_in = access_token().is_ok();
        (meta.server_url, resolve_device_id(&conn), logged_in)
    };
    if base.trim().is_empty() || !logged_in {
        let conn = lock_db(state)?;
        return cached_pengelola_options(&conn);
    }
    match api_request(
        &base,
        &device_id,
        Method::GET,
        "/api/v1/studio-sync/employees/",
        &[],
        None,
        true,
    )
    .await
    {
        Ok(raw) => {
            let mut names = Vec::new();
            let mut seen = HashSet::new();
            if let Some(items) = raw.get("employees").and_then(Value::as_array) {
                for item in items {
                    if !item.get("is_active").and_then(Value::as_bool).unwrap_or(true) {
                        continue;
                    }
                    let name = value_as_str(item, "name").unwrap_or("").trim().to_string();
                    let key = normalize_name(&name);
                    if !key.is_empty() && seen.insert(key) {
                        names.push(name);
                    }
                }
            }
            names.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
            {
                let conn = lock_db(state)?;
                replace_cloud_employees(&conn, &names)?;
            }
            Ok(names)
        }
        Err(_) => {
            let conn = lock_db(state)?;
            cached_pengelola_options(&conn)
        }
    }
}

fn apply_server_profile(
    conn: &Connection,
    profile: &Value,
    force: bool,
    create_missing: bool,
) -> Result<Option<(usize, usize)>, String> {
    let cloud_id = value_as_str(profile, "cloud_id").unwrap_or("").to_string();
    if cloud_id.is_empty() {
        return Ok(None);
    }
    let account_key = value_as_str(profile, "account_key")
        .map(str::to_string)
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| {
            account_key_for(
                value_as_str(profile, "gmail")
                    .or_else(|| value_as_str(profile, "normalized_email"))
                    .unwrap_or(""),
            )
        });
    let gmail = value_as_str(profile, "gmail")
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string)
        .or_else(|| {
            value_as_str(profile, "normalized_email")
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
        });
    let name = value_as_str(profile, "name").unwrap_or("").trim().to_string();
    let server_revision = profile.get("revision").and_then(Value::as_i64).unwrap_or(0);

    let existing = find_local_profile_for_server(conn, profile)?;
    let (local_id, _data_dir, _state) = match existing {
        Some(found) => found,
        None if create_missing => {
            let id = Uuid::new_v4().to_string();
            let profile_name = if name.is_empty() {
                gmail.clone().unwrap_or_else(|| "Profil Cloud".to_string())
            } else {
                name.clone()
            };
            let email = gmail.clone();
            let pengelola_json = serde_json::to_string(&server_pengelola_names(profile)).unwrap_or_else(|_| "[]".to_string());
            conn.execute(
                "INSERT INTO profiles (id, name, email, source_dir, data_dir, created_at,
                                       cloud_profile_id, account_key, cloud_revision,
                                       sync_state, pengelola)
                 VALUES (?1, ?2, ?3, NULL, '', ?4, ?5, ?6, ?7, 'synced', ?8)",
                params![
                    id,
                    profile_name,
                    email,
                    now_unix(),
                    cloud_id,
                    account_key,
                    server_revision,
                    pengelola_json
                ],
            )
            .map_err(|e| format!("Gagal membuat profil cloud lokal: {e}"))?;
            (id, String::new(), "synced".to_string())
        }
        None => return Ok(None),
    };

    let existing_name: Option<String> = conn
        .query_row(
            "SELECT name FROM profiles WHERE id = ?1",
            params![local_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    let next_name = if name.is_empty() {
        existing_name.unwrap_or_default()
    } else {
        name
    };
    let pengelola_json = serde_json::to_string(&server_pengelola_names(profile))
        .unwrap_or_else(|_| "[]".to_string());
    conn.execute(
        "UPDATE profiles
         SET name = ?2, email = COALESCE(?3, email), cloud_profile_id = ?4,
             account_key = ?5, cloud_revision = ?6, sync_state = 'synced', pengelola = ?7
         WHERE id = ?1",
        params![
            local_id,
            next_name,
            gmail,
            cloud_id,
            account_key,
            server_revision,
            pengelola_json
        ],
    )
    .map_err(|e| e.to_string())?;

    let empty_map = Map::new();
    let server_values = profile
        .get("attributes")
        .and_then(Value::as_object)
        .unwrap_or(&empty_map);
    apply_profile_values_from_server(conn, &local_id, server_values)?;

    let rows = profile
        .get("channel_rows")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let applied_rows = apply_channel_rows_from_server(conn, &local_id, &cloud_id, rows, force)?;
    Ok(Some((1, applied_rows)))
}

// ---- catalog preview & import -------------------------------------------

fn selector_query(selector: &CloudSelector) -> Vec<(String, String)> {
    let mut query = Vec::new();
    for value in &selector.pengelola {
        if !value.trim().is_empty() {
            query.push(("pengelola".to_string(), value.trim().to_string()));
        }
    }
    for value in &selector.gmail {
        if !value.trim().is_empty() {
            query.push(("gmail".to_string(), value.trim().to_string()));
        }
    }
    query
}

fn catalog_fields_for_scope(
    catalog: &Value,
    scope: &str,
    start_id: i64,
    skip_names: &[&str],
) -> Vec<KvField> {
    let mut out = Vec::new();
    let mut next_id = start_id;
    let definitions = catalog
        .get("definitions")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    for definition in definitions {
        let def_scope = value_as_str(definition, "scope").unwrap_or("profile");
        if def_scope != scope {
            continue;
        }
        let cloud_id = value_as_str(definition, "cloud_id").unwrap_or("").to_string();
        if cloud_id.is_empty() {
            continue;
        }
        let normalized = value_as_str(definition, "normalized_name")
            .unwrap_or("")
            .trim()
            .to_lowercase();
        if skip_names.iter().any(|name| *name == normalized) {
            continue;
        }
        let id = next_id;
        next_id += 1;
        let options = definition
            .get("options")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .enumerate()
                    .filter_map(|(index, item)| {
                        item.as_str().map(|name| KvFieldOption {
                            id: id * 1000 + index as i64 + 1,
                            field_id: id,
                            name: name.to_string(),
                            position: index as i64,
                        })
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        out.push(KvField {
            id,
            name: value_as_str(definition, "name").unwrap_or("").to_string(),
            field_type: value_as_str(definition, "field_type")
                .unwrap_or("str")
                .to_string(),
            position: definition.get("position").and_then(Value::as_i64).unwrap_or(0),
            is_builtin: false,
            builtin_key: None,
            show_in_filter: definition
                .get("show_in_filter")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            show_in_card: definition
                .get("show_in_card")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            scope: scope.to_string(),
            options,
            cloud_id: Some(cloud_id),
        });
    }
    out
}

fn profile_attributes_map(profile: &Value) -> HashMap<String, String> {
    let mut attributes = HashMap::new();
    if let Some(values) = profile.get("attributes").and_then(Value::as_object) {
        for (key, value) in values {
            let text = json_value_to_local_string(value);
            if !local_text_is_empty(&text) {
                attributes.insert(key.clone(), text);
            }
        }
    }
    attributes
}

fn card_field_value(field_type: &str, raw: &str) -> String {
    if field_type == "multioption" || field_type == "label" {
        if let Ok(items) = serde_json::from_str::<Vec<String>>(raw) {
            return items.join(", ");
        }
    }
    raw.to_string()
}

fn card_fields_for_cloud_profile(
    fields: &[KvField],
    attributes: &HashMap<String, String>,
) -> Vec<ProfileCardField> {
    fields
        .iter()
        .filter(|field| field.show_in_card)
        .filter_map(|field| {
            let cloud_id = field.cloud_id.as_deref()?;
            let raw = attributes.get(cloud_id)?;
            let value = card_field_value(&field.field_type, raw);
            if value.trim().is_empty() {
                return None;
            }
            Some(ProfileCardField {
                field_id: field.id,
                name: field.name.clone(),
                field_type: field.field_type.clone(),
                value,
            })
        })
        .collect()
}

fn preview_from_catalog(
    conn: &Connection,
    catalog: &Value,
    data_root: &std::path::Path,
) -> Result<CloudCatalogPreview, String> {
    let revision = catalog.get("revision").and_then(Value::as_i64).unwrap_or(0);
    let profile_fields = catalog_fields_for_scope(catalog, "profile", 1, &["pengelola"]);
    let channel_fields = catalog_fields_for_scope(
        catalog,
        "channel",
        10_001,
        &["nama channel", "channel_name", "channel name", "url"],
    );
    let mut all_fields = profile_fields.clone();
    all_fields.extend(channel_fields.iter().cloned());
    let profiles = catalog
        .get("profiles")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let mut out = Vec::new();
    let mut matched_local = 0usize;
    for profile in profiles {
        let cloud_id = value_as_str(profile, "cloud_id").unwrap_or("").to_string();
        if cloud_id.is_empty() {
            continue;
        }
        let local = find_local_profile_for_server(conn, profile)?;
        let local_profile_id = local.as_ref().map(|(id, _, _)| id.clone());
        let has_local_folder = local
            .as_ref()
            .map(|(_, data_dir, _)| {
                let dir = data_dir.trim();
                if dir.is_empty() {
                    false
                } else {
                    data_root.join(dir).join("Default").is_dir()
                }
            })
            .unwrap_or(false);
        if local_profile_id.is_some() {
            matched_local += 1;
        }
        let pengelola = profile
            .get("pengelola")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str().map(str::to_string))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let email = value_as_str(profile, "gmail")
            .filter(|value| !value.trim().is_empty())
            .or_else(|| value_as_str(profile, "normalized_email"))
            .map(str::to_string);
        let raw_rows = profile
            .get("channel_rows")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let channel_rows: Vec<CloudCatalogChannelRow> = raw_rows
            .iter()
            .map(|row| CloudCatalogChannelRow {
                cloud_id: value_as_str(row, "cloud_id").unwrap_or("").to_string(),
                name: value_as_str(row, "name").unwrap_or("").to_string(),
                url: value_as_str(row, "url").unwrap_or("").to_string(),
                position: row.get("position").and_then(Value::as_i64).unwrap_or(0),
                attributes: row
                    .get("attributes")
                    .and_then(Value::as_object)
                    .map(|map| {
                        map.iter()
                            .map(|(key, value)| (key.clone(), json_value_to_local_string(value)))
                            .filter(|(_, value)| !local_text_is_empty(value))
                            .collect::<HashMap<_, _>>()
                    })
                    .unwrap_or_default(),
            })
            .collect();
        let channel_count = channel_rows.len();
        let attributes = profile_attributes_map(profile);
        let card_fields = card_fields_for_cloud_profile(&profile_fields, &attributes);
        out.push(CloudCatalogProfile {
            cloud_id,
            name: value_as_str(profile, "name").unwrap_or("").to_string(),
            email,
            account_key: value_as_str(profile, "account_key").unwrap_or("").to_string(),
            pengelola,
            local_profile_id,
            has_local_folder,
            channel_count,
            attributes,
            card_fields,
            channel_rows,
        });
    }
    let total = out.len();
    Ok(CloudCatalogPreview {
        revision,
        total,
        matched_local,
        cloud_only: total - matched_local,
        fields: all_fields,
        profiles: out,
    })
}

fn build_cloud_profile_detail(catalog: &Value, profile: &Value) -> Result<ProfileDetail, String> {
    let cloud_id = value_as_str(profile, "cloud_id").unwrap_or("").to_string();
    if cloud_id.is_empty() {
        return Err("Profil cloud tidak ditemukan pada katalog.".to_string());
    }
    let profile_fields = catalog_fields_for_scope(catalog, "profile", 1, &["pengelola"]);
    let channel_fields = catalog_fields_for_scope(
        catalog,
        "channel",
        10_001,
        &["nama channel", "channel_name", "channel name", "url"],
    );
    let attributes = profile_attributes_map(profile);
    let fields: Vec<ProfileFieldValue> = profile_fields
        .iter()
        .map(|field| ProfileFieldValue {
            id: field.id,
            name: field.name.clone(),
            field_type: field.field_type.clone(),
            position: field.position,
            is_builtin: field.is_builtin,
            builtin_key: field.builtin_key.clone(),
            show_in_filter: field.show_in_filter,
            options: field.options.clone(),
            value: field
                .cloud_id
                .as_deref()
                .and_then(|id| attributes.get(id))
                .cloned()
                .unwrap_or_default(),
            cloud_id: field.cloud_id.clone(),
        })
        .collect();
    let pengelola = profile
        .get("pengelola")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let rows_raw = profile
        .get("channel_rows")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let mut channel_rows = Vec::new();
    for (index, row) in rows_raw.iter().enumerate() {
        let row_attributes = row.get("attributes").and_then(Value::as_object);
        let attributes = channel_fields
            .iter()
            .map(|field| ChannelCell {
                field_id: field.id,
                cloud_id: field.cloud_id.clone(),
                value: field
                    .cloud_id
                    .as_deref()
                    .and_then(|id| row_attributes.and_then(|map| map.get(id)))
                    .map(json_value_to_local_string)
                    .unwrap_or_default(),
            })
            .collect();
        channel_rows.push(ChannelRow {
            id: index as i64 + 1,
            cloud_id: value_as_str(row, "cloud_id").map(str::to_string),
            name: value_as_str(row, "name").unwrap_or("").to_string(),
            url: value_as_str(row, "url").unwrap_or("").to_string(),
            position: row.get("position").and_then(Value::as_i64).unwrap_or(0),
            attributes,
        });
    }
    let email = value_as_str(profile, "gmail")
        .filter(|value| !value.trim().is_empty())
        .or_else(|| value_as_str(profile, "normalized_email"))
        .map(str::to_string);
    let card_fields = card_fields_for_cloud_profile(&profile_fields, &attributes);
    let summary = ProfileSummary {
        id: cloud_id,
        name: value_as_str(profile, "name").unwrap_or("").to_string(),
        email,
        source_dir: None,
        data_dir: String::new(),
        created_at: 0,
        last_launched_at: None,
        card_fields,
    };
    Ok(ProfileDetail {
        profile: summary,
        pengelola,
        fields,
        channel_fields,
        channel_rows,
    })
}

#[tauri::command]
pub async fn cloud_profile_detail(
    state: State<'_, AppState>,
    cloud_id: String,
) -> Result<ProfileDetail, String> {
    let cloud_id = Uuid::parse_str(cloud_id.trim())
        .map_err(|_| "cloud_id profil tidak valid.".to_string())?
        .to_string();
    let (base, device_id) = {
        let conn = lock_db(&state)?;
        let meta = load_meta(&conn)?;
        (meta.server_url, resolve_device_id(&conn))
    };
    if base.trim().is_empty() {
        return Err("URL server belum diatur.".to_string());
    }
    let raw = api_request(
        &base,
        &device_id,
        Method::GET,
        "/api/v1/studio-sync/catalog/",
        &[],
        None,
        true,
    )
    .await?;
    let profiles = raw
        .get("profiles")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let profile = profiles
        .iter()
        .find(|item| value_as_str(item, "cloud_id") == Some(cloud_id.as_str()))
        .ok_or_else(|| "Profil cloud tidak ditemukan.".to_string())?;
    build_cloud_profile_detail(&raw, profile)
}

#[tauri::command]
pub async fn cloud_catalog_preview(
    state: State<'_, AppState>,
    selector: CloudSelector,
) -> Result<CloudCatalogPreview, String> {
    let (base, device_id) = {
        let conn = lock_db(&state)?;
        let meta = load_meta(&conn)?;
        (meta.server_url, resolve_device_id(&conn))
    };
    if base.trim().is_empty() {
        return Err("URL server belum diatur.".to_string());
    }
    let raw = api_request(
        &base,
        &device_id,
        Method::GET,
        "/api/v1/studio-sync/catalog/",
        &selector_query(&selector),
        None,
        true,
    )
    .await?;
    let conn = lock_db(&state)?;
    preview_from_catalog(&conn, &raw, &state.data_root)
}

fn create_local_profile_folder(
    data_root: &Path,
    profiles_root: &Path,
    conn: &Connection,
    local_id: &str,
    name: &str,
    email: Option<&str>,
    data_dir: &str,
) -> Result<String, String> {
    let trimmed = data_dir.trim();
    if !trimmed.is_empty() {
        let existing = data_root.join(trimmed);
        if existing.join("Default").is_dir() {
            return Ok(trimmed.to_string());
        }
    }
    let folder_name = local_id.trim();
    if folder_name.is_empty() {
        return Err("ID profil lokal tidak valid.".to_string());
    }
    let profile_dir = profiles_root.join(folder_name);
    std::fs::create_dir_all(profile_dir.join("Default"))
        .map_err(|e| format!("Gagal membuat folder profil lokal: {e}"))?;
    let fallback_name = if name.trim().is_empty() {
        email.unwrap_or("Profil Cloud")
    } else {
        name.trim()
    };
    let local_state = chrome::build_local_state(None, "Default", fallback_name, email);
    let content = serde_json::to_string_pretty(&local_state)
        .map_err(|e| format!("Gagal menyusun Local State: {e}"))?;
    std::fs::write(profile_dir.join("Local State"), content)
        .map_err(|e| format!("Gagal menulis Local State: {e}"))?;
    let _ = std::fs::write(profile_dir.join("First Run"), "");
    let next_data_dir = format!("profiles/{folder_name}");
    conn.execute(
        "UPDATE profiles SET data_dir = ?2 WHERE id = ?1",
        params![local_id, next_data_dir],
    )
    .map_err(|e| e.to_string())?;
    Ok(next_data_dir)
}

pub fn ensure_cloud_profile_folders(
    conn: &Connection,
    data_root: &Path,
    profiles_root: &Path,
) -> Result<usize, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, COALESCE(email, ''), data_dir FROM profiles
             WHERE cloud_profile_id IS NOT NULL AND TRIM(cloud_profile_id) != ''
               AND TRIM(data_dir) = ''",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?;
    let mut pending = Vec::new();
    for row in rows {
        pending.push(row.map_err(|e| e.to_string())?);
    }
    drop(stmt);
    let mut healed = 0usize;
    for (id, name, email, data_dir) in pending {
        let email_opt = if email.trim().is_empty() {
            None
        } else {
            Some(email.as_str())
        };
        create_local_profile_folder(data_root, profiles_root, conn, &id, &name, email_opt, &data_dir)?;
        healed += 1;
    }
    Ok(healed)
}

#[tauri::command]
pub async fn cloud_import(
    state: State<'_, AppState>,
    selector: CloudSelector,
    cloud_profile_ids: Option<Vec<String>>,
) -> Result<CloudImportResult, String> {
    let _cloud_guard = CLOUD_OP_LOCK.lock().await;
    let (base, device_id) = {
        let conn = lock_db(&state)?;
        let meta = load_meta(&conn)?;
        (meta.server_url, resolve_device_id(&conn))
    };
    if base.trim().is_empty() {
        return Err("URL server belum diatur.".to_string());
    }
    let raw = api_request(
        &base,
        &device_id,
        Method::GET,
        "/api/v1/studio-sync/catalog/",
        &selector_query(&selector),
        None,
        true,
    )
    .await?;
    let revision = raw.get("revision").and_then(Value::as_i64).unwrap_or(0);
    let selected: Option<HashSet<String>> = cloud_profile_ids
        .map(|ids| ids.into_iter().collect::<HashSet<_>>())
        .filter(|set| !set.is_empty());
    let mut definitions_count = 0usize;
    let mut profiles_count = 0usize;
    let mut rows_count = 0usize;
    {
        let conn = lock_db(&state)?;
        let tx = conn
            .unchecked_transaction()
            .map_err(|e| format!("Gagal memulai transaksi: {e}"))?;
        if let Some(definitions) = raw.get("definitions").and_then(Value::as_array) {
            for definition in definitions {
                ensure_local_field_from_server(&tx, definition, true)?;
                definitions_count += 1;
            }
        }
        if let Some(profiles) = raw.get("profiles").and_then(Value::as_array) {
            for profile in profiles {
                if let Some(selected) = &selected {
                    let cloud_id = value_as_str(profile, "cloud_id").unwrap_or("");
                    if !selected.contains(cloud_id) {
                        continue;
                    }
                }
                if let Some((profiles_added, rows_added)) =
                    apply_server_profile(&tx, profile, true, true)?
                {
                    profiles_count += profiles_added;
                    rows_count += rows_added;
                    let cloud_id = value_as_str(profile, "cloud_id").unwrap_or("");
                    if !cloud_id.is_empty() {
                        let local_row: Option<(String, String, String, String)> = tx
                            .query_row(
                                "SELECT id, name, COALESCE(email, ''), data_dir FROM profiles
                                 WHERE cloud_profile_id = ?1 LIMIT 1",
                                params![cloud_id],
                                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                            )
                            .optional()
                            .map_err(|e| e.to_string())?;
                        if let Some((local_id, local_name, local_email, local_data_dir)) = local_row {
                            let email_opt = if local_email.trim().is_empty() {
                                None
                            } else {
                                Some(local_email.as_str())
                            };
                            create_local_profile_folder(
                                &state.data_root,
                                &state.profiles_root,
                                &tx,
                                &local_id,
                                &local_name,
                                email_opt,
                                &local_data_dir,
                            )?;
                        }
                    }
                }
            }
        }
        let current_rev: i64 = tx
            .query_row(
                "SELECT last_revision FROM sync_meta WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .unwrap_or(0);
        let next_rev = current_rev.max(revision);
        tx.execute(
            "UPDATE sync_meta SET last_revision = ?1 WHERE id = 1",
            params![next_rev],
        )
        .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| format!("Gagal menyimpan impor: {e}"))?;
    }
    Ok(CloudImportResult {
        revision,
        profiles: profiles_count,
        channel_rows: rows_count,
        definitions: definitions_count,
    })
}

// ---- local snapshot (untuk migrasi lokal -> cloud) ---------------------

fn build_local_snapshot_filtered(
    conn: &Connection,
    profile_ids: Option<&HashSet<String>>,
) -> Result<Value, String> {
    let fields: Vec<(i64, String, String, String, i64, i64, i64, String)> = {
        let mut stmt = conn
            .prepare(
                "SELECT id, name, field_type, scope, position, show_in_filter, show_in_card, builtin_key
                 FROM kv_fields ORDER BY scope, position, id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, Option<String>>(7)?.unwrap_or_default(),
                ))
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        out
    };
    let mut attributes = Vec::new();
    for (id, name, field_type, scope, position, show_filter, show_card, _builtin) in &fields {
        let options = local_field_options(conn, *id)?;
        attributes.push(json!({
            "scope": scope,
            "name": name,
            "field_type": field_type,
            "options": options,
            "show_in_filter": *show_filter != 0,
            "show_in_card": *show_card != 0,
            "position": position,
        }));
    }
    let profile_fields: Vec<(i64, String, String)> = fields
        .iter()
        .filter(|f| f.3 == "profile")
        .map(|f| (f.0, f.1.clone(), f.7.clone()))
        .collect();
    let channel_fields: Vec<(i64, String)> = fields
        .iter()
        .filter(|f| f.3 == "channel" && f.7 != "channel_name")
        .map(|f| (f.0, f.1.clone()))
        .collect();
    let mut profiles_data: Vec<(String, String, Option<String>, String, String)> = {
        let mut stmt = conn
            .prepare(
                "SELECT id, name, email, COALESCE(account_key, ''), COALESCE(pengelola, '[]')
                 FROM profiles ORDER BY created_at, id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        out
    };
    if let Some(profile_ids) = profile_ids {
        profiles_data.retain(|(id, _, _, _, _)| profile_ids.contains(id));
    }
    let mut profiles = Vec::new();
    for (profile_id, name, email, _account_key, pengelola_raw) in profiles_data {
        let mut values = Vec::new();
        let pengelola: Vec<String> = serde_json::from_str(&pengelola_raw).unwrap_or_default();
        for (field_id, field_name, builtin_key) in &profile_fields {
            if builtin_key == "pengelola" || normalize_name(field_name) == "pengelola" {
                continue;
            }
            let value: Option<String> = conn
                .query_row(
                    "SELECT value FROM profile_field_values WHERE profile_id = ?1 AND field_id = ?2",
                    params![profile_id, field_id],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if let Some(value) = value {
                if !local_text_is_empty(&value) {
                    values.push(json!({
                        "scope": "profile",
                        "attribute": field_name,
                        "value": value,
                    }));
                }
            }
        }
        let row_ids: Vec<(i64, String, String, i64)> = {
            let mut stmt = conn
                .prepare(
                    "SELECT id, COALESCE(name, ''), COALESCE(url, ''), position FROM channel_rows
                     WHERE profile_id = ?1 ORDER BY position, id",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![profile_id], |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, i64>(3)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            for row in rows {
                out.push(row.map_err(|e| e.to_string())?);
            }
            out
        };
        let mut channel_rows = Vec::new();
        for (row_id, row_name, row_url, position) in row_ids {
            let mut cells = Vec::new();
            for (field_id, field_name) in &channel_fields {
                let value: Option<String> = conn
                    .query_row(
                        "SELECT value FROM channel_row_values WHERE row_id = ?1 AND field_id = ?2",
                        params![row_id, field_id],
                        |row| row.get(0),
                    )
                    .optional()
                    .map_err(|e| e.to_string())?;
                if let Some(value) = value {
                    if !local_text_is_empty(&value) {
                        cells.push(json!({
                            "scope": "channel",
                            "attribute": field_name,
                            "value": value,
                        }));
                    }
                }
            }
            let display_name = if row_name.trim().is_empty() {
                format!("Channel {}", position + 1)
            } else {
                row_name
            };
            channel_rows.push(json!({
                "name": display_name,
                "url": row_url,
                "position": position,
                "attributes": cells,
            }));
        }
        profiles.push(json!({
            "gmail": email.unwrap_or_default(),
            "name": name,
            "pengelola": pengelola,
            "values": values,
            "channel_rows": channel_rows,
        }));
    }
    Ok(json!({
        "attributes": attributes,
        "profiles": profiles,
    }))
}

// ---- pull / push sync ---------------------------------------------------

fn apply_tombstone(conn: &Connection, tombstone: &Value) -> Result<(), String> {
    let entity_type = value_as_str(tombstone, "entity_type").unwrap_or("");
    let cloud_id = value_as_str(tombstone, "cloud_id").unwrap_or("");
    if cloud_id.is_empty() {
        return Ok(());
    }
    match entity_type {
        "attribute" => {
            if let Some(field_id) = mapped_field_id(conn, cloud_id) {
                let builtin: Option<String> = builtin_key_of(conn, field_id)?;
                if builtin.is_none() {
                    conn.execute("DELETE FROM kv_fields WHERE id = ?1", params![field_id])
                        .map_err(|e| e.to_string())?;
                }
            }
            conn.execute("DELETE FROM sync_field_map WHERE cloud_id = ?1", params![cloud_id])
                .map_err(|e| e.to_string())?;
        }
        "channel_row" => {
            let row_id: Option<i64> = conn
                .query_row(
                    "SELECT row_id FROM sync_channel_row_map WHERE cloud_row_id = ?1",
                    params![cloud_id],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if let Some(row_id) = row_id {
                conn.execute("DELETE FROM channel_rows WHERE id = ?1", params![row_id])
                    .map_err(|e| e.to_string())?;
                conn.execute(
                    "DELETE FROM sync_channel_row_map WHERE row_id = ?1",
                    params![row_id],
                )
                .map_err(|e| e.to_string())?;
            }
        }
        "profile" => {
            let local: Option<(String, String)> = conn
                .query_row(
                    "SELECT id, data_dir FROM profiles WHERE cloud_profile_id = ?1 LIMIT 1",
                    params![cloud_id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if let Some((profile_id, data_dir)) = local {
                if data_dir.trim().is_empty() {
                    conn.execute("DELETE FROM profiles WHERE id = ?1", params![profile_id])
                        .map_err(|e| e.to_string())?;
                } else {
                    conn.execute(
                        "UPDATE profiles SET cloud_profile_id = NULL, sync_state = 'local' WHERE id = ?1",
                        params![profile_id],
                    )
                    .map_err(|e| e.to_string())?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}

fn apply_pull_response(
    conn: &Connection,
    response: &Value,
    force: bool,
) -> Result<(usize, i64), String> {
    let revision = response.get("revision").and_then(Value::as_i64).unwrap_or(0);
    let incoming_definitions_revision = response
        .get("definitions_revision")
        .and_then(Value::as_i64);
    let current_revision: i64 = conn
        .query_row(
            "SELECT COALESCE(last_revision, 0) FROM sync_meta WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?
        .unwrap_or(0);
    if revision < current_revision {
        return Ok((0, current_revision));
    }
    let tx = conn
        .unchecked_transaction()
        .map_err(|e| format!("Gagal memulai transaksi pull: {e}"))?;
    let mut count = 0usize;
    if let Some(definitions) = response.get("definitions").and_then(Value::as_array) {
        for definition in definitions {
            ensure_local_field_from_server(&tx, definition, force)?;
            count += 1;
        }
    }
    if let Some(profiles) = response.get("profiles").and_then(Value::as_array) {
        for profile in profiles {
            // Pull hanya memperbarui profil yang sudah ada/linked di desktop.
            // Profil cloud-only hanya masuk lewat aksi Import manual (cloud_import).
            if let Some((profiles_added, rows_added)) = apply_server_profile(&tx, profile, force, false)?
            {
                count += profiles_added + rows_added;
            }
        }
    }
    if let Some(tombstones) = response.get("tombstones").and_then(Value::as_array) {
        for tombstone in tombstones {
            apply_tombstone(&tx, tombstone)?;
            count += 1;
        }
    }
    tx.execute(
        "UPDATE sync_meta
         SET last_revision = ?1,
             write_revision = CASE
                 WHEN write_revision < ?1 THEN ?1
                 ELSE write_revision
             END,
             last_sync_at = ?2,
             definitions_revision = CASE
                 WHEN ?3 IS NOT NULL AND ?3 > definitions_revision THEN ?3
                 ELSE definitions_revision
             END
         WHERE id = 1",
        params![revision, now_unix(), incoming_definitions_revision],
    )
    .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| format!("Gagal menyimpan pull: {e}"))?;
    Ok((count, revision))
}

async fn pull_cache_delta(state: &AppState, since_revision: i64, force: bool) -> Result<(usize, i64), String> {
    let (base, device_id, definitions_revision) = {
        let conn = lock_db(state)?;
        let meta = load_meta(&conn)?;
        (meta.server_url, resolve_device_id(&conn), meta.definitions_revision)
    };
    if base.trim().is_empty() {
        return Err("URL server belum diatur.".to_string());
    }
    if access_token().is_err() {
        return Err("Belum login SSO ke server studio.".to_string());
    }
    let raw = api_request(
        &base,
        &device_id,
        Method::GET,
        "/api/v1/studio-sync/pull/",
        &[
            ("since_revision".to_string(), since_revision.to_string()),
            ("definitions_revision".to_string(), definitions_revision.to_string()),
        ],
        None,
        true,
    )
    .await?;
    let conn = lock_db(state)?;
    apply_pull_response(&conn, &raw, force)
}

async fn flush_pending_profile_metadata_locked(state: &AppState) -> Result<usize, String> {
    let pending: Vec<(String, Option<String>, Option<String>, String)> = {
        let conn = lock_db(state)?;
        let mut stmt = conn
            .prepare(
                "SELECT p.profile_id, p.name, p.email, COALESCE(pr.cloud_profile_id, '')
                 FROM pending_profile_metadata p
                 JOIN profiles pr ON pr.id = p.profile_id
                 ORDER BY p.updated_at, p.profile_id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        out
    };
    let mut pushed = 0usize;
    for (local_id, name, email, cloud_profile_id) in pending {
        let cloud_profile_id = cloud_profile_id.trim().to_string();
        if cloud_profile_id.is_empty() {
            let conn = lock_db(state)?;
            conn.execute(
                "DELETE FROM pending_profile_metadata WHERE profile_id = ?1",
                params![local_id],
            )
            .map_err(|e| e.to_string())?;
            continue;
        }
        let (base, device_id, base_revision, operator_label) = {
            let conn = lock_db(state)?;
            let meta = load_meta(&conn)?;
            let base_revision = write_base_revision(&meta);
            (
                meta.server_url,
                resolve_device_id(&conn),
                base_revision,
                meta.operator_label,
            )
        };
        if base.trim().is_empty() || access_token().is_err() {
            break;
        }
        let mut body = Map::new();
        body.insert("base_revision".to_string(), json!(base_revision));
        body.insert("operator_label".to_string(), json!(operator_label));
        if let Some(name) = name.map(|value| value.trim().to_string()).filter(|value| !value.is_empty()) {
            body.insert("name".to_string(), json!(name));
        }
        if let Some(email) = email.map(|value| value.trim().to_string()).filter(|value| !value.is_empty()) {
            body.insert("gmail".to_string(), json!(email));
        }
        if body.len() <= 2 {
            let conn = lock_db(state)?;
            conn.execute(
                "DELETE FROM pending_profile_metadata WHERE profile_id = ?1",
                params![local_id],
            )
            .map_err(|e| e.to_string())?;
            continue;
        }
        let path = format!("/api/v1/studio-sync/profiles/{cloud_profile_id}/");
        let raw = api_request(
            &base,
            &device_id,
            Method::PATCH,
            &path,
            &[],
            Some(&Value::Object(body)),
            true,
        )
        .await?;
        {
            let conn = lock_db(state)?;
            record_write_response(&conn, &raw)?;
            conn.execute(
                "DELETE FROM pending_profile_metadata WHERE profile_id = ?1",
                params![local_id],
            )
            .map_err(|e| e.to_string())?;
        }
        pushed += 1;
    }
    Ok(pushed)
}

pub async fn flush_pending_profile_metadata(state: &AppState) -> Result<usize, String> {
    let _cloud_guard = CLOUD_OP_LOCK.lock().await;
    flush_pending_profile_metadata_locked(state).await
}

async fn perform_sync(state: &AppState, auto: bool) -> Result<CloudSyncResult, String> {
    let _cloud_guard = CLOUD_OP_LOCK.lock().await;
    let (base, logged_in, revision) = {
        let conn = lock_db(state)?;
        let meta = load_meta(&conn)?;
        let logged_in = access_token().is_ok();
        (meta.server_url, logged_in, meta.last_revision)
    };
    if base.trim().is_empty() || !logged_in {
        if auto {
            return Ok(CloudSyncResult {
                skipped: true,
                revision,
                pushed: 0,
                pulled: 0,
                conflicts: 0,
                message: None,
            });
        }
        return Err("Belum login SSO ke server studio.".to_string());
    }
    let pushed = flush_pending_profile_metadata_locked(state).await?;
    let (device_id, revision, definitions_revision) = {
        let conn = lock_db(state)?;
        let meta = load_meta(&conn)?;
        (resolve_device_id(&conn), meta.last_revision, meta.definitions_revision)
    };
    match fetch_remote_revision(&base, &device_id, revision, definitions_revision).await? {
        RevisionCheck::Unchanged => Ok(CloudSyncResult {
            skipped: false,
            revision,
            pushed,
            pulled: 0,
            conflicts: 0,
            message: None,
        }),
        RevisionCheck::Changed | RevisionCheck::Unsupported => {
            let (pulled, server_revision) = pull_cache_delta(state, revision, true).await?;
            Ok(CloudSyncResult {
                skipped: false,
                revision: server_revision,
                pushed,
                pulled,
                conflicts: 0,
                message: None,
            })
        }
    }
}

fn local_profile_migration_item(
    conn: &Connection,
    data_root: &Path,
    profile_id: &str,
) -> Result<Option<LocalProfileMigrationItem>, String> {
    let row = conn
        .query_row(
            "SELECT id, name, email, data_dir, cloud_profile_id,
                    COALESCE(account_key, ''), sync_state
             FROM profiles WHERE id = ?1",
            params![profile_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                ))
            },
        )
        .optional()
        .map_err(|e| e.to_string())?;
    let Some((id, name, email, data_dir, cloud_profile_id, account_key, sync_state)) = row
    else {
        return Ok(None);
    };
    let has_local_folder = {
        let dir = data_dir.trim();
        !dir.is_empty() && data_root.join(dir).is_dir()
    };
    let cloud_linked = cloud_profile_id
        .as_deref()
        .map(|value| !value.trim().is_empty())
        .unwrap_or(false);
    let has_local_data = !data_dir.trim().is_empty()
        || conn
            .query_row(
                "SELECT 1 FROM profile_field_values WHERE profile_id = ?1 LIMIT 1",
                params![id],
                |row| row.get::<_, i64>(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .is_some()
        || conn
            .query_row(
                "SELECT 1 FROM channel_rows WHERE profile_id = ?1 LIMIT 1",
                params![id],
                |row| row.get::<_, i64>(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .is_some();
    let migration_needed = !cloud_linked && has_local_data;
    Ok(Some(LocalProfileMigrationItem {
        profile_id: id,
        name,
        email,
        data_dir,
        has_local_folder,
        cloud_profile_id: cloud_profile_id.filter(|value| !value.trim().is_empty()),
        cloud_linked,
        account_key: if account_key.trim().is_empty() { None } else { Some(account_key) },
        migration_needed: migration_needed && sync_state != "local_only",
    }))
}

fn local_migration_overview_inner(
    conn: &Connection,
    data_root: &Path,
    logged_in: bool,
) -> Result<LocalMigrationOverview, String> {
    let meta = load_meta(conn)?;
    let mut stmt = conn
        .prepare("SELECT id FROM profiles ORDER BY created_at, id")
        .map_err(|e| e.to_string())?;
    let ids = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    let mut profiles = Vec::new();
    for id in ids {
        if let Some(item) = local_profile_migration_item(conn, data_root, &id)? {
            profiles.push(item);
        }
    }
    let pending_profiles = profiles.iter().filter(|item| item.migration_needed).count();
    let pending_attributes: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM kv_fields f
             LEFT JOIN sync_field_map m ON m.field_id = f.id
             WHERE m.field_id IS NULL",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?
        .unwrap_or(0);
    Ok(LocalMigrationOverview {
        cloud_configured: !meta.server_url.trim().is_empty(),
        logged_in,
        pending_profiles,
        pending_attributes: pending_attributes.max(0) as usize,
        profiles,
    })
}

#[tauri::command]
pub fn cloud_local_migration_overview(
    state: State<'_, AppState>,
) -> Result<LocalMigrationOverview, String> {
    let conn = lock_db(&state)?;
    let logged_in = access_token().is_ok();
    local_migration_overview_inner(&conn, &state.data_root, logged_in)
}

#[tauri::command]
pub fn cloud_profile_migration_status(
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<Option<LocalProfileMigrationItem>, String> {
    let conn = lock_db(&state)?;
    local_profile_migration_item(&conn, &state.data_root, &profile_id)
}

pub async fn cloud_migrate_local_internal(
    state: &AppState,
    profile_ids: Option<Vec<String>>,
) -> Result<CloudMigrationResult, String> {
    let _cloud_guard = CLOUD_OP_LOCK.lock().await;
    let (base, device_id, operator_label, payload, old_revision, logged_in) = {
        let conn = lock_db(state)?;
        let meta = load_meta(&conn)?;
        let logged_in = access_token().is_ok();
        let ids_set: Option<HashSet<String>> = profile_ids
            .as_ref()
            .map(|ids| ids.iter().cloned().collect::<HashSet<_>>())
            .filter(|set| !set.is_empty());
        let payload = build_local_snapshot_filtered(&conn, ids_set.as_ref())?;
        (
            meta.server_url,
            resolve_device_id(&conn),
            meta.operator_label,
            payload,
            meta.last_revision,
            logged_in,
        )
    };
    if base.trim().is_empty() {
        return Err("URL server cloud belum diatur.".to_string());
    }
    if !logged_in {
        return Err("Login SSO ke server studio diperlukan untuk migrasi.".to_string());
    }
    let raw = api_request(
        &base,
        &device_id,
        Method::POST,
        "/api/v1/studio-sync/migration/local/",
        &[],
        Some(&json!({
            "payload": payload,
            "operator_label": operator_label,
        })),
        true,
    )
    .await?;
    let created_attributes = raw
        .get("created_attributes")
        .and_then(Value::as_u64)
        .unwrap_or(0) as usize;
    let created_profiles = raw
        .get("created_profiles")
        .and_then(Value::as_u64)
        .unwrap_or(0) as usize;
    let created_channels = raw
        .get("created_channels")
        .and_then(Value::as_u64)
        .unwrap_or(0) as usize;
    let pending_profiles = raw
        .get("profiles")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter(|item| value_as_str(item, "status") == Some("pending_identity"))
                .count()
        })
        .unwrap_or(0);
    // Link local folder rows to the returned cloud profile IDs.
    if let Some(profiles) = raw.get("profiles").and_then(Value::as_array) {
        let conn = lock_db(state)?;
        for item in profiles {
            let cloud_profile_id = value_as_str(item, "cloud_profile_id")
                .filter(|value| !value.trim().is_empty());
            let account_key = value_as_str(item, "account_key").unwrap_or("");
            let gmail = value_as_str(item, "gmail")
                .filter(|value| !value.trim().is_empty())
                .or_else(|| value_as_str(item, "normalized_email"))
                .unwrap_or("");
            let Some(cloud_profile_id) = cloud_profile_id else {
                continue;
            };
            if account_key.is_empty() && gmail.is_empty() {
                continue;
            }
            let email_norm = normalize_email(gmail);
            conn.execute(
                "UPDATE profiles SET cloud_profile_id = ?1, account_key = ?2,
                        sync_state = 'synced'
                 WHERE (cloud_profile_id IS NULL OR TRIM(cloud_profile_id) = '')
                   AND (
                     (COALESCE(account_key, '') <> '' AND COALESCE(account_key, '') = ?2)
                     OR (?3 <> '' AND LOWER(TRIM(COALESCE(email, ''))) = ?3)
                   )",
                params![cloud_profile_id, account_key, email_norm],
            )
            .map_err(|e| e.to_string())?;
        }
    }
    let (pulled, revision) = pull_cache_delta(state, old_revision, true).await?;
    let _ = pulled;
    Ok(CloudMigrationResult {
        created_attributes,
        created_profiles,
        created_channels,
        pending_profiles,
        revision,
        message: None,
    })
}

#[tauri::command]
pub async fn cloud_migrate_local(
    state: State<'_, AppState>,
    profile_ids: Option<Vec<String>>,
) -> Result<CloudMigrationResult, String> {
    cloud_migrate_local_internal(&state, profile_ids).await
}


async fn remote_attribute_patch(
    state: &AppState,
    field_id: i64,
    fields: Value,
) -> Result<Option<Value>, String> {
    let _cloud_guard = CLOUD_OP_LOCK.lock().await;
    let (base, device_id, cloud_id, base_revision, operator_label) = {
        let conn = lock_db(state)?;
        let cloud_id: Option<String> = conn
            .query_row(
                "SELECT cloud_id FROM sync_field_map WHERE field_id = ?1",
                params![field_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .filter(|value: &String| !value.trim().is_empty());
        let meta = load_meta(&conn)?;
        let base_revision = write_base_revision(&meta);
        (
            meta.server_url,
            resolve_device_id(&conn),
            cloud_id,
            base_revision,
            meta.operator_label,
        )
    };
    let cloud_id = cloud_id
        .ok_or_else(|| "Atribut belum tersinkron ke cloud. Jalankan migrasi atribut terlebih dahulu.".to_string())?;
    if base.trim().is_empty() {
        return Err("URL server cloud belum diatur.".to_string());
    }
    if access_token().is_err() {
        return Err("Mode offline/read-only: login SSO dan koneksi internet diperlukan untuk mengubah atribut.".to_string());
    }
    let mut body = fields
        .as_object()
        .cloned()
        .ok_or_else(|| "Field atribut tidak valid.".to_string())?;
    body.insert("base_revision".to_string(), json!(base_revision));
    body.insert("operator_label".to_string(), json!(operator_label));
    let path = format!("/api/v1/studio-sync/attributes/{cloud_id}/");
    let raw = api_request(
        &base,
        &device_id,
        Method::PATCH,
        &path,
        &[],
        Some(&Value::Object(body)),
        true,
    )
    .await?;
    let attribute = raw.get("attribute").cloned();
    let conn = lock_db(state)?;
    record_write_response(&conn, &raw)?;
    if let Some(attribute) = attribute.as_ref() {
        ensure_local_field_from_server(&conn, attribute, true)?;
    }
    Ok(attribute)
}

pub async fn remote_create_attribute(
    state: &AppState,
    name: &str,
    field_type: &str,
    scope: &str,
) -> Result<KvField, String> {
    let _cloud_guard = CLOUD_OP_LOCK.lock().await;
    let (base, device_id, position, base_revision, operator_label) = {
        let conn = lock_db(state)?;
        let position: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(position), -1) + 1 FROM kv_fields",
                [],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;
        let meta = load_meta(&conn)?;
        let base_revision = write_base_revision(&meta);
        (
            meta.server_url,
            resolve_device_id(&conn),
            position,
            base_revision,
            meta.operator_label,
        )
    };
    if base.trim().is_empty() {
        return Err("URL server cloud belum diatur.".to_string());
    }
    if access_token().is_err() {
        return Err("Mode offline/read-only: login SSO dan koneksi internet diperlukan untuk menambah atribut.".to_string());
    }
    let show_in_filter = matches!(field_type, "option" | "multioption" | "tags" | "label");
    let body = json!({
        "scope": scope,
        "name": name.trim(),
        "field_type": field_type,
        "options": [],
        "position": position,
        "show_in_filter": show_in_filter,
        "show_in_card": false,
        "base_revision": base_revision,
        "operator_label": operator_label,
    });
    let raw = api_request(
        &base,
        &device_id,
        Method::POST,
        "/api/v1/studio-sync/attributes/",
        &[],
        Some(&body),
        true,
    )
    .await?;
    let conn = lock_db(state)?;
    record_write_response(&conn, &raw)?;
    if let Some(attribute) = raw.get("attribute") {
        ensure_local_field_from_server(&conn, attribute, true)?;
    }
    let fields = db::list_kv_fields_for_scope(&conn, Some(scope))?;
    let normalized = normalize_name(name);
    fields
        .into_iter()
        .find(|field| normalize_name(&field.name) == normalized)
        .ok_or_else(|| "Atribut baru tidak ditemukan di cache.".to_string())
}

pub async fn remote_update_attribute(
    state: &AppState,
    field_id: i64,
    fields: Value,
) -> Result<(), String> {
    remote_attribute_patch(state, field_id, fields).await?;
    Ok(())
}

pub async fn remote_delete_attribute(state: &AppState, field_id: i64) -> Result<(), String> {
    let _cloud_guard = CLOUD_OP_LOCK.lock().await;
    let (base, device_id, cloud_id, base_revision, operator_label) = {
        let conn = lock_db(state)?;
        let cloud_id: Option<String> = conn
            .query_row(
                "SELECT cloud_id FROM sync_field_map WHERE field_id = ?1",
                params![field_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .filter(|value: &String| !value.trim().is_empty());
        let meta = load_meta(&conn)?;
        let base_revision = write_base_revision(&meta);
        (
            meta.server_url,
            resolve_device_id(&conn),
            cloud_id,
            base_revision,
            meta.operator_label,
        )
    };
    let cloud_id = cloud_id
        .ok_or_else(|| "Atribut belum tersinkron ke cloud.".to_string())?;
    if base.trim().is_empty() || access_token().is_err() {
        return Err("Mode offline/read-only: login SSO dan koneksi internet diperlukan untuk menghapus atribut.".to_string());
    }
    let body = json!({
        "base_revision": base_revision,
        "operator_label": operator_label,
    });
    let path = format!("/api/v1/studio-sync/attributes/{cloud_id}/");
    let raw = api_request(
        &base,
        &device_id,
        Method::DELETE,
        &path,
        &[],
        Some(&body),
        true,
    )
    .await?;
    let conn = lock_db(state)?;
    record_write_response(&conn, &raw)?;
    apply_tombstone(
        &conn,
        &json!({"entity_type": "attribute", "cloud_id": cloud_id}),
    )?;
    Ok(())
}

pub async fn remote_create_attribute_option(
    state: &AppState,
    field_id: i64,
    name: &str,
) -> Result<KvFieldOption, String> {
    let mut options = {
        let conn = lock_db(state)?;
        let fields = db::list_kv_fields_for_scope(&conn, None)?;
        let field = fields
            .into_iter()
            .find(|field| field.id == field_id)
            .ok_or_else(|| "Atribut tidak ditemukan".to_string())?;
        field.options.iter().map(|opt| opt.name.clone()).collect::<Vec<_>>()
    };
    options.push(name.trim().to_string());
    remote_attribute_patch(state, field_id, json!({ "options": options })).await?;
    let conn = lock_db(state)?;
    let fields = db::list_kv_fields_for_scope(&conn, None)?;
    let field = fields
        .into_iter()
        .find(|field| field.id == field_id)
        .ok_or_else(|| "Atribut tidak ditemukan".to_string())?;
    field
        .options
        .into_iter()
        .find(|option| normalize_name(&option.name) == normalize_name(name))
        .ok_or_else(|| "Opsi baru tidak ditemukan di cache.".to_string())
}

pub async fn remote_delete_attribute_option(
    state: &AppState,
    option_id: i64,
) -> Result<(), String> {
    let (field_id, option_name, options) = {
        let conn = lock_db(state)?;
        let (field_id, option_name): (i64, String) = conn
            .query_row(
                "SELECT field_id, name FROM kv_field_options WHERE id = ?1",
                params![option_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "Opsi atribut tidak ditemukan".to_string())?;
        let fields = db::list_kv_fields_for_scope(&conn, None)?;
        let field = fields
            .into_iter()
            .find(|field| field.id == field_id)
            .ok_or_else(|| "Atribut tidak ditemukan".to_string())?;
        (
            field_id,
            option_name,
            field.options.iter().map(|option| option.name.clone()).collect::<Vec<_>>(),
        )
    };
    let remaining: Vec<String> = options
        .into_iter()
        .filter(|name| normalize_name(name) != normalize_name(&option_name))
        .collect();
    remote_attribute_patch(state, field_id, json!({ "options": remaining })).await?;
    Ok(())
}

pub async fn remote_set_profile_value(
    state: &AppState,
    profile_id: &str,
    field_id: i64,
    raw_value: &str,
) -> Result<(), String> {
    let _cloud_guard = CLOUD_OP_LOCK.lock().await;
    let (base, device_id, cloud_profile_id, cloud_attr_id, normalized, base_revision, operator_label) = {
        let conn = lock_db(state)?;
        let normalized = db::normalize_profile_field_value(&conn, profile_id, field_id, raw_value)?;
        let cloud_profile_id: Option<String> = conn
            .query_row(
                "SELECT cloud_profile_id FROM profiles WHERE id = ?1",
                params![profile_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .flatten()
            .filter(|value: &String| !value.trim().is_empty());
        let cloud_attr_id: Option<String> = conn
            .query_row(
                "SELECT m.cloud_id FROM sync_field_map m JOIN kv_fields f ON f.id = m.field_id
                 WHERE m.field_id = ?1 AND f.scope = 'profile'",
                params![field_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let meta = load_meta(&conn)?;
        let base_revision = write_base_revision(&meta);
        (
            meta.server_url,
            resolve_device_id(&conn),
            cloud_profile_id,
            cloud_attr_id.filter(|value| !value.trim().is_empty()),
            normalized,
            base_revision,
            meta.operator_label,
        )
    };
    let cloud_profile_id = cloud_profile_id
        .ok_or_else(|| "Profil belum dimigrasikan ke cloud. Gunakan tombol Migrasi ke Cloud.".to_string())?;
    let cloud_attr_id = cloud_attr_id
        .ok_or_else(|| "Atribut belum tersinkron ke cloud. Jalankan migrasi atribut.".to_string())?;
    if base.trim().is_empty() {
        return Err("URL server cloud belum diatur.".to_string());
    }
    if access_token().is_err() {
        return Err("Mode offline/read-only: login SSO dan koneksi internet diperlukan untuk mengubah data.".to_string());
    }
    let body = json!({
        "base_revision": base_revision,
        "operator_label": operator_label,
        "attributes": { cloud_attr_id: normalized.clone().unwrap_or_default() },
    });
    let path = format!("/api/v1/studio-sync/profiles/{cloud_profile_id}/");
    let raw = api_request(
        &base,
        &device_id,
        Method::PATCH,
        &path,
        &[],
        Some(&body),
        true,
    )
    .await?;
    {
        let conn = lock_db(state)?;
        record_write_response(&conn, &raw)?;
        match normalized {
            Some(value) => {
                conn.execute(
                    "INSERT INTO profile_field_values (profile_id, field_id, value)
                     VALUES (?1, ?2, ?3)
                     ON CONFLICT(profile_id, field_id) DO UPDATE SET value = excluded.value",
                    params![profile_id, field_id, value],
                )
                .map_err(|e| e.to_string())?;
            }
            None => {
                conn.execute(
                    "DELETE FROM profile_field_values WHERE profile_id = ?1 AND field_id = ?2",
                    params![profile_id, field_id],
                )
                .map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

pub async fn remote_set_profile_pengelola(
    state: &AppState,
    profile_id: &str,
    pengelola: Vec<String>,
) -> Result<(), String> {
    let _cloud_guard = CLOUD_OP_LOCK.lock().await;
    let (base, device_id, cloud_profile_id, base_revision, operator_label) = {
        let conn = lock_db(state)?;
        let cloud_profile_id: Option<String> = conn
            .query_row(
                "SELECT cloud_profile_id FROM profiles WHERE id = ?1",
                params![profile_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .flatten()
            .filter(|value: &String| !value.trim().is_empty());
        let meta = load_meta(&conn)?;
        let base_revision = write_base_revision(&meta);
        (
            meta.server_url,
            resolve_device_id(&conn),
            cloud_profile_id,
            base_revision,
            meta.operator_label,
        )
    };
    let cloud_profile_id = cloud_profile_id
        .ok_or_else(|| "Profil belum dimigrasikan ke cloud. Gunakan tombol Migrasi ke Cloud.".to_string())?;
    if base.trim().is_empty() || access_token().is_err() {
        return Err("Mode offline/read-only: login SSO dan koneksi internet diperlukan untuk mengubah Pengelola.".to_string());
    }
    let names: Vec<String> = {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for name in pengelola {
            let trimmed = name.trim().to_string();
            let key = normalize_name(&trimmed);
            if !key.is_empty() && seen.insert(key) {
                out.push(trimmed);
            }
        }
        out
    };
    let names_json = serde_json::to_string(&names).unwrap_or_else(|_| "[]".to_string());
    let body = json!({
        "base_revision": base_revision,
        "operator_label": operator_label,
        "pengelola": names,
    });
    let path = format!("/api/v1/studio-sync/profiles/{cloud_profile_id}/");
    let raw = api_request(
        &base,
        &device_id,
        Method::PATCH,
        &path,
        &[],
        Some(&body),
        true,
    )
    .await?;
    {
        let conn = lock_db(state)?;
        record_write_response(&conn, &raw)?;
        conn.execute(
            "UPDATE profiles SET pengelola = ?2 WHERE id = ?1",
            params![profile_id, names_json],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub async fn remote_set_channel_cell(
    state: &AppState,
    row_id: i64,
    field_id: i64,
    raw_value: &str,
) -> Result<(), String> {
    let _cloud_guard = CLOUD_OP_LOCK.lock().await;
    let (base, device_id, cloud_row_id, cloud_attr_id, normalized, base_revision, operator_label) = {
        let conn = lock_db(state)?;
        let normalized = db::normalize_channel_cell_value(&conn, row_id, field_id, raw_value)?;
        let cloud_row_id: Option<String> = conn
            .query_row(
                "SELECT cloud_row_id FROM sync_channel_row_map WHERE row_id = ?1",
                params![row_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let cloud_attr_id: Option<String> = conn
            .query_row(
                "SELECT m.cloud_id FROM sync_field_map m JOIN kv_fields f ON f.id = m.field_id
                 WHERE m.field_id = ?1 AND f.scope = 'channel'",
                params![field_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let meta = load_meta(&conn)?;
        let base_revision = write_base_revision(&meta);
        (
            meta.server_url,
            resolve_device_id(&conn),
            cloud_row_id.filter(|value| !value.trim().is_empty()),
            cloud_attr_id.filter(|value| !value.trim().is_empty()),
            normalized,
            base_revision,
            meta.operator_label,
        )
    };
    let cloud_row_id = cloud_row_id
        .ok_or_else(|| "Baris channel belum tersinkron ke cloud.".to_string())?;
    let cloud_attr_id = cloud_attr_id
        .ok_or_else(|| "Atribut channel belum tersinkron ke cloud.".to_string())?;
    if base.trim().is_empty() {
        return Err("URL server cloud belum diatur.".to_string());
    }
    if access_token().is_err() {
        return Err("Mode offline/read-only: login SSO dan koneksi internet diperlukan untuk mengubah data.".to_string());
    }
    let body = json!({
        "base_revision": base_revision,
        "operator_label": operator_label,
        "attributes": { cloud_attr_id: normalized.clone().unwrap_or_default() },
    });
    let path = format!("/api/v1/studio-sync/channel-rows/{cloud_row_id}/");
    let raw = api_request(
        &base,
        &device_id,
        Method::PATCH,
        &path,
        &[],
        Some(&body),
        true,
    )
    .await?;
    {
        let conn = lock_db(state)?;
        record_write_response(&conn, &raw)?;
        match normalized {
            Some(value) => {
                conn.execute(
                    "INSERT INTO channel_row_values (row_id, field_id, value)
                     VALUES (?1, ?2, ?3)
                     ON CONFLICT(row_id, field_id) DO UPDATE SET value = excluded.value",
                    params![row_id, field_id, value],
                )
                .map_err(|e| e.to_string())?;
            }
            None => {
                conn.execute(
                    "DELETE FROM channel_row_values WHERE row_id = ?1 AND field_id = ?2",
                    params![row_id, field_id],
                )
                .map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

async fn remote_update_channel_row_field(
    state: &AppState,
    row_id: i64,
    field: &str,
    value: &str,
) -> Result<(), String> {
    let _cloud_guard = CLOUD_OP_LOCK.lock().await;
    let (base, device_id, cloud_row_id, base_revision, operator_label) = {
        let conn = lock_db(state)?;
        let cloud_row_id: Option<String> = conn
            .query_row(
                "SELECT cloud_row_id FROM sync_channel_row_map WHERE row_id = ?1",
                params![row_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .filter(|value: &String| !value.trim().is_empty());
        let meta = load_meta(&conn)?;
        let base_revision = write_base_revision(&meta);
        (
            meta.server_url,
            resolve_device_id(&conn),
            cloud_row_id,
            base_revision,
            meta.operator_label,
        )
    };
    let cloud_row_id = cloud_row_id
        .ok_or_else(|| "Baris channel belum tersinkron ke cloud.".to_string())?;
    if base.trim().is_empty() || access_token().is_err() {
        return Err("Mode offline/read-only: login SSO dan koneksi internet diperlukan untuk mengubah channel.".to_string());
    }
    let stored_value = if field == "url" {
        value.trim().chars().take(500).collect::<String>()
    } else {
        value.trim().to_string()
    };
    let mut body = Map::new();
    body.insert("base_revision".to_string(), json!(base_revision));
    body.insert("operator_label".to_string(), json!(operator_label));
    body.insert(field.to_string(), json!(stored_value));
    let path = format!("/api/v1/studio-sync/channel-rows/{cloud_row_id}/");
    let raw = api_request(
        &base,
        &device_id,
        Method::PATCH,
        &path,
        &[],
        Some(&Value::Object(body)),
        true,
    )
    .await?;
    {
        let conn = lock_db(state)?;
        record_write_response(&conn, &raw)?;
        let row_entity = raw.get("channel_row");
        if field == "url" {
            let stored = value_as_str(row_entity.unwrap_or(&Value::Null), "url")
                .map(str::to_string)
                .unwrap_or_else(|| value.trim().chars().take(500).collect::<String>());
            conn.execute(
                "UPDATE channel_rows SET url = ?2, sync_state = 'synced' WHERE id = ?1",
                params![row_id, stored],
            )
            .map_err(|e| e.to_string())?;
        } else {
            let stored = value_as_str(row_entity.unwrap_or(&Value::Null), "name")
                .map(str::to_string)
                .unwrap_or_else(|| value.trim().to_string());
            conn.execute(
                "UPDATE channel_rows SET name = ?2, sync_state = 'synced' WHERE id = ?1",
                params![row_id, stored],
            )
            .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub async fn remote_set_channel_name(state: &AppState, row_id: i64, value: &str) -> Result<(), String> {
    remote_update_channel_row_field(state, row_id, "name", value).await
}

pub async fn remote_set_channel_url(state: &AppState, row_id: i64, value: &str) -> Result<(), String> {
    remote_update_channel_row_field(state, row_id, "url", &value.chars().take(500).collect::<String>()).await
}

pub async fn remote_add_channel_row(
    state: &AppState,
    profile_id: &str,
) -> Result<crate::models::ChannelRow, String> {
    let _cloud_guard = CLOUD_OP_LOCK.lock().await;
    let (base, device_id, cloud_profile_id, name, position, base_revision, operator_label) = {
        let conn = lock_db(state)?;
        let cloud_profile_id: Option<String> = conn
            .query_row(
                "SELECT cloud_profile_id FROM profiles WHERE id = ?1",
                params![profile_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .flatten()
            .filter(|value: &String| !value.trim().is_empty());
        let position: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(position), -1) + 1 FROM channel_rows WHERE profile_id = ?1",
                params![profile_id],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;
        let meta = load_meta(&conn)?;
        let base_revision = write_base_revision(&meta);
        (
            meta.server_url,
            resolve_device_id(&conn),
            cloud_profile_id,
            format!("Channel {}", position + 1),
            position,
            base_revision,
            meta.operator_label,
        )
    };
    let cloud_profile_id = cloud_profile_id
        .ok_or_else(|| "Profil belum dimigrasikan ke cloud.".to_string())?;
    if base.trim().is_empty() || access_token().is_err() {
        return Err("Mode offline/read-only: login SSO diperlukan untuk menambah channel.".to_string());
    }
    let body = json!({
        "profile_id": cloud_profile_id,
        "name": name,
        "url": "",
        "position": position,
        "base_revision": base_revision,
        "operator_label": operator_label,
        "attributes": {},
    });
    let raw = api_request(
        &base,
        &device_id,
        Method::POST,
        "/api/v1/studio-sync/channel-rows/",
        &[],
        Some(&body),
        true,
    )
    .await?;
    let row_entity = raw.get("channel_row").cloned().unwrap_or(Value::Null);
    let created_revision = response_revision(&raw).unwrap_or(base_revision);
    let cloud_row_id = value_as_str(&row_entity, "cloud_id")
        .unwrap_or("")
        .to_string();
    let created_name = value_as_str(&row_entity, "name")
        .map(str::to_string)
        .unwrap_or(name);
    let created_url = value_as_str(&row_entity, "url")
        .map(str::to_string)
        .unwrap_or_default();
    let conn = lock_db(state)?;
    record_write_response(&conn, &raw)?;
    conn.execute(
        "INSERT INTO channel_rows (profile_id, position, name, url, sync_state)
         VALUES (?1, ?2, ?3, ?4, 'synced')",
        params![profile_id, position, created_name, created_url],
    )
    .map_err(|e| e.to_string())?;
    let local_row_id = conn.last_insert_rowid();
    if !cloud_row_id.is_empty() {
        conn.execute(
            "INSERT INTO sync_channel_row_map (row_id, cloud_row_id, cloud_profile_id, synced_revision)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(row_id) DO UPDATE SET cloud_row_id = excluded.cloud_row_id,
                 cloud_profile_id = excluded.cloud_profile_id",
            params![local_row_id, cloud_row_id, cloud_profile_id, created_revision],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(attributes) = row_entity.get("attributes").and_then(Value::as_object) {
        for (attr_cloud_id, value) in attributes {
            let field_id: Option<i64> = conn
                .query_row(
                    "SELECT m.field_id FROM sync_field_map m JOIN kv_fields f ON f.id = m.field_id
                     WHERE m.cloud_id = ?1 AND f.scope = 'channel'",
                    params![attr_cloud_id],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if let Some(field_id) = field_id {
                let text = json_value_to_local_string(value);
                if !local_text_is_empty(&text) {
                    conn.execute(
                        "INSERT INTO channel_row_values (row_id, field_id, value)
                         VALUES (?1, ?2, ?3)
                         ON CONFLICT(row_id, field_id) DO UPDATE SET value = excluded.value",
                        params![local_row_id, field_id, text],
                    )
                    .map_err(|e| e.to_string())?;
                }
            }
        }
    }
    let detail = db::get_profile(&conn, profile_id)?;
    detail
        .channel_rows
        .into_iter()
        .find(|row| row.id == local_row_id)
        .ok_or_else(|| "Baris channel baru tidak ditemukan di cache.".to_string())
}

pub async fn remote_delete_channel_row(state: &AppState, row_id: i64) -> Result<(), String> {
    let _cloud_guard = CLOUD_OP_LOCK.lock().await;
    let (base, device_id, cloud_row_id, base_revision, operator_label) = {
        let conn = lock_db(state)?;
        let cloud_row_id: Option<String> = conn
            .query_row(
                "SELECT cloud_row_id FROM sync_channel_row_map WHERE row_id = ?1",
                params![row_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let meta = load_meta(&conn)?;
        let base_revision = write_base_revision(&meta);
        (
            meta.server_url,
            resolve_device_id(&conn),
            cloud_row_id.filter(|value| !value.trim().is_empty()),
            base_revision,
            meta.operator_label,
        )
    };
    let cloud_row_id = cloud_row_id
        .ok_or_else(|| "Baris channel belum tersinkron ke cloud.".to_string())?;
    if base.trim().is_empty() || access_token().is_err() {
        return Err("Mode offline/read-only: login SSO diperlukan untuk menghapus channel.".to_string());
    }
    let body = json!({
        "base_revision": base_revision,
        "operator_label": operator_label,
    });
    let path = format!("/api/v1/studio-sync/channel-rows/{cloud_row_id}/");
    let raw = api_request(
        &base,
        &device_id,
        Method::DELETE,
        &path,
        &[],
        Some(&body),
        true,
    )
    .await?;
    {
        let conn = lock_db(state)?;
        record_write_response(&conn, &raw)?;
        conn.execute(
            "DELETE FROM sync_channel_row_map WHERE row_id = ?1",
            params![row_id],
        )
        .map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM channel_rows WHERE id = ?1", params![row_id])
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

async fn cloud_write_request(
    state: &AppState,
    method: Method,
    path: &str,
    mut body: Map<String, Value>,
) -> Result<Value, String> {
    let _cloud_guard = CLOUD_OP_LOCK.lock().await;
    let (base, device_id, base_revision, operator_label) = {
        let conn = lock_db(state)?;
        let meta = load_meta(&conn)?;
        let base_revision = write_base_revision(&meta);
        (
            meta.server_url,
            resolve_device_id(&conn),
            base_revision,
            meta.operator_label,
        )
    };
    if base.trim().is_empty() {
        return Err("URL server cloud belum diatur.".to_string());
    }
    if access_token().is_err() {
        return Err(
            "Mode offline/read-only: login SSO dan koneksi internet diperlukan untuk mengubah data."
                .to_string(),
        );
    }
    body.insert("base_revision".to_string(), json!(base_revision));
    body.insert("operator_label".to_string(), json!(operator_label));
    let raw = api_request(
        &base,
        &device_id,
        method,
        path,
        &[],
        Some(&Value::Object(body)),
        true,
    )
    .await?;
    {
        let conn = lock_db(state)?;
        record_write_response(&conn, &raw)?;
    }
    Ok(raw)
}

fn parse_cloud_id(value: &str, label: &str) -> Result<String, String> {
    Uuid::parse_str(value.trim())
        .map(|id| id.to_string())
        .map_err(|_| format!("{label} tidak valid."))
}

#[tauri::command]
pub async fn cloud_set_profile_field(
    state: State<'_, AppState>,
    cloud_profile_id: String,
    cloud_attr_id: String,
    value: String,
) -> Result<(), String> {
    let profile_id = parse_cloud_id(&cloud_profile_id, "Profil cloud")?;
    let attr_id = parse_cloud_id(&cloud_attr_id, "Atribut cloud")?;
    let mut attributes = Map::new();
    attributes.insert(attr_id, json!(value.trim()));
    let mut body = Map::new();
    body.insert("attributes".to_string(), Value::Object(attributes));
    let path = format!("/api/v1/studio-sync/profiles/{profile_id}/");
    cloud_write_request(&state, Method::PATCH, &path, body).await?;
    Ok(())
}

#[tauri::command]
pub async fn cloud_set_profile_pengelola(
    state: State<'_, AppState>,
    cloud_profile_id: String,
    pengelola: Vec<String>,
) -> Result<(), String> {
    let profile_id = parse_cloud_id(&cloud_profile_id, "Profil cloud")?;
    let mut names = Vec::new();
    let mut seen = HashSet::new();
    for name in pengelola {
        let trimmed = name.trim().to_string();
        let key = normalize_name(&trimmed);
        if !key.is_empty() && seen.insert(key) {
            names.push(trimmed);
        }
    }
    let mut body = Map::new();
    body.insert("pengelola".to_string(), json!(names));
    let path = format!("/api/v1/studio-sync/profiles/{profile_id}/");
    cloud_write_request(&state, Method::PATCH, &path, body).await?;
    Ok(())
}

#[tauri::command]
pub async fn cloud_set_channel_cell(
    state: State<'_, AppState>,
    cloud_row_id: String,
    cloud_attr_id: String,
    value: String,
) -> Result<(), String> {
    let row_id = parse_cloud_id(&cloud_row_id, "Baris channel cloud")?;
    let attr_id = parse_cloud_id(&cloud_attr_id, "Atribut channel cloud")?;
    let mut attributes = Map::new();
    attributes.insert(attr_id, json!(value.trim()));
    let mut body = Map::new();
    body.insert("attributes".to_string(), Value::Object(attributes));
    let path = format!("/api/v1/studio-sync/channel-rows/{row_id}/");
    cloud_write_request(&state, Method::PATCH, &path, body).await?;
    Ok(())
}

#[tauri::command]
pub async fn cloud_set_channel_name(
    state: State<'_, AppState>,
    cloud_row_id: String,
    value: String,
) -> Result<(), String> {
    let row_id = parse_cloud_id(&cloud_row_id, "Baris channel cloud")?;
    let mut body = Map::new();
    body.insert("name".to_string(), json!(value.trim()));
    let path = format!("/api/v1/studio-sync/channel-rows/{row_id}/");
    cloud_write_request(&state, Method::PATCH, &path, body).await?;
    Ok(())
}

#[tauri::command]
pub async fn cloud_set_channel_url(
    state: State<'_, AppState>,
    cloud_row_id: String,
    value: String,
) -> Result<(), String> {
    let row_id = parse_cloud_id(&cloud_row_id, "Baris channel cloud")?;
    let mut body = Map::new();
    body.insert(
        "url".to_string(),
        json!(value.trim().chars().take(500).collect::<String>()),
    );
    let path = format!("/api/v1/studio-sync/channel-rows/{row_id}/");
    cloud_write_request(&state, Method::PATCH, &path, body).await?;
    Ok(())
}

#[tauri::command]
pub async fn cloud_add_channel_row(
    state: State<'_, AppState>,
    cloud_profile_id: String,
    position: Option<i64>,
) -> Result<CloudCatalogChannelRow, String> {
    let profile_id = parse_cloud_id(&cloud_profile_id, "Profil cloud")?;
    let position = position.unwrap_or(0);
    let mut body = Map::new();
    body.insert("profile_id".to_string(), json!(profile_id));
    body.insert("name".to_string(), json!(format!("Channel {}", position + 1)));
    body.insert("url".to_string(), json!(""));
    body.insert("position".to_string(), json!(position));
    body.insert("attributes".to_string(), json!({}));
    let raw = cloud_write_request(
        &state,
        Method::POST,
        "/api/v1/studio-sync/channel-rows/",
        body,
    )
    .await?;
    let row = raw.get("channel_row").cloned().unwrap_or(Value::Null);
    let attributes = row
        .get("attributes")
        .and_then(Value::as_object)
        .map(|map| {
            map.iter()
                .map(|(key, value)| (key.clone(), json_value_to_local_string(value)))
                .filter(|(_, value)| !local_text_is_empty(value))
                .collect::<HashMap<_, _>>()
        })
        .unwrap_or_default();
    Ok(CloudCatalogChannelRow {
        cloud_id: value_as_str(&row, "cloud_id").unwrap_or("").to_string(),
        name: value_as_str(&row, "name").unwrap_or("").to_string(),
        url: value_as_str(&row, "url").unwrap_or("").to_string(),
        position: row.get("position").and_then(Value::as_i64).unwrap_or(position),
        attributes,
    })
}

#[tauri::command]
pub async fn cloud_delete_channel_row(
    state: State<'_, AppState>,
    cloud_row_id: String,
) -> Result<(), String> {
    let row_id = parse_cloud_id(&cloud_row_id, "Baris channel cloud")?;
    let path = format!("/api/v1/studio-sync/channel-rows/{row_id}/");
    cloud_write_request(&state, Method::DELETE, &path, Map::new()).await?;
    Ok(())
}

#[tauri::command]
pub async fn cloud_sync_now(
    state: State<'_, AppState>,
    auto: Option<bool>,
) -> Result<CloudSyncResult, String> {
    perform_sync(&state, auto.unwrap_or(false)).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use rusqlite::Connection;

    fn make_conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        db::init_schema(&conn).unwrap();
        conn
    }

    #[test]
    fn write_response_advances_write_cursor_without_moving_pull_cursor() {
        let conn = make_conn();
        let meta = load_meta(&conn).unwrap();
        assert_eq!(write_base_revision(&meta), 0);

        record_write_response(&conn, &json!({"revision": 5})).unwrap();
        let meta = load_meta(&conn).unwrap();
        assert_eq!(meta.last_revision, 0);
        assert_eq!(meta.write_revision, 5);
        assert_eq!(write_base_revision(&meta), 5);

        record_write_response(&conn, &json!({"revision": 3})).unwrap();
        let meta = load_meta(&conn).unwrap();
        assert_eq!(meta.write_revision, 5);
        assert_eq!(write_base_revision(&meta), 5);
    }

    #[test]
    fn device_id_derivation_is_stable_and_distinct() {
        let a = derive_device_id_from_machine_id("machine-a");
        let b = derive_device_id_from_machine_id("machine-a");
        let c = derive_device_id_from_machine_id("machine-b");
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert!(Uuid::parse_str(&a).is_ok());
        assert_eq!(a, derive_device_id_from_machine_id("  machine-a  "));
    }

    #[test]
    fn pkce_challenge_matches_verifier_and_url_has_pkce() {
        let (verifier, challenge) = pkce_pair();
        let mut hasher = Sha256::new();
        hasher.update(verifier.as_bytes());
        let expected = URL_SAFE_NO_PAD.encode(hasher.finalize());
        assert_eq!(challenge, expected);
        let url = build_authorize_url(
            "https://studio.example.com/",
            CLIENT_ID,
            REDIRECT_URI,
            "state-1",
            &challenge,
        )
        .unwrap();
        assert!(url.starts_with("https://studio.example.com/o/authorize/?"));
        assert!(url.contains("code_challenge_method=S256"));
        assert!(url.contains("scope=studio_sync"));
        assert!(url.contains("client_id=swaloka-profiles-desktop"));
    }

    #[test]
    fn account_key_helper_uses_email() {
        assert_eq!(account_key_for("A@Example.com"), "email:a@example.com");
        assert_eq!(account_key_for(" A@Example.com "), "email:a@example.com");
        assert_eq!(account_key_for(""), "");
    }

    #[test]
    fn cloud_sync_migration_creates_columns_and_tables_idempotently() {
        let conn = make_conn();
        db::init_schema(&conn).unwrap();
        let tables: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN
                 ('sync_meta','sync_field_map','sync_channel_row_map')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(tables, 3);
        let meta: i64 = conn
            .query_row("SELECT COUNT(*) FROM sync_meta WHERE id = 1", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(meta, 1);
        assert!(column_exists_for_test(&conn, "profiles", "sync_state"));
        assert!(column_exists_for_test(&conn, "kv_fields", "sync_state"));
        assert!(column_exists_for_test(&conn, "channel_rows", "sync_state"));
        assert!(column_exists_for_test(&conn, "sync_meta", "device_id"));
        assert!(column_exists_for_test(&conn, "sync_meta", "definitions_revision"));
        assert!(column_exists_for_test(&conn, "sync_meta", "write_revision"));
    }

    fn column_exists_for_test(conn: &Connection, table: &str, column: &str) -> bool {
        let mut stmt = conn
            .prepare(&format!("PRAGMA table_info({table})"))
            .unwrap();
        let names = stmt
            .query_map([], |row| row.get::<_, String>(1))
            .unwrap();
        for name in names {
            if name.unwrap() == column {
                return true;
            }
        }
        false
    }

    #[test]
    fn catalog_preview_and_cloud_detail_map_profile_channels_and_fields() {
        let conn = make_conn();
        let profile_cloud = Uuid::new_v4();
        let status_cloud = Uuid::new_v4();
        let hp_cloud = Uuid::new_v4();
        let channel_attr = Uuid::new_v4();
        let channel_cloud = Uuid::new_v4();
        let catalog = json!({
            "revision": 9,
            "definitions": [
                {"cloud_id": status_cloud.to_string(), "scope": "profile", "name": "Status",
                 "normalized_name": "status", "field_type": "option", "options": ["A", "B"],
                 "show_in_filter": true, "show_in_card": true, "position": 1},
                {"cloud_id": hp_cloud.to_string(), "scope": "profile", "name": "HP",
                 "normalized_name": "hp", "field_type": "multioption", "options": ["Nokia", "Oppo"],
                 "show_in_filter": false, "show_in_card": true, "position": 2},
                {"cloud_id": channel_attr.to_string(), "scope": "channel", "name": "Views",
                 "normalized_name": "views", "field_type": "angka", "options": [],
                 "show_in_filter": true, "show_in_card": false, "position": 1}
            ],
            "profiles": [{
                "cloud_id": profile_cloud.to_string(),
                "account_key": "email:ani@example.com",
                "gmail": "ani@example.com",
                "normalized_email": "ani@example.com",
                "name": "Ani",
                "pengelola": ["Andi"],
                "attributes": {
                    status_cloud.to_string(): "A",
                    hp_cloud.to_string(): "[\"Nokia\"]"
                },
                "revision": 9,
                "channel_rows": [{
                    "cloud_id": channel_cloud.to_string(),
                    "profile_id": profile_cloud.to_string(),
                    "name": "Channel 1",
                    "url": "https://example.com",
                    "position": 0,
                    "attributes": { channel_attr.to_string(): "40" },
                    "revision": 9
                }]
            }]
        });
        let preview = preview_from_catalog(&conn, &catalog, std::path::Path::new("/tmp")).unwrap();
        assert_eq!(preview.fields.len(), 3);
        assert!(preview.fields.iter().all(|field| field.cloud_id.is_some()));
        assert!(preview.fields.iter().any(|field| field.scope == "channel"));
        let profile = &preview.profiles[0];
        assert_eq!(profile.channel_rows.len(), 1);
        assert_eq!(profile.channel_rows[0].name, "Channel 1");
        assert_eq!(profile.channel_rows[0].attributes.get(&channel_attr.to_string()).map(String::as_str), Some("40"));
        assert_eq!(profile.attributes.get(&status_cloud.to_string()).map(String::as_str), Some("A"));
        assert_eq!(profile.card_fields.len(), 2);
        assert_eq!(profile.card_fields[1].value, "Nokia");

        let profile_raw = &catalog["profiles"][0];
        let detail = build_cloud_profile_detail(&catalog, profile_raw).unwrap();
        assert_eq!(detail.profile.id, profile_cloud.to_string());
        assert_eq!(detail.profile.name, "Ani");
        assert_eq!(detail.pengelola, vec!["Andi"]);
        assert_eq!(detail.fields.len(), 2);
        assert_eq!(detail.fields[0].value, "A");
        assert!(detail.fields[0].cloud_id.is_some());
        assert_eq!(detail.channel_fields.len(), 1);
        assert_eq!(detail.channel_fields[0].name, "Views");
        assert_eq!(detail.channel_rows.len(), 1);
        assert_eq!(detail.channel_rows[0].cloud_id.as_deref(), Some(channel_cloud.to_string().as_str()));
        assert_eq!(detail.channel_rows[0].attributes[0].value, "40");
        assert!(detail.channel_rows[0].attributes[0].cloud_id.is_some());
    }

    #[test]
    fn cloud_import_folder_helper_creates_chrome_folder_for_empty_data_dir() {
        let conn = make_conn();
        db::insert_profile(&conn, "local-import-1", "Ani", Some("ani@example.com"), None, "").unwrap();
        conn.execute(
            "UPDATE profiles SET cloud_profile_id = 'cloud-1' WHERE id = 'local-import-1'",
            [],
        )
        .unwrap();
        let root = std::env::temp_dir().join(format!("swaloka-cloud-import-{}", Uuid::new_v4()));
        let profiles_root = root.join("profiles");
        std::fs::create_dir_all(&profiles_root).unwrap();
        create_local_profile_folder(
            &root,
            &profiles_root,
            &conn,
            "local-import-1",
            "Ani",
            Some("ani@example.com"),
            "",
        )
        .unwrap();
        let data_dir: String = conn
            .query_row(
                "SELECT data_dir FROM profiles WHERE id = 'local-import-1'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(data_dir, "profiles/local-import-1");
        assert!(profiles_root.join("local-import-1").join("Default").is_dir());
        assert!(profiles_root.join("local-import-1").join("Local State").is_file());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn local_snapshot_is_metadata_only() {
        let conn = make_conn();
        let views = db::create_kv_field_scoped(&conn, "Views", "angka", "channel").unwrap();
        db::insert_profile(
            &conn,
            "p1",
            "Ani",
            Some("ani@example.com"),
            None,
            "profiles/p1",
        )
        .unwrap();
        conn.execute(
            "UPDATE profiles SET pengelola = ?2 WHERE id = ?1",
            params!["p1", "[\"A\",\"B\"]"],
        )
        .unwrap();
        let row = db::add_channel_row(&conn, "p1").unwrap();
        db::set_channel_cell(&conn, row.id, views.id, "40").unwrap();

        let snapshot = build_local_snapshot_filtered(&conn, None).unwrap();
        let text = snapshot.to_string();
        assert!(!text.contains("profiles/p1"));
        assert!(!text.contains("data_dir"));
        assert!(snapshot["attributes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|attr| attr["name"] == "Views"));
        let profile = &snapshot["profiles"][0];
        assert_eq!(profile["gmail"], "ani@example.com");
        assert_eq!(profile["pengelola"], json!(["A", "B"]));
        assert_eq!(profile["channel_rows"][0]["name"], "Channel 1");
        assert!(profile["channel_rows"][0]["attributes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|cell| cell["attribute"] == "Views" && cell["value"] == "40"));
    }

    #[test]
    fn pull_does_not_auto_import_cloud_only_profiles() {
        let conn = make_conn();
        let cloud_profile = Uuid::new_v4();
        let pull = json!({
            "revision": 2,
            "definitions": [],
            "profiles": [{
                "cloud_id": cloud_profile.to_string(),
                "account_key": "email:baru@example.com",
                "gmail": "baru@example.com",
                "normalized_email": "baru@example.com",
                "name": "Baru",
                "pengelola": ["A"],
                "attributes": {},
                "revision": 2,
                "channel_rows": []
            }],
            "tombstones": []
        });
        let (pulled, revision) = apply_pull_response(&conn, &pull, true).unwrap();
        assert_eq!(revision, 2);
        assert_eq!(pulled, 0);
        let profiles: i64 = conn
            .query_row("SELECT COUNT(*) FROM profiles", [], |row| row.get(0))
            .unwrap();
        assert_eq!(profiles, 0);
        let meta = load_meta(&conn).unwrap();
        assert_eq!(meta.last_revision, 2);
    }

    #[test]
    fn pull_applies_definitions_profile_rows_and_tombstone() {
        let conn = make_conn();
        let views = db::create_kv_field_scoped(&conn, "Views", "angka", "channel").unwrap();
        db::insert_profile(
            &conn,
            "local-1",
            "Ani Lama",
            Some("ani@example.com"),
            None,
            "profiles/local-1",
        )
        .unwrap();
        conn.execute(
            "UPDATE profiles SET sync_state = 'synced' WHERE id = 'local-1'",
            [],
        )
        .unwrap();
        let attr_views = Uuid::new_v4();
        let profile_cloud = Uuid::new_v4();
        let row_cloud = Uuid::new_v4();
        let mut attributes = Map::new();
        attributes.insert(attr_views.to_string(), Value::String("40".to_string()));
        let pull = json!({
            "revision": 5,
            "definitions": [
                {"cloud_id": attr_views.to_string(), "scope": "channel", "name": "Views",
                 "normalized_name": "views", "field_type": "angka", "options": [],
                 "show_in_filter": true, "show_in_card": false, "position": 1}
            ],
            "profiles": [{
                "cloud_id": profile_cloud.to_string(),
                "account_key": "email:ani@example.com",
                "gmail": "ani@example.com",
                "normalized_email": "ani@example.com",
                "name": "Ani",
                "pengelola": ["A"],
                "attributes": {},
                "revision": 5,
                "channel_rows": [{
                    "cloud_id": row_cloud.to_string(),
                    "profile_id": profile_cloud.to_string(),
                    "name": "Channel Utama",
                    "url": "https://youtube.com/@utama",
                    "position": 0,
                    "attributes": Value::Object(attributes),
                    "revision": 5
                }]
            }],
            "tombstones": []
        });
        let (pulled, revision) = apply_pull_response(&conn, &pull, false).unwrap();
        assert!(pulled >= 3);
        assert_eq!(revision, 5);
        let linked: Option<String> = conn
            .query_row(
                "SELECT cloud_profile_id FROM profiles WHERE id = 'local-1'",
                [],
                |row| row.get(0),
            )
            .optional()
            .unwrap();
        assert_eq!(linked, Some(profile_cloud.to_string()));
        let pengelola: String = conn
            .query_row(
                "SELECT pengelola FROM profiles WHERE id = 'local-1'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(pengelola, "[\"A\"]");
        let (row_name, row_url): (String, String) = conn
            .query_row(
                "SELECT name, url FROM channel_rows WHERE profile_id = 'local-1' LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(row_name, "Channel Utama");
        assert_eq!(row_url, "https://youtube.com/@utama");
        let row_value: String = conn
            .query_row(
                "SELECT v.value FROM channel_row_values v
                 JOIN channel_rows r ON r.id = v.row_id
                 JOIN profiles p ON p.id = r.profile_id
                 WHERE p.id = 'local-1' AND v.field_id = ?1",
                params![views.id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(row_value, "40");
        let meta = load_meta(&conn).unwrap();
        assert_eq!(meta.last_revision, 5);

        let tombstone_pull = json!({
            "revision": 6,
            "definitions": [],
            "profiles": [],
            "tombstones": [{"entity_type": "channel_row", "cloud_id": row_cloud.to_string()}]
        });
        apply_pull_response(&conn, &tombstone_pull, false).unwrap();
        let rows: i64 = conn
            .query_row("SELECT COUNT(*) FROM channel_rows", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 0);
    }

    #[tokio::test]
    async fn http_client_sends_auth_device_and_query() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 4096];
            let read = stream.read(&mut buf).unwrap();
            let request = String::from_utf8_lossy(&buf[..read]).to_string();
            let body = r#"{"revision":7,"ok":true}"#;
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(response.as_bytes()).unwrap();
            let _ = tx.send(request);
        });
        let base = format!("http://127.0.0.1:{}", addr.port());
        let (status, json, _) = send_api_once(
            &base,
            "device-1",
            Method::GET,
            "/api/v1/studio-sync/pull/",
            &[("since_revision".to_string(), "3".to_string())],
            None,
            true,
            "test-token",
        )
        .await
        .unwrap();
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["revision"], 7);
        let request = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        handle.join().unwrap();
        let lower = request.to_lowercase();
        assert!(lower.contains("authorization: bearer test-token"));
        assert!(lower.contains("x-device-id: device-1"));
        assert!(request.contains("since_revision=3"));
    }

    #[test]
    fn local_migration_overview_detects_unlinked_profiles_and_attributes() {
        let conn = make_conn();
        db::insert_profile(
            &conn,
            "p1",
            "Ani",
            Some("ani@example.com"),
            Some("Profile 1"),
            "profiles/p1",
        )
        .unwrap();
        let overview = local_migration_overview_inner(&conn, Path::new(""), false).unwrap();
        assert_eq!(overview.pending_profiles, 1);
        assert!(overview.pending_attributes >= 2);
        let item = overview
            .profiles
            .iter()
            .find(|item| item.profile_id == "p1")
            .unwrap();
        assert!(item.migration_needed);
        assert!(!item.cloud_linked);

        conn.execute(
            "UPDATE profiles SET cloud_profile_id = 'cloud-1', account_key = 'email:ani@example.com',
                    sync_state = 'synced' WHERE id = 'p1'",
            [],
        )
        .unwrap();
        let overview = local_migration_overview_inner(&conn, Path::new(""), false).unwrap();
        assert_eq!(overview.pending_profiles, 0);
        let item = overview
            .profiles
            .iter()
            .find(|item| item.profile_id == "p1")
            .unwrap();
        assert!(item.cloud_linked);
        assert!(!item.migration_needed);
    }

    #[test]
    fn filtered_local_snapshot_only_includes_selected_profiles() {
        let conn = make_conn();
        db::insert_profile(
            &conn,
            "p1",
            "Ani",
            Some("ani@example.com"),
            None,
            "profiles/p1",
        )
        .unwrap();
        db::insert_profile(
            &conn,
            "p2",
            "Budi",
            Some("budi@example.com"),
            None,
            "profiles/p2",
        )
        .unwrap();
        let ids = HashSet::from(["p1".to_string()]);
        let snapshot = build_local_snapshot_filtered(&conn, Some(&ids)).unwrap();
        let profiles = snapshot["profiles"].as_array().unwrap();
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0]["gmail"], "ani@example.com");
        assert!(!snapshot["attributes"].as_array().unwrap().is_empty());
    }


    #[test]
    fn local_migration_status_resolves_relative_folder_against_data_root() {
        let conn = make_conn();
        db::insert_profile(
            &conn,
            "p1",
            "Ani",
            Some("ani@example.com"),
            Some("Profile 1"),
            "profiles/p1",
        )
        .unwrap();
        conn.execute(
            "UPDATE profiles SET cloud_profile_id = 'cloud-1' WHERE id = 'p1'",
            [],
        )
        .unwrap();
        let root = std::env::temp_dir().join(format!("swaloka-folder-test-{}", Uuid::new_v4()));
        std::fs::create_dir_all(root.join("profiles/p1/Default")).unwrap();
        let item = local_profile_migration_item(&conn, &root, "p1")
            .unwrap()
            .unwrap();
        assert!(item.has_local_folder);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn revision_check_classification_handles_304_404_and_changes() {
        assert!(matches!(
            classify_revision_response(StatusCode::NOT_MODIFIED, &Value::Null, "", 3, 2).unwrap(),
            RevisionCheck::Unchanged
        ));
        assert!(matches!(
            classify_revision_response(StatusCode::NOT_FOUND, &Value::Null, "", 3, 2).unwrap(),
            RevisionCheck::Unsupported
        ));
        assert!(matches!(
            classify_revision_response(
                StatusCode::OK,
                &json!({"revision": 3, "definitions_revision": 2}),
                "",
                3,
                2,
            )
            .unwrap(),
            RevisionCheck::Unchanged
        ));
        assert!(matches!(
            classify_revision_response(
                StatusCode::OK,
                &json!({"revision": 4, "definitions_revision": 2}),
                "",
                3,
                2,
            )
            .unwrap(),
            RevisionCheck::Changed
        ));
        assert!(matches!(
            classify_revision_response(
                StatusCode::OK,
                &json!({"revision": 3, "definitions_revision": 5}),
                "",
                3,
                2,
            )
            .unwrap(),
            RevisionCheck::Changed
        ));
        assert!(classify_revision_response(StatusCode::BAD_REQUEST, &json!({}), "bad", 0, 0).is_err());
    }

    #[test]
    fn apply_pull_response_updates_definitions_revision_monotonically() {
        let conn = make_conn();
        let first = json!({
            "revision": 3,
            "definitions_revision": 7,
            "profiles": [],
            "tombstones": []
        });
        apply_pull_response(&conn, &first, true).unwrap();
        let meta = load_meta(&conn).unwrap();
        assert_eq!(meta.last_revision, 3);
        assert_eq!(meta.definitions_revision, 7);

        let second = json!({
            "revision": 4,
            "profiles": [],
            "tombstones": []
        });
        apply_pull_response(&conn, &second, true).unwrap();
        let meta = load_meta(&conn).unwrap();
        assert_eq!(meta.last_revision, 4);
        assert_eq!(meta.definitions_revision, 7);
    }

    #[tokio::test]
    async fn http_client_sends_if_none_match_header() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 4096];
            let read = stream.read(&mut buf).unwrap();
            let request = String::from_utf8_lossy(&buf[..read]).to_string();
            let response = "HTTP/1.1 304 Not Modified\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
            stream.write_all(response.as_bytes()).unwrap();
            let _ = tx.send(request);
        });
        let base = format!("http://127.0.0.1:{}", addr.port());
        let (status, _, _) = send_api_once_with_headers(
            &base,
            "device-1",
            Method::GET,
            "/api/v1/studio-sync/revision/",
            &[],
            None,
            true,
            "test-token",
            &[("If-None-Match", "\"3-2\"")],
        )
        .await
        .unwrap();
        assert_eq!(status, StatusCode::NOT_MODIFIED);
        let request = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        handle.join().unwrap();
        assert!(request.to_lowercase().contains("if-none-match: \"3-2\""));
    }
}
