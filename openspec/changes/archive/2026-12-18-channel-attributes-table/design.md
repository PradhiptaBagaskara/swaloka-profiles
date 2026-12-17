# Design

## Backend

### Schema & migrasi
- Hapus tabel `custom_tables`, `custom_table_columns`, `custom_table_rows`, `custom_table_cells`
  dari `SCHEMA_SQL`; tambah:
  - `channel_rows(id, profile_id FK CASCADE, position)`
  - `channel_row_values(row_id FK channel_rows CASCADE, field_id FK kv_fields CASCADE, value,
    PRIMARY KEY(row_id, field_id))`
- `BUILTIN_FIELDS` menjadi 4-tuple dengan scope: `pengelola/profile`,
  `label/profile`, `channel_name/Nama Channel/str/channel`.
- Seed builtin: scope builtin dinormalisasi (`channel_name` → `channel`, lainnya `profile`);
  adopsi by-name/by-key memakai scope & tipe yang benar; `show_in_filter` default mengikuti
  tipe (option/multioption/tags/label → aktif, lainnya nonaktif); insert menyertakan `scope`.
- `create_kv_field_scoped`: default `show_in_filter` berdasarkan tipe untuk kedua scope;
  `show_in_card` selalu false.
- `set_kv_field_scope`: untuk builtin scope tidak dapat diubah; non-bawaan update scope; ke
  `channel` mematikan `show_in_card` (show_in_filter dipertahankan).
- `list_filter_facets`: facet Atribut Profil (scope profile) + facet Atribut Channel (scope
  channel; hanya show_in_filter aktif); hitung distinct profile per nilai channel.
  `FilterFacet` mendapat field `scope`.
- `list_profiles` filter: pisahkan selection scope profile vs channel.
  - Profile: clause existing pada `profile_field_values`.
  - Channel: satu `EXISTS (SELECT 1 FROM channel_rows cr WHERE cr.profile_id=p.id AND EXISTS
    (SELECT 1 FROM channel_row_values cv ... field_id & nilai) AND ... semua channel selection)`
    → seluruh filter atribut channel pada daftar profile cocok pada baris channel yang sama.
- `list_profiles` search: ganti EXISTS custom table dengan `channel_rows` +
  `channel_row_values` + `kv_fields` (match nama atribut channel atau nilai sel); total 6
  parameter per token.
- Hapus semua fungsi/command custom table; tambah:
  - `add_channel_row(profile_id)` — insert row posisi bawah, nilainya `Nama Channel` default
    `Channel N`.
  - `delete_channel_row(row_id)`.
  - `set_channel_cell(row_id, field_id, value)` — field wajib scope channel; normalisasi
    `normalize_typed_value` dengan opsi milik field sendiri; upsert/delete `channel_row_values`.
  - `get_profile` mengembalikan `channel_fields: Vec<KvField>` dan `channel_rows: Vec<ChannelRow>`
    (cell `{field_id,value}` untuk semua field channel).
- `delete_kv_field_option`: selain membersihkan `profile_field_values`, bersihkan juga
  `channel_row_values` (hapus/trim JSON) untuk field channel.
- Normalisasi pesan error opsi disesuaikan karena opsi kini langsung pada atribut (bukan sumber).

### Migrasi legacy Master Channel
- Setelah seed builtin dan inference scope attribut, jika tabel legacy custom table ada:
  - Pilih tabel dengan baris/kolom terbanyak (sama seperti collapse sebelumnya).
  - Untuk setiap kolom lama (urut posisi), map ke field channel:
    - Bila kolom bertipe option-like dan `options_source_field_id` menunjuk atribut channel
      dengan nama & tipe sama → pakai field tersebut.
    - Bila ada field channel lain nama & tipe sama → pakai field tersebut (salin opsi dari
      sumber bila kosong).
    - Selain itu buat Atribut Channel baru (nama unik; suffix `(Channel)` bila bentrok dengan
      field lain), scope channel, default `show_in_filter` sesuai tipe; jika ada sumber opsi,
      salin `kv_field_options` sumber.
  - Setiap baris lama → insert `channel_rows(profile_id, position)`; nilai `row_key`
    (fallback `Channel N`) → `channel_row_values` untuk field builtin `channel_name`; sel lama
    dipetakan `column_id → field_id` ke `channel_row_values`.
  - Set default `show_in_filter` atribut channel non-bawaan berdasarkan tipe (migrasi dari
    periode sebelumnya yang memaksa false).
  - Drop tabel legacy custom table. Idempoten karena tabel legacy hilang setelah migrasi.
