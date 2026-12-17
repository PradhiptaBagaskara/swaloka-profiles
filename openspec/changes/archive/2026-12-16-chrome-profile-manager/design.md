# Design

## Context

Proyek greenfield (direktori kosong selain git). Target desktop macOS dan Windows. Motivasi dan perilaku yang diwajibkan ada di `proposal.md` dan delta spec pada `specs/`. Tidak ada kode aplikasi sebelumnya; template Tauri 2 + SvelteKit (adapter-static) sudah di-scaffold.

## Goals / Non-Goals

**Goals:**
- Isolasi Chrome benar-benar per profile melalui `user-data-dir` dan `Local State` satu entri.
- Satu sumber kebenaran metadata di SQLite yang mudah di-query untuk search/filter.
- Backend Rust melakukan semua operasi file/Chrome/DB; frontend hanya UI + IPC.
- Struktur kode modular dan teruji unit di sisi Rust.

**Non-Goals:**
- Manajemen banyak window/lokasi data bersamaan dalam satu instance.
- Dukungan browser selain Chrome dan platform selain macOS/Windows.
- Sinkronisasi akun atau backup cloud.
- Progress persentase per-file saat copy profile.

## Decisions

### Backend Rust + SQLite via `rusqlite` (bundled)
- **Pilihan**: `rusqlite` dengan feature `bundled`, satu `Connection` dibungkus `Arc<Mutex<Connection>>` di state Tauri.
- **Alasan**: operasi DB dekat dengan operasi file/import dalam satu transaksi; bundled tidak butuh SQLite sistem di Windows; query filter/search dinamis lebih ekspresif daripada JSON file.
- **Alternatif**: plugin SQL Tauri dari frontend (logika bisnis terpecah ke JS, transaksi lintas import sulit) atau file JSON (query search/filter manual, rawan korupsi).

### Frontend SvelteKit SPA + Svelte 5 runes
- **Pilihan**: template svelte-ts yang sudah ada (`adapter-static`, `ssr=false`), state runes (`$state`, `$effect`), tanpa framework UI tambahan.
- **Alasan**: bundle ringan, CSS manual cukup untuk UI master-detail; IPC memakai `@tauri-apps/api/core` `invoke`.
- **Alternatif**: React/Tailwind (dipilih user Svelte).

### Isolasi Chrome: copy penuh + rewrite `Local State`
- **Pilihan**: salin isi folder profile ke `<data-dir>/profiles/<id>/Default` (kecuali cache & lock file), bangun `Local State` dengan `profile.info_cache = { "Default": info_cache[source] }`, `last_used`/`last_active_profiles` = `Default`, pertahankan key lain termasuk `os_crypt`; tulis file `First Run` kosong; launch dengan `--user-data-dir=<data-dir>/profiles/<id>`.
- **Alasan**: menu profile Chrome bersumber dari `info_cache` di `user-data-dir` aktif; dengan satu entri hanya akun profile itu yang tampil. Menyalin isi profile mempertahankan login/cookie/ekstensi.
- **Alternatif ditolak**: berbagi satu `user-data-dir` + `--profile-directory` (menu tetap menampilkan semua akun); import metadata saja (harus login ulang); symlink folder profile (masih berbagi `Local State` dan rawan konflik lock).

### Klasifikasi file saat copy
- Exclude direktori cache top-level: `Cache`, `Code Cache`, `GPUCache`, `DawnCache`, `DawnGraphiteCache`, `DawnWebGPUCache`, `GrShaderCache`, `ShaderCache`, `GraphiteDawnCache`.
- Exclude file lock: `SingletonLock`, `SingletonCookie`, `SingletonSocket`, `LOCK`, `LOG`.
- Kegagalan copy satu file → kumpulkan warning, lanjutkan file lain.
- **Alasan**: folder cache bisa berukuran besar dan bisa dibuat ulang Chrome; file lock tidak boleh ikut terbawa.
- **Alternatif**: copy seluruh folder (disk besar/kopi file rusak) atau whitelist file (mudah ketinggalan data penting).

### Root data `--data-dir`
- **Pilihan**: parsing manual `std::env::args()` untuk `--data-dir <path>` dan `--data-dir=<path>`; fallback ke `app.path().app_data_dir()`.
- **Alasan**: sederhana, konsisten di Windows/macOS, tidak menambah dependensi CLI parser; `--data-dir` dipakai juga untuk pengetesan.
- **Alternatif**: dialog pemilih folder di UI (tidak diminta); env var saja (tidak sesuai requirement argumen CLI).

