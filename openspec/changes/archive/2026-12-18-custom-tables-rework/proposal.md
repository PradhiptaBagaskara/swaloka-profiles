# Proposal

## Why

Tabel custom saat ini hanya satu tabel global tanpa nama dan tanpa tipe value. Sesuai
`contoh-table.md`, tabel perlu beberapa tabel bernama (setup umum untuk semua profile),
dua opsi layout (baris dengan key kiri atau grid biasa), sel bertipe value seperti atribut
dengan opsi yang memakai definisi atribut global, setiap key-value bisa dicari, dan baris
diberi warna berbeda agar mudah dibedakan.

## What Changes

- **BREAKING**: tabel custom lama (satu tabel global `table_columns`/`profile_table_rows`/
  `profile_table_cells`) beserta datanya dihapus (sesuai keputusan user).
- Menambahkan **multiple tabel custom bernama** di level aplikasi:
  - nama tabel unik case-insensitive dan ditampilkan di halaman detail profile;
  - `layout`: `row_key` (Opsi 1: setiap baris punya key kiri teks + sel typed) atau `grid`
    (Opsi 2: grid biasa tanpa key baris);
  - definisi tabel berlaku untuk semua profile; baris & sel diisi per profile.
- **Kolom tabel bertipe value** seperti atribut (`str`, `angka`, `date`, `datetime`,
  `option`, `multioption`, `tags`, `label`). Untuk kolom `option`/`multioption`/`label`,
  daftar opsi memakai **sumber atribut global** (memilih atribut yang memiliki opsi), bukan
  opsi per kolom. Nilai sel divalidasi sesuai tipe (angka/tanggal/datetime, opsi kanonik,
  JSON array untuk multioption/label, tags comma-separated).
- Pencarian teks mencakup nama tabel, key baris, nama kolom, dan isi sel tabel.
- Di detail profile, setiap tabel ditampilkan sebagai section dengan nama tabel, input sel
  sesuai tipe, tombol tambah/hapus baris, dan warna latar berbeda per baris.
- Halaman `/table` dikelola ulang untuk daftar tabel: buat tabel (nama + layout), ganti nama/
  hapus tabel, kelola kolom (nama, tipe value, sumber opsi atribut global untuk tipe opsi).

## Capabilities

### New Capabilities
- (tidak ada)

### Modified Capabilities
- `profile-custom-data`: tabel custom menjadi multiple tabel bernama dengan dua layout dan
  kolom bertipe value bersumber opsi atribut global; baris/sel per profile.
- `profile-search`: pencarian mencakup nama tabel, key baris, nama kolom, dan isi sel.
- `profile-management-ui`: halaman `/table` mengelola multiple tabel/kolom/layout; detail
  profile menampilkan semua tabel dengan editor sel bertipe dan warna baris berbeda.

## Impact

- Skema SQLite: tabel baru `custom_tables`, `custom_table_columns`,
  `custom_table_rows`, `custom_table_cells`; tabel tabel lama di-drop.
- Command Tauri berubah: `list_custom_tables`, `create_custom_table`, `rename_custom_table`,
  `delete_custom_table`, `create_table_column(table_id, name, value_type,
  options_source_field_id)`, `rename_table_column`, `delete_table_column`,
  `add_table_row(table_id, profile_id)`, `delete_table_row`, `set_table_row_key`,
  `set_table_cell` (validasi tipe).
- `ProfileDetail.table` diganti `tables: ProfileCustomTable[]`.
- Frontend: tipe/API baru, halaman `/table` baru, komponen `TableCellEditor.svelte`,
  halaman detail menampilkan daftar tabel dengan warna baris, CSS.
