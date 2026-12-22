# Proposal

## Why

Saat ini desktop melakukan polling sync setiap 5 detik dan halaman web studio setiap 10 detik, sementara setiap pull selalu mengirim semua definisi atribut. Untuk studio dengan beberapa komputer dan browser terbuka, ini menciptakan request dan query database berulang walaupun data tidak berubah (beban mirip self-DDoS). Sync realtime event-driven (SSE/WebSocket) terlalu kompleks untuk kebutuhan sekarang karena backend production masih memakai gunicorn sync worker; pendekatan trigger-based memberi pengurangan beban terbesar dengan perubahan paling sederhana.

## What Changes

- Desktop (`Swaloka Profiles`):
  - Hapus `setInterval` auto-sync 5 detik dan penjadwalan sync otomatis setelah setiap perubahan lokal.
  - Sync hanya dipicu oleh event nyata: startup aplikasi, window focus, kembali visible dari hidden, setelah edit lokal (single-flight), dan tombol **Sync Sekarang** manual.
  - Tetap single-flight/coalesced, tidak reload UI saat user sedang mengetik, dan pause saat app hidden.
- Desktop Cloud page:
  - Cek revision ringan sebelum pull saat focus/visible/manual; pull delta hanya jika revision berubah.
- Backend `live_manager` (API `/api/v1/studio-sync/`):
  - Tambah endpoint ringan `GET /revision/` yang mengembalikan revision saat ini (dan revision definisi) dengan dukungan `ETag`/`304 Not Modified`.
  - Pull delta hanya mengirim `definitions` saat revision definisi berubah sejak revision yang diketahui klien; compact response dipertahankan untuk field lain.
- Halaman web `/studio-sync/`:
  - Hapus `refreshAll` berkala 10 detik; refresh saat halaman/​tab dibuka, kembali fokus/visible, setelah CRUD, dan tombol Refresh manual; cek revision ringan dulu sebelum memuat ulang data besar.
- Non-goals: SSE/WebSocket/Redis pubsub, pagination/batch API besar, perubahan skema data yang tidak diperlukan, dan jaminan update realtime <2 detik antar klien. Ini bisa menjadi change lanjutan bila diperlukan.

## Capabilities

### New Capabilities

- (tidak ada)

### Modified Capabilities

- `studio-cloud-sync`: perubahan requirement sinkronisasi delta dari polling berkala menjadi trigger-based dengan endpoint revision ringan dan pull definisi kondisional.

## Impact

- `src/routes/+layout.svelte`, `src/routes/cloud/+page.svelte`, `src-tauri/src/cloud.rs` (trigger sync, single-flight, revision check, metadata `sync_meta` untuk revision definisi bila diperlukan).
- Backend `live_manager`: `apps/studio_sync/api/views.py`, `api/urls.py`, `services/studio_sync.py` (endpoint `/revision/`, ETag/304, filter definisi di pull).
- Template web `apps/studio_sync/templates/studio_sync/index.html` (hapus refreshAll berkala, trigger focus/visible/manual + revision check).
- Test backend (`tests/test_studio_sync`), test Rust desktop, `svelte-check`/build.
- Tidak ada dependency baru, tidak mengubah data Chrome lokal, tidak mengubah kontrak auth/OAuth2.
