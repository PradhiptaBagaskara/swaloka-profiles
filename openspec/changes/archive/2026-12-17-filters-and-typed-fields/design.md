# Design

## Context

Melanjutkan `profile-management-pages` (diarsipkan). Backend Rust (`db.rs`, `chrome.rs`,
`commands.rs`), frontend SvelteKit multi-halaman dengan sidebar collapsible. Change ini
mengganti konsep Group/Label menjadi Filter + builtin filters, menghapus fitur Label, dan
mengganti key-value bebas menjadi field global bertipe. Motivasi di `proposal.md`, perilaku
di delta `specs/`.

## Goals / Non-Goals

**Goals:**
- Migrasi otomatis data lama: groups→filters, labels→opsi filter Label, profile_kv→field teks.
- Filter bawaan `Pengelola` & `Label` tidak dapat dihapus dan selalu tersedia.
- Field key-value global bertipe dengan validasi backend.
- UI filter (halaman `/filters` dan panel filter daftar profile) lebih ramah pengguna.

**Non-Goals:**
- Menghapus tabel custom (tetap ada sesuai permintaan).
- Rename/delete filter bawaan.
- Rename opsi field (hanya tambah/hapus opsi).
- Mengubah tipe field yang sudah ada (buat ulang field bila perlu ganti tipe).
- Filter atau search khusus per tipe field (search teks lintas nilai tetap).

## Decisions

### Skema & migrasi
- Tabel baru:
  - `filters(id, name COLLATE NOCASE UNIQUE, created_at, builtin_key TEXT)` + unique index
    partial/unique pada `builtin_key` (NULL boleh banyak).
  - `filter_options(id, filter_id FK→filters CASCADE, name COLLATE NOCASE, UNIQUE(filter_id, name))`.
  - `profile_filter_options(profile_id FK→profiles CASCADE, option_id FK→filter_options CASCADE, PK)`.
  - `kv_fields(id, name COLLATE NOCASE UNIQUE, field_type, position)`.
  - `kv_field_options(id, field_id FK→kv_fields CASCADE, name COLLATE NOCASE, position, UNIQUE(field_id, name))`.
  - `profile_field_values(profile_id FK CASCADE, field_id FK CASCADE, value TEXT, PK(profile_id, field_id))`.
- Hapus tabel `labels`, `profile_labels`, `profile_kv` setelah migrasi.
- `init_schema`:
  1. `PRAGMA foreign_keys = ON`.
  2. Rename tabel lama:
     - `groups`→`filters`, `group_items`→`filter_options`, `profile_group_items`→`profile_filter_options` (jika `filters` belum ada); rename kolom `group_id`→`filter_id`, `item_id`→`option_id`; tambah kolom `builtin_key` + index unik.
     - Deteksi kolom tabel legacy `profile_table_columns` seperti migrasi sebelumnya (rename ke `legacy_*`).
     - Rename `labels`→`legacy_labels`, `profile_labels`→`legacy_profile_labels`, `profile_kv`→`legacy_profile_kv` bila ada.
  3. Jalankan `CREATE TABLE IF NOT EXISTS` untuk seluruh skema baru.
  4. Migrasi data legacy:
     - Kolom tabel legacy → `table_columns`/`profile_table_cells` (sama seperti sebelumnya).
     - Seed filter bawaan (`pengelola`→`Pengelola`, `label`→`Label`): bila ada filter lama dengan nama sama (case-insensitive), set `builtin_key`-nya; else insert.
     - Label legacy → opsi pada filter `Label` (nama opsi unik case-insensitive) + `profile_filter_options`; drop legacy label tables.
     - `profile_kv` legacy → `kv_fields` bertipe `str` per key unik + `profile_field_values`; drop `legacy_profile_kv`.

### Filter bawaan
- `seed_builtin_filters` dipanggil saat init (dan aman idempoten).
- `Filter` model: `{ id, name, isBuiltin, builtinKey?: string, options: [...] }`.
- `delete_filter`: cek `builtin_key IS NOT NULL` → error "Filter bawaan tidak dapat dihapus".
- Opsi pada filter bawaan bisa ditambah/dihapus seperti filter lain.
- Semua command filter mengembalikan data terbaru; frontend memanggil `reload`/`load` setelah
  mutasi sehingga daftar filter/opsi selalu mencerminkan perubahan.

### Field key-value bertipe
- Tipe valid: `str`, `angka`, `date`, `datetime`, `option`, `multioption`.
- Validasi `set_profile_field_value(profile_id, field_id, value)`:
  - `str`: simpan apa adanya (trim? simpan teks; kosong berarti hapus baris nilai).
  - `angka`: kosong → hapus; selain itu `parse::<f64>()` harus sukses.
  - `date`: kosong → hapus; format `YYYY-MM-DD` dengan bulan 1-12 dan hari 1-31 (validasi
    manual tanpa dependency baru).
  - `datetime`: kosong → hapus; format `YYYY-MM-DDTHH:MM` atau `YYYY-MM-DDTHH:MM:SS` dengan
    jam 0-23, menit/detik 0-59.
  - `option`: kosong → hapus; nama opsi harus ada pada field (case-insensitive), disimpan
    memakai nama kanonik opsi.
  - `multioption`: input JSON array of strings (atau `[]`); setiap nama opsi harus ada,
    dideduplikasi, disimpan sebagai JSON array nama kanonik.
