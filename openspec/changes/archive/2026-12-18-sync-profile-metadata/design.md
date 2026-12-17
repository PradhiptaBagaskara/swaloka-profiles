# Design

## Backend

- `chrome.rs`:
  - `extract_sync_metadata(info, prefs)` menghasilkan `(Option<String> name, Option<String>
    email)` tanpa fallback `dir_name`: nama dari `info.name` lalu `/profile/name`; email dari
    `account_info[].email` (Chrome account login) lalu `info.user_name` lalu `/profile/name`
    yang mengandung `@`; semua hanya non-kosong.
  - `sync_profile_metadata(conn, data_root, profile_id)`: query `data_dir`, baca `Local
    State` + `Default/Preferences`; bila keduanya `None` return `Ok(false)`; panggil
    `db::update_profile_metadata`.
  - `sync_all_profile_metadata(conn, data_root)`: iterasi id profile, abaikan error file per
    profile.
  - Baca file yang hilang/JSON rusak sudah ditangani `read_json` → `None`.
- `db.rs`: `update_profile_metadata(conn, id, name, email)` hanya `UPDATE` field yang
  `Some` dan setelah trim non-kosong; perbandingan dengan nilai lama; return bool berubah.
- `commands.rs`: `list_profiles` panggil `sync_all_profile_metadata` dulu; `get_profile`
  panggil `sync_profile_metadata` sebelum `db::get_profile`. Error sync diabaikan (`let _ =`).

## Frontend

- `src/routes/+page.svelte`: `onMount` pasang listener `window.focus` → `loadProfilesNow()`
  (dan cleanup).
- `src/routes/profiles/[id]/+page.svelte`: `onMount` pasang listener `window.focus` →
  `reload()` (dan cleanup) sehingga setelah login di Chrome lalu kembali ke app detail
  langsung menampilkan email/nama terbaru.
- Data detail/profile list tetap dari backend yang sudah tersinkron.

## Test

- Test `chrome.rs` `sync_profile_metadata_only_updates_present_non_empty_values`:
  1. Buat profile `"Nama Awal"` email `random@example.com`.
  2. Kosongkan `name`/`user_name` di Local State dan `Preferences` → sync tidak mengubah DB
     (nama & email lama tetap).
  3. Isi nama Chrome + `account_info[].email = real@gmail.com` → sync mengubah keduanya.
  4. Kosongkan lagi semua nilai Chrome → sync tidak mengembalikan/menghapus nilai yang sudah
     di-set.
