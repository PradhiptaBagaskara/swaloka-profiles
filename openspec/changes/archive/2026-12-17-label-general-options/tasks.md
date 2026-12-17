# Tasks

## 1. Backend

- [x] 1.1 Ubah `db.rs`: izinkan opsi untuk tipe `label`, validasi/simpan nilai `label` sebagai JSON array opsi kanonik, cleanup opsi label, facet & filter label memakai opsi terdefinisi; tambah test; verifikasi `cargo test db`.
- [x] 1.2 Tambah migrasi nilai field `label` lama (comma-separated → JSON array + buat opsi dari label lama) + test idempotensi; verifikasi `cargo test`.

## 2. Frontend

- [x] 2.1 Update `FieldCard.svelte` agar mengelola opsi untuk tipe `label`; update halaman detail `/profiles/[id]` agar `label` dirender sebagai chip pilihan opsi (bukan input tag bebas), hint bila belum ada opsi; verifikasi `pnpm run check`.
- [x] 2.2 Update copy halaman Filter/README (label dibuat di halaman filter, diterapkan di profile); verifikasi `pnpm run build`.

## 3. Verifikasi & Arsip

- [x] 3.1 Jalankan `cargo test`, `cargo check`, `pnpm run check`, `pnpm run build`; validasi `openspec validate label-general-options --strict`, arsipkan change, verifikasi spec utama.
