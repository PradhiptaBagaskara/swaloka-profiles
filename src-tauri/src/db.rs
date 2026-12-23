use crate::models::{
    ChannelCell, ChannelRow, FilterFacet, FilterFacetValue, KvField, KvFieldOption,
    ProfileCardField, ProfileDetail, ProfileFieldValue, ProfileFilter, ProfileSummary,
};
use rusqlite::types::Value as SqlValue;
use rusqlite::{params, params_from_iter, Connection, OptionalExtension};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const BUILTIN_FIELDS: [(&str, &str, &str, &str); 2] = [
    ("pengelola", "Pengelola", "multioption", "profile"),
    ("channel_name", "Nama Channel", "str", "channel"),
];

const KV_FIELD_TYPES: [&str; 9] = [
    "str",
    "password",
    "angka",
    "date",
    "datetime",
    "option",
    "multioption",
    "tags",
    "label",
];

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

#[cfg(test)]
fn unique_err<E: std::fmt::Display>(e: E, friendly: &str) -> String {
    let text = e.to_string();
    if text.contains("UNIQUE constraint failed") {
        friendly.to_string()
    } else {
        text
    }
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn table_exists(conn: &Connection, name: &str) -> Result<bool, String> {
    let found: Option<i64> = conn
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1",
            params![name],
            |row| row.get(0),
        )
        .optional()
        .map_err(err)?;
    Ok(found.is_some())
}

fn column_exists(conn: &Connection, table: &str, column: &str) -> Result<bool, String> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info({})", table))
        .map_err(err)?;
    let names = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(err)?;
    for name in names {
        if name.map_err(err)? == column {
            return Ok(true);
        }
    }
    Ok(false)
}

const SCHEMA_SQL: &str = "
    CREATE TABLE IF NOT EXISTS profiles (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        email TEXT,
        source_dir TEXT,
        data_dir TEXT NOT NULL,
        created_at INTEGER NOT NULL,
        last_launched_at INTEGER
    );

    CREATE TABLE IF NOT EXISTS kv_fields (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        name TEXT NOT NULL COLLATE NOCASE UNIQUE,
        field_type TEXT NOT NULL,
        position INTEGER NOT NULL DEFAULT 0,
        builtin_key TEXT,
        show_in_filter INTEGER NOT NULL DEFAULT 0,
        show_in_card INTEGER NOT NULL DEFAULT 0,
        scope TEXT NOT NULL DEFAULT 'profile'
    );

    CREATE TABLE IF NOT EXISTS kv_field_options (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        field_id INTEGER NOT NULL REFERENCES kv_fields(id) ON DELETE CASCADE,
        name TEXT NOT NULL COLLATE NOCASE,
        position INTEGER NOT NULL DEFAULT 0,
        UNIQUE (field_id, name)
    );

    CREATE TABLE IF NOT EXISTS profile_field_values (
        profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
        field_id INTEGER NOT NULL REFERENCES kv_fields(id) ON DELETE CASCADE,
        value TEXT NOT NULL DEFAULT '',
        PRIMARY KEY (profile_id, field_id)
    );

    CREATE TABLE IF NOT EXISTS channel_rows (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
        position INTEGER NOT NULL DEFAULT 0
    );

    CREATE TABLE IF NOT EXISTS channel_row_values (
        row_id INTEGER NOT NULL REFERENCES channel_rows(id) ON DELETE CASCADE,
        field_id INTEGER NOT NULL REFERENCES kv_fields(id) ON DELETE CASCADE,
        value TEXT NOT NULL DEFAULT '',
        PRIMARY KEY (row_id, field_id)
    );
";

pub fn init_schema(conn: &Connection) -> Result<(), String> {
    conn.execute_batch("PRAGMA foreign_keys = ON;").map_err(err)?;
    prepare_legacy_kv(conn)?;
    drop_old_filter_tables(conn)?;
    drop_old_custom_table_tables(conn)?;
    conn.execute_batch(SCHEMA_SQL).map_err(err)?;
    let scope_added = ensure_kv_fields_builtin_column(conn)?;
    migrate_legacy_kv(conn)?;
    seed_builtin_fields(conn)?;
    clear_label_builtin_flag(conn)?;
    migrate_label_field_values(conn)?;
    if scope_added {
        migrate_channel_scope_from_table_columns(conn)?;
    }
    migrate_legacy_master_channel(conn)?;
    migrate_cloud_sync(conn)?;
    Ok(())
}

fn ensure_column(conn: &Connection, table: &str, column: &str, definition: &str) -> Result<(), String> {
    if !column_exists(conn, table, column)? {
        conn.execute(&format!("ALTER TABLE {} ADD COLUMN {}", table, definition), [])
            .map_err(err)?;
    }
    Ok(())
}

fn migrate_cloud_sync(conn: &Connection) -> Result<(), String> {
    ensure_column(conn, "profiles", "cloud_profile_id", "cloud_profile_id TEXT")?;
    ensure_column(conn, "profiles", "account_key", "account_key TEXT")?;
    ensure_column(conn, "profiles", "device_id", "device_id TEXT")?;
    ensure_column(
        conn,
        "profiles",
        "cloud_revision",
        "cloud_revision INTEGER NOT NULL DEFAULT 0",
    )?;
    ensure_column(
        conn,
        "profiles",
        "sync_state",
        "sync_state TEXT NOT NULL DEFAULT 'synced'",
    )?;
    ensure_column(
        conn,
        "kv_fields",
        "sync_state",
        "sync_state TEXT NOT NULL DEFAULT 'synced'",
    )?;
    ensure_column(
        conn,
        "channel_rows",
        "sync_state",
        "sync_state TEXT NOT NULL DEFAULT 'synced'",
    )?;
    ensure_column(
        conn,
        "profiles",
        "pengelola",
        "pengelola TEXT NOT NULL DEFAULT '[]'",
    )?;
    ensure_column(conn, "channel_rows", "name", "name TEXT NOT NULL DEFAULT ''")?;
    ensure_column(conn, "channel_rows", "url", "url TEXT NOT NULL DEFAULT ''")?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS sync_meta (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            server_url TEXT NOT NULL DEFAULT '',
            studio_email TEXT,
            operator_label TEXT NOT NULL DEFAULT '',
            last_revision INTEGER NOT NULL DEFAULT 0,
            write_revision INTEGER NOT NULL DEFAULT 0,
            last_sync_at INTEGER,
            device_id TEXT NOT NULL DEFAULT '',
            definitions_revision INTEGER NOT NULL DEFAULT 0
        );
        INSERT OR IGNORE INTO sync_meta (id) VALUES (1);
        CREATE TABLE IF NOT EXISTS sync_field_map (
            field_id INTEGER PRIMARY KEY REFERENCES kv_fields(id) ON DELETE CASCADE,
            cloud_id TEXT NOT NULL UNIQUE,
            synced_revision INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS sync_channel_row_map (
            row_id INTEGER PRIMARY KEY REFERENCES channel_rows(id) ON DELETE CASCADE,
            cloud_row_id TEXT NOT NULL UNIQUE,
            cloud_profile_id TEXT,
            synced_revision INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS cloud_employees (
        name TEXT PRIMARY KEY COLLATE NOCASE,
        active INTEGER NOT NULL DEFAULT 1,
        synced_at INTEGER NOT NULL DEFAULT 0
    );

    CREATE TABLE IF NOT EXISTS pending_profile_metadata (
            profile_id TEXT PRIMARY KEY REFERENCES profiles(id) ON DELETE CASCADE,
            name TEXT,
            email TEXT,
            updated_at INTEGER NOT NULL DEFAULT 0
        );
        CREATE INDEX IF NOT EXISTS idx_profiles_cloud_profile ON profiles(cloud_profile_id);
        CREATE INDEX IF NOT EXISTS idx_profiles_account_key ON profiles(account_key);",
    )
    .map_err(err)?;
    ensure_column(conn, "sync_meta", "device_id", "device_id TEXT NOT NULL DEFAULT ''")?;
    ensure_column(
        conn,
        "sync_meta",
        "definitions_revision",
        "definitions_revision INTEGER NOT NULL DEFAULT 0",
    )?;
    ensure_column(
        conn,
        "sync_meta",
        "write_revision",
        "write_revision INTEGER NOT NULL DEFAULT 0",
    )?;
    conn.execute_batch(
        "DROP INDEX IF EXISTS idx_profiles_gaia_id;
         DROP INDEX IF EXISTS idx_sync_conflicts_entity;
         DROP TABLE IF EXISTS sync_tombstones;
         DROP TABLE IF EXISTS sync_conflicts;",
    )
    .map_err(err)?;
    if column_exists(conn, "sync_meta", "bootstrap_status")? {
        let _ = conn.execute("ALTER TABLE sync_meta DROP COLUMN bootstrap_status", []);
    }
    if column_exists(conn, "profiles", "gaia_id")? {
        let _ = conn.execute("ALTER TABLE profiles DROP COLUMN gaia_id", []);
    }
    migrate_fixed_fields(conn)?;
    Ok(())
}

fn migrate_fixed_fields(conn: &Connection) -> Result<(), String> {
    // Legacy builtin Pengelola values -> profiles.pengelola JSON names.
    let pengelola_field: Option<i64> = conn
        .query_row(
            "SELECT id FROM kv_fields WHERE builtin_key = 'pengelola' LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(err)?;
    if let Some(field_id) = pengelola_field {
        let rows: Vec<(String, String)> = {
            let mut stmt = conn
                .prepare(
                    "SELECT p.id, v.value FROM profiles p
                     JOIN profile_field_values v ON v.profile_id = p.id AND v.field_id = ?1
                     WHERE COALESCE(TRIM(p.pengelola), '') IN ('', '[]')",
                )
                .map_err(err)?;
            let iter = stmt
                .query_map(params![field_id], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })
                .map_err(err)?;
            let mut out = Vec::new();
            for row in iter {
                out.push(row.map_err(err)?);
            }
            out
        };
        for (profile_id, raw) in rows {
            let names: Vec<String> = match serde_json::from_str::<Vec<String>>(&raw) {
                Ok(list) => list
                    .into_iter()
                    .map(|item| item.trim().to_string())
                    .filter(|item| !item.is_empty())
                    .collect(),
                Err(_) => raw
                    .split(',')
                    .map(|item| item.trim().to_string())
                    .filter(|item| !item.is_empty())
                    .collect(),
            };
            let encoded = serde_json::to_string(&names).map_err(err)?;
            conn.execute(
                "UPDATE profiles SET pengelola = ?2 WHERE id = ?1",
                params![profile_id, encoded],
            )
            .map_err(err)?;
        }
    }
    // Legacy builtin Nama Channel cell -> channel_rows.name.
    let channel_name_field: Option<i64> = conn
        .query_row(
            "SELECT id FROM kv_fields WHERE builtin_key = 'channel_name' LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(err)?;
    if let Some(field_id) = channel_name_field {
        conn.execute(
            "UPDATE channel_rows
             SET name = COALESCE(
               (SELECT v.value FROM channel_row_values v
                WHERE v.row_id = channel_rows.id AND v.field_id = ?1),
               ''
             )
             WHERE COALESCE(TRIM(name), '') = ''",
            params![field_id],
        )
        .map_err(err)?;
    }
    Ok(())
}

#[cfg(test)]
fn mark_profile_dirty(conn: &Connection, profile_id: &str) -> Result<(), String> {
    conn.execute(
        "UPDATE profiles SET sync_state = 'cloud_dirty' WHERE id = ?1",
        params![profile_id],
    )
    .map_err(err)?;
    Ok(())
}

#[cfg(test)]
fn mark_field_dirty(conn: &Connection, field_id: i64) -> Result<(), String> {
    conn.execute(
        "UPDATE kv_fields SET sync_state = 'cloud_dirty' WHERE id = ?1",
        params![field_id],
    )
    .map_err(err)?;
    Ok(())
}

#[cfg(test)]
fn mark_row_dirty(conn: &Connection, row_id: i64) -> Result<(), String> {
    conn.execute(
        "UPDATE channel_rows SET sync_state = 'cloud_dirty' WHERE id = ?1",
        params![row_id],
    )
    .map_err(err)?;
    Ok(())
}

fn drop_old_custom_table_tables(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "DROP TABLE IF EXISTS profile_table_cells;
         DROP TABLE IF EXISTS profile_table_rows;
         DROP TABLE IF EXISTS table_columns;
         DROP TABLE IF EXISTS legacy_profile_table_cells;
         DROP TABLE IF EXISTS legacy_profile_table_columns;
         DROP TABLE IF EXISTS profile_table_columns;",
    )
    .map_err(err)
}

fn drop_old_filter_tables(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "DROP TABLE IF EXISTS profile_filter_options;
         DROP TABLE IF EXISTS filter_options;
         DROP TABLE IF EXISTS filters;
         DROP TABLE IF EXISTS profile_group_items;
         DROP TABLE IF EXISTS group_items;
         DROP TABLE IF EXISTS groups;
         DROP TABLE IF EXISTS profile_labels;
         DROP TABLE IF EXISTS labels;
         DROP TABLE IF EXISTS legacy_profile_labels;
         DROP TABLE IF EXISTS legacy_labels;",
    )
    .map_err(err)
}


fn prepare_legacy_kv(conn: &Connection) -> Result<(), String> {
    if table_exists(conn, "profile_kv")? {
        conn.execute("ALTER TABLE profile_kv RENAME TO legacy_profile_kv", [])
            .map_err(err)?;
    }
    Ok(())
}

fn ensure_kv_fields_builtin_column(conn: &Connection) -> Result<bool, String> {
    if !column_exists(conn, "kv_fields", "builtin_key")? {
        conn.execute("ALTER TABLE kv_fields ADD COLUMN builtin_key TEXT", [])
            .map_err(err)?;
    }
    if !column_exists(conn, "kv_fields", "show_in_filter")? {
        conn.execute(
            "ALTER TABLE kv_fields ADD COLUMN show_in_filter INTEGER NOT NULL DEFAULT 0",
            [],
        )
        .map_err(err)?;
        conn.execute(
            "UPDATE kv_fields SET show_in_filter = 1
             WHERE field_type IN ('option', 'multioption', 'tags', 'label')",
            [],
        )
        .map_err(err)?;
    }
    if !column_exists(conn, "kv_fields", "show_in_card")? {
        conn.execute(
            "ALTER TABLE kv_fields ADD COLUMN show_in_card INTEGER NOT NULL DEFAULT 0",
            [],
        )
        .map_err(err)?;
    }
    let scope_added = !column_exists(conn, "kv_fields", "scope")?;
    if scope_added {
        conn.execute(
            "ALTER TABLE kv_fields ADD COLUMN scope TEXT NOT NULL DEFAULT 'profile'",
            [],
        )
        .map_err(err)?;
    }
    conn.execute(
        "CREATE UNIQUE INDEX IF NOT EXISTS idx_kv_fields_builtin_key ON kv_fields(builtin_key)",
        [],
    )
    .map_err(err)?;
    Ok(scope_added)
}

fn migrate_channel_scope_from_table_columns(conn: &Connection) -> Result<(), String> {
    if !table_exists(conn, "custom_table_columns")?
        || !column_exists(conn, "custom_table_columns", "options_source_field_id")?
    {
        return Ok(());
    }
    conn.execute(
        "UPDATE kv_fields
         SET scope = 'channel',
             show_in_card = 0,
             show_in_filter = CASE WHEN field_type IN ('option', 'multioption', 'tags', 'label')
                                   THEN 1 ELSE 0 END
         WHERE builtin_key IS NULL
           AND id IN (SELECT DISTINCT options_source_field_id FROM custom_table_columns
                      WHERE options_source_field_id IS NOT NULL)",
        [],
    )
    .map_err(err)?;
    Ok(())
}

fn copy_kv_field_options(conn: &Connection, from_field_id: i64, to_field_id: i64) -> Result<(), String> {
    let options: Vec<(String, i64)> = {
        let mut stmt = conn
            .prepare(
                "SELECT name, position FROM kv_field_options
                 WHERE field_id = ?1 ORDER BY position, id",
            )
            .map_err(err)?;
        let iter = stmt
            .query_map(params![from_field_id], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })
            .map_err(err)?;
        let mut out = Vec::new();
        for row in iter {
            out.push(row.map_err(err)?);
        }
        out
    };
    for (name, position) in options {
        conn.execute(
            "INSERT OR IGNORE INTO kv_field_options (field_id, name, position) VALUES (?1, ?2, ?3)",
            params![to_field_id, name, position],
        )
        .map_err(err)?;
    }
    Ok(())
}

fn field_name_exists(conn: &Connection, name: &str) -> Result<bool, String> {
    let found: Option<i64> = conn
        .query_row(
            "SELECT id FROM kv_fields WHERE name = ?1",
            params![name],
            |row| row.get(0),
        )
        .optional()
        .map_err(err)?;
    Ok(found.is_some())
}

