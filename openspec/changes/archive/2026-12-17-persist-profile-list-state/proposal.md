# Proposal

## Why

Saat user mengisi pencarian atau memilih filter di daftar profile lalu membuka halaman detail
dan menekan tombol kembali, pencarian dan filter tereset karena state hanya disimpan di
komponen halaman daftar yang di-unmount saat navigasi.

## What Changes

- Menyimpan state daftar profile (`searchQuery` dan `selectedFilters`) di store modul
  (`.svelte.ts`) yang bertahan selama navigasi SPA dan disinkronkan ke `sessionStorage`
  sehingga tetap ada saat kembali dari halaman detail (dan refresh dalam sesi yang sama).
- Halaman daftar profile membaca/menulis state dari store tersebut.

## Capabilities

### New Capabilities
- (tidak ada)

### Modified Capabilities
- `profile-management-ui`: pencarian dan filter daftar profile dipertahankan saat user
  membuka detail profile lalu kembali.

## Impact

- Frontend saja: file baru `src/lib/profileListState.svelte.ts`, perubahan
  `src/routes/+page.svelte`. Backend tidak berubah.
