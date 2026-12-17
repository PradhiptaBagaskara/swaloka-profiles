# Tasks

## 1. Implementasi UI

- [x] 1.1 Buat `src/lib/components/FilterPopover.svelte` (pencarian opsi, accordion field, checkbox opsi + count, reset per field, link Kelola filter, tutup klik luar/Escape); verifikasi `pnpm run check`.
- [x] 1.2 Update `src/routes/+page.svelte`: toolbar search + tombol `Filter (n)`, baris pill filter aktif + `Atur ulang filter`, hapus panel filter lama, integrasikan popover; verifikasi `pnpm run check`.
- [x] 1.3 Tambah CSS popover/accordion/pill/responsif di `src/app.css`; verifikasi `pnpm run build`.

## 2. Verifikasi & Arsip

- [x] 2.1 Jalankan `pnpm run check`, `pnpm run build`, `cargo test` (memastikan backend tetap lulus); perbarui README bila perlu; validasi `openspec validate filter-popover-ui --strict`, arsipkan change, verifikasi spec utama.