- Nilai kosong menghapus record `profile_field_values` untuk field tersebut.
- `delete_kv_field_option`: hapus opsi lalu bersihkan nilai semua profile pada field terkait
  (`option` yang sama → hapus nilai; `multioption` → buang elemen tersebut dari JSON array).
- `ProfileDetail` mengganti `kv` menjadi `fields: ProfileFieldValue[]` (`{id, name, fieldType,
  options, position, value}`). Halaman manajemen memakai `KvField` tanpa value.

### Pencarian & filter
- `ProfileFilter { query?, optionIds: number[] }` (hapus `labelIds`).
- Filter opsi: dikelompokkan per `filter_id`; tiap filter `EXISTS profile_filter_options`
  dengan `option_id IN (...)` (OR dalam filter), digabung AND antar filter.
- Pencarian token tetap AND lintas: `profiles.name`, `email`, `filters.name`,
  `filter_options.name`, `kv_fields.name`, `profile_field_values.value`, sel tabel.
  (Opsi terpilih tersimpan sebagai teks nama/JSON di `profile_field_values.value` sehingga
  substring cocok.)

### UI
- Sidebar nav: `Profil` (`/`), `Filter` (`/filters`), `Field` (`/fields`), `Tabel` (`/table`).
  Hapus rute `/labels` dan `/groups`.
- `/filters`: kartu filter dengan judul + badge `Bawaan`, tombol hapus filter (hanya non
  bawaan), daftar opsi (nama, jumlah profile, tombol hapus), dan form tambah opsi yang selalu
  terlihat di tiap kartu; form tambah filter di atas.
- Panel filter halaman daftar profil: collapsible, dikelompokkan per filter dengan nama
  filter jelas, chip opsi dengan count, tombol `Atur ulang filter`; memuat ulang data filter
  saat halaman dibuka.
- `/fields`: form tambah field (nama + select tipe), daftar kartu field: nama (inline
  rename), badge tipe, tombol hapus, dan untuk tipe `option`/`multioption` pengelolaan opsi
  (chip dengan hapus + form tambah opsi selalu terlihat).
- Detail profile: section `Filter` (opsi chips per filter + tautan Kelola filter), section
  `Field` (render input sesuai tipe: text, number, date, datetime-local, select option,
  chip toggle multioption; simpan onchange + reload), section `Tabel Custom` (tetap).
- Hapus label dari kartu daftar profil; tampilkan opsi filter.
- CSS: perbaiki tampilan filter (spacing, kartu, badge, fokus, konsisten).

### Kontrak command berubah
- Hapus: command label (`list_labels`, `create_label`, `rename_label`, `delete_label`,
  `set_profile_labels`), command group (`list_groups`, `create_group`, `delete_group`,
  `create_group_item`, `delete_group_item`, `set_profile_group_items`), command KV
  (`add_kv`, `update_kv`, `delete_kv`).
- Tambah: `list_filters`, `create_filter`, `delete_filter`, `create_filter_option`,
  `delete_filter_option`, `set_profile_filter_options`; `list_kv_fields`,
  `create_kv_field`, `rename_kv_field`, `delete_kv_field`, `create_kv_field_option`,
  `delete_kv_field_option`, `set_profile_field_value`.
- Ubah: `list_profiles` filter `{query, optionIds}`; `get_profile` detail `{profile, fields,
  table}`; `ProfileSummary.filterOptions` menggantikan `labels` + `groupItems`.

## Risks / Trade-offs

- [Migrasi nama tabel/kolom dengan foreign key aktif] → urutan rename: rename tabel lama
  sebelum membuat tabel baru; uji migrasi pada DB in-memory dengan skema lama.
- [Data label lama digabung ke opsi filter Label] → `INSERT OR IGNORE` berdasarkan nama
  case-insensitive; assignment profile di-`INSERT OR IGNORE`.
- [Nilai opsi disimpan sebagai nama] → nama opsi unik per field; menghapus opsi membersihkan
  nilai profile; rename opsi tidak didukung (di luar scope).
- [Validasi tanggal manual] → cukup untuk format HTML date/datetime-local; error jelas bila
  format salah.
- [Banyak state filter di UI] → muat ulang dari API setelah setiap mutasi agar opsi selalu
  sinkron.

## Migration Plan

Berjalan otomatis di `db::init_schema` saat aplikasi start; idempoten. Rollback: hapus data
root (default / `--data-dir`).
