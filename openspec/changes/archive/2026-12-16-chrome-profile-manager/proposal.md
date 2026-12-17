# Proposal

## Why

Chrome bawaan menggabungkan semua profile/akun Google dalam satu `user-data-dir`, sehingga sulit mengelola dan mengisolasi profile untuk akun, klien, atau kebutuhan berbeda. Dibutuhkan aplikasi desktop (macOS dan Windows) untuk mengelola profile Chrome yang benar-benar terisolasi per profile/akun, lengkap dengan label, pengelompokan, metadata custom, dan pencarian.

## What Changes

- Menambahkan aplikasi desktop Tauri 2 + SvelteKit (TypeScript) untuk manajemen profile Chrome.
- Deteksi dan import profile Chrome yang ada di mesin (copy penuh tanpa cache) ke direktori data terkelola.
- Isolasi total per profile: setiap profile memakai `user-data-dir` sendiri dengan `Local State` yang hanya berisi satu entri profile (`Default`), sehingga menu profile Chrome hanya menampilkan akun profile tersebut.
- Dukungan argumen `--data-dir` untuk lokasi penyimpanan metadata SQLite dan folder profile.
- Label bebas per profile dan pengelompokan Group → Item (many-to-many) yang bisa difilter.
- Custom data per profile: daftar single key-value dan satu tabel dinamis (kolom dan baris).
- Pencarian lintas nama, email Gmail, label, group/item, key-value, dan isi sel tabel; dapat dikombinasikan dengan filter.
- Aksi launch profile ke Chrome terisolasi dan hapus profile beserta data direktorinya.

## Capabilities

### New Capabilities
- `chrome-profile-import`: deteksi profile Chrome, import salinan penuh terisolasi, pembentukan `Local State` satu profile, launch Chrome dengan `--user-data-dir`, hapus profile, dan root data `--data-dir`.
- `profile-organizing`: label bebas per profile serta group dan item dengan relasi many-to-many untuk filter.
- `profile-custom-data`: single key-value dan satu tabel custom dinamis (kolom, baris, sel) per profile.
- `profile-search`: pencarian teks dan filter label/group-item yang dapat dikombinasikan.

### Modified Capabilities
- (tidak ada)

## Impact

- Kode baru backend Rust di `src-tauri/src/` (`config.rs`, `models.rs`, `db.rs`, `chrome.rs`, `commands.rs`, `lib.rs`).
- Kode baru frontend Svelte di `src/` (API wrapper, tipe, komponen UI, state).
- Dependensi baru: `rusqlite` (bundled), `uuid`; plugin bawaan yang tidak terpakai dihapus.
- Data tersimpan di SQLite `<data-dir>/metadata.db` dan folder `<data-dir>/profiles/<id>/`.
