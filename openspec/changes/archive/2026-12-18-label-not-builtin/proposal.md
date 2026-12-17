# Proposal

## Why

Atribut `Label` saat ini dibuat otomatis dan dilindungi sebagai atribut bawaan, padahal user
ingin `Label` menjadi atribut biasa yang dapat dikelola seperti atribut buatan sendiri.
Atribut bawaan yang tersisa hanya `Pengelola` (profil) dan `Nama Channel` (channel).

## What Changes

- `Label` dihapus dari daftar field bawaan yang dibuat otomatis saat database baru dibuat.
- Database lama yang masih memiliki `Label` dengan `builtin_key = 'label'` otomatis
  dibersihkan `builtin_key`-nya saat migrasi; atribut `Label`, opsi, dan nilai profile tetap
  dipertahankan sebagai atribut non-bawaan (dapat diganti nama, dipindah scope, dan dihapus).
- Atribut bawaan yang tersisa: `Pengelola` (scope profile) dan `Nama Channel` (scope channel).
- Copy UI dan README disesuaikan agar tidak menyebut `Label` sebagai atribut bawaan.

## Capabilities

### New Capabilities
- (tidak ada)

### Modified Capabilities
- `profile-custom-data`: atribut bawaan hanya `Pengelola` dan `Nama Channel`; `Label` bukan
  bawaan.
- `profile-organizing`: requirement field bawaan diperbarui; `Label` menjadi atribut biasa.
- `profile-management-ui`: section Bawaan tab Profil hanya berisi `Pengelola`; Label tampil
  sebagai atribut buatan saya bila ada.

## Impact

- Backend: `BUILTIN_FIELDS` tanpa `label`; migrasi `clear_label_builtin_flag`; test builtin,
  migrasi, sample, dan assertion jumlah field profile disesuaikan.
- Frontend: copy halaman Atribut/README.
- Verifikasi: `cargo test`, `cargo check`, `pnpm run check`, `pnpm run build`, arsip OpenSpec.
