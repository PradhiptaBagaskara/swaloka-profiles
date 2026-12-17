# Tasks

## 1. Database & Migrasi

- [x] 1.1 Ubah skema `db.rs`: tabel `filters`/`filter_options`/`profile_filter_options`, `kv_fields`/`kv_field_options`/`profile_field_values`; hapus tabel labels/profile_kv; migrasi otomatis dari groups/labels/profile_kv lama + seed filter bawaan Pengelola & Label + test migrasi; verifikasi `cargo test db`.
- [x] 1.2 Implementasi query filter (`list_filters`, `create_filter`, `delete_filter` menolak bawaan, `create_filter_option`, `delete_filter_option`, `set_profile_filter_options`) dan ganti query profile/search/filter ke filter-opsi; verifikasi `cargo test db`.
- [x] 1.3 Implementasi field key-value bertipe (`list_kv_fields`, `create_kv_field`, `rename_kv_field`, `delete_kv_field`, `create_kv_field_option`, `delete_kv_field_option`, `set_profile_field_value` dengan validasi semua tipe) + test; verifikasi `cargo test db`.

## 2. Backend Commands

- [x] 2.1 Update `models.rs`, `commands.rs`, `lib.rs` sesuai kontrak baru (filter, field, profile summary/detail/filter); hapus command label/group/kv lama; verifikasi `cargo test` dan `cargo check`.

## 3. Frontend Data & Navigasi

- [x] 3.1 Update `src/lib/types.ts` dan `src/lib/api.ts` untuk Filter, Field, ProfileFieldValue, ProfileFilter.optionIds; update `Sidebar.svelte` (Profil, Filter, Field, Tabel) dan hapus rute `/labels` & `/groups`; verifikasi `pnpm run check`.
- [x] 3.2 Update halaman daftar `/` (panel filter collapsible per filter, tanpa label, kartu menampilkan opsi filter) dan `ProfileList.svelte`; verifikasi `pnpm run check`.
- [x] 3.3 Update halaman detail `/profiles/[id]`: section Filter (chips per filter + Kelola filter), section Field bertipe (input sesuai tipe + validasi error toast), tetap Tabel Custom; verifikasi `pnpm run check`.

## 4. Halaman Manajemen

- [x] 4.1 Buat ulang halaman `/filters` yang ramah pengguna: kartu filter, badge Bawaan, hapus filter non-bawaan, daftar opsi + count + hapus, form tambah opsi selalu terlihat, form tambah filter, refresh setelah mutasi; verifikasi `pnpm run check`.
- [x] 4.2 Buat halaman `/fields`: tambah field (nama+tipe), rename inline, hapus field, kelola opsi untuk option/multioption; verifikasi `pnpm run check`.
- [x] 4.3 Rapikan CSS filter/fields (kartu, spacing, chip, badge, responsive) dan pastikan halaman tabel tetap berfungsi; verifikasi `pnpm run build`.

## 5. Dokumentasi & Verifikasi

- [x] 5.1 Update README (Filter, filter bawaan Pengelola & Label, hapus Label, Field key-value bertipe, migrasi data, halaman baru); verifikasi sesuai aplikasi.
- [x] 5.2 Jalankan `cargo test`, `cargo check`, `pnpm run check`, `pnpm run build`; perbaiki semua kegagalan.
- [x] 5.3 Tandai seluruh task selesai, validasi `openspec validate filters-and-typed-fields --strict`, arsipkan change, dan verifikasi spec utama di `openspec/specs/`.
