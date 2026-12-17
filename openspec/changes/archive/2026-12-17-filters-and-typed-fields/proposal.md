# Proposal

## Why

Konsep `Group → Item` perlu diganti menjadi `Filter → Opsi Filter` agar sesuai dengan cara
pengguna memfilter profil, dengan tampilan yang lebih ramah pengguna. Fitur Label terpisah
digabung ke filter bawaan sehingga tidak ada lagi dua mekanisme pengelompokan yang mirip.
Key-value yang sekarang berupa teks bebas perlu tipe (date, datetime, angka, str, option,
multioption) agar data lebih terstruktur dan valid.

## What Changes

- **BREAKING**: `Group`/`Item group` diganti menjadi `Filter`/`Opsi Filter` pada UI, API,
  dan database (migrasi otomatis dari tabel lama; logic filter sama: OR dalam satu filter,
  AND antar filter).
- **BREAKING**: fitur **Label** dihapus (halaman, API, tabel DB). Data label lama dipindah
  menjadi opsi pada filter bawaan `Label`.
- Ditambahkan dua **filter bawaan** `Pengelola` dan `Label` yang selalu ada dan tidak dapat
  dihapus; opsi di dalamnya tetap dapat ditambah/dihapus. Filter lain yang ditambah/dihapus
  langsung tercermin pada daftar opsi filter.
- UI filter di halaman manajemen dan panel filter daftar profil dirombak agar ramah
  pengguna (kartu filter, badge bawaan, input opsi selalu terlihat, panel filter collapsible).
- **BREAKING**: key-value menjadi **field global bertipe** yang dikelola di halaman Field
  dengan tipe `str` (teks), `angka` (number), `date`, `datetime`, `option` (pilihan tunggal),
  dan `multioption` (pilihan banyak); tiap profil mengisi nilai sesuai tipe. Data key-value
  lama dimigrasi menjadi field bertipe teks.
- Tabel custom tetap seperti sebelumnya (kolom global, baris per profile).

## Capabilities

### New Capabilities
- (tidak ada)

### Modified Capabilities
- `profile-organizing`: Group/Item menjadi Filter/Opsi Filter; Label dihapus dan diganti
  filter bawaan Pengelola & Label yang tidak dapat dihapus.
- `profile-custom-data`: single key-value teks bebas diganti field global bertipe
  (str, angka, date, datetime, option, multioption) dengan nilai per profile.
- `profile-search`: pencarian dan filter memakai Filter/Opsi Filter serta nilai field
  bertipe; filter label dihapus.
- `profile-management-ui`: navigasi sidebar diubah (Profil, Filter, Field, Tabel); halaman
  manajemen label diganti halaman filter yang ramah pengguna dan halaman field; halaman
  detail menampilkan filter dan field, bukan label/key-value bebas.

## Impact

- Migrasi SQLite otomatis: `groups` → `filters`, `group_items` → `filter_options`,
  `profile_group_items` → `profile_filter_options`, `labels` → opsi filter `Label`,
  `profile_kv` → `kv_fields` + `profile_field_values` (tipe teks).
- Command Tauri berubah: command group/label diganti command filter; command KV diganti
  command field global + `set_profile_field_value`; `list_profiles` filter memakai
  `optionIds`.
- Frontend: hapus rute `/labels` & `/groups`; tambah `/filters` & `/fields`; update halaman
  daftar, detail profile, sidebar, dan CSS filter UI.
