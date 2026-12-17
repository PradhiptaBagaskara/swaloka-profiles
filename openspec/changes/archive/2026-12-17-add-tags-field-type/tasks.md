# Tasks

## 1. Backend

- [x] 1.1 Tambah tipe `tags` di `db.rs` (daftar tipe valid + validasi/normalisasi comma-separated di `set_profile_field_value`) dan test (normalisasi, dedupe, kosong menghapus, pencarian); verifikasi `cargo test db`.

## 2. Frontend

- [x] 2.1 Tambah `tags` di `KvFieldType`/`FIELD_TYPE_LABELS` dan render input tag (chip, tambah via koma/Enter, hapus ×, Backspace) di halaman detail profile; tambah CSS input tag; verifikasi `pnpm run check`.
- [x] 2.2 Update README (tipe `tags`, format comma-separated, UI input tag); verifikasi `pnpm run build`.

## 3. Verifikasi & Arsip

- [x] 3.1 Jalankan `cargo test`, `cargo check`, `pnpm run check`, `pnpm run build`; validasi `openspec validate add-tags-field-type --strict`, arsipkan change, verifikasi spec utama.
