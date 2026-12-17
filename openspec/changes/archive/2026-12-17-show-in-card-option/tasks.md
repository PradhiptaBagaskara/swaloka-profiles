# Tasks

## 1. Backend

- [x] 1.1 Tambah kolom `show_in_card` + migrasi, model `KvField.show_in_card`, `ProfileCardField`, `ProfileSummary.card_fields`, fungsi `set_kv_field_show_in_card` + command `set_filter_field_show_in_card` (register di `lib.rs`), isi `card_fields` pada summary/list profiles; tambah test; verifikasi `cargo test` dan `cargo check`.

## 2. Frontend

- [x] 2.1 Update `types.ts` & `api.ts` (`showInCard`, `cardFields`, `setFilterFieldShowInCard`); tambah toggle `Tampilkan di kartu profil` di `AttributeDrawer.svelte` dan penanda status Filter/Kartu di daftar atribut; verifikasi `pnpm run check`.
- [x] 2.2 Tampilkan chip atribut (`Nama: nilai`) di `ProfileList.svelte` dari `profile.cardFields` + CSS; verifikasi `pnpm run build`.
- [x] 2.3 Update README (opsi `showInCard` / Tampilkan di kartu profil).

## 3. Verifikasi & Arsip

- [x] 3.1 Jalankan `cargo test`, `cargo check`, `pnpm run check`, `pnpm run build`; validasi `openspec validate show-in-card-option --strict`, arsipkan change, verifikasi spec utama.
