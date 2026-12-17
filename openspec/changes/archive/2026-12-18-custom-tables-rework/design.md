# Design

## Context

Tabel custom lama adalah satu tabel global (`table_columns`, `profile_table_rows`,
`profile_table_cells`) tanpa nama dan tanpa tipe value. User memilih: dukung dua layout
(Opsi 1 `row_key`, Opsi 2 `grid`), multiple tabel bernama global, kolom bertipe value
seperti atribut dengan opsi memakai atribut global, data tabel lama dibuang.

## Decisions

### Skema SQLite (tabel lama di-drop)
- `custom_tables(id, name COLLATE NOCASE UNIQUE, layout TEXT NOT NULL, created_at)`.
  `layout` ∈ {`row_key`, `grid`}.
- `custom_table_columns(id, table_id FK→custom_tables CASCADE, name COLLATE NOCASE,
  value_type TEXT NOT NULL, options_source_field_id INTEGER NULL REFERENCES kv_fields(id)
  ON DELETE SET NULL, position INTEGER NOT NULL DEFAULT 0, UNIQUE(table_id, name))`.
- `custom_table_rows(id, table_id FK→custom_tables CASCADE, profile_id FK→profiles CASCADE,
  row_key TEXT NOT NULL DEFAULT '', position INTEGER NOT NULL DEFAULT 0)`.
- `custom_table_cells(row_id FK→custom_table_rows CASCADE, column_id FK→custom_table_columns
  CASCADE, value TEXT NOT NULL DEFAULT '', PRIMARY KEY(row_id, column_id))`.
- Migrasi: drop `profile_table_cells`, `profile_table_rows`, `table_columns`,
  `legacy_profile_table_*` (dan `profile_table_columns` lama) — data tabel lama dibuang.
  Hapus kode migrasi kolom tabel lama.

### Model Rust
- `CustomTableColumn { id, table_id, name, value_type, options_source_field_id,
  options_source_field_name, position, options: Vec<KvFieldOption> }` (options diambil dari
  `kv_field_options` milik atribut sumber).
- `CustomTable { id, name, layout, columns }`.
- `TableCell { column_id, value }`, `CustomTableRow { id, row_key, position, cells }`,
  `ProfileCustomTable { id, name, layout, columns, rows }`.
- `ProfileDetail { profile, fields, tables: Vec<ProfileCustomTable> }` (ganti `table`).

### Validasi nilai & helper bersama
- Ekstrak `normalize_typed_value(conn, field_type, option_source: Option<i64>, raw)`:
  - `str`: trim/non-empty; `angka`: parse f64; `date`/`datetime`: validasi format;
  - `option`: cari opsi kanonik pada `kv_field_options` milik `option_source` (error bila
    sumber tidak ada / opsi tidak terdaftar);
  - `multioption` | `label`: parse JSON array string, validasi tiap nama opsi terhadap
    `option_source`, dedupe, simpan JSON array nama kanonik;
  - `tags`: normalisasi comma-separated (trim, dedupe case-insensitive, join `", "`).
- `set_profile_field_value` memakai helper dengan sumber = field id sendiri.
- `set_table_cell` memakai helper dengan sumber = `column.options_source_field_id`;
  validasi baris & kolom ada dan satu tabel (`custom_table_rows.table_id =
  custom_table_columns.table_id`); simpan hasil (atau `""` bila kosong).

### Query & command
- `list_custom_tables`, `create_custom_table(name, layout)`, `rename_custom_table(id, name)`,
  `delete_custom_table(id)`.
- `create_table_column(table_id, name, value_type, options_source_field_id: Option<i64>)`:
  validasi tipe; untuk `option`/`multioption`/`label` wajib sumber atribut bertipe
  option-like (bukan null, field ada, field_type ∈ option/multioption/label); tipe lain
  sumber harus null. Nama unik per tabel.
- `rename_table_column(id, name)`, `delete_table_column(id)`.
- `add_table_row(table_id, profile_id) -> CustomTableRow` (row_key `""`; cells default
  `""`), `delete_table_row(row_id)`, `set_table_row_key(row_id, row_key)`.
- `set_table_cell(row_id, column_id, value)`.
- `profile_tables_for_profile(conn, profile_id)`: semua tabel global (urut id) + baris
  profile + matriks sel; dipakai `get_profile`.
- Pencarian `list_profiles`: token cocok pada `p.name`, `p.email`, atribut (`kv_fields.name`,
  `profile_field_values.value`), dan tabel custom: EXISTS join `custom_table_rows` +
  `custom_table_cells` + `custom_tables` + `custom_table_columns` dengan `t.name LIKE ? OR
  r.row_key LIKE ? OR col.name LIKE ? OR c.value LIKE ?` (total 8 placeholder per token).

### Frontend
- `types.ts`: tipe `CustomTableColumn`, `CustomTable`, `CustomTableRow`, `TableCell`,
  `ProfileCustomTable`; `ProfileDetail.tables`.
- `api.ts`: command custom table baru; hapus `listTableColumns/createTableColumn` lama
  diganti `create_table_column(tableId, name, valueType, optionsSourceFieldId)`.
- Halaman `/table`:
  - Muat `listCustomTables()` + `listFilterFields()` (untuk sumber opsi atribut).
  - Header + tombol `+ Tabel Baru` → modal: nama + pilih layout via dua kartu radio
    (Opsi 1 key kiri / Opsi 2 grid dengan deskripsi).
  - Daftar kartu tabel: nama (input inline rename onchange), badge layout, tombol hapus
    (askConfirm), daftar kolom (nama inline rename, badge tipe, info sumber opsi + jumlah
    opsi, tombol hapus), form tambah kolom: nama + select tipe + select sumber opsi atribut
    (hanya saat tipe option/multioption/label; daftar atribut bertipe option-like) + tombol
    tambah; validasi client sebelum submit.
- Detail profile `/profiles/[id]`:
  - Render `detail.tables` sebagai beberapa section/kartu masing-masing dengan judul nama
    tabel + badge layout + tombol `+ Baris`; jika kosong hint ke `/table`.
  - Tabel render: layout `row_key` menampilkan kolom key kiri (input teks, onchange
    simpan via `setTableRowKey`) + header kolom; layout `grid` tanpa kolom key.
  - Komponen `TableCellEditor.svelte` (props `cell`, `column`, `onSave(value)`): render
    input sesuai `column.valueType` (text/number/date/datetime-local/select option; chip
    multioption/label toggling dihitung dari `column.options`; tag input koma/Enter untuk
    tags), memanggil `onSave` dengan string ternormalisasi/JSON.
  - Warna baris: CSS `tbody tr:nth-child(n)` dengan palet latar lembut berbeda (berlaku
    untuk kedua layout).
  - Hapus baris dengan askConfirm.
- Hapus komponen tabel lama di detail (bagian "Tabel Custom" diganti loop).

## Risks / Trade-offs

- [Sumber opsi atribut dihapus] → FK `ON DELETE SET NULL`; kolom tanpa opsi, validasi sel
  opsi akan menolak (error jelas) sampai kolom dibuat ulang.
- [Data tabel lama hilang] → sesuai keputusan user (drop).
- [Banyak sel & reload tiap edit] → data lokal kecil; tetap sederhana dan konsisten.
- [Layout row_key row_key kosong] → boleh; key kiri opsional teks; dapat diisi kapan saja.
