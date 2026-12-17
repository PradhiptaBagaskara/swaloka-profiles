# Tasks

## 1. Setup & Konfigurasi

- [x] 1.1 Ganti identitas project (package.json, `tauri.conf.json`, `Cargo.toml`, `main.rs`), hapus plugin opener yang tidak dipakai, dan hapus halaman demo; verifikasi `npm install` sukses dan `svelte.config.js`/`vite.config.js` tetap valid.
- [x] 1.2 Tambahkan dependency `rusqlite` (feature `bundled`) dan `uuid` (feature `v4`) di `src-tauri/Cargo.toml`; verifikasi `cargo check` berhasil mengompilasi dependency.

## 2. Backend Rust

- [x] 2.1 Implementasi `config.rs` untuk parsing `--data-dir <path>` / `--data-dir=<path>`; verifikasi unit test parsing kedua bentuk dan fallback.
- [x] 2.2 Implementasi `models.rs` untuk seluruh tipe serde camelCase (AppInfo, ChromeProfileCandidate, ImportOutcome, ProfileSummary/Detail, Label, Group, GroupItem, KvEntry, Table*); verifikasi `cargo check`.
- [x] 2.3 Implementasi `db.rs` bagian skema SQLite, profile CRUD, dan `get_profile` (matriks penuh tabel + empty default); verifikasi unit test in-memory SQLite lulus.
- [x] 2.4 Implementasi `db.rs` label (create-if-missing case-insensitive, attach/detach, list dengan count) dan group/item (unique, cascade, set assignment) beserta unit test; verifikasi `cargo test db`.
- [x] 2.5 Implementasi `db.rs` single KV dan custom table (column add/rename/delete, row add/delete, cell upsert, cascade) beserta unit test; verifikasi `cargo test db`.
- [x] 2.6 Implementasi `db.rs` `list_profiles` dengan search multi-token AND lintas relasi serta filter label (OR) dan item group-aware (OR dalam group, AND antar group) beserta unit test; verifikasi `cargo test db`.
- [x] 2.7 Implementasi `chrome.rs` discovery profile + ekstraksi nama/email, copy terisolasi dengan exclusion cache/lock dan warning, rebuild `Local State` satu entri `Default` + `os_crypt`, dan launch Chrome per OS; verifikasi unit test dengan direktori temp lulus.
- [x] 2.8 Implementasi `commands.rs` dan wiring `lib.rs` (state `Arc<Mutex<Connection>>`, root data, `--data-dir`, async import via `spawn_blocking`, hapus folder sebelum hapus DB); verifikasi `cargo check` dan `cargo test`.

## 3. Frontend Svelte

- [x] 3.1 Implementasi `src/lib/types.ts` dan `src/lib/api.ts` (wrapper invoke typed sesuai `contracts/commands`); verifikasi `npm run check` lulus.
- [x] 3.2 Implementasi `+page.svelte` state utama: load profiles/labels/groups/appInfo, search debounce, filter label/item, seleksi profile, refresh setelah mutasi; verifikasi `npm run check`.
- [x] 3.3 Implementasi `Sidebar.svelte`: kelola group/item, filter item/label dengan count, info data-dir; verifikasi `npm run check` dan interaksi filter memanggil API filter.
- [x] 3.4 Implementasi `ProfileList.svelte` (menampilkan nama, Gmail, label, item group, empty state) dan `ImportModal.svelte` (deteksi, pilih, import, tampilkan warning/error); verifikasi `npm run check`.
- [x] 3.5 Implementasi `ProfileDetail.svelte`: label add/remove, assign group item, single KV add/edit/delete, custom table kolom/baris/sel, tombol launch, tombol delete dengan konfirmasi; verifikasi `npm run check` dan semua mutasi memanggil API lalu refresh.
- [x] 3.6 Styling aplikasi (`app.css`, layout master-detail, `app.html` title) dan dokumentasi README (dev, build, `--data-dir`, perilaku isolasi); verifikasi `npm run build` sukses dan perintah di README benar.

## 4. Verifikasi Integrasi

- [x] 4.1 Jalankan `cargo test`, `npm run check`, `npm run build`, dan `cargo check`; perbaiki seluruh kegagalan.
- [x] 4.2 Verifikasi alur import-isolasi end-to-end melalui test Rust dengan Chrome user-data tiruan (copy folder, `Local State` hanya `Default`, metadata DB) dan pastikan lulus.
- [x] 4.3 Jalankan `openspec validate chrome-profile-manager --strict`, tandai seluruh task selesai, lalu arsipkan change dengan `openspec archive chrome-profile-manager --yes` dan verifikasi spec utama terbentuk di `openspec/specs/`.