fn resolve_or_create_migrated_channel_field(
    conn: &Connection,
    name: &str,
    field_type: &str,
    source_field_id: Option<i64>,
) -> Result<i64, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Nama kolom legacy tidak valid".to_string());
    }
    if !KV_FIELD_TYPES.contains(&field_type) {
        return Err(format!("Tipe kolom legacy tidak valid: {}", field_type));
    }
    if let Some(source_id) = source_field_id {
        let info: Option<(String, String, String)> = conn
            .query_row(
                "SELECT field_type, name, scope FROM kv_fields WHERE id = ?1",
                params![source_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(err)?;
        if let Some((source_type, source_name, source_scope)) = info {
            if source_scope == "channel"
                && source_type == field_type
                && source_name.eq_ignore_ascii_case(name)
            {
                return Ok(source_id);
            }
        }
    }
    let existing: Option<(i64, String, String)> = conn
        .query_row(
            "SELECT id, field_type, scope FROM kv_fields WHERE name = ?1",
            params![name],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .map_err(err)?;
    if let Some((id, existing_type, existing_scope)) = existing {
        if existing_scope == "channel" && existing_type == field_type {
            if source_field_id.is_some() && kv_field_options(conn, id)?.is_empty() {
                copy_kv_field_options(conn, source_field_id.unwrap(), id)?;
            }
            return Ok(id);
        }
    }
    let mut candidate = name.to_string();
    let mut counter = 1;
    while field_name_exists(conn, &candidate)? {
        candidate = if counter == 1 {
            format!("{} (Channel)", name)
        } else {
            format!("{} (Channel {})", name, counter)
        };
        counter += 1;
    }
    let position = next_kv_field_position(conn)?;
    let show_in_filter = matches!(field_type, "option" | "multioption" | "tags" | "label");
    conn.execute(
        "INSERT INTO kv_fields
         (name, field_type, position, show_in_filter, show_in_card, scope)
         VALUES (?1, ?2, ?3, ?4, 0, 'channel')",
        params![
            candidate,
            field_type,
            position,
            if show_in_filter { 1 } else { 0 }
        ],
    )
    .map_err(err)?;
    let field_id = conn.last_insert_rowid();
    if let Some(source_id) = source_field_id {
        copy_kv_field_options(conn, source_id, field_id)?;
    }
    Ok(field_id)
}

fn migrate_legacy_master_channel(conn: &Connection) -> Result<(), String> {
    let has_tables = table_exists(conn, "custom_tables")?;
    let has_columns = table_exists(conn, "custom_table_columns")?;
    let has_rows = table_exists(conn, "custom_table_rows")?;
    let has_cells = table_exists(conn, "custom_table_cells")?;
    if !(has_tables || has_columns || has_rows || has_cells) {
        return Ok(());
    }
    let channel_name_id: i64 = conn
        .query_row(
            "SELECT id FROM kv_fields WHERE builtin_key = 'channel_name'",
            [],
            |row| row.get(0),
        )
        .map_err(err)?;

    let keep_table: Option<i64> = if has_tables {
        conn.query_row(
            "SELECT t.id FROM custom_tables t
             ORDER BY (SELECT COUNT(*) FROM custom_table_rows r WHERE r.table_id = t.id) DESC,
                      (SELECT COUNT(*) FROM custom_table_columns c WHERE c.table_id = t.id) DESC,
                      t.id ASC
             LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(err)?
    } else {
        None
    };

    if let Some(table_id) = keep_table {
        let mut column_map: HashMap<i64, i64> = HashMap::new();
        if has_columns {
            let has_source = column_exists(conn, "custom_table_columns", "options_source_field_id")?;
            let sql = if has_source {
                "SELECT id, name, value_type, options_source_field_id, position
                 FROM custom_table_columns WHERE table_id = ?1 ORDER BY position, id"
            } else {
                "SELECT id, name, value_type, NULL, position
                 FROM custom_table_columns WHERE table_id = ?1 ORDER BY position, id"
            };
            let columns: Vec<(i64, String, String, Option<i64>, i64)> = {
                let mut stmt = conn.prepare(sql).map_err(err)?;
                let iter = stmt
                    .query_map(params![table_id], |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, String>(2)?,
                            row.get::<_, Option<i64>>(3)?,
                            row.get::<_, i64>(4)?,
                        ))
                    })
                    .map_err(err)?;
                let mut out = Vec::new();
                for row in iter {
                    out.push(row.map_err(err)?);
                }
                out
            };
            for (col_id, col_name, col_type, source_id, _position) in columns {
                let field_id =
                    resolve_or_create_migrated_channel_field(conn, &col_name, &col_type, source_id)?;
                column_map.insert(col_id, field_id);
            }
        }
        if has_rows {
            let rows: Vec<(i64, String, String, i64)> = {
                let mut stmt = conn
                    .prepare(
                        "SELECT id, profile_id, row_key, position FROM custom_table_rows
                         WHERE table_id = ?1 ORDER BY position, id",
                    )
                    .map_err(err)?;
                let iter = stmt
                    .query_map(params![table_id], |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, String>(2)?,
                            row.get::<_, i64>(3)?,
                        ))
                    })
                    .map_err(err)?;
                let mut out = Vec::new();
                for row in iter {
                    out.push(row.map_err(err)?);
                }
                out
            };
            for (old_row_id, profile_id, row_key, position) in rows {
                let profile_exists: Option<i64> = conn
                    .query_row(
                        "SELECT 1 FROM profiles WHERE id = ?1",
                        params![profile_id],
                        |row| row.get(0),
                    )
                    .optional()
                    .map_err(err)?;
                if profile_exists.is_none() {
                    continue;
                }
                conn.execute(
                    "INSERT INTO channel_rows (profile_id, position) VALUES (?1, ?2)",
                    params![profile_id, position],
                )
                .map_err(err)?;
                let new_row_id = conn.last_insert_rowid();
                let name_value = if row_key.trim().is_empty() {
                    format!("Channel {}", position + 1)
                } else {
                    row_key.trim().to_string()
                };
                conn.execute(
                    "INSERT OR REPLACE INTO channel_row_values (row_id, field_id, value)
                     VALUES (?1, ?2, ?3)",
                    params![new_row_id, channel_name_id, name_value],
                )
                .map_err(err)?;
                if has_cells {
                    let cells: Vec<(i64, String)> = {
                        let mut stmt = conn
                            .prepare(
                                "SELECT column_id, value FROM custom_table_cells
                                 WHERE row_id = ?1 AND value <> ''",
                            )
                            .map_err(err)?;
                        let iter = stmt
                            .query_map(params![old_row_id], |row| {
                                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
                            })
                            .map_err(err)?;
                        let mut out = Vec::new();
                        for row in iter {
                            out.push(row.map_err(err)?);
                        }
                        out
                    };
                    for (old_col_id, value) in cells {
                        if let Some(field_id) = column_map.get(&old_col_id) {
                            conn.execute(
                                "INSERT OR REPLACE INTO channel_row_values (row_id, field_id, value)
                                 VALUES (?1, ?2, ?3)",
                                params![new_row_id, field_id, value],
                            )
                            .map_err(err)?;
                        }
                    }
                }
            }
        }
    }

    conn.execute(
        "UPDATE kv_fields
         SET show_in_filter = CASE WHEN field_type IN ('option', 'multioption', 'tags', 'label')
                                   THEN 1 ELSE 0 END
         WHERE scope = 'channel' AND builtin_key IS NULL",
        [],
    )
    .map_err(err)?;

    conn.execute_batch(
        "DROP TABLE IF EXISTS custom_table_cells;
         DROP TABLE IF EXISTS custom_table_rows;
         DROP TABLE IF EXISTS custom_table_columns;
         DROP TABLE IF EXISTS custom_tables;",
    )
    .map_err(err)?;
    Ok(())
}

fn clear_label_builtin_flag(conn: &Connection) -> Result<(), String> {
    conn.execute(
        "UPDATE kv_fields SET builtin_key = NULL WHERE builtin_key = 'label'",
        [],
    )
    .map_err(err)?;
    Ok(())
}

fn seed_builtin_fields(conn: &Connection) -> Result<(), String> {
    conn.execute(
        "UPDATE kv_fields
         SET scope = CASE WHEN builtin_key = 'channel_name' THEN 'channel' ELSE 'profile' END
         WHERE builtin_key IS NOT NULL",
        [],
    )
    .map_err(err)?;
    for (key, name, field_type, scope) in BUILTIN_FIELDS {
        let by_key: Option<i64> = conn
            .query_row(
                "SELECT id FROM kv_fields WHERE builtin_key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
            .map_err(err)?;
        if by_key.is_some() {
            continue;
        }
        let show_in_filter = matches!(field_type, "option" | "multioption" | "tags" | "label");
        let by_name: Option<i64> = conn
            .query_row(
                "SELECT id FROM kv_fields WHERE name = ?1",
                params![name],
                |row| row.get(0),
            )
            .optional()
            .map_err(err)?;
        match by_name {
            Some(id) => {
                conn.execute(
                    "UPDATE kv_fields
                     SET builtin_key = ?2, field_type = ?3, scope = ?4, show_in_filter = ?5
                     WHERE id = ?1",
                    params![
                        id,
                        key,
                        field_type,
                        scope,
                        if show_in_filter { 1 } else { 0 }
                    ],
                )
                .map_err(err)?;
            }
            None => {
                let position: i64 = conn
                    .query_row(
                        "SELECT COALESCE(MAX(position), -1) + 1 FROM kv_fields",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(err)?;
                conn.execute(
                    "INSERT INTO kv_fields
                     (name, field_type, position, builtin_key, show_in_filter, show_in_card, scope)
                     VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6)",
                    params![
                        name,
                        field_type,
                        position,
                        key,
                        if show_in_filter { 1 } else { 0 },
                        scope
                    ],
                )
                .map_err(err)?;
            }
        }
    }
    Ok(())
}

fn migrate_label_field_values(conn: &Connection) -> Result<(), String> {
    let label_fields: Vec<i64> = {
        let mut stmt = conn
            .prepare("SELECT id FROM kv_fields WHERE field_type = 'label'")
            .map_err(err)?;
        let rows = stmt
            .query_map([], |row| row.get::<_, i64>(0))
            .map_err(err)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(err)?);
        }
        out
    };

    for field_id in label_fields {
        let values: Vec<(String, String)> = {
            let mut stmt = conn
                .prepare(
                    "SELECT profile_id, value FROM profile_field_values
                     WHERE field_id = ?1 AND value <> ''",
                )
                .map_err(err)?;
            let rows = stmt
                .query_map(params![field_id], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })
                .map_err(err)?;
            let mut out = Vec::new();
            for row in rows {
                out.push(row.map_err(err)?);
            }
            out
        };

        let mut updates: Vec<(String, Option<String>)> = Vec::new();
        for (profile_id, value) in values {
            let names: Vec<String> = match serde_json::from_str::<Vec<String>>(&value) {
                Ok(parsed) => parsed,
                Err(_) => value
                    .split(',')
                    .map(|part| part.trim().to_string())
                    .filter(|part| !part.is_empty())
                    .collect(),
            };
            let mut canonical: Vec<String> = Vec::new();
            let mut seen: Vec<String> = Vec::new();
            for name in names {
                let name = name.trim();
                if name.is_empty() {
                    continue;
                }
                let existing: Option<String> = conn
                    .query_row(
                        "SELECT name FROM kv_field_options WHERE field_id = ?1 AND name = ?2",
                        params![field_id, name],
                        |row| row.get(0),
                    )
                    .optional()
                    .map_err(err)?;
                let canonical_name = match existing {
                    Some(name) => name,
                    None => {
                        let position: i64 = conn
                            .query_row(
                                "SELECT COALESCE(MAX(position), -1) + 1 FROM kv_field_options WHERE field_id = ?1",
                                params![field_id],
                                |row| row.get(0),
                            )
                            .map_err(err)?;
                        conn.execute(
                            "INSERT INTO kv_field_options (field_id, name, position) VALUES (?1, ?2, ?3)",
                            params![field_id, name, position],
                        )
                        .map_err(err)?;
                        name.to_string()
                    }
                };
                let lower = canonical_name.to_lowercase();
                if !seen.contains(&lower) {
                    seen.push(lower);
                    canonical.push(canonical_name);
                }
            }
            let new_value = if canonical.is_empty() {
                None
            } else {
                Some(serde_json::to_string(&canonical).map_err(err)?)
            };
            updates.push((profile_id, new_value));
        }

        for (profile_id, new_value) in updates {
            match new_value {
                Some(value) => {
                    conn.execute(
                        "UPDATE profile_field_values SET value = ?3 WHERE profile_id = ?1 AND field_id = ?2",
                        params![profile_id, field_id, value],
                    )
                    .map_err(err)?;
                }
                None => {
                    conn.execute(
                        "DELETE FROM profile_field_values WHERE profile_id = ?1 AND field_id = ?2",
                        params![profile_id, field_id],
                    )
                    .map_err(err)?;
                }
            }
        }
    }
    Ok(())
}


fn migrate_legacy_kv(conn: &Connection) -> Result<(), String> {
    if !table_exists(conn, "legacy_profile_kv")? {
        return Ok(());
    }
    let mut rows: Vec<(String, String, String)> = Vec::new();
    {
        let mut stmt = conn
            .prepare("SELECT profile_id, key, value FROM legacy_profile_kv ORDER BY id")
            .map_err(err)?;
        let iter = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })
            .map_err(err)?;
        for row in iter {
            rows.push(row.map_err(err)?);
        }
    }
    let mut field_map: HashMap<String, i64> = HashMap::new();
    for (profile_id, key, value) in rows {
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        let lookup = key.to_lowercase();
        let field_id = match field_map.get(&lookup) {
            Some(id) => *id,
            None => {
                let existing: Option<i64> = conn
                    .query_row(
                        "SELECT id FROM kv_fields WHERE name = ?1",
                        params![key],
                        |row| row.get(0),
                    )
                    .optional()
                    .map_err(err)?;
                let id = match existing {
                    Some(id) => id,
                    None => {
                        let position: i64 = conn
                            .query_row(
                                "SELECT COALESCE(MAX(position), -1) + 1 FROM kv_fields",
                                [],
                                |row| row.get(0),
                            )
                            .map_err(err)?;
                        conn.execute(
                            "INSERT INTO kv_fields (name, field_type, position) VALUES (?1, 'str', ?2)",
                            params![key, position],
                        )
                        .map_err(err)?;
                        conn.last_insert_rowid()
                    }
                };
                field_map.insert(lookup, id);
                id
            }
        };
        if value.is_empty() {
            conn.execute(
                "DELETE FROM profile_field_values WHERE profile_id = ?1 AND field_id = ?2",
                params![profile_id, field_id],
            )
            .map_err(err)?;
        } else {
            conn.execute(
                "INSERT INTO profile_field_values (profile_id, field_id, value)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(profile_id, field_id) DO UPDATE SET value = excluded.value",
                params![profile_id, field_id, value],
            )
            .map_err(err)?;
        }
    }
    conn.execute("DROP TABLE IF EXISTS legacy_profile_kv", [])
        .map_err(err)?;
    Ok(())
}

fn profile_exists(conn: &Connection, profile_id: &str) -> Result<bool, String> {
    let found: Option<i64> = conn
        .query_row(
            "SELECT 1 FROM profiles WHERE id = ?1",
            params![profile_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(err)?;
    Ok(found.is_some())
}

fn ensure_profile_exists(conn: &Connection, profile_id: &str) -> Result<(), String> {
    if profile_exists(conn, profile_id)? {
        Ok(())
    } else {
        Err("Profil tidak ditemukan".to_string())
    }
}

pub fn insert_profile(
    conn: &Connection,
    id: &str,
    name: &str,
    email: Option<&str>,
    source_dir: Option<&str>,
    data_dir: &str,
) -> Result<(), String> {
    conn.execute(
        "INSERT INTO profiles (id, name, email, source_dir, data_dir, created_at, sync_state)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'cloud_dirty')",
        params![id, name, email, source_dir, data_dir, now_unix()],
    )
    .map_err(err)?;
    Ok(())
}

struct ProfileRow {
    id: String,
    name: String,
    email: Option<String>,
    source_dir: Option<String>,
    data_dir: String,
    created_at: i64,
    last_launched_at: Option<i64>,
}

fn summary_from_row(conn: &Connection, row: ProfileRow) -> Result<ProfileSummary, String> {
    let card_fields = card_fields_for_profile(conn, &row.id)?;
    Ok(ProfileSummary {
        id: row.id,
        name: row.name,
        email: row.email,
        source_dir: row.source_dir,
        data_dir: row.data_dir,
        created_at: row.created_at,
        last_launched_at: row.last_launched_at,
        card_fields,
    })
}

pub fn get_profile_summary(
    conn: &Connection,
    id: &str,
) -> Result<Option<ProfileSummary>, String> {
    let row = conn
        .query_row(
            "SELECT id, name, email, source_dir, data_dir, created_at, last_launched_at
             FROM profiles WHERE id = ?1",
            params![id],
            |row| {
                Ok(ProfileRow {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    email: row.get(2)?,
                    source_dir: row.get(3)?,
                    data_dir: row.get(4)?,
                    created_at: row.get(5)?,
                    last_launched_at: row.get(6)?,
                })
            },
        )
        .optional()
        .map_err(err)?;
    match row {
        Some(row) => Ok(Some(summary_from_row(conn, row)?)),
        None => Ok(None),
    }
}

fn kv_field_options(conn: &Connection, field_id: i64) -> Result<Vec<KvFieldOption>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, field_id, name, position FROM kv_field_options
             WHERE field_id = ?1 ORDER BY position, id",
        )
        .map_err(err)?;
    let iter = stmt
        .query_map(params![field_id], |row| {
            Ok(KvFieldOption {
                id: row.get(0)?,
                field_id: row.get(1)?,
                name: row.get(2)?,
                position: row.get(3)?,
            })
        })
        .map_err(err)?;
    let mut out = Vec::new();
    for option in iter {
        out.push(option.map_err(err)?);
    }
    Ok(out)
}

pub fn list_kv_fields_for_scope(
    conn: &Connection,
    scope: Option<&str>,
) -> Result<Vec<KvField>, String> {
    let base_sql = "SELECT id, name, field_type, position, builtin_key, show_in_filter, show_in_card, scope FROM kv_fields";
    let sql = if scope.is_some() {
        format!(
            "{} WHERE scope = ?1 ORDER BY (builtin_key IS NULL), position, id",
            base_sql
        )
    } else {
        format!("{} ORDER BY (builtin_key IS NULL), position, id", base_sql)
    };
    let params_vec: Vec<SqlValue> = scope
        .map(|value| vec![SqlValue::Text(value.to_string())])
        .unwrap_or_default();
    let mut stmt = conn.prepare(&sql).map_err(err)?;
    let iter = stmt
        .query_map(params_from_iter(params_vec.iter()), |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, i64>(6)?,
                row.get::<_, String>(7)?,
            ))
        })
        .map_err(err)?;
    let mut fields = Vec::new();
    for row in iter {
        let (
            id,
            name,
            field_type,
            position,
            builtin_key,
            show_in_filter,
            show_in_card,
            field_scope,
        ) = row.map_err(err)?;
        let options = kv_field_options(conn, id)?;
        fields.push(KvField {
            id,
            name,
            field_type,
            position,
            is_builtin: builtin_key.is_some(),
            builtin_key,
            show_in_filter: show_in_filter != 0,
            show_in_card: show_in_card != 0,
            scope: field_scope,
            options,
            cloud_id: None,
        });
    }
    Ok(fields)
}

#[cfg(test)]
pub fn list_kv_fields(conn: &Connection) -> Result<Vec<KvField>, String> {
    list_kv_fields_for_scope(conn, None)
}

fn card_fields_for_profile(
    conn: &Connection,
    profile_id: &str,
) -> Result<Vec<ProfileCardField>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT kf.id, kf.name, kf.field_type, fv.value
             FROM kv_fields kf
             JOIN profile_field_values fv ON fv.field_id = kf.id
             WHERE fv.profile_id = ?1 AND kf.show_in_card = 1 AND kf.scope = 'profile'
               AND fv.value <> ''
             ORDER BY (kf.builtin_key IS NULL), kf.position, kf.id",
        )
        .map_err(err)?;
    let iter = stmt
        .query_map(params![profile_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })
        .map_err(err)?;
    let mut out = Vec::new();
    for row in iter {
        let (field_id, name, field_type, raw_value) = row.map_err(err)?;
        let value = if field_type == "multioption" || field_type == "label" {
            let names: Vec<String> = serde_json::from_str(&raw_value).unwrap_or_default();
            names.join(", ")
        } else {
            raw_value
        };
        if value.trim().is_empty() {
            continue;
        }
        out.push(ProfileCardField {
            field_id,
            name,
            field_type,
            value,
        });
    }
    Ok(out)
}