### Skema SQLite relasional dengan cascade
- Tabel: `profiles`, `labels`, `profile_labels`, `groups`, `group_items`, `profile_group_items`, `profile_kv`, `profile_table_columns`, `profile_table_rows`, `profile_table_cells` (detail di `specs/data-model` / design lampiran; lihat kontrak).
- `PRAGMA foreign_keys = ON` per koneksi; semua FK `ON DELETE CASCADE`.
- Tabel custom satu per profile direpresentasikan langsung oleh kolom/baris milik `profile_id`; response detail membentuk matriks penuh `rows × columns` dengan sel default kosong.
- **Alasan**: query filter lintas relasi mudah (`EXISTS`), integritas terjaga; tidak perlu tabel `tables` karena satu tabel per profile.
- **Alternatif**: menyimpan kolom/baris sebagai JSON blob (query search per sel jadi sulit).

### Search & filter di SQL
- Tokenisasi query per whitespace; tiap token wajib cocok (`LIKE '%escaped%' ESCAPE '\'`) di salah satu: `profiles.name`, `profiles.email`, `labels.name`, `groups.name`, `group_items.name`, `profile_kv.key/value`, `profile_table_cells.value`.
- Filter label: satu klausa `IN` (OR).
- Filter item: dikelompokkan per `group_id`; untuk tiap group `EXISTS profile_group_items` dengan `item_id IN (...)` (OR dalam group), digabung AND antar group. Hanya item terpilih yang group-nya ditentukan dari tabel `group_items`.
- **Alasan**: dataset lokal kecil-menengah; `LIKE` case-insensitive ASCII untuk email/nama; tanpa sinkronisasi index tambahan.
- **Alternatif**: SQLite FTS5 (butuh tabel virtual + trigger sinkron untuk multi-relasi; overkill untuk skala ini).

### Chrome discovery & launch cross-platform
- Path user data dan executable ditentukan via helper per `cfg(target_os)` dengan kandidat path (HOME/Program Files/LOCALAPPDATA, `~/Applications`).
- Metadata: `info_cache[dir].name/user_name` → fallback `Preferences.profile.name` dan `account_info[].email` → fallback nama dir yang berbentuk email.
- Launch: `std::process::Command::new(executable).arg(format!("--user-data-dir={}", dir)).spawn()`; update `last_launched_at`.
- **Alasan**: tidak bergantung shell atau plugin opener; path Chrome umum di kedua OS tercakup.
- **Alternatif**: `open -na "Google Chrome"` di macOS (kurang deterministik dalam menemukan binary).

### Import di worker blocking
- Command `import_chrome_profiles` bersifat async dan menjalankan copy + DB dalam `spawn_blocking`; state berisi path + `Arc<Mutex<Connection>>`.
- **Alasan**: copy folder bisa lama (ratusan MB–GB), tidak boleh membekukan UI.
- **Trade-off**: tidak ada progress granular; UI menampilkan status loading sampai semua selesai.

### Penghapusan profile
- Hapus folder data terlebih dahulu, lalu hapus row DB (cascade). Bila penghapusan folder gagal (mis. Chrome masih terbuka di Windows), kembalikan error dan metadata dipertahankan agar bisa diulang.
- **Alasan**: menghindari metadata yatim yang menunjuk folder gagal dihapus.

### UI master-detail
- Sidebar: manajemen + filter Group/Item dan label, info data-dir.
- Konten utama: header search + tombol import, daftar profile (kartu), modal import.
- Detail profile: panel detail (atau view yang menggantikan list di layar sempit) berisi label, assign group item, single KV, custom table, launch, delete.
- Auto-save pada `change`/`blur`; setiap mutasi diikuti refresh detail + list + sidebar counts; debounce search 150 ms.

## Risks / Trade-offs

- [File profile terkunci saat Chrome sumber masih berjalan (umum di Windows)] → copy file yang gagal dilewati dan dilaporkan sebagai warning; UI menyarankan menutup Chrome terlebih dahulu.
- [Ukuran profile besar memperlambat/menghabiskan disk] → cache dieksklusi; proses di worker; user memilih profile yang diimport.
- [Enkripsi cookie bergantung OS: Windows memakai `os_crypt` di `Local State`, macOS memakai Keychain `Chrome Safe Storage`] → `Local State` sumber disalin dengan `os_crypt` dipertahankan; copy pada mesin & user yang sama.
- [Struktur `Local State`/`Preferences` Chrome bisa berubah antar versi] → parsing toleran (serde_json `Value`, fallback bertingkat, tidak gagal bila field hilang).
- [Menghapus profile saat Chrome sedang memakai folder] → hapus folder dulu dan kembalikan error jika gagal; metadata tetap ada.
- [Chrome tidak terinstal / data Chrome kosong] → deteksi mengembalikan daftar kosong + pesan; launch mengembalikan error jelas.
- [Satu koneksi SQLite di Mutex] → cukup untuk satu window desktop; operasi cepat sehingga kontensi minimal.

## Migration Plan

Tidak ada data lama. Saat pertama dijalankan, direktori data root dibuat dan skema SQLite diinisialisasi otomatis (`CREATE TABLE IF NOT EXISTS`). Rollback: hapus folder data root (default atau path `--data-dir`).
