# Design

## Context

Melanjutkan `filters-and-typed-fields` dan `add-tags-field-type`. Saat ini ada dua fitur
terpisah: Filter (tabel `filters`/`filter_options`/`profile_filter_options`) dan Field
key-value bertipe (`kv_fields`/`kv_field_options`/`profile_field_values`). Change ini
menghapus fitur Filter lama beserta datanya dan menjadikan field key-value sebagai fitur
Filter, menambah tipe `label`, field bawaan `Pengelola` & `Label`, filter daftar profile
berbasis nilai field, serta dialog konfirmasi in-app.

## Goals / Non-Goals

**Goals:**
- Satu konsep: field key-value bertipe = definisi filter.
- Hapus total tabel/command/UI filter lama; buang datanya.
- Field bawaan `Pengelola` (multioption) & `Label` (label) selalu ada, tak bisa dihapus.
- Tipe `label` (perilaku seperti `tags`, comma-separated).
- Panel filter daftar profile dari facet field `option`/`multioption`/`tags`/`label`.
- Aksi hapus berfungsi lewat dialog konfirmasi in-app.

**Non-Goals:**
- Migrasi data filter lama (dibuang sesuai keputusan user).
- Filter facet untuk tipe `str`, `angka`, `date`, `datetime` (tetap lewat search).
- Rename opsi field.

## Decisions

### Skema & migrasi
- Hapus tabel `filters`, `filter_options`, `profile_filter_options` (dan sisa legacy
  `groups`/`group_items`/`profile_group_items`, `labels`/`profile_labels`) di migrasi:
  `DROP TABLE IF EXISTS ...` (urutan child dulu) sehingga data filter lama terbuang.
- `kv_fields` tambah kolom `builtin_key TEXT` + unique index; migrasi `ALTER TABLE kv_fields
  ADD COLUMN builtin_key TEXT` bila kolom belum ada.
- Seed field bawaan (idempoten):
  - `pengelola` → name `Pengelola`, field_type `multioption`.
  - `label` → name `Label`, field_type `label`.
  Bila sudah ada field dengan nama sama (case-insensitive), set `builtin_key`-nya; else insert.
- `delete_kv_field` menolak field dengan `builtin_key IS NOT NULL`.
- Tetap pertahankan migrasi lama yang relevan: `profile_table_columns` → `table_columns`
  (jika database sangat lama), `profile_kv` → `kv_fields` tipe `str` (jika ada).
- Tipe valid: `str`, `angka`, `date`, `datetime`, `option`, `multioption`, `tags`, `label`.
- Nilai `label` disimpan comma-separated sama seperti `tags` (trim, buang kosong, dedupe
  case-insensitive, join `", "`).

### Facet & filter daftar profile
- Model baru:
  - `FilterFacetValue { value: String, profile_count: i64 }`
  - `FilterFacet { field_id, field_name, field_type, values: Vec<FilterFacetValue> }`
- `db::list_filter_facets(conn) -> Vec<FilterFacet>`:
  - Field `option`: semua opsi terdefinisi dengan count (nilai sama case-insensitive).
  - Field `multioption`: semua opsi terdefinisi dengan count (parse nilai JSON array per
    profile; hitung setiap opsi sekali per profile).
  - Field `tags`/`label`: agregasi tag/label unik dari nilai comma-separated semua profile
    (split `,`, trim, dedupe case-insensitive per profile, hitung jumlah profile; urut nama;
    hanya nilai yang muncul).
  - Tipe lain tidak masuk facet.
- `ProfileFilter { query: Option<String>, filters: Vec<FieldFilterSelection> }` dengan
  `FieldFilterSelection { field_id: i64, values: Vec<String> }` (serde camelCase).
  - Untuk tiap selection: ambil `field_type`; jika field tidak ada atau bukan tipe filterable
    → clause `0` (hasil kosong).
  - `option`: `EXISTS (SELECT 1 FROM profile_field_values fv WHERE fv.profile_id = p.id AND
    fv.field_id = ? AND (fv.value COLLATE NOCASE IN (?,...)))`.
  - `multioption`: `EXISTS (... AND (fv.value LIKE '%"value"%' ESCAPE '\' OR ...))`.
  - `tags`/`label`: cocokkan tag/label utuh di string comma-separated dengan pola `= nilai
    COLLATE NOCASE`, `LIKE 'nilai, %'`, `LIKE '%, nilai, %'`, `LIKE '%, nilai'` (escape LIKE).
  - Nilai dalam satu selection OR; antar selection AND.