fn fields_for_profile(
    conn: &Connection,
    profile_id: &str,
) -> Result<Vec<ProfileFieldValue>, String> {
    let fields = list_kv_fields_for_scope(conn, Some("profile"))?;
    let mut values: HashMap<i64, String> = HashMap::new();
    {
        let mut stmt = conn
            .prepare("SELECT field_id, value FROM profile_field_values WHERE profile_id = ?1")
            .map_err(err)?;
        let iter = stmt
            .query_map(params![profile_id], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(err)?;
        for row in iter {
            let (field_id, value) = row.map_err(err)?;
            values.insert(field_id, value);
        }
    }
    Ok(fields
        .into_iter()
        .map(|field| ProfileFieldValue {
            id: field.id,
            name: field.name,
            field_type: field.field_type,
            position: field.position,
            is_builtin: field.is_builtin,
            builtin_key: field.builtin_key,
            show_in_filter: field.show_in_filter,
            options: field.options,
            value: values.remove(&field.id).unwrap_or_default(),
            cloud_id: None,
        })
        .collect())
}

pub fn get_profile(conn: &Connection, id: &str) -> Result<ProfileDetail, String> {
    let summary = get_profile_summary(conn, id)?
        .ok_or_else(|| "Profil tidak ditemukan".to_string())?;
    let pengelola_raw: Option<String> = conn
        .query_row(
            "SELECT pengelola FROM profiles WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()
        .map_err(err)?;
    let pengelola: Vec<String> = pengelola_raw
        .as_deref()
        .and_then(|value| serde_json::from_str::<Vec<String>>(value).ok())
        .unwrap_or_default();
    let fields = fields_for_profile(conn, id)?;
    let channel_fields = list_kv_fields_for_scope(conn, Some("channel"))?;
    let channel_rows = channel_rows_for_profile(conn, id, &channel_fields)?;
    Ok(ProfileDetail {
        profile: summary,
        pengelola,
        fields,
        channel_fields,
        channel_rows,
    })
}

fn escape_like(token: &str) -> String {
    token
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

pub fn update_profile_metadata(
    conn: &Connection,
    id: &str,
    name: Option<&str>,
    email: Option<&str>,
) -> Result<bool, String> {
    let current: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT name, email FROM profiles WHERE id = ?1",
            params![id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(err)?;
    let Some((current_name, current_email)) = current else {
        return Ok(false);
    };
    let next_name = name.map(str::trim).filter(|value| !value.is_empty());
    let next_email = email.map(str::trim).filter(|value| !value.is_empty());
    let mut changed = false;
    let mut pending_name: Option<&str> = None;
    let mut pending_email: Option<&str> = None;
    if let Some(next_name) = next_name {
        if next_name != current_name {
            conn.execute(
                "UPDATE profiles SET name = ?2 WHERE id = ?1",
                params![id, next_name],
            )
            .map_err(err)?;
            changed = true;
            pending_name = Some(next_name);
        }
    }
    if let Some(next_email) = next_email {
        if current_email.as_deref() != Some(next_email) {
            conn.execute(
                "UPDATE profiles SET email = ?2 WHERE id = ?1",
                params![id, next_email],
            )
            .map_err(err)?;
            changed = true;
            pending_email = Some(next_email);
        }
    }
    if changed {
        let cloud_profile_id: Option<String> = conn
            .query_row(
                "SELECT cloud_profile_id FROM profiles WHERE id = ?1",
                params![id],
                |row| row.get::<_, Option<String>>(0),
            )
            .optional()
            .map_err(err)?
            .flatten()
            .filter(|value| !value.trim().is_empty());
        if cloud_profile_id.is_some() {
            conn.execute(
                "INSERT INTO pending_profile_metadata (profile_id, name, email, updated_at)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(profile_id) DO UPDATE SET
                     name = COALESCE(excluded.name, pending_profile_metadata.name),
                     email = COALESCE(excluded.email, pending_profile_metadata.email),
                     updated_at = excluded.updated_at",
                params![id, pending_name, pending_email, now_unix()],
            )
            .map_err(err)?;
        }
    }
    Ok(changed)
}

pub fn list_profiles(
    conn: &Connection,
    filter: &ProfileFilter,
) -> Result<Vec<ProfileSummary>, String> {
    let mut sql = String::from(
        "SELECT p.id, p.name, p.email, p.source_dir, p.data_dir, p.created_at, p.last_launched_at
         FROM profiles p",
    );
    let mut clauses: Vec<String> = Vec::new();
    let mut params: Vec<SqlValue> = Vec::new();
    let mut channel_conditions: Vec<(i64, String, Vec<String>)> = Vec::new();

    for selection in &filter.filters {
        if selection.values.is_empty() {
            continue;
        }
        let field_info: Option<(String, i64, String, String)> = conn
            .query_row(
                "SELECT field_type, show_in_filter, scope, COALESCE(builtin_key, '')
                 FROM kv_fields WHERE id = ?1",
                params![selection.field_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()
            .map_err(err)?;
        let Some((field_type, show_in_filter, scope, builtin_key)) = field_info else {
            clauses.push("0".to_string());
            continue;
        };
        if show_in_filter == 0 {
            clauses.push("0".to_string());
            continue;
        }
        if builtin_key == "pengelola" {
            let ors = vec!["COALESCE(p.pengelola, '[]') LIKE ? ESCAPE '\\'"; selection.values.len()]
                .join(" OR ");
            clauses.push(format!("({ors})"));
            for value in &selection.values {
                params.push(SqlValue::Text(format!("%\"{}\"%", escape_like(value))));
            }
            continue;
        }
        if scope == "channel" {
            channel_conditions.push((
                selection.field_id,
                field_type,
                selection.values.clone(),
            ));
            continue;
        }
        match field_type.as_str() {
            "option" | "str" | "password" | "angka" | "date" | "datetime" => {
                let placeholders = vec!["?"; selection.values.len()].join(", ");
                clauses.push(format!(
                    "EXISTS (SELECT 1 FROM profile_field_values fv
                             WHERE fv.profile_id = p.id AND fv.field_id = ?
                               AND fv.value COLLATE NOCASE IN ({}))",
                    placeholders
                ));
                params.push(SqlValue::Integer(selection.field_id));
                for value in &selection.values {
                    params.push(SqlValue::Text(value.clone()));
                }
            }
            "multioption" | "label" => {
                let ors = vec!["fv.value LIKE ? ESCAPE '\\'"; selection.values.len()].join(" OR ");
                clauses.push(format!(
                    "EXISTS (SELECT 1 FROM profile_field_values fv
                             WHERE fv.profile_id = p.id AND fv.field_id = ? AND ({}))",
                    ors
                ));
                params.push(SqlValue::Integer(selection.field_id));
                for value in &selection.values {
                    params.push(SqlValue::Text(format!("%\"{}\"%", escape_like(value))));
                }
            }
            "tags" => {
                let ors = vec![
                    "(fv.value = ? COLLATE NOCASE OR fv.value LIKE ? ESCAPE '\\' OR fv.value LIKE ? ESCAPE '\\' OR fv.value LIKE ? ESCAPE '\\')";
                    selection.values.len()
                ]
                .join(" OR ");
                clauses.push(format!(
                    "EXISTS (SELECT 1 FROM profile_field_values fv
                             WHERE fv.profile_id = p.id AND fv.field_id = ? AND ({}))",
                    ors
                ));
                params.push(SqlValue::Integer(selection.field_id));
                for value in &selection.values {
                    let escaped = escape_like(value);
                    params.push(SqlValue::Text(value.clone()));
                    params.push(SqlValue::Text(format!("{}, %", escaped)));
                    params.push(SqlValue::Text(format!("%, {}, %", escaped)));
                    params.push(SqlValue::Text(format!("%, {}", escaped)));
                }
            }
            _ => clauses.push("0".to_string()),
        }
    }

    if !channel_conditions.is_empty() {
        let mut clause = String::from(
            "EXISTS (SELECT 1 FROM channel_rows cr WHERE cr.profile_id = p.id",
        );
        for (field_id, field_type, values) in &channel_conditions {
            match field_type.as_str() {
                "option" | "str" | "password" | "angka" | "date" | "datetime" => {
                    let placeholders = vec!["?"; values.len()].join(", ");
                    clause.push_str(&format!(
                        " AND EXISTS (SELECT 1 FROM channel_row_values cv
                                      WHERE cv.row_id = cr.id AND cv.field_id = ?
                                        AND cv.value COLLATE NOCASE IN ({}))",
                        placeholders
                    ));
                    params.push(SqlValue::Integer(*field_id));
                    for value in values {
                        params.push(SqlValue::Text(value.clone()));
                    }
                }
                "multioption" | "label" => {
                    let ors = vec!["cv.value LIKE ? ESCAPE '\\'"; values.len()].join(" OR ");
                    clause.push_str(&format!(
                        " AND EXISTS (SELECT 1 FROM channel_row_values cv
                                      WHERE cv.row_id = cr.id AND cv.field_id = ? AND ({}))",
                        ors
                    ));
                    params.push(SqlValue::Integer(*field_id));
                    for value in values {
                        params.push(SqlValue::Text(format!("%\"{}\"%", escape_like(value))));
                    }
                }
                "tags" => {
                    let ors = vec![
                        "(cv.value = ? COLLATE NOCASE OR cv.value LIKE ? ESCAPE '\\' OR cv.value LIKE ? ESCAPE '\\' OR cv.value LIKE ? ESCAPE '\\')";
                        values.len()
                    ]
                    .join(" OR ");
                    clause.push_str(&format!(
                        " AND EXISTS (SELECT 1 FROM channel_row_values cv
                                      WHERE cv.row_id = cr.id AND cv.field_id = ? AND ({}))",
                        ors
                    ));
                    params.push(SqlValue::Integer(*field_id));
                    for value in values {
                        let escaped = escape_like(value);
                        params.push(SqlValue::Text(value.clone()));
                        params.push(SqlValue::Text(format!("{}, %", escaped)));
                        params.push(SqlValue::Text(format!("%, {}, %", escaped)));
                        params.push(SqlValue::Text(format!("%, {}", escaped)));
                    }
                }
                _ => clause.push_str(" AND 0"),
            }
        }
        clause.push(')');
        clauses.push(clause);
    }

    if let Some(query) = filter
        .query
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
    {
        for token in query.split_whitespace() {
            let pattern = format!("%{}%", escape_like(token));
            clauses.push(
                "(p.name LIKE ? ESCAPE '\\'
                  OR COALESCE(p.email, '') LIKE ? ESCAPE '\\'
                  OR COALESCE(p.pengelola, '[]') LIKE ? ESCAPE '\\'
                  OR EXISTS (SELECT 1 FROM profile_field_values fv
                             JOIN kv_fields kf ON kf.id = fv.field_id
                             WHERE fv.profile_id = p.id AND kf.scope = 'profile'
                               AND (kf.name LIKE ? ESCAPE '\\' OR fv.value LIKE ? ESCAPE '\\'))
                  OR EXISTS (SELECT 1 FROM channel_rows cr
                             WHERE cr.profile_id = p.id
                               AND (COALESCE(cr.name, '') LIKE ? ESCAPE '\\'
                                 OR COALESCE(cr.url, '') LIKE ? ESCAPE '\\'
                                 OR EXISTS (SELECT 1 FROM channel_row_values cv
                                            JOIN kv_fields ckf ON ckf.id = cv.field_id
                                            WHERE cv.row_id = cr.id AND ckf.scope = 'channel'
                                              AND (ckf.name LIKE ? ESCAPE '\\' OR cv.value LIKE ? ESCAPE '\\')))))"
                    .to_string(),
            );
            for _ in 0..9 {
                params.push(SqlValue::Text(pattern.clone()));
            }
        }
    }

    if !clauses.is_empty() {
        sql.push_str(" WHERE ");
        sql.push_str(&clauses.join(" AND "));
    }
    sql.push_str(" ORDER BY p.name COLLATE NOCASE, p.created_at");

    let mut stmt = conn.prepare(&sql).map_err(err)?;
    let rows = stmt
        .query_map(params_from_iter(params.iter()), |row| {
            Ok(ProfileRow {
                id: row.get(0)?,
                name: row.get(1)?,
                email: row.get(2)?,
                source_dir: row.get(3)?,
                data_dir: row.get(4)?,
                created_at: row.get(5)?,
                last_launched_at: row.get(6)?,
            })
        })
        .map_err(err)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(summary_from_row(conn, row.map_err(err)?)?);
    }
    Ok(out)
}

pub fn mark_launched(conn: &Connection, id: &str) -> Result<(), String> {
    let changed = conn
        .execute(
            "UPDATE profiles SET last_launched_at = ?2 WHERE id = ?1",
            params![id, now_unix()],
        )
        .map_err(err)?;
    if changed == 0 {
        return Err("Profil tidak ditemukan".to_string());
    }
    Ok(())
}

pub fn delete_profile(conn: &Connection, id: &str) -> Result<(), String> {
    let changed = conn
        .execute("DELETE FROM profiles WHERE id = ?1", params![id])
        .map_err(err)?;
    if changed == 0 {
        return Err("Profil tidak ditemukan".to_string());
    }
    Ok(())
}

pub fn purge_cloud_profiles_without_folder_once(
    conn: &Connection,
    data_root: &Path,
) -> Result<usize, String> {
    ensure_column(
        conn,
        "sync_meta",
        "folder_cleanup_done",
        "folder_cleanup_done INTEGER NOT NULL DEFAULT 0",
    )?;
    let done: i64 = conn
        .query_row(
            "SELECT COALESCE(folder_cleanup_done, 0) FROM sync_meta WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(err)?
        .unwrap_or(0);
    if done != 0 {
        return Ok(0);
    }
    let removed = purge_cloud_profiles_without_folder(conn, data_root)?;
    conn.execute(
        "UPDATE sync_meta SET folder_cleanup_done = 1 WHERE id = 1",
        [],
    )
    .map_err(err)?;
    Ok(removed)
}

pub fn purge_cloud_profiles_without_folder(
    conn: &Connection,
    data_root: &Path,
) -> Result<usize, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, data_dir FROM profiles
             WHERE cloud_profile_id IS NOT NULL AND TRIM(cloud_profile_id) != ''",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(err)?;
    let mut stale_ids = Vec::new();
    for row in rows {
        let (id, data_dir) = row.map_err(err)?;
        let dir = data_dir.trim();
        let has_folder = !dir.is_empty() && data_root.join(dir).join("Default").is_dir();
        if !has_folder {
            stale_ids.push(id);
        }
    }
    drop(stmt);
    let mut removed = 0usize;
    for id in stale_ids {
        removed += conn
            .execute("DELETE FROM profiles WHERE id = ?1", params![id])
            .map_err(err)?;
    }
    Ok(removed)
}

fn build_filter_facet(
    field: &KvField,
    scope: &str,
    entries: Vec<(String, String)>,
) -> Option<FilterFacet> {
    if !field.show_in_filter {
        return None;
    }
    let mut facet_values: Vec<FilterFacetValue> = Vec::new();
    match field.field_type.as_str() {
        "option" | "multioption" | "label" => {
            let mut counts: HashMap<String, HashSet<String>> = HashMap::new();
            for (owner, value) in entries {
                if field.field_type == "option" {
                    let lower = value.trim().to_lowercase();
                    if !lower.is_empty() {
                        counts.entry(lower).or_default().insert(owner);
                    }
                } else {
                    let parsed: Vec<String> = serde_json::from_str(&value).unwrap_or_default();
                    let mut seen: HashSet<String> = HashSet::new();
                    for name in parsed {
                        let lower = name.trim().to_lowercase();
                        if lower.is_empty() || !seen.insert(lower.clone()) {
                            continue;
                        }
                        counts.entry(lower).or_default().insert(owner.clone());
                    }
                }
            }
            for option in &field.options {
                let profile_count = counts
                    .get(&option.name.to_lowercase())
                    .map(|owners| owners.len() as i64)
                    .unwrap_or(0);
                facet_values.push(FilterFacetValue {
                    value: option.name.clone(),
                    profile_count,
                });
            }
        }
        "str" | "password" | "angka" | "date" | "datetime" => {
            let mut counts: HashMap<String, (String, HashSet<String>)> = HashMap::new();
            for (owner, value) in entries {
                let trimmed = value.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let lower = trimmed.to_lowercase();
                counts
                    .entry(lower)
                    .and_modify(|entry| {
                        entry.1.insert(owner.clone());
                    })
                    .or_insert_with(|| (trimmed.to_string(), HashSet::from([owner])));
            }
            let mut list: Vec<(String, HashSet<String>)> = counts.into_values().collect();
            list.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
            facet_values = list
                .into_iter()
                .map(|(value, owners)| FilterFacetValue {
                    value,
                    profile_count: owners.len() as i64,
                })
                .collect();
        }
        "tags" => {
            let mut counts: HashMap<String, (String, HashSet<String>)> = HashMap::new();
            for (owner, value) in entries {
                let mut seen: HashSet<String> = HashSet::new();
                for part in value.split(',') {
                    let tag = part.trim();
                    if tag.is_empty() {
                        continue;
                    }
                    let lower = tag.to_lowercase();
                    if !seen.insert(lower.clone()) {
                        continue;
                    }
                    counts
                        .entry(lower)
                        .and_modify(|entry| {
                            entry.1.insert(owner.clone());
                        })
                        .or_insert_with(|| (tag.to_string(), HashSet::from([owner.clone()])));
                }
            }
            let mut list: Vec<(String, HashSet<String>)> = counts.into_values().collect();
            list.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
            facet_values = list
                .into_iter()
                .map(|(value, owners)| FilterFacetValue {
                    value,
                    profile_count: owners.len() as i64,
                })
                .collect();
        }
        _ => {}
    }
    Some(FilterFacet {
        field_id: field.id,
        field_name: field.name.clone(),
        field_type: field.field_type.clone(),
        scope: scope.to_string(),
        values: facet_values,
    })
}

fn build_pengelola_filter_facet(
    conn: &Connection,
    field: &KvField,
) -> Result<Option<FilterFacet>, String> {
    if !field.show_in_filter {
        return Ok(None);
    }
    let mut counts: HashMap<String, (String, HashSet<String>)> = HashMap::new();
    {
        let mut stmt = conn
            .prepare("SELECT id, COALESCE(pengelola, '[]') FROM profiles")
            .map_err(err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(err)?;
        for row in rows {
            let (profile_id, raw) = row.map_err(err)?;
            let names: Vec<String> = serde_json::from_str(&raw).unwrap_or_default();
            for name in names {
                let trimmed = name.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let key = trimmed.to_lowercase();
                counts
                    .entry(key)
                    .and_modify(|entry| {
                        entry.1.insert(profile_id.clone());
                    })
                    .or_insert_with(|| (trimmed.to_string(), HashSet::from([profile_id.clone()])));
            }
        }
    }
    {
        let mut stmt = conn
            .prepare("SELECT name FROM cloud_employees WHERE active = 1")
            .map_err(err)?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(err)?;
        for row in rows {
            let name = row.map_err(err)?;
            let trimmed = name.trim();
            if trimmed.is_empty() {
                continue;
            }
            let key = trimmed.to_lowercase();
            counts
                .entry(key)
                .and_modify(|entry| {
                    if entry.0.is_empty() {
                        entry.0 = trimmed.to_string();
                    }
                })
                .or_insert_with(|| (trimmed.to_string(), HashSet::new()));
        }
    }
    let mut values: Vec<FilterFacetValue> = counts
        .into_values()
        .map(|(value, owners)| FilterFacetValue {
            value,
            profile_count: owners.len() as i64,
        })
        .collect();
    values.sort_by(|a, b| a.value.to_lowercase().cmp(&b.value.to_lowercase()));
    if values.is_empty() {
        return Ok(None);
    }
    Ok(Some(FilterFacet {
        field_id: field.id,
        field_name: field.name.clone(),
        field_type: field.field_type.clone(),
        scope: "profile".to_string(),
        values,
    }))
}

pub fn list_filter_facets(conn: &Connection) -> Result<Vec<FilterFacet>, String> {
    let mut facets = Vec::new();
    let profile_fields = list_kv_fields_for_scope(conn, Some("profile"))?;
    for field in profile_fields {
        if !field.show_in_filter {
            continue;
        }
        if field.builtin_key.as_deref() == Some("pengelola") {
            if let Some(facet) = build_pengelola_filter_facet(conn, &field)? {
                facets.push(facet);
            }
            continue;
        }
        let entries: Vec<(String, String)> = {
            let mut stmt = conn
                .prepare(
                    "SELECT profile_id, value FROM profile_field_values
                     WHERE field_id = ?1 AND value <> ''",
                )
                .map_err(err)?;
            let iter = stmt
                .query_map(params![field.id], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })
                .map_err(err)?;
            let mut out = Vec::new();
            for row in iter {
                out.push(row.map_err(err)?);
            }
            out
        };
        if let Some(facet) = build_filter_facet(&field, "profile", entries) {
            facets.push(facet);
        }
    }
    let channel_fields = list_kv_fields_for_scope(conn, Some("channel"))?;
    for field in channel_fields {
        if !field.show_in_filter {
            continue;
        }
        let entries: Vec<(String, String)> = {
            let mut stmt = conn
                .prepare(
                    "SELECT r.profile_id, v.value FROM channel_row_values v
                     JOIN channel_rows r ON r.id = v.row_id
                     WHERE v.field_id = ?1 AND v.value <> ''",
                )
                .map_err(err)?;
            let iter = stmt
                .query_map(params![field.id], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })
                .map_err(err)?;
            let mut out = Vec::new();
            for row in iter {
                out.push(row.map_err(err)?);
            }
            out
        };
        if let Some(facet) = build_filter_facet(&field, "channel", entries) {
            facets.push(facet);
        }
    }
    Ok(facets)
}

#[cfg(test)]
fn validate_field_type(field_type: &str) -> Result<(), String> {
    if KV_FIELD_TYPES.contains(&field_type) {
        Ok(())
    } else {
        Err("Tipe atribut tidak valid".to_string())
    }
}

