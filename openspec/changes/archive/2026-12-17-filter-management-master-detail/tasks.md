# Tasks

## 1. Implementasi UI

- [x] 1.0 Backend `show_in_filter`: kolom + migrasi, default berdasarkan tipe, seed builtin, command `set_filter_field_show_in_filter`, facet untuk tipe teks/angka/tanggal saat aktif, filter exact match; tambah test; verifikasi `cargo test`.
- [x] 1.1 Buat `src/lib/components/FilterFieldDrawer.svelte`: header + tombol tutup, edit nama (Enter/blur/Escape), badge tipe/bawaan, daftar opsi + count profil + hapus opsi, tambah opsi massal (koma/baris baru), hapus filter non-bawaan, transisi fly; verifikasi `pnpm run check`.
- [x] 1.2 Ubah `src/routes/filters/+page.svelte` menjadi master-detail: daftar kiri dengan pencarian + section Bawaan/Custom + item aktif, muat facets untuk count opsi, dialog `+ Filter Baru` (nama, tipe, opsi awal), tampilkan drawer saat item diklik; hapus `FieldCard.svelte`; verifikasi `pnpm run check`.
- [x] 1.3 Tambah CSS master-detail, daftar filter, drawer, animasi, dialog form; verifikasi `pnpm run build`.

## 2. Verifikasi & Arsip

- [x] 2.1 Jalankan `pnpm run check`, `pnpm run build`, `cargo test`; update README bila perlu; validasi `openspec validate filter-management-master-detail --strict`, arsipkan change, verifikasi spec utama.