- Pencarian teks: remove subquery filter/option lama; pakai `kv_fields` + `profile_field_values`
  (nama field dan nilai field) serta tabel custom.

### Kontrak command
- Hapus command filter lama (`list_filters`, `create_filter`, `delete_filter`,
  `create_filter_option`, `delete_filter_option`, `set_profile_filter_options`).
- Command field menjadi command filter (nama tetap `*_kv_fields`? Untuk kejelasan publik,
  rename menjadi: `list_filters` (mengembalikan `KvField`), `create_filter_field`,
  `rename_filter_field`, `delete_filter_field`, `create_filter_option`,
  `delete_filter_option`, `set_profile_field_value`, `list_filter_facets`). Hmm hindari
  kebingungan: gunakan nama command baru:
  - `list_filter_fields`, `create_filter_field`, `rename_filter_field`,
    `delete_filter_field`, `create_filter_field_option`, `delete_filter_field_option`,
    `set_profile_field_value`, `list_filter_facets`.
- `ProfileSummary` hapus `filter_options`; `ProfileDetail.fields` tetap.
- `get_profile` mengembalikan fields (termasuk field bawaan).
- Model `KvField`/`ProfileFieldValue` tambah `is_builtin`, `builtin_key`.

### Frontend
- Sidebar: `Profil` (`/`), `Filter` (`/filters`), `Tabel` (`/table`); hapus menu/route `/fields`.
- `/filters`: halaman manajemen field/filter bertipe memakai kartu (adaptasi `FieldCard`):
  form tambah field (nama + tipe `str/angka/date/datetime/option/multioption/tags/label`),
  kartu field: nama (inline rename), badge tipe, badge `Bawaan` + tanpa tombol hapus untuk
  field bawaan, tombol hapus untuk non-bawaan (dengan dialog in-app), kelola opsi untuk
  `option`/`multioption`.
- `/profiles/[id]`: satu section `Filter` berisi seluruh field sesuai tipe (input teks/angka/
  date/datetime/select option/chip multioption/input tag untuk `tags` dan `label`); tautan
  `Kelola filter`. Section Tabel Custom tetap.
- Daftar profile `/`: panel filter dibangun dari `api.listFilterFacets()`; setiap facet
  (field) menampilkan nilai + count; state terpilih `selectedFilters: {fieldId, value}[]`;
  kirim ke `listProfiles({ query, filters })` dikelompokkan per fieldId; cartu profile tidak
  lagi menampilkan `filterOptions`.
- Dialog konfirmasi in-app: `src/lib/confirm.svelte.ts` (store promise) + `ConfirmDialog.svelte`
  dirender di layout; ganti semua `confirm()` di FilterCard/FieldCard/detail/table. Perbaiki
  penempatan `<svelte:window>` di luar `{#if}`.

## Risks / Trade-offs

- [Data filter lama hilang] → sesuai keputusan user (buang data); field lama dari key-value
  tetap dipertahankan.
- [Field bawaan bentrok nama dengan field buatan user] → seeding mencari nama case-insensitive
  dan menandai sebagai bawaan; tidak membuat duplikat.
- [Filter tags harus utuh, bukan substring] → pola LIKE batas koma/spasi; diuji `vip` vs `vip2`.
- [Nilai option case-insensitive] → perbandingan `COLLATE NOCASE` dan nilai disimpan kanonik.
- [Dialog konfirmasi custom] → store global satu dialog; resolve `false` untuk request lama
  bila ada dialog baru.

## Migration Plan

Otomatis di `db::init_schema`: drop tabel filter/label lama, tambah kolom `builtin_key`,
migrasi tabel custom & profile_kv lama bila perlu, seed field bawaan. Idempoten. Rollback:
hapus data root.
