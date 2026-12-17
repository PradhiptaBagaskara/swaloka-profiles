# Tasks

## 1. Backend

- [x] 1.1 Ganti skema tabel custom di `db.rs`: drop tabel tabel lama, buat `custom_tables`/`custom_table_columns`/`custom_table_rows`/`custom_table_cells`; update model Rust (`CustomTable*`, `ProfileCustomTable`, `ProfileDetail.tables`); verifikasi `cargo check`.
- [x] 1.2 Implementasi helper `normalize_typed_value` (dipakai atribut & sel tabel), CRUD tabel/kolom/baris/cell (validasi tipe + sumber opsi atribut global, row_key, cascade), `profile_tables_for_profile`, update search SQL (nama tabel, key baris, nama kolom, nilai sel); verifikasi `cargo test db`.
- [x] 1.3 Update `commands.rs` & `lib.rs` ke command custom table baru (hapus command lama); tambah/perbarui test tabel custom & migrasi drop tabel lama; verifikasi `cargo test` dan `cargo check`.

## 2. Frontend

- [x] 2.1 Update `types.ts` & `api.ts` untuk tipe tabel baru dan command custom table; verifikasi `pnpm run check`.
- [x] 2.2 Buat halaman `/table` baru: daftar multiple tabel, modal buat tabel (nama + pilihan layout Opsi 1/Opsi 2), rename/hapus tabel, kelola kolom (nama, tipe value, sumber opsi atribut global untuk option/multioption/label), error/validasi; verifikasi `pnpm run check`.
- [x] 2.3 Buat `TableCellEditor.svelte` dan update halaman detail `/profiles/[id]` untuk menampilkan semua tabel custom (section per nama tabel, layout row_key/grid, key kiri editable, editor sel sesuai tipe, tambah/hapus baris); verifikasi `pnpm run check`.
- [x] 2.4 Tambah CSS tabel (warna baris berbeda, layout, editor sel, halaman manajemen tabel); verifikasi `pnpm run build`.

## 3. Dokumentasi & Verifikasi

- [x] 3.1 Update README (tabel custom multiple bernama, dua layout, kolom bertipe + sumber opsi atribut, search, warna baris, migrasi buang tabel lama); verifikasi sesuai aplikasi.
- [x] 3.2 Jalankan `cargo test`, `cargo check`, `pnpm run check`, `pnpm run build`; perbaiki kegagalan.
- [x] 3.3 Tandai task selesai, validasi `openspec validate custom-tables-rework --strict`, arsipkan change, verifikasi spec utama.
