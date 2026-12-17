# Tasks

## 1. Backend

- [x] 1.1 Update `add_table_row` di `db.rs`: default `row_key` = `Key N` untuk layout `row_key`, kosong untuk `grid`; tambah assertion di test tabel custom; verifikasi `cargo test db`.

## 2. Frontend

- [x] 2.1 Update rendering tabel di `src/routes/profiles/[id]/+page.svelte`: layout `row_key` transpose (kolom sebagai baris kiri, entri sebagai kolom kanan dengan key atas editable + hapus entri), layout `grid` tetap; verifikasi `pnpm run check`.
- [x] 2.2 Update CSS transpose (warna per kolom entri, row label cell, entry head) dan deskripsi/preview Opsi 1 di halaman `/table`; verifikasi `pnpm run build`.
- [x] 2.3 Update README (Opsi 1 transpose: kolom di kiri, entri di kanan, tambah baris ke kanan).

## 3. Verifikasi & Arsip

- [x] 3.1 Jalankan `cargo test`, `cargo check`, `pnpm run check`, `pnpm run build`; validasi `openspec validate transpose-row-key-table --strict`, arsipkan change, verifikasi spec utama.
