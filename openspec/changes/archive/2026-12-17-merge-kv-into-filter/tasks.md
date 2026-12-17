# Tasks

## 1. Backend Database & Query

- [x] 1.1 Ubah skema `db.rs`: hapus tabel filter/label lama (drop data), tambah `builtin_key` pada `kv_fields`, seed field bawaan `Pengelola` (multioption) & `Label` (label), tolak hapus field bawaan; tambah tipe `label` (comma-separated seperti tags); update test migrasi & test field bawaan; verifikasi `cargo test db`.
- [x] 1.2 Implementasi `list_filter_facets` (option/multioption/tags/label dengan count) dan filter `list_profiles` berbasis `filters: [{fieldId, values}]` (OR dalam field, AND antar field, tags/label utuh bukan substring, option case-insensitive); hapus query filter lama; update test search/filter; verifikasi `cargo test db`.
- [x] 1.3 Update `models.rs`, `commands.rs`, `lib.rs` ke kontrak baru (`list_filter_fields`, `create_filter_field`, `rename_filter_field`, `delete_filter_field`, `create_filter_field_option`, `delete_filter_field_option`, `set_profile_field_value`, `list_filter_facets`); hapus model/command filter lama; verifikasi `cargo test` dan `cargo check`.

## 2. Frontend Filter & Halaman

- [x] 2.1 Perbaiki `ConfirmDialog.svelte` (svelte:window di luar blok) dan pastikan semua aksi hapus memakai dialog konfirmasi in-app (`askConfirm`); verifikasi `pnpm run check`.
- [x] 2.2 Update `types.ts` & `api.ts` (FilterFacet, KvFieldType `label`, ProfileFilter `filters`, command filter baru; hapus command filter lama); update `Sidebar.svelte` jadi `Profil`, `Filter`, `Tabel`; hapus rute `/fields`; verifikasi `pnpm run check`.
- [x] 2.3 Ubah `/filters` menjadi halaman manajemen field/filter bertipe (tambah field nama+tipe, kartu field: rename, badge tipe, badge Bawaan tanpa tombol hapus untuk builtin, hapus non-bawaan dengan konfirmasi, kelola opsi option/multioption); hapus komponen FilterCard lama yang tidak dipakai; verifikasi `pnpm run check`.
- [x] 2.4 Update halaman daftar `/`: panel filter dari `listFilterFacets` (field option/multioption/tags/label, nilai + count, toggle, atur ulang, collapsible), kirim `filters` ke `listProfiles`; update `ProfileList` hapus tampilan `filterOptions`; verifikasi `pnpm run check`.
- [x] 2.5 Update halaman detail `/profiles/[id]`: section Filter berisi semua field bertipe (termasuk label/tags sebagai input tag, option/multioption, text/angka/date/datetime); hapus section filter lama; tetap Tabel Custom; verifikasi `pnpm run check`.

## 3. Dokumentasi & Verifikasi

- [x] 3.1 Update README (Filter = field key-value bertipe, tipe `label`, field bawaan Pengelola & Label, filter facet, hapus fitur filter lama, dialog konfirmasi); verifikasi sesuai aplikasi.
- [x] 3.2 Jalankan `cargo test`, `cargo check`, `pnpm run check`, `pnpm run build`; perbaiki seluruh kegagalan.
- [x] 3.3 Tandai semua task selesai, validasi `openspec validate merge-kv-into-filter --strict`, arsipkan change, verifikasi spec utama di `openspec/specs/`.
