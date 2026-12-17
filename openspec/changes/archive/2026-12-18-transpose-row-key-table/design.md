# Design

## Context

Layout `row_key` (Opsi 1) saat ini dirender horizontal dengan header `Key` + nama kolom di
atas. User meminta transpose: kolom tabel ditampilkan di kiri sebagai baris; baris data
(entri) milik profile tampil sebagai kolom di kanan dengan judul key atas editable; tombol
tambah baris menambah entri/kolom di kanan. Tidak ada perubahan skema database.

## Decisions

- **Model data tetap**: `custom_table_columns` = definisi kolom (tampil sebagai baris kiri
  pada layout `row_key`), `custom_table_rows` = entri milik profile (tampil sebagai kolom
  kanan pada layout `row_key`, atau baris bawah pada layout `grid`), `row_key` = judul
  key atas (layout `row_key`) / tidak dipakai (grid), `custom_table_cells` = nilai sel.
- **Backend**: `add_table_row(conn, table_id, profile_id)` membaca layout tabel:
  - `row_key` → default `row_key = format!("Key {}", position + 1)`;
  - `grid` → `row_key = ""`.
- **Halaman detail `/profiles/[id]`**:
  - Jika `table.layout === "row_key"`: render `<table class="custom-table transposed-table">`:
    - `thead`: `<th></th>` pojok kiri atas (tanpa label), lalu untuk setiap `row` (entri):
      `<th class="entry-head">` berisi `<input value={row.rowKey} onchange=saveRowKey>` +
      tombol `×` hapus entri.
    - `tbody`: untuk setiap `column` (definisi kolom): `<td class="row-label-cell">`
      `{column.name}` + badge tipe, lalu untuk tiap `row` (entri) sel dengan `TableCellEditor`
      (mencari `cell` di `row.cells` untuk `column.id`); simpan via `saveCell(row.id, column.id, value)`.
    - Jika `rows` kosong: tampilkan hint kolom + ajakan klik `+ Baris` (entri akan muncul di
      kanan).
    - Tombol `+ Baris` memanggil `addRow(table.id)` seperti biasa (backend menambah entri;
      karena transpose, tampil sebagai kolom di kanan).
  - Jika `layout === "grid"`: tetap horizontal seperti sekarang (header kolom di atas, baris
    di bawah, warna per baris `tbody tr:nth-child`).
  - Hapus kolom/key: tombol `×` pada header entri (key atas) memanggil `deleteRow(row.id)`
    dengan konfirmasi in-app.
- **CSS**:
  - `.transposed-table thead th:nth-child(5n+2..6)` dan `.transposed-table tbody td:nth-child(5n+2..6)`
    dengan 5 warna latar lembut berbeda (entri 1..5 berulang) agar kolom entri mudah dibedakan;
    label kiri netral.
  - `.row-label-cell` berisi nama kolom + badge tipe, `min-width` cukup.
  - `.entry-head-inner` flex: input `entry-key-input` + tombol hapus; input header stylish.
- **Halaman `/table`**: perbarui deskripsi & preview Opsi 1 menjadi transpose
  (`Key atas 1`/`Key atas 2` di atas, `Kolom 1`/`Kolom 2` di kiri, nilai di sel) dan teks
  tombol/hint; layout grid tidak berubah.
- **Test**: assert `add_table_row` pada layout `row_key` memberi `row_key` default `Key 1`
  (lalu bisa diubah), grid tetap kosong; test transpose UI diverifikasi via `svelte-check` &
  build.

## Risks / Trade-offs

- [Kebiasaan pengguna dengan grid horizontal] → label layout di `/table` dan hint di detail
  menjelaskan transpose; Opsi 2 `grid` tetap tersedia untuk tampilan horizontal.
- [Header key atas default `Key N` setelah hapus entri bisa tidak unik] → judul hanya label,
  boleh diedit; tidak diwajibkan unik.