fn next_kv_field_position(conn: &Connection) -> Result<i64, String> {
    conn.query_row(
        "SELECT COALESCE(MAX(position), -1) + 1 FROM kv_fields",
        [],
        |row| row.get(0),
    )
    .map_err(err)
}

#[cfg(test)]
pub fn create_kv_field(
    conn: &Connection,
    name: &str,
    field_type: &str,
) -> Result<KvField, String> {
    create_kv_field_scoped(conn, name, field_type, "profile")
}

#[cfg(test)]
pub fn create_kv_field_scoped(
    conn: &Connection,
    name: &str,
    field_type: &str,
    scope: &str,
) -> Result<KvField, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Nama atribut tidak boleh kosong".to_string());
    }
    validate_field_type(field_type)?;
    if scope != "profile" && scope != "channel" {
        return Err("Scope atribut tidak valid".to_string());
    }
    let position = next_kv_field_position(conn)?;
    let show_in_filter = matches!(field_type, "option" | "multioption" | "tags" | "label");
    conn.execute(
        "INSERT INTO kv_fields (name, field_type, position, show_in_filter, show_in_card, scope, sync_state)
         VALUES (?1, ?2, ?3, ?4, 0, ?5, 'cloud_dirty')",
        params![
            name,
            field_type,
            position,
            if show_in_filter { 1 } else { 0 },
            scope
        ],
    )
    .map_err(|e| unique_err(e, "Nama atribut sudah ada"))?;
    Ok(KvField {
        id: conn.last_insert_rowid(),
        name: name.to_string(),
        field_type: field_type.to_string(),
        position,
        is_builtin: false,
        builtin_key: None,
        show_in_filter,
        show_in_card: false,
        scope: scope.to_string(),
        options: Vec::new(),
        cloud_id: None,
    })
}

#[cfg(test)]
pub fn rename_kv_field(conn: &Connection, id: i64, name: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Nama atribut tidak boleh kosong".to_string());
    }
    let changed = conn
        .execute(
            "UPDATE kv_fields SET name = ?2, sync_state = 'cloud_dirty' WHERE id = ?1",
            params![id, name],
        )
        .map_err(|e| unique_err(e, "Nama atribut sudah ada"))?;
    if changed == 0 {
        return Err("Atribut tidak ditemukan".to_string());
    }
    Ok(())
}

#[cfg(test)]
pub fn set_kv_field_show_in_filter(
    conn: &Connection,
    id: i64,
    show_in_filter: bool,
) -> Result<(), String> {
    let changed = conn
        .execute(
            "UPDATE kv_fields SET show_in_filter = ?2, sync_state = 'cloud_dirty' WHERE id = ?1",
            params![id, if show_in_filter { 1 } else { 0 }],
        )
        .map_err(err)?;
    if changed == 0 {
        return Err("Atribut tidak ditemukan".to_string());
    }
    Ok(())
}

#[cfg(test)]
pub fn set_kv_field_scope(conn: &Connection, id: i64, scope: &str) -> Result<(), String> {
    if scope != "profile" && scope != "channel" {
        return Err("Scope atribut tidak valid".to_string());
    }
    let row: Option<(Option<String>, String)> = conn
        .query_row(
            "SELECT builtin_key, scope FROM kv_fields WHERE id = ?1",
            params![id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(err)?;
    match row {
        None => Err("Atribut tidak ditemukan".to_string()),
        Some((Some(_), current_scope)) if scope != current_scope => {
            Err("Scope atribut bawaan tidak dapat diubah".to_string())
        }
        Some((_, _)) => {
            if scope == "channel" {
                conn.execute(
                    "UPDATE kv_fields SET scope = ?2, show_in_card = 0, sync_state = 'cloud_dirty' WHERE id = ?1",
                    params![id, scope],
                )
                .map_err(err)?;
            } else {
                conn.execute(
                    "UPDATE kv_fields SET scope = ?2, sync_state = 'cloud_dirty' WHERE id = ?1",
                    params![id, scope],
                )
                .map_err(err)?;
            }
            Ok(())
        }
    }
}

#[cfg(test)]
pub fn set_kv_field_show_in_card(
    conn: &Connection,
    id: i64,
    show_in_card: bool,
) -> Result<(), String> {
    let changed = conn
        .execute(
            "UPDATE kv_fields SET show_in_card = ?2, sync_state = 'cloud_dirty' WHERE id = ?1",
            params![id, if show_in_card { 1 } else { 0 }],
        )
        .map_err(err)?;
    if changed == 0 {
        return Err("Atribut tidak ditemukan".to_string());
    }
    Ok(())
}

#[cfg(test)]
pub fn delete_kv_field(conn: &Connection, id: i64) -> Result<(), String> {
    let row: Option<Option<String>> = conn
        .query_row(
            "SELECT builtin_key FROM kv_fields WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()
        .map_err(err)?;
    match row {
        None => Err("Atribut tidak ditemukan".to_string()),
        Some(Some(_)) => Err("Atribut bawaan tidak dapat dihapus".to_string()),
        Some(None) => {
            conn.execute("DELETE FROM kv_fields WHERE id = ?1", params![id])
                .map_err(err)?;
            Ok(())
        }
    }
}

#[cfg(test)]
pub fn create_kv_field_option(
    conn: &Connection,
    field_id: i64,
    name: &str,
) -> Result<KvFieldOption, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Nama opsi tidak boleh kosong".to_string());
    }
    let field_type: Option<String> = conn
        .query_row(
            "SELECT field_type FROM kv_fields WHERE id = ?1",
            params![field_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(err)?;
    let field_type = field_type.ok_or_else(|| "Atribut tidak ditemukan".to_string())?;
    if field_type != "option" && field_type != "multioption" && field_type != "label" {
        return Err(
            "Opsi hanya untuk atribut bertipe option, multioption, atau label".to_string(),
        );
    }
    let position: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(position), -1) + 1 FROM kv_field_options WHERE field_id = ?1",
            params![field_id],
            |row| row.get(0),
        )
        .map_err(err)?;
    conn.execute(
        "INSERT INTO kv_field_options (field_id, name, position) VALUES (?1, ?2, ?3)",
        params![field_id, name, position],
    )
    .map_err(|e| unique_err(e, "Nama opsi sudah ada"))?;
    mark_field_dirty(conn, field_id)?;
    Ok(KvFieldOption {
        id: conn.last_insert_rowid(),
        field_id,
        name: name.to_string(),
        position,
    })
}

#[cfg(test)]
pub fn delete_kv_field_option(conn: &Connection, id: i64) -> Result<(), String> {
    let info: Option<(i64, String, String)> = conn
        .query_row(
            "SELECT o.field_id, o.name, f.field_type
             FROM kv_field_options o
             JOIN kv_fields f ON f.id = o.field_id
             WHERE o.id = ?1",
            params![id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .map_err(err)?;
    let (field_id, option_name, field_type) =
        info.ok_or_else(|| "Opsi field tidak ditemukan".to_string())?;

    conn.execute("DELETE FROM kv_field_options WHERE id = ?1", params![id])
        .map_err(err)?;
    mark_field_dirty(conn, field_id)?;

    let mut values: Vec<(String, String)> = Vec::new();
    {
        let mut stmt = conn
            .prepare("SELECT profile_id, value FROM profile_field_values WHERE field_id = ?1")
            .map_err(err)?;
        let iter = stmt
            .query_map(params![field_id], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(err)?;
        for row in iter {
            values.push(row.map_err(err)?);
        }
    }

    for (profile_id, value) in values {
        if field_type == "option" {
            if value.eq_ignore_ascii_case(&option_name) {
                conn.execute(
                    "DELETE FROM profile_field_values WHERE profile_id = ?1 AND field_id = ?2",
                    params![profile_id, field_id],
                )
                .map_err(err)?;
                mark_profile_dirty(conn, &profile_id)?;
            }
        } else if field_type == "multioption" || field_type == "label" {
            let mut names: Vec<String> = serde_json::from_str(&value).unwrap_or_default();
            let before = names.len();
            names.retain(|name| !name.eq_ignore_ascii_case(&option_name));
            if names.len() != before {
                if names.is_empty() {
                    conn.execute(
                        "DELETE FROM profile_field_values WHERE profile_id = ?1 AND field_id = ?2",
                        params![profile_id, field_id],
                    )
                    .map_err(err)?;
                } else {
                    let updated = serde_json::to_string(&names).map_err(err)?;
                    conn.execute(
                        "UPDATE profile_field_values SET value = ?3 WHERE profile_id = ?1 AND field_id = ?2",
                        params![profile_id, field_id, updated],
                    )
                    .map_err(err)?;
                }
                mark_profile_dirty(conn, &profile_id)?;
            }
        }
    }

    let mut channel_values: Vec<(i64, String)> = Vec::new();
    {
        let mut stmt = conn
            .prepare("SELECT row_id, value FROM channel_row_values WHERE field_id = ?1")
            .map_err(err)?;
        let iter = stmt
            .query_map(params![field_id], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(err)?;
        for row in iter {
            channel_values.push(row.map_err(err)?);
        }
    }
    for (row_id, value) in channel_values {
        if field_type == "option" {
            if value.eq_ignore_ascii_case(&option_name) {
                conn.execute(
                    "DELETE FROM channel_row_values WHERE row_id = ?1 AND field_id = ?2",
                    params![row_id, field_id],
                )
                .map_err(err)?;
                mark_row_dirty(conn, row_id)?;
            }
        } else if field_type == "multioption" || field_type == "label" {
            let mut names: Vec<String> = serde_json::from_str(&value).unwrap_or_default();
            let before = names.len();
            names.retain(|name| !name.eq_ignore_ascii_case(&option_name));
            if names.len() != before {
                if names.is_empty() {
                    conn.execute(
                        "DELETE FROM channel_row_values WHERE row_id = ?1 AND field_id = ?2",
                        params![row_id, field_id],
                    )
                    .map_err(err)?;
                } else {
                    let updated = serde_json::to_string(&names).map_err(err)?;
                    conn.execute(
                        "UPDATE channel_row_values SET value = ?3 WHERE row_id = ?1 AND field_id = ?2",
                        params![row_id, field_id, updated],
                    )
                    .map_err(err)?;
                }
                mark_row_dirty(conn, row_id)?;
            }
        }
    }
    Ok(())
}

fn find_canonical_option(
    conn: &Connection,
    field_id: i64,
    name: &str,
) -> Result<Option<String>, String> {
    conn.query_row(
        "SELECT name FROM kv_field_options WHERE field_id = ?1 AND name = ?2",
        params![field_id, name],
        |row| row.get(0),
    )
    .optional()
    .map_err(err)
}

fn is_leap_year(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn parse_date_parts(value: &str) -> Option<(i64, u32, u32)> {
    if value.len() != 10 {
        return None;
    }
    let bytes = value.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let year: i64 = value[0..4].parse().ok()?;
    let month: u32 = value[5..7].parse().ok()?;
    let day: u32 = value[8..10].parse().ok()?;
    if !(1..=12).contains(&month) {
        return None;
    }
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => return None,
    };
    if day == 0 || day > max_day {
        return None;
    }
    Some((year, month, day))
}

fn validate_date(value: &str) -> Result<(), String> {
    if parse_date_parts(value).is_some() {
        Ok(())
    } else {
        Err("Format tanggal harus YYYY-MM-DD".to_string())
    }
}

fn validate_datetime(value: &str) -> Result<(), String> {
    let (date_part, time_part) = value
        .split_once('T')
        .ok_or_else(|| "Format tanggal-waktu harus YYYY-MM-DDTHH:MM".to_string())?;
    if parse_date_parts(date_part).is_none() {
        return Err("Format tanggal-waktu harus YYYY-MM-DDTHH:MM".to_string());
    }
    if time_part.len() != 5 && time_part.len() != 8 {
        return Err("Format tanggal-waktu harus YYYY-MM-DDTHH:MM".to_string());
    }
    let mut parts = time_part.split(':');
    let hour: u32 = parts
        .next()
        .and_then(|p| p.parse().ok())
        .ok_or_else(|| "Format tanggal-waktu harus YYYY-MM-DDTHH:MM".to_string())?;
    let minute: u32 = parts
        .next()
        .and_then(|p| p.parse().ok())
        .ok_or_else(|| "Format tanggal-waktu harus YYYY-MM-DDTHH:MM".to_string())?;
    let second: u32 = match parts.next() {
        Some(part) => part
            .parse()
            .map_err(|_| "Format tanggal-waktu harus YYYY-MM-DDTHH:MM".to_string())?,
        None => 0,
    };
    if parts.next().is_some() || hour > 23 || minute > 59 || second > 59 {
        return Err("Format tanggal-waktu harus YYYY-MM-DDTHH:MM".to_string());
    }
    Ok(())
}

fn normalize_delimited_tags(raw_value: &str) -> Option<String> {
    let trimmed = raw_value.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut tags: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for part in trimmed.split(',') {
        let tag = part.trim();
        if tag.is_empty() {
            continue;
        }
        let lower = tag.to_lowercase();
        if !seen.contains(&lower) {
            seen.push(lower);
            tags.push(tag.to_string());
        }
    }
    if tags.is_empty() {
        None
    } else {
        Some(tags.join(", "))
    }
}

fn normalize_typed_value(
    conn: &Connection,
    field_type: &str,
    option_source: Option<i64>,
    raw_value: &str,
) -> Result<Option<String>, String> {
    match field_type {
        "str" | "password" => {
            let trimmed = raw_value.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                Ok(Some(trimmed.to_string()))
            }
        }
        "angka" => {
            let trimmed = raw_value.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                trimmed
                    .parse::<f64>()
                    .map_err(|_| "Nilai harus berupa angka".to_string())?;
                Ok(Some(trimmed.to_string()))
            }
        }
        "date" => {
            let trimmed = raw_value.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                validate_date(trimmed)?;
                Ok(Some(trimmed.to_string()))
            }
        }
        "datetime" => {
            let trimmed = raw_value.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                validate_datetime(trimmed)?;
                Ok(Some(trimmed.to_string()))
            }
        }
        "option" => {
            let trimmed = raw_value.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                let source = option_source
                    .ok_or_else(|| "Opsi atribut tidak tersedia".to_string())?;
                let canonical = find_canonical_option(conn, source, trimmed)?
                    .ok_or_else(|| "Opsi tidak terdaftar pada atribut".to_string())?;
                Ok(Some(canonical))
            }
        }
        "multioption" | "label" => {
            let trimmed = raw_value.trim();
            if trimmed.is_empty() || trimmed == "[]" {
                return Ok(None);
            }
            let parsed: Vec<String> = serde_json::from_str(trimmed)
                .map_err(|_| "Nilai opsi tidak valid".to_string())?;
            let source = option_source
                .ok_or_else(|| "Opsi atribut tidak tersedia".to_string())?;
            let mut canonical: Vec<String> = Vec::new();
            let mut seen: Vec<String> = Vec::new();
            for name in parsed {
                let name = name.trim();
                if name.is_empty() {
                    continue;
                }
                let canonical_name = find_canonical_option(conn, source, name)?
                    .ok_or_else(|| format!("Opsi \"{}\" tidak terdaftar pada atribut", name))?;
                let lower = canonical_name.to_lowercase();
                if !seen.contains(&lower) {
                    seen.push(lower);
                    canonical.push(canonical_name);
                }
            }
            if canonical.is_empty() {
                Ok(None)
            } else {
                Ok(Some(serde_json::to_string(&canonical).map_err(err)?))
            }
        }
        "tags" => Ok(normalize_delimited_tags(raw_value)),
        _ => Err("Tipe atribut tidak valid".to_string()),
    }
}