- `ensure_single_custom_table` dihapus dari `init_schema`; `migrate_channel_scope_from_table_columns`
  hanya jalan bila tabel legacy + kolom sumber ada.

### Test backend
- Update test lama yang mengandalkan custom table → channel tables.
- Test baru:
  - Builtin `Nama Channel` scope channel, type str, nondeletable, scope terkunci.
  - CRUD channel rows/cells: default `Channel N`, typed validation option/tags/date/angka,
    delete field cascade, delete profile cascade, delete option membersihkan nilai channel.
  - Filter facet channel: count distinct profile, scope badge.
  - Filter profile list channel: OR nilai dalam field; AND beberapa field pada baris channel
    sama (profile dengan dua baris berbeda tidak lolos), AND dengan filter atribut profile.
  - Search profile: nama atribut channel & nilai sel channel (termasuk Nama Channel).
  - Migrasi legacy Master Channel: kolom `Bank` str, kolom opsi dari sumber, row_key→Nama
    Channel, sel→channel_row_values, legacy tables terhapus, idempoten.
- Update test migrasi old schema ekspektasi builtin channel_name.

## Frontend

- Types/API:
  - `FilterFacet.scope: AttributeScope`; hapus tipe CustomTable*; tambah
    `ChannelCell{fieldId,value}`, `ChannelRow{id,position,cells}`; `ProfileDetail` =
    `{profile, fields, channelFields, channelRows}`.
  - API: hapus getCustomTable/rename/create/rename/delete column/addTableRow/deleteTableRow/
    setTableRowKey/setTableCell; tambah `addChannelRow(profileId)`,
    `deleteChannelRow(rowId)`, `setChannelCell(rowId, fieldId, value)`.
- `TableCellEditor`: props `{cell: ChannelCell, field: KvField, onSave}`; render berdasarkan
  `field.fieldType` & `field.options`.
- Helper baru `src/lib/channelTableFilter.ts`:
  - `buildChannelFacets(fields, rows)`: facet Atribut Channel showInFilter dengan counts per
    baris channel (opsi/label/multioption, tags, nilai unik teks/angka/date/datetime; scope
    channel).
  - `filterChannelRows(rows, fields, selections)`: row match OR dalam field, AND antar field.
  - `channelCellSearchMatch(row, query)`: substring case-insensitive nilai sel (termasuk Nama
    Channel).
- Detail profile page:
  - Section `Atribut Profil` (judul) + input fields (existing).
  - Section `Channel`: judul + count channel + link `Kelola atribut channel` ke
    `/attributes?scope=channel`; toolbar tombol `Filter (n)` (FilterPopover facets client-side,
    countUnit `channel`, manageHref `/attributes?scope=channel`), input search, tombol
    `+ Channel`.
  - Active filter row/pills; reset all; derived filtered rows = filter channel AND search;
    meta `X dari Y channel cocok`.
  - Header tabel = `detail.channelFields` (field pertama `Nama Channel` bawaan), cell rendering
    via TableCellEditor; delete row; `+ Channel` → api.addChannelRow.
- FilterPopover:
  - Props opsional `countUnit` (default `profil`), `ariaLabel` (default `Filter profil`),
    `manageHref` (default `/attributes`); badge `Channel` untuk facet scope channel.
- Halaman daftar profile: facet list otomatis memuat channel; pill memakai nama field; FilterPopover
  badge channel (`scope`).
- Halaman Atribut:
  - Tab Channel menampilkan section `Bawaan` (`Nama Channel`) + `Atribut Channel Buatan Saya`.
  - Initialize tab dari query `?scope=channel`.
  - Drawer: scope selector non-bawaan; builtin scope tidak dapat dipindah (hint dinamis);
    toggle `Tampilkan di filter` untuk kedua scope (label/hint sesuai scope; channel filter
    menyaring baris channel & daftar profile); toggle `Tampilkan di kartu profil` hanya scope
    profile; catatan channel "menjadi kolom tabel channel di detail profil"; opsi massal & jumlah
    profil tersedia kedua scope; hint tipe channel menyebut pengisian per channel.
  - Modal copy channel: tidak tampil sebagai input Atribut Profil, menjadi kolom tabel channel.
- Hapus route `/master-channel`, `TableAdminCard.svelte`, menu sidebar Master Channel.
- CSS: pill/filter styles reuse; tambah sedikit style untuk badge scope/header channel bila
  perlu.

## Docs & verification
- README: terminologi Atribut Channel sebagai kolom, Nama Channel bawaan, filter channel dua
  tempat, migrasi Master Channel.
- Verifikasi: `cargo test`, `cargo check`, `pnpm run check`, `pnpm run build`,
  `openspec validate --strict`, lalu arsipkan change.
