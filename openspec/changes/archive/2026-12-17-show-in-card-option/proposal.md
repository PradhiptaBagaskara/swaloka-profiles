# Proposal

## Why

User ingin mengatur atribut mana yang nilainya langsung terlihat di kartu profil pada daftar
profile, tanpa harus membuka detail. Diperlukan opsi boolean per atribut `showInCard`
(lawan dari `showInFilter`) agar tampilan kartu dapat disesuaikan.

## What Changes

- Menambahkan opsi boolean **`showInCard`** (label UI `Tampilkan di kartu profil`) pada tiap
  atribut; default nonaktif untuk semua atribut (termasuk bawaan) dan dapat diubah user.
- Drawer detail atribut di `/attributes` menampilkan toggle `Tampilkan di kartu profil`.
- Daftar atribut di kiri menampilkan penanda status `Filter` dan `Kartu` (aktif).
- Kartu profil di halaman daftar profil menampilkan nilai atribut yang `showInCard` aktif dan
  tidak kosong dalam bentuk chip `Nama: nilai`; nilai `multioption`/`label` ditampilkan
  digabung koma; nilai kosong dilewati.
- `ProfileSummary` mengembalikan `cardFields` (fieldId, name, fieldType, value) untuk kartu.

## Capabilities

### New Capabilities
- (tidak ada)

### Modified Capabilities
- `profile-management-ui`: halaman manajemen atribut memiliki toggle `Tampilkan di kartu
  profil`; kartu profil di daftar profile menampilkan atribut yang `showInCard` aktif.

## Impact

- Backend: kolom `show_in_card` pada `kv_fields` (+ migrasi default 0), `KvField.show_in_card`,
  command `set_filter_field_show_in_card`, `ProfileSummary.card_fields`,
  `list_profiles`/`get_profile_summary` mengisi `card_fields`.
- Frontend: types/api, toggle di `AttributeDrawer.svelte`, penanda di daftar atribut,
  tampilan chip atribut di `ProfileList.svelte`, CSS.