pub fn normalize_profile_field_value(
    conn: &Connection,
    profile_id: &str,
    field_id: i64,
    raw_value: &str,
) -> Result<Option<String>, String> {
    ensure_profile_exists(conn, profile_id)?;
    let field_info: Option<(String, String)> = conn
        .query_row(
            "SELECT field_type, scope FROM kv_fields WHERE id = ?1",
            params![field_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(err)?;
    let (field_type, scope) =
        field_info.ok_or_else(|| "Atribut tidak ditemukan".to_string())?;
    if scope != "profile" {
        return Err("Atribut channel tidak dapat diisi di profile".to_string());
    }
    normalize_typed_value(conn, &field_type, Some(field_id), raw_value)
}

pub fn normalize_channel_cell_value(
    conn: &Connection,
    row_id: i64,
    field_id: i64,
    raw_value: &str,
) -> Result<Option<String>, String> {
    let row_exists: Option<i64> = conn
        .query_row(
            "SELECT 1 FROM channel_rows WHERE id = ?1",
            params![row_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(err)?;
    if row_exists.is_none() {
        return Err("Baris channel tidak ditemukan".to_string());
    }
    let field_info: Option<(String, String)> = conn
        .query_row(
            "SELECT field_type, scope FROM kv_fields WHERE id = ?1",
            params![field_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(err)?;
    let (field_type, scope) =
        field_info.ok_or_else(|| "Atribut tidak ditemukan".to_string())?;
    if scope != "channel" {
        return Err("Atribut profil tidak dapat diisi pada baris channel".to_string());
    }
    normalize_typed_value(conn, &field_type, Some(field_id), raw_value)
}

#[cfg(test)]
pub fn set_profile_field_value(
    conn: &Connection,
    profile_id: &str,
    field_id: i64,
    raw_value: &str,
) -> Result<(), String> {
    ensure_profile_exists(conn, profile_id)?;
    let field_info: Option<(String, String, String)> = conn
        .query_row(
            "SELECT field_type, scope, COALESCE(builtin_key, '') FROM kv_fields WHERE id = ?1",
            params![field_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .map_err(err)?;
    let (field_type, scope, builtin_key) =
        field_info.ok_or_else(|| "Atribut tidak ditemukan".to_string())?;
    if scope != "profile" {
        return Err("Atribut channel tidak dapat diisi di profile".to_string());
    }

    let normalized = normalize_typed_value(conn, &field_type, Some(field_id), raw_value)?;
    let pengelola_json = if builtin_key == "pengelola" {
        Some(normalized.clone().unwrap_or_else(|| "[]".to_string()))
    } else {
        None
    };
    match normalized {
        Some(value) => {
            conn.execute(
                "INSERT INTO profile_field_values (profile_id, field_id, value)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(profile_id, field_id) DO UPDATE SET value = excluded.value",
                params![profile_id, field_id, value],
            )
            .map_err(err)?;
        }
        None => {
            conn.execute(
                "DELETE FROM profile_field_values WHERE profile_id = ?1 AND field_id = ?2",
                params![profile_id, field_id],
            )
            .map_err(err)?;
        }
    }
    if let Some(pengelola_json) = pengelola_json {
        conn.execute(
            "UPDATE profiles SET pengelola = ?2 WHERE id = ?1",
            params![profile_id, pengelola_json],
        )
        .map_err(err)?;
    }
    mark_profile_dirty(conn, profile_id)?;
    Ok(())
}

fn channel_rows_for_profile(
    conn: &Connection,
    profile_id: &str,
    channel_fields: &[KvField],
) -> Result<Vec<ChannelRow>, String> {
    let mut value_map: HashMap<(i64, i64), String> = HashMap::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT v.row_id, v.field_id, v.value
                 FROM channel_row_values v
                 JOIN channel_rows r ON r.id = v.row_id
                 WHERE r.profile_id = ?1",
            )
            .map_err(err)?;
        let iter = stmt
            .query_map(params![profile_id], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })
            .map_err(err)?;
        for row in iter {
            let (row_id, field_id, value) = row.map_err(err)?;
            value_map.insert((row_id, field_id), value);
        }
    }
    let rows_data: Vec<(i64, String, String, i64)> = {
        let mut stmt = conn
            .prepare(
                "SELECT id, COALESCE(name, ''), COALESCE(url, ''), position FROM channel_rows
                 WHERE profile_id = ?1 ORDER BY position, id",
            )
            .map_err(err)?;
        let iter = stmt
            .query_map(params![profile_id], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            })
            .map_err(err)?;
        let mut rows = Vec::new();
        for row in iter {
            rows.push(row.map_err(err)?);
        }
        rows
    };
    let rows = rows_data
        .into_iter()
        .map(|(row_id, name, url, position)| {
            let attributes = channel_fields
                .iter()
                .map(|field| ChannelCell {
                    field_id: field.id,
                    value: value_map
                        .get(&(row_id, field.id))
                        .cloned()
                        .unwrap_or_default(),
                    cloud_id: None,
                })
                .collect();
            ChannelRow {
                id: row_id,
                name,
                url,
                position,
                attributes,
                cloud_id: None,
            }
        })
        .collect();
    Ok(rows)
}

#[cfg(test)]
pub fn add_channel_row(conn: &Connection, profile_id: &str) -> Result<ChannelRow, String> {
    ensure_profile_exists(conn, profile_id)?;
    let position: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(position), -1) + 1 FROM channel_rows WHERE profile_id = ?1",
            params![profile_id],
            |row| row.get(0),
        )
        .map_err(err)?;
    let default_name = format!("Channel {}", position + 1);
    conn.execute(
        "INSERT INTO channel_rows (profile_id, position, name, url, sync_state)
         VALUES (?1, ?2, ?3, '', 'cloud_dirty')",
        params![profile_id, position, default_name],
    )
    .map_err(err)?;
    let row_id = conn.last_insert_rowid();
    let name_field_id: Option<i64> = conn
        .query_row(
            "SELECT id FROM kv_fields WHERE builtin_key = 'channel_name' LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(err)?;
    if let Some(field_id) = name_field_id {
        conn.execute(
            "INSERT INTO channel_row_values (row_id, field_id, value) VALUES (?1, ?2, ?3)",
            params![row_id, field_id, default_name],
        )
        .map_err(err)?;
    }
    let channel_fields = list_kv_fields_for_scope(conn, Some("channel"))?;
    let attributes = channel_fields
        .iter()
        .map(|field| ChannelCell {
            field_id: field.id,
            value: if Some(field.id) == name_field_id {
                default_name.clone()
            } else {
                String::new()
            },
            cloud_id: None,
        })
        .collect();
    Ok(ChannelRow {
        id: row_id,
        name: default_name,
        url: String::new(),
        position,
        attributes,
        cloud_id: None,
    })
}

#[cfg(test)]
pub fn delete_channel_row(conn: &Connection, row_id: i64) -> Result<(), String> {
    let changed = conn
        .execute("DELETE FROM channel_rows WHERE id = ?1", params![row_id])
        .map_err(err)?;
    if changed == 0 {
        return Err("Baris channel tidak ditemukan".to_string());
    }
    Ok(())
}

#[cfg(test)]
pub fn set_channel_cell(
    conn: &Connection,
    row_id: i64,
    field_id: i64,
    value: &str,
) -> Result<(), String> {
    let row_exists: Option<i64> = conn
        .query_row(
            "SELECT 1 FROM channel_rows WHERE id = ?1",
            params![row_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(err)?;
    if row_exists.is_none() {
        return Err("Baris channel tidak ditemukan".to_string());
    }
    let field_info: Option<(String, String)> = conn
        .query_row(
            "SELECT field_type, scope FROM kv_fields WHERE id = ?1",
            params![field_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(err)?;
    let (field_type, scope) =
        field_info.ok_or_else(|| "Atribut tidak ditemukan".to_string())?;
    if scope != "channel" {
        return Err("Atribut profil tidak dapat diisi pada baris channel".to_string());
    }
    let normalized = normalize_typed_value(conn, &field_type, Some(field_id), value)?;
    match normalized {
        Some(normalized_value) => {
            conn.execute(
                "INSERT INTO channel_row_values (row_id, field_id, value)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(row_id, field_id) DO UPDATE SET value = excluded.value",
                params![row_id, field_id, normalized_value],
            )
            .map_err(err)?;
        }
        None => {
            conn.execute(
                "DELETE FROM channel_row_values WHERE row_id = ?1 AND field_id = ?2",
                params![row_id, field_id],
            )
            .map_err(err)?;
        }
    }
    mark_row_dirty(conn, row_id)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::FieldFilterSelection;

    fn make_conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init_schema(&conn).unwrap();
        conn
    }

    fn ids(profiles: &[ProfileSummary]) -> Vec<String> {
        profiles.iter().map(|p| p.id.clone()).collect()
    }

    fn field_value(detail: &ProfileDetail, field_id: i64) -> String {
        detail
            .fields
            .iter()
            .find(|field| field.id == field_id)
            .map(|field| field.value.clone())
            .unwrap_or_default()
    }

    fn find_field<'a>(fields: &'a [KvField], name: &str) -> &'a KvField {
        fields
            .iter()
            .find(|field| field.name == name)
            .unwrap_or_else(|| panic!("field {} not found", name))
    }

    fn facet_count(facets: &[FilterFacet], field_name: &str, value: &str) -> i64 {
        facets
            .iter()
            .find(|facet| facet.field_name == field_name)
            .and_then(|facet| facet.values.iter().find(|item| item.value == value))
            .map(|item| item.profile_count)
            .unwrap_or_else(|| panic!("facet {}:{} not found", field_name, value))
    }

    fn find_channel_field<'a>(detail: &'a ProfileDetail, name: &str) -> &'a KvField {
        detail
            .channel_fields
            .iter()
            .find(|field| field.name == name)
            .unwrap_or_else(|| panic!("channel field {} not found", name))
    }

    fn channel_cell_value(row: &ChannelRow, field_id: i64) -> String {
        row.attributes
            .iter()
            .find(|cell| cell.field_id == field_id)
            .map(|cell| cell.value.clone())
            .unwrap_or_default()
    }

    fn insert_sample(conn: &mut Connection) {
        insert_profile(
            conn,
            "p-alice",
            "Alice",
            Some("alice@gmail.com"),
            Some("Default"),
            "profiles/p-alice",
        )
        .unwrap();
        insert_profile(
            conn,
            "p-bob",
            "Bob",
            Some("bob@gmail.com"),
            Some("Profile 1"),
            "profiles/p-bob",
        )
        .unwrap();
        insert_profile(
            conn,
            "p-carol",
            "Carol",
            Some("carol@gmail.com"),
            Some("Profile 2"),
            "profiles/p-carol",
        )
        .unwrap();

        let fields = list_kv_fields(conn).unwrap();
        let pengelola = find_field(&fields, "Pengelola");
        let budi = create_kv_field_option(conn, pengelola.id, "Budi").unwrap();
        let siti = create_kv_field_option(conn, pengelola.id, "Siti").unwrap();
        set_profile_field_value(conn, "p-alice", pengelola.id, "[\"Budi\"]").unwrap();
        set_profile_field_value(conn, "p-bob", pengelola.id, "[\"Budi\"]").unwrap();
        set_profile_field_value(conn, "p-carol", pengelola.id, "[\"Siti\"]").unwrap();
        let _ = (budi, siti);

        let platform = create_kv_field(conn, "Platform", "multioption").unwrap();
        let shopee = create_kv_field_option(conn, platform.id, "Shopee").unwrap();
        let tiktok = create_kv_field_option(conn, platform.id, "TikTok").unwrap();
        set_profile_field_value(
            conn,
            "p-alice",
            platform.id,
            &format!("[\"{}\"]", shopee.name),
        )
        .unwrap();
        set_profile_field_value(
            conn,
            "p-bob",
            platform.id,
            &format!("[\"{}\"]", tiktok.name),
        )
        .unwrap();
        set_profile_field_value(
            conn,
            "p-carol",
            platform.id,
            &format!("[\"{}\"]", shopee.name),
        )
        .unwrap();

        let tags = create_kv_field(conn, "Tags", "tags").unwrap();
        set_profile_field_value(conn, "p-alice", tags.id, "promo, vip").unwrap();
        set_profile_field_value(conn, "p-bob", tags.id, "vip2").unwrap();
        set_profile_field_value(conn, "p-carol", tags.id, "promo").unwrap();

        let label = create_kv_field(conn, "Label", "label").unwrap();
        create_kv_field_option(conn, label.id, "penting").unwrap();
        create_kv_field_option(conn, label.id, "rutin").unwrap();
        set_profile_field_value(conn, "p-alice", label.id, "[\"penting\"]").unwrap();
        set_profile_field_value(conn, "p-bob", label.id, "[\"rutin\"]").unwrap();
        set_profile_field_value(conn, "p-carol", label.id, "[\"penting\",\"rutin\"]").unwrap();

        let status = create_kv_field(conn, "status", "option").unwrap();
        create_kv_field_option(conn, status.id, "Aktif").unwrap();
        create_kv_field_option(conn, status.id, "Nonaktif").unwrap();
        set_profile_field_value(conn, "p-bob", status.id, "Aktif").unwrap();

        let phone = create_kv_field(conn, "phone", "str").unwrap();
        set_profile_field_value(conn, "p-carol", phone.id, "08123").unwrap();

        let channel_status =
            create_kv_field_scoped(conn, "Status Channel", "option", "channel").unwrap();
        create_kv_field_option(conn, channel_status.id, "Aktif").unwrap();
        create_kv_field_option(conn, channel_status.id, "Libur").unwrap();
        let channel_jenis =
            create_kv_field_scoped(conn, "Jenis Konten", "multioption", "channel").unwrap();
        create_kv_field_option(conn, channel_jenis.id, "Gaming").unwrap();
        create_kv_field_option(conn, channel_jenis.id, "Tutorial").unwrap();
        let channel_tags = create_kv_field_scoped(conn, "Tags Channel", "tags", "channel").unwrap();
        let channel_bank = create_kv_field_scoped(conn, "Bank", "str", "channel").unwrap();
        let channel_name = find_field(&list_kv_fields(conn).unwrap(), "Nama Channel").clone();

        let add_channel = |profile_id: &str,
                           name: &str,
                           status_value: &str,
                           jenis_value: &str,
                           tags_value: &str,
                           bank_value: &str| -> i64 {
            let row = add_channel_row(conn, profile_id).unwrap();
            set_channel_cell(conn, row.id, channel_name.id, name).unwrap();
            set_channel_cell(conn, row.id, channel_status.id, status_value).unwrap();
            set_channel_cell(conn, row.id, channel_jenis.id, jenis_value).unwrap();
            if !tags_value.is_empty() {
                set_channel_cell(conn, row.id, channel_tags.id, tags_value).unwrap();
            }
            if !bank_value.is_empty() {
                set_channel_cell(conn, row.id, channel_bank.id, bank_value).unwrap();
            }
            row.id
        };

        add_channel("p-alice", "Alice 1", "Aktif", "[\"Gaming\"]", "promo", "");
        add_channel("p-bob", "Utama", "Aktif", "[\"Gaming\"]", "", "BCA");
        add_channel("p-bob", "Kedua", "Libur", "[\"Tutorial\"]", "", "");
        add_channel("p-carol", "Carol 1", "Aktif", "[\"Tutorial\"]", "", "");
        add_channel("p-carol", "Carol 2", "Libur", "[\"Gaming\"]", "", "");
    }

    #[test]
    fn profile_crud_and_empty_detail() {
        let conn = make_conn();
        insert_profile(
            &conn,
            "p-1",
            "Test",
            Some("test@gmail.com"),
            Some("Default"),
            "profiles/p-1",
        )
        .unwrap();
        let detail = get_profile(&conn, "p-1").unwrap();
        assert_eq!(detail.profile.name, "Test");
        assert_eq!(detail.profile.email.as_deref(), Some("test@gmail.com"));
        assert_eq!(detail.fields.len(), 1);
        assert!(detail
            .fields
            .iter()
            .any(|field| field.name == "Pengelola" && field.is_builtin));
        assert!(!detail.fields.iter().any(|field| field.name == "Label"));
        for field in &detail.fields {
            assert_eq!(field.value, "");
        }
        assert_eq!(detail.channel_fields.len(), 1);
        assert_eq!(detail.channel_fields[0].name, "Nama Channel");
        assert!(detail.channel_fields[0].is_builtin);
        assert_eq!(detail.channel_fields[0].scope, "channel");
        assert!(detail.channel_rows.is_empty());

        mark_launched(&conn, "p-1").unwrap();
        let summary = get_profile_summary(&conn, "p-1").unwrap().unwrap();
        assert!(summary.last_launched_at.is_some());

        delete_profile(&conn, "p-1").unwrap();
        assert!(get_profile_summary(&conn, "p-1").unwrap().is_none());
        assert!(get_profile(&conn, "p-1").is_err());
    }

    #[test]
    fn builtin_fields_exist_and_are_protected() {
        let conn = make_conn();
        let fields = list_kv_fields(&conn).unwrap();
        let pengelola = find_field(&fields, "Pengelola");
        assert!(pengelola.is_builtin);
        assert_eq!(pengelola.field_type, "multioption");
        assert_eq!(pengelola.builtin_key.as_deref(), Some("pengelola"));
        assert_eq!(pengelola.scope, "profile");
        assert_eq!(fields.iter().filter(|field| field.is_builtin).count(), 2);
        assert!(!fields.iter().any(|field| field.name == "Label"));
        let label = create_kv_field(&conn, "Label", "label").unwrap();
        assert!(!label.is_builtin);
        assert_eq!(label.field_type, "label");
        assert_eq!(label.scope, "profile");
        assert!(label.show_in_filter);
        let channel_name = find_field(&fields, "Nama Channel");
        assert!(channel_name.is_builtin);
        assert_eq!(channel_name.field_type, "str");
        assert_eq!(channel_name.builtin_key.as_deref(), Some("channel_name"));
        assert_eq!(channel_name.scope, "channel");

        assert!(delete_kv_field(&conn, pengelola.id).is_err());
        assert!(delete_kv_field(&conn, channel_name.id).is_err());
        assert!(set_kv_field_scope(&conn, pengelola.id, "channel").is_err());
        assert!(set_kv_field_scope(&conn, channel_name.id, "profile").is_err());

        let budi = create_kv_field_option(&conn, pengelola.id, "Budi").unwrap();
        assert!(create_kv_field_option(&conn, pengelola.id, "budi").is_err());
        assert!(create_kv_field_option(&conn, pengelola.id, " ").is_err());
        assert!(create_kv_field_option(&conn, channel_name.id, "X").is_err());

        insert_profile(&conn, "p-1", "A", None, None, "profiles/p-1").unwrap();
        create_kv_field_option(&conn, label.id, "penting").unwrap();
        create_kv_field_option(&conn, label.id, "vip").unwrap();
        assert!(create_kv_field_option(&conn, label.id, "Penting").is_err());
        set_profile_field_value(&conn, "p-1", pengelola.id, "[\"Budi\"]").unwrap();
        set_profile_field_value(&conn, "p-1", label.id, "[\"penting\",\"vip\"]").unwrap();
        assert!(set_profile_field_value(&conn, "p-1", label.id, "[\"unknown\"]").is_err());
        assert_eq!(
            field_value(&get_profile(&conn, "p-1").unwrap(), pengelola.id),
            "[\"Budi\"]"
        );
        let label_value: Vec<String> = serde_json::from_str(&field_value(
            &get_profile(&conn, "p-1").unwrap(),
            label.id,
        ))
        .unwrap();
        assert_eq!(label_value, vec!["penting", "vip"]);

        let facets = list_filter_facets(&conn).unwrap();
        assert_eq!(facet_count(&facets, "Pengelola", "Budi"), 1);
        assert_eq!(facet_count(&facets, "Label", "penting"), 1);
        assert_eq!(facet_count(&facets, "Label", "vip"), 1);
        assert!(facets.iter().all(|facet| facet.scope == "profile"));

        delete_kv_field_option(&conn, budi.id).unwrap();
        assert_eq!(
            field_value(&get_profile(&conn, "p-1").unwrap(), pengelola.id),
            ""
        );
    }

    #[test]
    fn typed_kv_fields_crud_validation_and_cleanup() {
        let conn = make_conn();
        insert_profile(&conn, "p1", "A", None, None, "profiles/p1").unwrap();
        insert_profile(&conn, "p2", "B", None, None, "profiles/p2").unwrap();

        let text = create_kv_field(&conn, "Catatan", "str").unwrap();
        let num = create_kv_field(&conn, "Umur", "angka").unwrap();
        let date = create_kv_field(&conn, "Tanggal Lahir", "date").unwrap();
        let dt = create_kv_field(&conn, "Waktu", "datetime").unwrap();
        let opt = create_kv_field(&conn, "Status", "option").unwrap();
        let multi = create_kv_field(&conn, "Channel", "multioption").unwrap();
        let tags = create_kv_field(&conn, "Tags", "tags").unwrap();
        let label = create_kv_field(&conn, "Label Lain", "label").unwrap();
        let label_promo = create_kv_field_option(&conn, label.id, "promo").unwrap();
        let _label_vip = create_kv_field_option(&conn, label.id, "vip").unwrap();

        assert!(create_kv_field(&conn, "umur", "str").is_err());
        assert!(create_kv_field(&conn, "X", "boolean").is_err());
        assert!(create_kv_field(&conn, " ", "str").is_err());

        let aktif = create_kv_field_option(&conn, opt.id, "Aktif").unwrap();
        let _nonaktif = create_kv_field_option(&conn, opt.id, "Nonaktif").unwrap();
        assert!(create_kv_field_option(&conn, opt.id, "aktif").is_err());
        assert!(create_kv_field_option(&conn, text.id, "X").is_err());
        assert!(create_kv_field_option(&conn, 99999, "X").is_err());

        let shopee = create_kv_field_option(&conn, multi.id, "Shopee").unwrap();
        let tiktok = create_kv_field_option(&conn, multi.id, "TikTok").unwrap();

        set_profile_field_value(&conn, "p1", text.id, " halo ").unwrap();
        set_profile_field_value(&conn, "p1", num.id, "12.5").unwrap();
        assert!(set_profile_field_value(&conn, "p1", num.id, "abc").is_err());

        set_profile_field_value(&conn, "p1", date.id, "2026-12-17").unwrap();
        assert!(set_profile_field_value(&conn, "p1", date.id, "2026-02-30").is_err());
        assert!(set_profile_field_value(&conn, "p1", date.id, "17-12-2026").is_err());

        set_profile_field_value(&conn, "p1", dt.id, "2026-12-17T10:30").unwrap();
        set_profile_field_value(&conn, "p1", dt.id, "2026-12-17T10:30:45").unwrap();
        assert!(set_profile_field_value(&conn, "p1", dt.id, "2026-12-17 10:30").is_err());
        assert!(set_profile_field_value(&conn, "p1", dt.id, "2026-12-17T25:00").is_err());

        set_profile_field_value(&conn, "p1", opt.id, "aktif").unwrap();
        assert!(set_profile_field_value(&conn, "p1", opt.id, "Unknown").is_err());

        let multi_value = format!(
            "[\"{}\",\"{}\",\"{}\"]",
            shopee.name, tiktok.name, shopee.name
        );
        set_profile_field_value(&conn, "p1", multi.id, &multi_value).unwrap();
        assert!(set_profile_field_value(&conn, "p1", multi.id, "[\"Unknown\"]").is_err());
        assert!(set_profile_field_value(&conn, "p1", multi.id, "bukan json").is_err());

        set_profile_field_value(&conn, "p1", tags.id, " Shopee, promo,  Shopee , , VIP ").unwrap();
        set_profile_field_value(&conn, "p1", label.id, "[\"promo\",\"vip\",\"promo\"]").unwrap();
        assert!(set_profile_field_value(&conn, "p1", label.id, "[\"unknown\"]").is_err());
        assert_eq!(
            field_value(&get_profile(&conn, "p1").unwrap(), tags.id),
            "Shopee, promo, VIP"
        );
        let label_names: Vec<String> =
            serde_json::from_str(&field_value(&get_profile(&conn, "p1").unwrap(), label.id))
                .unwrap();
        assert_eq!(label_names, vec!["promo", "vip"]);
        set_profile_field_value(&conn, "p1", tags.id, " , ").unwrap();
        assert_eq!(field_value(&get_profile(&conn, "p1").unwrap(), tags.id), "");

        let detail = get_profile(&conn, "p1").unwrap();
        assert_eq!(detail.fields.len(), 9);
        assert_eq!(field_value(&detail, text.id), "halo");
        assert_eq!(field_value(&detail, num.id), "12.5");
        assert_eq!(field_value(&detail, date.id), "2026-12-17");
        assert_eq!(field_value(&detail, dt.id), "2026-12-17T10:30:45");
        assert_eq!(field_value(&detail, opt.id), "Aktif");
        let parsed: Vec<String> = serde_json::from_str(&field_value(&detail, multi.id)).unwrap();
        assert_eq!(parsed, vec!["Shopee", "TikTok"]);

        set_profile_field_value(&conn, "p1", text.id, "   ").unwrap();
        assert_eq!(field_value(&get_profile(&conn, "p1").unwrap(), text.id), "");

        set_profile_field_value(&conn, "p2", opt.id, "Aktif").unwrap();
        set_profile_field_value(&conn, "p2", multi.id, "[\"Shopee\"]").unwrap();
        delete_kv_field_option(&conn, aktif.id).unwrap();
        assert_eq!(field_value(&get_profile(&conn, "p1").unwrap(), opt.id), "");
        assert_eq!(field_value(&get_profile(&conn, "p2").unwrap(), opt.id), "");
        delete_kv_field_option(&conn, shopee.id).unwrap();
        let p1_multi: Vec<String> =
            serde_json::from_str(&field_value(&get_profile(&conn, "p1").unwrap(), multi.id))
                .unwrap();
        assert_eq!(p1_multi, vec!["TikTok"]);
        assert_eq!(field_value(&get_profile(&conn, "p2").unwrap(), multi.id), "");

        delete_kv_field_option(&conn, label_promo.id).unwrap();
        let remaining_labels: Vec<String> =
            serde_json::from_str(&field_value(&get_profile(&conn, "p1").unwrap(), label.id))
                .unwrap();
        assert_eq!(remaining_labels, vec!["vip"]);

        rename_kv_field(&conn, num.id, "Usia").unwrap();
        assert!(rename_kv_field(&conn, num.id, "Catatan").is_err());
        let detail = get_profile(&conn, "p1").unwrap();
        assert!(detail.fields.iter().any(|f| f.name == "Usia"));

        delete_kv_field(&conn, text.id).unwrap();
        assert!(!list_kv_fields(&conn).unwrap().iter().any(|f| f.id == text.id));
        assert!(delete_kv_field(&conn, 99999).is_err());
        assert!(rename_kv_field(&conn, 99999, "X").is_err());
        assert!(set_profile_field_value(&conn, "missing", num.id, "1").is_err());
        assert!(set_profile_field_value(&conn, "p1", 99999, "1").is_err());

        delete_profile(&conn, "p1").unwrap();
        let p2 = get_profile(&conn, "p2").unwrap();
        assert_eq!(field_value(&p2, multi.id), "");
    }

    #[test]
    fn channel_rows_attributes_validation_and_cleanup() {
        let conn = make_conn();
        insert_profile(&conn, "p1", "A", None, None, "profiles/p1").unwrap();
        insert_profile(&conn, "p2", "B", None, None, "profiles/p2").unwrap();
        let fields = list_kv_fields(&conn).unwrap();
        let channel_name = find_field(&fields, "Nama Channel").clone();
        assert!(channel_name.is_builtin);
        assert!(delete_kv_field(&conn, channel_name.id).is_err());

        let bank = create_kv_field_scoped(&conn, "Bank", "str", "channel").unwrap();
        let saldo = create_kv_field_scoped(&conn, "Saldo", "angka", "channel").unwrap();
        let tanggal = create_kv_field_scoped(&conn, "Tanggal", "date", "channel").unwrap();
        let waktu = create_kv_field_scoped(&conn, "Waktu", "datetime", "channel").unwrap();
        let tags = create_kv_field_scoped(&conn, "Tags Channel", "tags", "channel").unwrap();
        let status = create_kv_field_scoped(&conn, "Status Channel", "option", "channel").unwrap();
        let aktif = create_kv_field_option(&conn, status.id, "Aktif").unwrap();
        let _libur = create_kv_field_option(&conn, status.id, "Libur").unwrap();
        let platform = create_kv_field_scoped(&conn, "Platform", "multioption", "channel").unwrap();
        create_kv_field_option(&conn, platform.id, "Shopee").unwrap();
        create_kv_field_option(&conn, platform.id, "TikTok").unwrap();
        let label_channel = create_kv_field_scoped(&conn, "Label Channel", "label", "channel").unwrap();
        create_kv_field_option(&conn, label_channel.id, "promo").unwrap();
        create_kv_field_option(&conn, label_channel.id, "vip").unwrap();

        assert!(!bank.show_in_filter);
        assert!(!saldo.show_in_filter);
        assert!(!tanggal.show_in_filter);
        assert!(!waktu.show_in_filter);
        assert!(tags.show_in_filter);
        assert!(status.show_in_filter);
        assert!(platform.show_in_filter);
        assert!(label_channel.show_in_filter);
        assert!(create_kv_field_scoped(&conn, "Invalid", "str", "invalid").is_err());
        assert!(delete_kv_field(&conn, channel_name.id).is_err());

        let row1 = add_channel_row(&conn, "p1").unwrap();
        assert_eq!(channel_cell_value(&row1, channel_name.id), "Channel 1");
        let row2 = add_channel_row(&conn, "p1").unwrap();
        assert_eq!(channel_cell_value(&row2, channel_name.id), "Channel 2");
        delete_channel_row(&conn, row2.id).unwrap();
        assert!(add_channel_row(&conn, "missing").is_err());
        assert!(delete_channel_row(&conn, 99999).is_err());

        set_channel_cell(&conn, row1.id, channel_name.id, "Utama").unwrap();
        set_channel_cell(&conn, row1.id, bank.id, " BCA ").unwrap();
        set_channel_cell(&conn, row1.id, saldo.id, "12.5").unwrap();
        assert!(set_channel_cell(&conn, row1.id, saldo.id, "abc").is_err());
        set_channel_cell(&conn, row1.id, tanggal.id, "2026-12-17").unwrap();
        assert!(set_channel_cell(&conn, row1.id, tanggal.id, "2026-02-30").is_err());
        set_channel_cell(&conn, row1.id, waktu.id, "2026-12-17T10:30").unwrap();
        assert!(set_channel_cell(&conn, row1.id, waktu.id, "kemarin").is_err());
        set_channel_cell(&conn, row1.id, status.id, "aktif").unwrap();
        assert!(set_channel_cell(&conn, row1.id, status.id, "Unknown").is_err());
        set_channel_cell(
            &conn,
            row1.id,
            platform.id,
            "[\"Shopee\",\"TikTok\",\"Shopee\"]",
        )
        .unwrap();
        assert!(set_channel_cell(&conn, row1.id, platform.id, "[\"Unknown\"]").is_err());
        set_channel_cell(&conn, row1.id, label_channel.id, "[\"promo\"]").unwrap();
        set_channel_cell(&conn, row1.id, tags.id, " promo, vip, promo ").unwrap();
        assert!(set_channel_cell(&conn, row1.id, 99999, "x").is_err());
        assert!(set_channel_cell(&conn, 99999, bank.id, "x").is_err());

        let profile_field = find_field(&fields, "Pengelola").id;
        assert!(set_channel_cell(&conn, row1.id, profile_field, "[]").is_err());
        assert!(set_profile_field_value(&conn, "p1", status.id, "Aktif").is_err());

        let detail = get_profile(&conn, "p1").unwrap();
        assert_eq!(detail.fields.len(), 1);
        assert!(!detail.fields.iter().any(|f| f.name == "Bank"));
        assert_eq!(detail.channel_fields[0].name, "Nama Channel");
        assert_eq!(detail.channel_fields.len(), 9);
        assert_eq!(detail.channel_rows.len(), 1);
        let saved = &detail.channel_rows[0];
        assert_eq!(channel_cell_value(saved, channel_name.id), "Utama");
        assert_eq!(channel_cell_value(saved, bank.id), "BCA");
        assert_eq!(channel_cell_value(saved, saldo.id), "12.5");
        assert_eq!(channel_cell_value(saved, tanggal.id), "2026-12-17");
        assert_eq!(channel_cell_value(saved, waktu.id), "2026-12-17T10:30");
        assert_eq!(channel_cell_value(saved, status.id), "Aktif");
        assert_eq!(channel_cell_value(saved, tags.id), "promo, vip");
        let multi_names: Vec<String> =
            serde_json::from_str(&channel_cell_value(saved, platform.id)).unwrap();
        assert_eq!(multi_names, vec!["Shopee", "TikTok"]);
        assert_eq!(channel_cell_value(saved, label_channel.id), "[\"promo\"]");

        assert!(get_profile(&conn, "p2").unwrap().channel_rows.is_empty());

        rename_kv_field(&conn, bank.id, "Nama Bank").unwrap();
        assert!(rename_kv_field(&conn, saldo.id, "Nama Bank").is_err());
        assert!(get_profile(&conn, "p1")
            .unwrap()
            .channel_fields
            .iter()
            .any(|f| f.name == "Nama Bank"));

        delete_kv_field(&conn, saldo.id).unwrap();
        let detail = get_profile(&conn, "p1").unwrap();
        assert_eq!(detail.channel_fields.len(), 8);
        assert_eq!(detail.channel_rows[0].attributes.len(), 8);
        assert_eq!(channel_cell_value(&detail.channel_rows[0], bank.id), "BCA");
        assert!(set_channel_cell(&conn, row1.id, saldo.id, "1").is_err());

        delete_kv_field_option(&conn, aktif.id).unwrap();
        let detail = get_profile(&conn, "p1").unwrap();
        assert_eq!(channel_cell_value(&detail.channel_rows[0], status.id), "");

        delete_kv_field(&conn, platform.id).unwrap();
        let detail = get_profile(&conn, "p1").unwrap();
        assert!(!detail.channel_fields.iter().any(|f| f.name == "Platform"));
        assert!(set_channel_cell(&conn, row1.id, platform.id, "[\"Shopee\"]").is_err());

        delete_channel_row(&conn, row1.id).unwrap();
        assert!(get_profile(&conn, "p1").unwrap().channel_rows.is_empty());

        delete_profile(&conn, "p1").unwrap();
        assert_eq!(list_kv_fields_for_scope(&conn, Some("channel")).unwrap().len(), 7);
        assert!(get_profile(&conn, "p2").unwrap().channel_rows.is_empty());
    }

    #[test]
    fn filter_facets_and_search() {
        let mut conn = make_conn();
        insert_sample(&mut conn);

        let fields = list_kv_fields(&conn).unwrap();
        let pengelola = find_field(&fields, "Pengelola");
        let platform = find_field(&fields, "Platform");
        let tags = find_field(&fields, "Tags");
        let label = find_field(&fields, "Label");
        let status = find_field(&fields, "status");
        let phone = find_field(&fields, "phone");
        let channel_status = find_field(&fields, "Status Channel");
        let channel_jenis = find_field(&fields, "Jenis Konten");
        let channel_tags = find_field(&fields, "Tags Channel");
        let channel_bank = find_field(&fields, "Bank");

        let facets = list_filter_facets(&conn).unwrap();
        assert_eq!(facet_count(&facets, "Platform", "Shopee"), 2);
        assert_eq!(facet_count(&facets, "Platform", "TikTok"), 1);
        assert_eq!(facet_count(&facets, "Pengelola", "Budi"), 2);
        assert_eq!(facet_count(&facets, "Pengelola", "Siti"), 1);
        assert_eq!(facet_count(&facets, "Tags", "promo"), 2);
        assert_eq!(facet_count(&facets, "Tags", "vip"), 1);
        assert_eq!(facet_count(&facets, "Tags", "vip2"), 1);
        assert_eq!(facet_count(&facets, "Label", "penting"), 2);
        assert_eq!(facet_count(&facets, "Label", "rutin"), 2);
        assert_eq!(facet_count(&facets, "status", "Aktif"), 1);
        assert_eq!(facet_count(&facets, "status", "Nonaktif"), 0);
        assert!(!facets.iter().any(|facet| facet.field_id == phone.id));
        assert_eq!(facet_count(&facets, "Status Channel", "Aktif"), 3);
        assert_eq!(facet_count(&facets, "Status Channel", "Libur"), 2);
        assert_eq!(facet_count(&facets, "Jenis Konten", "Gaming"), 3);
        assert_eq!(facet_count(&facets, "Jenis Konten", "Tutorial"), 2);
        assert_eq!(facet_count(&facets, "Tags Channel", "promo"), 1);
        assert!(!facets.iter().any(|facet| facet.field_id == channel_bank.id));
        let status_facet = facets
            .iter()
            .find(|facet| facet.field_name == "Status Channel")
            .unwrap();
        assert_eq!(status_facet.scope, "channel");

        let run = |filter: ProfileFilter| {
            let mut found = ids(&list_profiles(&conn, &filter).unwrap());
            found.sort();
            found
        };
        let by_field = |field_id: i64, values: &[&str]| {
            run(ProfileFilter {
                filters: vec![FieldFilterSelection {
                    field_id,
                    values: values.iter().map(|value| value.to_string()).collect(),
                }],
                ..Default::default()
            })
        };

        assert_eq!(
            by_field(platform.id, &["Shopee", "TikTok"]),
            vec!["p-alice", "p-bob", "p-carol"]
        );
        assert_eq!(by_field(pengelola.id, &["Budi"]), vec!["p-alice", "p-bob"]);
        assert_eq!(by_field(tags.id, &["vip"]), vec!["p-alice"]);
        assert_eq!(by_field(tags.id, &["promo"]), vec!["p-alice", "p-carol"]);
        assert_eq!(by_field(label.id, &["penting"]), vec!["p-alice", "p-carol"]);
        assert_eq!(by_field(status.id, &["Aktif"]), vec!["p-bob"]);
        assert_eq!(by_field(status.id, &["aktif"]), vec!["p-bob"]);
        assert_eq!(by_field(phone.id, &["08123"]), Vec::<&str>::new());
        assert_eq!(by_field(99999, &["x"]), Vec::<&str>::new());
        assert_eq!(by_field(tags.id, &["nope"]), Vec::<&str>::new());
        assert_eq!(
            by_field(channel_status.id, &["Aktif"]),
            vec!["p-alice", "p-bob", "p-carol"]
        );
        assert_eq!(
            by_field(channel_status.id, &["Aktif", "Libur"]),
            vec!["p-alice", "p-bob", "p-carol"]
        );
        assert_eq!(
            by_field(channel_jenis.id, &["Gaming"]),
            vec!["p-alice", "p-bob", "p-carol"]
        );
        assert_eq!(by_field(channel_tags.id, &["promo"]), vec!["p-alice"]);
        assert_eq!(by_field(channel_bank.id, &["BCA"]), Vec::<&str>::new());

        let cross = run(ProfileFilter {
            filters: vec![
                FieldFilterSelection {
                    field_id: pengelola.id,
                    values: vec!["Budi".to_string()],
                },
                FieldFilterSelection {
                    field_id: platform.id,
                    values: vec!["Shopee".to_string()],
                },
            ],
            ..Default::default()
        });
        assert_eq!(cross, vec!["p-alice"]);

        let tags_and_label = run(ProfileFilter {
            filters: vec![
                FieldFilterSelection {
                    field_id: label.id,
                    values: vec!["penting".to_string()],
                },
                FieldFilterSelection {
                    field_id: tags.id,
                    values: vec!["promo".to_string()],
                },
            ],
            ..Default::default()
        });
        assert_eq!(tags_and_label, vec!["p-alice", "p-carol"]);

        let same_channel_row = run(ProfileFilter {
            filters: vec![
                FieldFilterSelection {
                    field_id: channel_status.id,
                    values: vec!["Aktif".to_string()],
                },
                FieldFilterSelection {
                    field_id: channel_jenis.id,
                    values: vec!["Gaming".to_string()],
                },
            ],
            ..Default::default()
        });
        assert_eq!(same_channel_row, vec!["p-alice", "p-bob"]);

        let cross_scope = run(ProfileFilter {
            filters: vec![
                FieldFilterSelection {
                    field_id: pengelola.id,
                    values: vec!["Budi".to_string()],
                },
                FieldFilterSelection {
                    field_id: channel_status.id,
                    values: vec!["Libur".to_string()],
                },
            ],
            ..Default::default()
        });
        assert_eq!(cross_scope, vec!["p-bob"]);

        let search = |query: &str| {
            run(ProfileFilter {
                query: Some(query.to_string()),
                ..Default::default()
            })
        };
        assert_eq!(search(""), vec!["p-alice", "p-bob", "p-carol"]);
        assert_eq!(search("alice"), vec!["p-alice"]);
        assert_eq!(search("gmail.com"), vec!["p-alice", "p-bob", "p-carol"]);
        assert_eq!(search("Budi"), vec!["p-alice", "p-bob"]);
        assert_eq!(search("Shopee"), vec!["p-alice", "p-carol"]);
        assert_eq!(search("Platform"), vec!["p-alice", "p-bob", "p-carol"]);
        assert_eq!(search("promo"), vec!["p-alice", "p-carol"]);
        assert_eq!(search("08123"), vec!["p-carol"]);
        assert_eq!(search("Aktif"), vec!["p-alice", "p-bob", "p-carol"]);
        assert_eq!(search("BCA"), vec!["p-bob"]);
        assert_eq!(search("Utama"), vec!["p-bob"]);
        assert_eq!(search("Bank"), vec!["p-bob"]);
        assert_eq!(search("Status Channel"), vec!["p-alice", "p-bob", "p-carol"]);
        assert_eq!(search("Alice 1"), vec!["p-alice"]);
        assert_eq!(search("Rekening"), Vec::<&str>::new());
        assert_eq!(search("Master Channel"), Vec::<&str>::new());
        assert_eq!(search("alice Budi"), vec!["p-alice"]);
        assert_eq!(search("alice Nonaktif"), Vec::<&str>::new());
        assert_eq!(search("nope"), Vec::<&str>::new());
        assert_eq!(search("100%"), Vec::<&str>::new());

        let combined = run(ProfileFilter {
            query: Some("08123".to_string()),
            filters: vec![FieldFilterSelection {
                field_id: platform.id,
                values: vec!["Shopee".to_string()],
            }],
        });
        assert_eq!(combined, vec!["p-carol"]);
    }

    #[test]
    fn search_matches_channel_name_and_url_from_channel_row() {
        let conn = make_conn();
        insert_profile(&conn, "p1", "Profil Satu", Some("satu@example.com"), None, "profiles/p1")
            .unwrap();
        insert_profile(&conn, "p2", "Profil Dua", Some("dua@example.com"), None, "profiles/p2")
            .unwrap();
        let row = add_channel_row(&conn, "p1").unwrap();
        conn.execute(
            "DELETE FROM channel_row_values WHERE row_id = ?1",
            params![row.id],
        )
        .unwrap();
        conn.execute(
            "UPDATE channel_rows SET name = 'Channel Bisnis', url = 'https://contoh.id/unik' WHERE id = ?1",
            params![row.id],
        )
        .unwrap();
        let search = |query: &str| {
            let mut out = ids(&list_profiles(
                &conn,
                &ProfileFilter {
                    query: Some(query.to_string()),
                    ..Default::default()
                },
            )
            .unwrap());
            out.sort();
            out
        };
        assert_eq!(search("Bisnis"), vec!["p1"]);
        assert_eq!(search("contoh.id"), vec!["p1"]);
        assert_eq!(search("Channel Bisnis"), vec!["p1"]);
    }

    #[test]
    fn channel_filters_profile_facets_and_row_semantics() {
        let conn = make_conn();
        insert_profile(&conn, "p1", "One", None, None, "profiles/p1").unwrap();
        insert_profile(&conn, "p2", "Two", None, None, "profiles/p2").unwrap();
        insert_profile(&conn, "p3", "Three", None, None, "profiles/p3").unwrap();
        let fields = list_kv_fields(&conn).unwrap();
        let pengelola = find_field(&fields, "Pengelola").clone();
        create_kv_field_option(&conn, pengelola.id, "Budi").unwrap();
        create_kv_field_option(&conn, pengelola.id, "Siti").unwrap();
        set_profile_field_value(&conn, "p1", pengelola.id, "[\"Budi\"]").unwrap();
        set_profile_field_value(&conn, "p2", pengelola.id, "[\"Siti\"]").unwrap();

        let status = create_kv_field_scoped(&conn, "Status Channel", "option", "channel").unwrap();
        create_kv_field_option(&conn, status.id, "Aktif").unwrap();
        create_kv_field_option(&conn, status.id, "Nonaktif").unwrap();
        let jenis = create_kv_field_scoped(&conn, "Jenis Konten", "multioption", "channel").unwrap();
        create_kv_field_option(&conn, jenis.id, "Gaming").unwrap();
        create_kv_field_option(&conn, jenis.id, "Tutorial").unwrap();
        let channel_tags = create_kv_field_scoped(&conn, "Tags Channel", "tags", "channel").unwrap();
        let kota = create_kv_field_scoped(&conn, "Kota Channel", "str", "channel").unwrap();
        assert!(status.show_in_filter);
        assert!(jenis.show_in_filter);
        assert!(channel_tags.show_in_filter);
        assert!(!kota.show_in_filter);

        let row1 = add_channel_row(&conn, "p1").unwrap();
        set_channel_cell(&conn, row1.id, status.id, "Aktif").unwrap();
        set_channel_cell(&conn, row1.id, jenis.id, "[\"Gaming\"]").unwrap();
        set_channel_cell(&conn, row1.id, channel_tags.id, "promo, vip").unwrap();
        set_channel_cell(&conn, row1.id, kota.id, "Jakarta").unwrap();
        let row2 = add_channel_row(&conn, "p1").unwrap();
        set_channel_cell(&conn, row2.id, status.id, "Nonaktif").unwrap();
        set_channel_cell(&conn, row2.id, jenis.id, "[\"Tutorial\"]").unwrap();
        set_channel_cell(&conn, row2.id, kota.id, "Bandung").unwrap();

        let p2row = add_channel_row(&conn, "p2").unwrap();
        set_channel_cell(&conn, p2row.id, status.id, "Aktif").unwrap();
        set_channel_cell(&conn, p2row.id, jenis.id, "[\"Tutorial\"]").unwrap();
        set_channel_cell(&conn, p2row.id, kota.id, "Jakarta").unwrap();

        let p3row = add_channel_row(&conn, "p3").unwrap();
        set_channel_cell(&conn, p3row.id, status.id, "Nonaktif").unwrap();
        set_channel_cell(&conn, p3row.id, jenis.id, "[\"Gaming\"]").unwrap();
        set_channel_cell(&conn, p3row.id, kota.id, "Bogor").unwrap();

        let facets = list_filter_facets(&conn).unwrap();
        assert_eq!(facet_count(&facets, "Status Channel", "Aktif"), 2);
        assert_eq!(facet_count(&facets, "Status Channel", "Nonaktif"), 2);
        assert_eq!(facet_count(&facets, "Jenis Konten", "Gaming"), 2);
        assert_eq!(facet_count(&facets, "Jenis Konten", "Tutorial"), 2);
        assert_eq!(facet_count(&facets, "Tags Channel", "promo"), 1);
        assert!(!facets.iter().any(|facet| facet.field_id == kota.id));

        let run = |filters: Vec<FieldFilterSelection>| {
            let mut found = ids(&list_profiles(
                &conn,
                &ProfileFilter {
                    filters,
                    ..Default::default()
                },
            )
            .unwrap());
            found.sort();
            found
        };
        assert_eq!(
            run(vec![FieldFilterSelection {
                field_id: status.id,
                values: vec!["Aktif".to_string()],
            }]),
            vec!["p1", "p2"]
        );
        assert_eq!(
            run(vec![FieldFilterSelection {
                field_id: status.id,
                values: vec!["Aktif".to_string(), "Nonaktif".to_string()],
            }]),
            vec!["p1", "p2", "p3"]
        );
        assert_eq!(
            run(vec![
                FieldFilterSelection {
                    field_id: status.id,
                    values: vec!["Aktif".to_string()],
                },
                FieldFilterSelection {
                    field_id: jenis.id,
                    values: vec!["Gaming".to_string()],
                },
            ]),
            vec!["p1"]
        );
        assert_eq!(
            run(vec![
                FieldFilterSelection {
                    field_id: pengelola.id,
                    values: vec!["Budi".to_string()],
                },
                FieldFilterSelection {
                    field_id: status.id,
                    values: vec!["Aktif".to_string()],
                },
            ]),
            vec!["p1"]
        );
        assert_eq!(
            run(vec![FieldFilterSelection {
                field_id: channel_tags.id,
                values: vec!["vip".to_string()],
            }]),
            vec!["p1"]
        );

        set_kv_field_show_in_filter(&conn, kota.id, true).unwrap();
        let facets = list_filter_facets(&conn).unwrap();
        assert_eq!(facet_count(&facets, "Kota Channel", "Jakarta"), 2);
        assert_eq!(facet_count(&facets, "Kota Channel", "Bandung"), 1);
        assert_eq!(facet_count(&facets, "Kota Channel", "Bogor"), 1);
        assert_eq!(
            run(vec![FieldFilterSelection {
                field_id: kota.id,
                values: vec!["jakarta".to_string()],
            }]),
            vec!["p1", "p2"]
        );

        set_kv_field_show_in_filter(&conn, status.id, false).unwrap();
        let facets = list_filter_facets(&conn).unwrap();
        assert!(!facets.iter().any(|facet| facet.field_id == status.id));
        assert!(run(vec![FieldFilterSelection {
            field_id: status.id,
            values: vec!["Aktif".to_string()],
        }])
        .is_empty());
    }

    #[test]
    fn migrates_legacy_master_channel_to_channel_attributes() {
        let conn = make_conn();
        insert_profile(&conn, "p1", "A", None, None, "profiles/p1").unwrap();
        insert_profile(&conn, "p2", "B", None, None, "profiles/p2").unwrap();
        let platform = create_kv_field_scoped(&conn, "Platform", "multioption", "channel").unwrap();
        create_kv_field_option(&conn, platform.id, "Shopee").unwrap();
        create_kv_field_option(&conn, platform.id, "TikTok").unwrap();
        conn.execute(
            "UPDATE kv_fields SET show_in_filter = 0 WHERE scope = 'channel' AND builtin_key IS NULL",
            [],
        )
        .unwrap();

        conn.execute_batch(
            "CREATE TABLE custom_tables (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL COLLATE NOCASE UNIQUE,
                layout TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );
            CREATE TABLE custom_table_columns (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                table_id INTEGER NOT NULL REFERENCES custom_tables(id) ON DELETE CASCADE,
                name TEXT NOT NULL COLLATE NOCASE,
                value_type TEXT NOT NULL,
                options_source_field_id INTEGER REFERENCES kv_fields(id) ON DELETE SET NULL,
                position INTEGER NOT NULL DEFAULT 0,
                UNIQUE (table_id, name)
            );
            CREATE TABLE custom_table_rows (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                table_id INTEGER NOT NULL REFERENCES custom_tables(id) ON DELETE CASCADE,
                profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
                row_key TEXT NOT NULL DEFAULT '',
                position INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE custom_table_cells (
                row_id INTEGER NOT NULL REFERENCES custom_table_rows(id) ON DELETE CASCADE,
                column_id INTEGER NOT NULL REFERENCES custom_table_columns(id) ON DELETE CASCADE,
                value TEXT NOT NULL DEFAULT '',
                PRIMARY KEY (row_id, column_id)
            );",
        )
        .unwrap();
        conn.execute(
            "INSERT INTO custom_tables (id, name, layout, created_at) VALUES (1, 'Kosong', 'grid', 1)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO custom_tables (id, name, layout, created_at) VALUES (2, 'Banyak', 'grid', 2)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO custom_table_columns (id, table_id, name, value_type, options_source_field_id, position)
             VALUES (10, 2, 'Bank', 'str', NULL, 0),
                    (11, 2, 'Platform', 'multioption', ?1, 1),
                    (12, 2, 'Pilihan', 'option', ?1, 2)",
            params![platform.id],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO custom_table_rows (id, table_id, profile_id, row_key, position)
             VALUES (100, 2, 'p1', 'Utama', 0),
                    (101, 2, 'p1', '', 1),
                    (102, 2, 'p2', 'Satu', 0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO custom_table_cells (row_id, column_id, value)
             VALUES (100, 10, 'BCA'),
                    (100, 11, '[\"Shopee\"]'),
                    (100, 12, 'TikTok'),
                    (102, 10, 'BRI')",
            [],
        )
        .unwrap();

        init_schema(&conn).unwrap();
        init_schema(&conn).unwrap();

        for legacy in [
            "custom_tables",
            "custom_table_columns",
            "custom_table_rows",
            "custom_table_cells",
        ] {
            assert!(!table_exists(&conn, legacy).unwrap(), "{} should be gone", legacy);
        }

        let channel_fields = list_kv_fields_for_scope(&conn, Some("channel")).unwrap();
        let bank = find_field(&channel_fields, "Bank");
        assert_eq!(bank.field_type, "str");
        assert!(!bank.show_in_filter);
        let migrated_platform = find_field(&channel_fields, "Platform");
        assert_eq!(migrated_platform.id, platform.id);
        assert!(migrated_platform.show_in_filter);
        assert_eq!(migrated_platform.options.len(), 2);
        let pilihan = find_field(&channel_fields, "Pilihan");
        assert_eq!(pilihan.field_type, "option");
        assert!(pilihan.show_in_filter);
        let pilihan_options: Vec<String> = pilihan
            .options
            .iter()
            .map(|option| option.name.clone())
            .collect();
        assert_eq!(pilihan_options, vec!["Shopee", "TikTok"]);
        assert!(channel_fields.iter().any(|field| field.name == "Nama Channel" && field.is_builtin));

        let detail = get_profile(&conn, "p1").unwrap();
        assert_eq!(detail.channel_rows.len(), 2);
        let row1 = &detail.channel_rows[0];
        let row2 = &detail.channel_rows[1];
        assert_eq!(channel_cell_value(row1, find_channel_field(&detail, "Nama Channel").id), "Utama");
        assert_eq!(channel_cell_value(row1, bank.id), "BCA");
        let plats: Vec<String> =
            serde_json::from_str(&channel_cell_value(row1, migrated_platform.id)).unwrap();
        assert_eq!(plats, vec!["Shopee"]);
        assert_eq!(channel_cell_value(row1, pilihan.id), "TikTok");
        assert_eq!(channel_cell_value(row2, find_channel_field(&detail, "Nama Channel").id), "Channel 2");

        let p2 = get_profile(&conn, "p2").unwrap();
        assert_eq!(p2.channel_rows.len(), 1);
        assert_eq!(channel_cell_value(&p2.channel_rows[0], bank.id), "BRI");
        let fields_after = list_kv_fields(&conn).unwrap();
        assert_eq!(
            fields_after
                .iter()
                .filter(|field| field.scope == "channel")
                .count(),
            channel_fields.len()
        );
    }

    #[test]
    fn show_in_filter_controls_facets_and_filtering() {
        let conn = make_conn();
        let fields = list_kv_fields(&conn).unwrap();
        let pengelola = find_field(&fields, "Pengelola");
        let label = create_kv_field(&conn, "Label", "label").unwrap();
        assert!(pengelola.show_in_filter);
        assert!(label.show_in_filter);

        let platform = create_kv_field(&conn, "Platform", "multioption").unwrap();
        assert!(platform.show_in_filter);
        let kota = create_kv_field(&conn, "kota", "str").unwrap();
        assert!(!kota.show_in_filter);
        let tgl = create_kv_field(&conn, "tgl", "date").unwrap();
        assert!(!tgl.show_in_filter);

        insert_profile(&conn, "p1", "A", None, None, "profiles/p1").unwrap();
        insert_profile(&conn, "p2", "B", None, None, "profiles/p2").unwrap();
        set_profile_field_value(&conn, "p1", kota.id, "Jakarta").unwrap();
        set_profile_field_value(&conn, "p2", kota.id, "jakarta").unwrap();
        set_profile_field_value(&conn, "p1", tgl.id, "2026-01-02").unwrap();

        let facets = list_filter_facets(&conn).unwrap();
        assert!(!facets.iter().any(|facet| facet.field_id == kota.id));
        assert!(!facets.iter().any(|facet| facet.field_id == tgl.id));

        let disabled_filter = list_profiles(
            &conn,
            &ProfileFilter {
                filters: vec![FieldFilterSelection {
                    field_id: kota.id,
                    values: vec!["Jakarta".to_string()],
                }],
                ..Default::default()
            },
        )
        .unwrap();
        assert!(disabled_filter.is_empty());

        set_kv_field_show_in_filter(&conn, kota.id, true).unwrap();
        set_kv_field_show_in_filter(&conn, tgl.id, true).unwrap();
        let fields = list_kv_fields(&conn).unwrap();
        assert!(find_field(&fields, "kota").show_in_filter);
        assert!(find_field(&fields, "tgl").show_in_filter);

        let facets = list_filter_facets(&conn).unwrap();
        assert_eq!(facet_count(&facets, "kota", "Jakarta"), 2);
        assert_eq!(facet_count(&facets, "tgl", "2026-01-02"), 1);

        let run = |field_id: i64, value: &str| {
            let mut found = ids(
                &list_profiles(
                    &conn,
                    &ProfileFilter {
                        filters: vec![FieldFilterSelection {
                            field_id,
                            values: vec![value.to_string()],
                        }],
                        ..Default::default()
                    },
                )
                .unwrap(),
            );
            found.sort();
            found
        };
        assert_eq!(run(kota.id, "Jakarta"), vec!["p1", "p2"]);
        assert_eq!(run(kota.id, "jakarta"), vec!["p1", "p2"]);
        assert_eq!(run(tgl.id, "2026-01-02"), vec!["p1"]);
        assert_eq!(run(tgl.id, "2026-01-03"), Vec::<&str>::new());

        set_kv_field_show_in_filter(&conn, kota.id, false).unwrap();
        let facets = list_filter_facets(&conn).unwrap();
        assert!(!facets.iter().any(|facet| facet.field_id == kota.id));
        assert!(run(kota.id, "Jakarta").is_empty());
        assert!(set_kv_field_show_in_filter(&conn, 99999, true).is_err());
    }

    #[test]
    fn show_in_card_fields_in_profile_summary() {
        let conn = make_conn();
        let label = create_kv_field(&conn, "Label", "label").unwrap();
        create_kv_field_option(&conn, label.id, "penting").unwrap();
        create_kv_field_option(&conn, label.id, "vip").unwrap();

        let status = create_kv_field(&conn, "Status", "option").unwrap();
        create_kv_field_option(&conn, status.id, "Aktif").unwrap();
        create_kv_field_option(&conn, status.id, "Nonaktif").unwrap();
        let platform = create_kv_field(&conn, "Platform", "multioption").unwrap();
        create_kv_field_option(&conn, platform.id, "Shopee").unwrap();
        create_kv_field_option(&conn, platform.id, "TikTok").unwrap();
        let tags = create_kv_field(&conn, "Tags", "tags").unwrap();
        let kota = create_kv_field(&conn, "kota", "str").unwrap();

        insert_profile(&conn, "p1", "A", None, None, "profiles/p1").unwrap();
        insert_profile(&conn, "p2", "B", None, None, "profiles/p2").unwrap();
        set_profile_field_value(&conn, "p1", status.id, "Aktif").unwrap();
        set_profile_field_value(&conn, "p1", platform.id, "[\"Shopee\",\"TikTok\"]").unwrap();
        set_profile_field_value(&conn, "p1", tags.id, "promo, vip").unwrap();
        set_profile_field_value(&conn, "p1", kota.id, "Jakarta").unwrap();
        set_profile_field_value(&conn, "p1", label.id, "[\"penting\",\"vip\"]").unwrap();
        set_profile_field_value(&conn, "p2", status.id, "Nonaktif").unwrap();

        let summaries = list_profiles(&conn, &ProfileFilter::default()).unwrap();
        assert!(summaries.iter().all(|profile| profile.card_fields.is_empty()));

        for field_id in [status.id, platform.id, tags.id, kota.id, label.id] {
            set_kv_field_show_in_card(&conn, field_id, true).unwrap();
        }
        let fields = list_kv_fields(&conn).unwrap();
        assert!(fields.iter().filter(|f| f.show_in_card).count() == 5);

        let summaries = list_profiles(&conn, &ProfileFilter::default()).unwrap();
        let p1 = summaries.iter().find(|p| p.id == "p1").unwrap();
        assert_eq!(p1.card_fields.len(), 5);
        let card_value = |name: &str| {
            p1.card_fields
                .iter()
                .find(|field| field.name == name)
                .map(|field| field.value.clone())
                .unwrap_or_default()
        };
        assert_eq!(card_value("Status"), "Aktif");
        assert_eq!(card_value("Platform"), "Shopee, TikTok");
        assert_eq!(card_value("Tags"), "promo, vip");
        assert_eq!(card_value("kota"), "Jakarta");
        assert_eq!(card_value("Label"), "penting, vip");

        let p2 = summaries.iter().find(|p| p.id == "p2").unwrap();
        assert_eq!(p2.card_fields.len(), 1);
        assert_eq!(p2.card_fields[0].name, "Status");
        assert_eq!(p2.card_fields[0].value, "Nonaktif");

        let summary = get_profile_summary(&conn, "p1").unwrap().unwrap();
        assert_eq!(summary.card_fields.len(), 5);

        set_kv_field_show_in_card(&conn, status.id, false).unwrap();
        let summaries = list_profiles(&conn, &ProfileFilter::default()).unwrap();
        let p1 = summaries.iter().find(|p| p.id == "p1").unwrap();
        assert!(!p1.card_fields.iter().any(|field| field.name == "Status"));
        assert!(get_profile_summary(&conn, "p2").unwrap().unwrap().card_fields.is_empty());
        assert!(set_kv_field_show_in_card(&conn, 99999, true).is_err());
    }

    #[test]
    fn migrates_label_values_and_creates_options() {
        let conn = make_conn();
        insert_profile(&conn, "p1", "A", None, None, "profiles/p1").unwrap();
        let label = create_kv_field(&conn, "Label", "label").unwrap();
        conn.execute(
            "INSERT INTO profile_field_values (profile_id, field_id, value)
             VALUES (?1, ?2, ?3)",
            params!["p1", label.id, "promo, vip, promo"],
        )
        .unwrap();

        init_schema(&conn).unwrap();
        init_schema(&conn).unwrap();

        let fields = list_kv_fields(&conn).unwrap();
        let label = find_field(&fields, "Label");
        assert!(!label.is_builtin);
        assert_eq!(label.options.len(), 2);
        assert!(label.options.iter().any(|option| option.name == "promo"));
        assert!(label.options.iter().any(|option| option.name == "vip"));
        let detail = get_profile(&conn, "p1").unwrap();
        let names: Vec<String> =
            serde_json::from_str(&field_value(&detail, label.id)).unwrap();
        assert_eq!(names, vec!["promo", "vip"]);
        let facets = list_filter_facets(&conn).unwrap();
        assert_eq!(facet_count(&facets, "Label", "promo"), 1);
        assert_eq!(facet_count(&facets, "Label", "vip"), 1);
    }

    #[test]
    fn purges_cloud_profiles_without_local_folder_only() {
        let conn = Connection::open_in_memory().unwrap();
        init_schema(&conn).unwrap();
        let root = std::env::temp_dir().join(format!("swaloka-purge-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(root.join("profiles/p1/Default")).unwrap();
        insert_profile(&conn, "p1", "Cloud With Folder", None, None, "profiles/p1").unwrap();
        insert_profile(&conn, "p2", "Cloud No Data Dir", None, None, "").unwrap();
        insert_profile(&conn, "p3", "Cloud Missing Folder", None, None, "profiles/p3").unwrap();
        insert_profile(&conn, "p4", "Local With Folder", None, None, "profiles/p1").unwrap();
        conn.execute_batch(
            "UPDATE profiles SET cloud_profile_id = 'cloud-1' WHERE id = 'p1';
             UPDATE profiles SET cloud_profile_id = 'cloud-2' WHERE id = 'p2';
             UPDATE profiles SET cloud_profile_id = 'cloud-3' WHERE id = 'p3';",
        )
        .unwrap();
        let removed = purge_cloud_profiles_without_folder(&conn, &root).unwrap();
        assert_eq!(removed, 2);
        let remaining: Vec<String> = {
            let mut stmt = conn.prepare("SELECT id FROM profiles ORDER BY id").unwrap();
            stmt.query_map([], |row| row.get(0))
                .unwrap()
                .map(|row| row.unwrap())
                .collect()
        };
        assert_eq!(remaining, vec!["p1".to_string(), "p4".to_string()]);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn migrates_legacy_schema_and_is_idempotent() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE profiles (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                email TEXT,
                source_dir TEXT,
                data_dir TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                last_launched_at INTEGER
            );
            CREATE TABLE labels (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL COLLATE NOCASE UNIQUE
            );
            CREATE TABLE profile_labels (
                profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
                label_id INTEGER NOT NULL REFERENCES labels(id) ON DELETE CASCADE,
                PRIMARY KEY (profile_id, label_id)
            );
            CREATE TABLE groups (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL COLLATE NOCASE UNIQUE,
                created_at INTEGER NOT NULL
            );
            CREATE TABLE group_items (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                group_id INTEGER NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
                name TEXT NOT NULL COLLATE NOCASE,
                UNIQUE (group_id, name)
            );
            CREATE TABLE profile_group_items (
                profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
                item_id INTEGER NOT NULL REFERENCES group_items(id) ON DELETE CASCADE,
                PRIMARY KEY (profile_id, item_id)
            );
            CREATE TABLE profile_kv (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
                key TEXT NOT NULL,
                value TEXT NOT NULL
            );
            CREATE TABLE profile_table_columns (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
                name TEXT NOT NULL,
                position INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE profile_table_rows (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
                position INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE profile_table_cells (
                row_id INTEGER NOT NULL REFERENCES profile_table_rows(id) ON DELETE CASCADE,
                column_id INTEGER NOT NULL REFERENCES profile_table_columns(id) ON DELETE CASCADE,
                value TEXT NOT NULL DEFAULT '',
                PRIMARY KEY (row_id, column_id)
            );
            INSERT INTO profiles VALUES ('p1', 'A', NULL, NULL, 'profiles/p1', 1, NULL);
            INSERT INTO profiles VALUES ('p2', 'B', NULL, NULL, 'profiles/p2', 1, NULL);
            INSERT INTO labels (id, name) VALUES (1, 'client-a');
            INSERT INTO profile_labels VALUES ('p1', 1);
            INSERT INTO groups VALUES (1, 'Users', 1);
            INSERT INTO group_items (id, group_id, name) VALUES (1, 1, 'User A');
            INSERT INTO profile_group_items VALUES ('p1', 1);
            INSERT INTO profile_kv (profile_id, key, value) VALUES ('p1', 'phone', '08123');
            INSERT INTO profile_kv (profile_id, key, value) VALUES ('p2', 'phone', '08999');
            INSERT INTO profile_kv (profile_id, key, value) VALUES ('p2', 'kota', 'Jakarta');
            INSERT INTO profile_table_columns VALUES (10, 'p1', 'Bank', 0);
            INSERT INTO profile_table_columns VALUES (11, 'p1', 'No Rek', 1);
            INSERT INTO profile_table_columns VALUES (12, 'p2', 'bank', 0);
            INSERT INTO profile_table_rows VALUES (1, 'p1', 0);
            INSERT INTO profile_table_rows VALUES (2, 'p2', 0);
            INSERT INTO profile_table_cells VALUES (1, 10, 'BCA');
            INSERT INTO profile_table_cells VALUES (1, 11, '123');
            INSERT INTO profile_table_cells VALUES (2, 12, 'BRI');",
        )
        .unwrap();

        init_schema(&conn).unwrap();
        init_schema(&conn).unwrap();

        for legacy in [
            "groups",
            "group_items",
            "profile_group_items",
            "filters",
            "filter_options",
            "profile_filter_options",
            "labels",
            "profile_labels",
            "profile_kv",
            "profile_table_columns",
            "legacy_labels",
            "legacy_profile_labels",
            "legacy_profile_kv",
            "legacy_profile_table_columns",
            "legacy_profile_table_cells",
            "table_columns",
            "profile_table_rows",
            "profile_table_cells",
        ] {
            assert!(!table_exists(&conn, legacy).unwrap(), "{} should be gone", legacy);
        }

        let fields = list_kv_fields(&conn).unwrap();
        assert_eq!(fields.len(), 4);
        let pengelola = find_field(&fields, "Pengelola");
        let channel_name = find_field(&fields, "Nama Channel");
        assert!(pengelola.is_builtin);
        assert_eq!(pengelola.field_type, "multioption");
        assert!(!fields.iter().any(|field| field.name == "Label"));
        assert!(channel_name.is_builtin);
        assert_eq!(channel_name.scope, "channel");
        let phone = find_field(&fields, "phone");
        let kota = find_field(&fields, "kota");
        assert_eq!(phone.field_type, "str");
        assert_eq!(kota.field_type, "str");

        let p1 = get_profile(&conn, "p1").unwrap();
        let p2 = get_profile(&conn, "p2").unwrap();
        assert_eq!(field_value(&p1, phone.id), "08123");
        assert_eq!(field_value(&p2, phone.id), "08999");
        assert_eq!(field_value(&p2, kota.id), "Jakarta");
        assert!(p1.channel_rows.is_empty());
        assert!(p2.channel_rows.is_empty());
    }

    #[test]
    fn migrates_previous_filter_and_kv_tables() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE profiles (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                email TEXT,
                source_dir TEXT,
                data_dir TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                last_launched_at INTEGER
            );
            CREATE TABLE filters (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL COLLATE NOCASE UNIQUE,
                created_at INTEGER NOT NULL,
                builtin_key TEXT
            );
            CREATE TABLE filter_options (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                filter_id INTEGER NOT NULL REFERENCES filters(id) ON DELETE CASCADE,
                name TEXT NOT NULL COLLATE NOCASE,
                UNIQUE (filter_id, name)
            );
            CREATE TABLE profile_filter_options (
                profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
                option_id INTEGER NOT NULL REFERENCES filter_options(id) ON DELETE CASCADE,
                PRIMARY KEY (profile_id, option_id)
            );
            CREATE TABLE kv_fields (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL COLLATE NOCASE UNIQUE,
                field_type TEXT NOT NULL,
                position INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE kv_field_options (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                field_id INTEGER NOT NULL REFERENCES kv_fields(id) ON DELETE CASCADE,
                name TEXT NOT NULL COLLATE NOCASE,
                position INTEGER NOT NULL DEFAULT 0,
                UNIQUE (field_id, name)
            );
            CREATE TABLE profile_field_values (
                profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
                field_id INTEGER NOT NULL REFERENCES kv_fields(id) ON DELETE CASCADE,
                value TEXT NOT NULL DEFAULT '',
                PRIMARY KEY (profile_id, field_id)
            );
            INSERT INTO profiles VALUES ('p1', 'A', NULL, NULL, 'profiles/p1', 1, NULL);
            INSERT INTO filters (id, name, created_at, builtin_key) VALUES (1, 'Platform', 1, NULL);
            INSERT INTO filter_options (id, filter_id, name) VALUES (1, 1, 'Shopee');
            INSERT INTO profile_filter_options VALUES ('p1', 1);
            INSERT INTO kv_fields (id, name, field_type, position) VALUES (1, 'Status', 'option', 0);
            INSERT INTO kv_field_options (id, field_id, name, position) VALUES (1, 1, 'Aktif', 0);
            INSERT INTO profile_field_values VALUES ('p1', 1, 'Aktif');",
        )
        .unwrap();

        init_schema(&conn).unwrap();
        init_schema(&conn).unwrap();

        for old in ["filters", "filter_options", "profile_filter_options"] {
            assert!(!table_exists(&conn, old).unwrap(), "{} should be gone", old);
        }
        let fields = list_kv_fields(&conn).unwrap();
        assert_eq!(fields.len(), 3);
        let status = find_field(&fields, "Status");
        assert_eq!(status.field_type, "option");
        assert_eq!(status.options.len(), 1);
        assert_eq!(status.options[0].name, "Aktif");
        assert!(find_field(&fields, "Pengelola").is_builtin);
        assert!(find_field(&fields, "Nama Channel").is_builtin);
        assert!(!fields.iter().any(|field| field.name == "Label"));
        assert_eq!(
            field_value(&get_profile(&conn, "p1").unwrap(), status.id),
            "Aktif"
        );
        assert!(status.show_in_filter);
        assert!(find_field(&fields, "Pengelola").show_in_filter);
    }

    #[test]
    fn attribute_scopes_separate_profile_and_channel() {
        let conn = make_conn();
        let fields = list_kv_fields(&conn).unwrap();
        let pengelola = find_field(&fields, "Pengelola");
        let channel_name = find_field(&fields, "Nama Channel");
        assert_eq!(pengelola.scope, "profile");
        assert_eq!(channel_name.scope, "channel");
        assert!(channel_name.is_builtin);

        let kota = create_kv_field(&conn, "Kota", "str").unwrap();
        assert_eq!(kota.scope, "profile");
        let status = create_kv_field_scoped(&conn, "Status Channel", "option", "channel").unwrap();
        assert_eq!(status.scope, "channel");
        assert!(status.show_in_filter);
        assert!(!status.show_in_card);
        assert!(create_kv_field_scoped(&conn, "Invalid", "str", "invalid").is_err());
        create_kv_field_option(&conn, status.id, "Aktif").unwrap();

        insert_profile(&conn, "p1", "A", None, None, "profiles/p1").unwrap();
        insert_profile(&conn, "p2", "B", None, None, "profiles/p2").unwrap();
        set_profile_field_value(&conn, "p1", kota.id, "Jakarta").unwrap();
        assert!(set_profile_field_value(&conn, "p1", status.id, "Aktif").is_err());

        let row = add_channel_row(&conn, "p1").unwrap();
        set_channel_cell(&conn, row.id, status.id, "Aktif").unwrap();

        let detail = get_profile(&conn, "p1").unwrap();
        assert!(detail.fields.iter().any(|f| f.name == "Kota"));
        assert!(!detail.fields.iter().any(|f| f.name == "Status Channel"));
        assert!(detail.channel_fields.iter().any(|f| f.name == "Status Channel"));
        assert_eq!(detail.channel_fields[0].name, "Nama Channel");
        let saved = &detail.channel_rows[0];
        assert_eq!(channel_cell_value(saved, status.id), "Aktif");
        let facets = list_filter_facets(&conn).unwrap();
        let status_facet = facets
            .iter()
            .find(|facet| facet.field_id == status.id)
            .unwrap();
        assert_eq!(status_facet.scope, "channel");
        assert_eq!(
            facet_count(&facets, "Status Channel", "Aktif"),
            1
        );

        let run = |query: &str| {
            let mut found: Vec<String> = list_profiles(
                &conn,
                &ProfileFilter {
                    query: Some(query.to_string()),
                    ..Default::default()
                },
            )
            .unwrap()
            .into_iter()
            .map(|profile| profile.id)
            .collect();
            found.sort();
            found
        };
        assert_eq!(run("Status Channel"), vec!["p1"]);
        assert_eq!(run("Jakarta"), vec!["p1"]);
        assert_eq!(run("Aktif"), vec!["p1"]);
        let by_channel_status = {
            let mut found = ids(
                &list_profiles(
                    &conn,
                    &ProfileFilter {
                        filters: vec![FieldFilterSelection {
                            field_id: status.id,
                            values: vec!["Aktif".to_string()],
                        }],
                        ..Default::default()
                    },
                )
                .unwrap(),
            );
            found.sort();
            found
        };
        assert_eq!(by_channel_status, vec!["p1"]);

        set_kv_field_scope(&conn, kota.id, "channel").unwrap();
        let detail = get_profile(&conn, "p1").unwrap();
        assert!(!detail.fields.iter().any(|f| f.name == "Kota"));
        assert!(detail.channel_fields.iter().any(|f| f.name == "Kota"));
        assert!(set_kv_field_scope(&conn, pengelola.id, "channel").is_err());
        assert!(set_kv_field_scope(&conn, channel_name.id, "profile").is_err());
        assert!(set_kv_field_scope(&conn, 99999, "channel").is_err());
        set_kv_field_scope(&conn, kota.id, "profile").unwrap();
        let detail = get_profile(&conn, "p1").unwrap();
        assert!(detail.fields.iter().any(|f| f.name == "Kota"));

        let channel_fields = list_kv_fields_for_scope(&conn, Some("channel")).unwrap();
        assert!(channel_fields.iter().all(|f| f.scope == "channel"));
        assert!(channel_fields.iter().any(|f| f.id == status.id));
        let profile_fields = list_kv_fields_for_scope(&conn, Some("profile")).unwrap();
        assert!(profile_fields.iter().all(|f| f.scope == "profile"));
        assert!(profile_fields.iter().any(|f| f.id == kota.id));
        assert!(!profile_fields.iter().any(|f| f.id == status.id));
    }

    #[test]
    fn migrates_referenced_profile_attributes_to_channel_scope() {
        let conn = make_conn();
        insert_profile(&conn, "p1", "A", None, None, "profiles/p1").unwrap();
        let kota = create_kv_field(&conn, "Kota", "str").unwrap();
        let status =
            create_kv_field_scoped(&conn, "Status Channel", "option", "channel").unwrap();
        create_kv_field_option(&conn, status.id, "Aktif").unwrap();
        conn.execute(
            "UPDATE kv_fields SET scope = 'profile' WHERE id = ?1",
            params![status.id],
        )
        .unwrap();
        conn.execute_batch(
            "CREATE TABLE custom_tables (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL COLLATE NOCASE UNIQUE,
                layout TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );
            CREATE TABLE custom_table_columns (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                table_id INTEGER NOT NULL REFERENCES custom_tables(id) ON DELETE CASCADE,
                name TEXT NOT NULL COLLATE NOCASE,
                value_type TEXT NOT NULL,
                options_source_field_id INTEGER REFERENCES kv_fields(id) ON DELETE SET NULL,
                position INTEGER NOT NULL DEFAULT 0,
                UNIQUE (table_id, name)
            );
            CREATE TABLE custom_table_rows (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                table_id INTEGER NOT NULL REFERENCES custom_tables(id) ON DELETE CASCADE,
                profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
                row_key TEXT NOT NULL DEFAULT '',
                position INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE custom_table_cells (
                row_id INTEGER NOT NULL REFERENCES custom_table_rows(id) ON DELETE CASCADE,
                column_id INTEGER NOT NULL REFERENCES custom_table_columns(id) ON DELETE CASCADE,
                value TEXT NOT NULL DEFAULT '',
                PRIMARY KEY (row_id, column_id)
            );",
        )
        .unwrap();
        conn.execute(
            "INSERT INTO custom_tables (id, name, layout, created_at) VALUES (1, 'Master Channel', 'row_key', 1)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO custom_table_columns (id, table_id, name, value_type, options_source_field_id, position)
             VALUES (10, 1, 'Status Channel', 'option', ?1, 0)",
            params![status.id],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO custom_table_rows (id, table_id, profile_id, row_key, position)
             VALUES (100, 1, 'p1', 'Utama', 0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO custom_table_cells (row_id, column_id, value) VALUES (100, 10, 'Aktif')",
            [],
        )
        .unwrap();
        conn.execute("ALTER TABLE kv_fields DROP COLUMN scope", []).unwrap();
        conn.execute(
            "UPDATE kv_fields SET show_in_filter = 1, show_in_card = 1 WHERE id = ?1",
            params![status.id],
        )
        .unwrap();

        init_schema(&conn).unwrap();
        init_schema(&conn).unwrap();

        let fields = list_kv_fields(&conn).unwrap();
        let kota_field = find_field(&fields, "Kota");
        let status_field = find_field(&fields, "Status Channel");
        assert_eq!(kota_field.scope, "profile");
        assert_eq!(status_field.scope, "channel");
        assert!(status_field.show_in_filter);
        assert!(!status_field.show_in_card);
        assert_eq!(find_field(&fields, "Pengelola").scope, "profile");
        assert_eq!(find_field(&fields, "Nama Channel").scope, "channel");
        assert!(!fields.iter().any(|field| field.name == "Label"));
        assert_eq!(kota.id, kota_field.id);

        let detail = get_profile(&conn, "p1").unwrap();
        assert!(detail.fields.iter().any(|f| f.name == "Kota"));
        assert!(!detail.fields.iter().any(|f| f.name == "Status Channel"));
        assert!(detail.channel_fields.iter().any(|f| f.name == "Status Channel"));
        assert_eq!(detail.channel_rows.len(), 1);
        let channel_name = find_channel_field(&detail, "Nama Channel");
        assert_eq!(
            channel_cell_value(&detail.channel_rows[0], channel_name.id),
            "Utama"
        );
        assert_eq!(
            channel_cell_value(&detail.channel_rows[0], status_field.id),
            "Aktif"
        );
        assert!(!table_exists(&conn, "custom_tables").unwrap());
    }

    #[test]
    fn label_is_not_builtin_and_legacy_flag_is_cleared() {
        let conn = make_conn();
        let fields = list_kv_fields(&conn).unwrap();
        assert!(fields.iter().filter(|field| field.is_builtin).count() == 2);
        assert!(!fields.iter().any(|field| field.name == "Label"));

        insert_profile(&conn, "p1", "A", None, None, "profiles/p1").unwrap();
        conn.execute(
            "INSERT INTO kv_fields
             (name, field_type, position, builtin_key, show_in_filter, show_in_card, scope)
             VALUES ('Label', 'label', 0, 'label', 1, 0, 'profile')",
            [],
        )
        .unwrap();
        let label_id = conn.last_insert_rowid();
        create_kv_field_option(&conn, label_id, "promo").unwrap();
        set_profile_field_value(&conn, "p1", label_id, "[\"promo\"]").unwrap();

        init_schema(&conn).unwrap();
        init_schema(&conn).unwrap();

        let fields = list_kv_fields(&conn).unwrap();
        let label = find_field(&fields, "Label");
        assert_eq!(label.id, label_id);
        assert!(!label.is_builtin);
        assert_eq!(label.builtin_key, None);
        assert_eq!(label.scope, "profile");
        assert_eq!(label.options.len(), 1);
        assert_eq!(label.options[0].name, "promo");
        assert_eq!(fields.iter().filter(|field| field.is_builtin).count(), 2);
        assert_eq!(
            field_value(&get_profile(&conn, "p1").unwrap(), label.id),
            "[\"promo\"]"
        );

        set_kv_field_scope(&conn, label.id, "channel").unwrap();
        assert_eq!(
            find_field(&list_kv_fields(&conn).unwrap(), "Label").scope,
            "channel"
        );
        set_kv_field_scope(&conn, label.id, "profile").unwrap();
        rename_kv_field(&conn, label.id, "Label Baru").unwrap();
        delete_kv_field(&conn, label.id).unwrap();
        assert!(!list_kv_fields(&conn).unwrap().iter().any(|field| field.id == label.id));
        assert!(!get_profile(&conn, "p1")
            .unwrap()
            .fields
            .iter()
            .any(|field| field.id == label.id));
    }
}
