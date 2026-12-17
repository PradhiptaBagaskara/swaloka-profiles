# Proposal

## Why

Profile yang dibuat lewat aplikasi bisa diisi nama/email awal, lalu user login Google asli di
Chrome. Chrome memperbarui file profilnya (`Local State` dan `Default/Preferences`), tetapi
aplikasi selama ini hanya membaca metadata saat import/deteksi; detail profile tetap
menampilkan email lama/random. Metadata profile perlu disinkronkan dari file Chrome.

## What Changes

- Backend membaca `Local State` (`profile.info_cache.Default`) dan
  `Default/Preferences` (`account_info[].email`, `profile.name`) dari direktori profil
  terisolasi saat daftar/detail profile dimuat.
- Metadata SQLite (`name`, `email`) diperbarui **hanya jika Chrome memiliki nilai non-kosong**
  dan berbeda; bila Chrome tidak punya email/nama atau kosong, nilai yang sudah diisi di
  aplikasi tidak diubah/dihapus.
- Sinkronisasi berjalan otomatis (dan idempoten) sebelum `list_profiles`/`get_profile`;
  kegagalan membaca file tidak membuat daftar/detail gagal.
- Frontend me-refresh daftar/detail profile saat jendela aplikasi kembali fokus (mis. setelah
  login di Chrome), sehingga hasil sinkronisasi langsung terlihat.
- Tambah unit test sinkronisasi: update email/nama dari Chrome, pertahankan nilai lama saat
  file Chrome kosong/tidak ada, dan idempoten.

## Capabilities

### New Capabilities
- (tidak ada)

### Modified Capabilities
- `chrome-profile-import`: profile metadata disinkronkan dari file profil terisolasi tanpa
  menimpa nilai app bila Chrome kosong.

## Impact

- `src-tauri/src/chrome.rs`: helper ekstraksi metadata sync + `sync_profile_metadata` /
  `sync_all_profile_metadata` + test.
- `src-tauri/src/db.rs`: `update_profile_metadata` (guard nilai kosong).
- `src-tauri/src/commands.rs`: panggil sync sebelum list/get profile.
- `src/routes/+page.svelte` dan `src/routes/profiles/[id]/+page.svelte`: refresh saat window
  focus.
