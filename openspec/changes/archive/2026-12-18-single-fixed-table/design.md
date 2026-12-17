# Design

## Context

Tabel custom sekarang multiple + dua layout (`row_key` transpose / `grid`). User memutuskan:
satu tabel tetap saja, layout kolom di atas + kolom kiri `Nama Channel` (key kiri), baris
ditambah ke bawah (untuk 99 channel scroll vertikal), kolom-value tetap seperti sekarang,
dan search di dalam tabel.

## Decisions

### Backend
- `ensure_single_custom_table(conn)` dipanggil di `init_schema` setelah skema dibuat:
  - Ambil tabel diurutkan berdasarkan jumlah baris terbanyak lalu jumlah kolom terbanyak
    lalu id terkecil; pertahankan satu tabel, hapus sisanya (cascade).
  - Paksa `layout = 'row_key'`.
  - Jika tidak ada tabel sama sekali, insert default `name = 'Master Channel'`,
    `layout = 'row_key'`, `created_at = now`.
- API tabel:
  - `get_custom_table(conn) -> CustomTable` (mengambil satu tabel + kolomnya; memanggil
    ensure jika perlu).
  - `rename_custom_table(id, name)` tetap.
  - Hapus `list_custom_tables`, `create_custom_table`, `delete_custom_table`.
- `add_table_row(table_id, profile_id)` selalu memakai default `row_key = format!("Key {}",
  position + 1)` (layout fixed) dan sel kosong.
- `ProfileDetail.tables` diganti `ProfileDetail.table: ProfileCustomTable`; `get_profile`
  membangun satu `ProfileCustomTable` lewat `profile_table_for_profile`.
- Command Tauri: tambah `get_custom_table`; hapus `list_custom_tables`,
  `create_custom_table`, `delete_custom_table`; command kolom/baris/sel tetap; update
  `lib.rs`.
- Test: default table otomatis bernama `Master Channel`; migration collapse multi tabel;
  CRUD kolom/baris/sel validasi seperti sebelumnya pada tabel tunggal; search global tetap.

### Frontend
- `types.ts`: `ProfileDetail.table: ProfileCustomTable`; `CustomTable` tetap ada (layout
  field tidak dipakai UI).
- `api.ts`: `getCustomTable`, `renameCustomTable`; hapus `listCustomTables`,
  `createCustomTable`, `deleteCustomTable`.
- `/table/+page.svelte`: hapus tombol `+ Tabel Baru`, modal, dan daftar multi tabel; muat
  `getCustomTable()` + `listFilterFields()`; tampilkan `TableAdminCard` untuk tabel tunggal.
- `TableAdminCard.svelte`: hapus tombol Hapus Tabel dan badge layout; tetap edisi nama
  tabel + daftar kolom + form tambah kolom (nama, tipe, sumber opsi atribut global) +
  rename/hapus kolom.
- Detail `/profiles/[id]/+page.svelte`:
  - Render satu `detail.table` sebagai section/kartu dengan judul nama tabel.
  - Header: tombol `+ Baris` (menambah baris ke bawah) + input pencarian tabel
    (`tableSearch`), menampilkan `x / y baris` saat mencari.
  - Tabel horizontal: `<thead><tr><th class="row-key-col">Nama Channel</th>` + kolom-kolom;
    `tbody`: baris-baris data; sel pertama `<td class="row-key-cell">` berisi input key kiri
    (`row_key`, placeholder `Nama Channel`, onchange `saveRowKey`) + tombol hapus baris di
    kolom aksi terakhir; sel lain `TableCellEditor`.
  - `filteredTableRows = $derived.by(...)`: query kosong → semua baris; selain itu saring
    baris jika `row_key` atau salah satu `cell.value` mengandung query (lowercase
    substring).
  - Bila filtered kosong: baris info "Tidak ada baris yang cocok" di dalam tabel.
- CSS: `.row-key-col, .row-key-cell` latar `surface-muted` + border kanan; zebra netral +
  hover tetap; search input di header kartu tabel; transposed CSS lama tidak dipakai.

## Risks / Trade-offs

- [Migrasi multiple tabel menghapus tabel lain] → dipilih tabel dengan data paling banyak
  (baris lalu kolom) agar kehilangan data minimal; UI sekarang hanya satu tabel.
- [99 channel per profile] → baris vertikal (halaman scroll) + search tabel untuk temuan
  cepat; pencarian global juga tetap bekerja.
- [Key kiri default `Key N`] → user dapat mengganti nama channel di kolom kiri (mis. nama
  channel sebenarnya).
