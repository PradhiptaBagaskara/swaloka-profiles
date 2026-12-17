# Tasks

## 1. Database & Backend

- [x] 1.1 Ubah skema `db.rs`: tabel global `table_columns`, `profile_table_cells` mengarah ke `table_columns`, dan migrasi otomatis dari `profile_table_columns` lama; tambah unit test migrasi dan matriks tabel global.
- [x] 1.2 Implementasi CRUD label level aplikasi di `db.rs` (`create_label`, `rename_label`, `delete_label`, `set_profile_labels`) dan ganti pemakaian fungsi label lama di test/sample; verifikasi `cargo test db`.
- [x] 1.3 Implementasi `chrome::create_profile` (direktori terisolasi, `Local State` minimal satu entri `Default`, `First Run`, insert DB) beserta unit test; verifikasi `cargo test`.
- [x] 1.4 Perbarui `commands.rs` dan `models.rs` (command label global, command kolom tabel global, `create_profile`), hapus command lama, dan daftarkan di `lib.rs`; verifikasi `cargo test` dan `cargo check`.

## 2. Frontend Foundation

- [x] 2.1 Perbarui `src/lib/types.ts` dan `src/lib/api.ts` sesuai kontrak command baru; tambahkan `src/lib/toast.svelte.ts` untuk toast global; verifikasi `pnpm run check`.
- [x] 2.2 Implementasi ulang `+layout.svelte` + `Sidebar.svelte` navigasi collapsible (Profil, Grup, Label, Tabel) dengan ikon, active state, persist collapse di localStorage, footer info data dir; verifikasi `pnpm run check` dan halaman berpindah sesuai rute.
- [x] 2.3 Update `src/app.css` untuk layout sidebar collapsible, kartu aksi, panel filter, halaman manajemen, dan detail full-page; verifikasi `pnpm run build`.

## 3. Halaman Daftar Profil

- [x] 3.1 Ubah halaman `/` menjadi daftar profil dengan pencarian, panel filter label/group-item, tombol `+ Impor Profil` dan `+ Profil Baru`, modal create profile, dan navigasi ke detail saat kartu diklik; verifikasi `pnpm run check`.
- [x] 3.2 Tambahkan tombol pintasan `Buka Chrome` di kartu profile (tanpa membuka detail, ada state loading dan refresh setelah sukses) di `ProfileList.svelte`; verifikasi `pnpm run check` dan alur launch di daftar.
- [x] 3.3 Implementasi `CreateProfileModal.svelte` (nama wajib, email opsional) yang memanggil `create_profile` lalu refresh daftar dan membuka detail profile baru; verifikasi `pnpm run check`.

## 4. Halaman Detail Profil

- [x] 4.1 Buat rute `/profiles/[id]/+page.svelte` untuk detail profile full-page: header dengan kembali, identitas, tombol Buka Chrome & Hapus, label toggle dari label global + tautan Kelola label, group assignment + tautan Kelola grup, single KV CRUD; verifikasi `pnpm run check`.
- [x] 4.2 Tampilkan baris tabel custom di halaman detail memakai kolom global (tanpa edit/hapus kolom) dengan tambah/hapus baris, edit sel, tautan Kelola tabel; pastikan hapus profile kembali ke daftar; verifikasi `pnpm run check` dan `pnpm run build`.

## 5. Halaman Manajemen

- [x] 5.1 Implementasi `/labels/+page.svelte`: daftar label + jumlah pemakaian, tambah, ganti nama inline, hapus dengan konfirmasi, refresh setelah mutasi; verifikasi `pnpm run check`.
- [x] 5.2 Implementasi `/groups/+page.svelte`: daftar group + item + jumlah profile, buat group, tambah item, hapus item/group dengan konfirmasi; verifikasi `pnpm run check`.
- [x] 5.3 Implementasi `/table/+page.svelte`: daftar kolom global, tambah kolom, ganti nama inline, hapus kolom dengan konfirmasi bahwa berlaku untuk semua profile; verifikasi `pnpm run check`.

## 6. Dokumentasi & Integrasi

- [x] 6.1 Perbarui README (navigasi halaman, pembuatan profile baru, label/tabel app-level, catatan migrasi data); verifikasi isi sesuai aplikasi.
- [x] 6.2 Jalankan `cargo test`, `cargo check`, `pnpm run check`, `pnpm run build`; perbaiki seluruh kegagalan.
- [x] 6.3 Tandai semua task selesai, validasi `openspec validate profile-management-pages --strict`, arsipkan change dengan `openspec archive profile-management-pages --yes`, dan verifikasi spec utama di `openspec/specs/`.
