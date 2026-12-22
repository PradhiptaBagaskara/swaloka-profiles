# Tasks

## 1. Backend `live_manager`: revision endpoint & pull kondisional

- [x] 1.1 Tambah helper service untuk menghitung `definitions_revision` owner dari revision definisi atribut (termasuk definisi terhapus; fallback 0). Verifikasi: unit test memastikan nilai berubah saat atribut/opsi dibuat/diubah/dihapus dan tetap sama saat hanya profil/channel berubah.
- [x] 1.2 Tambah endpoint `GET /api/v1/studio-sync/revision/` yang mengembalikan `{revision, definitions_revision}` dengan header `ETag: "<revision>-<definitions_revision>"` dan `Cache-Control: no-store`; return `304 Not Modified` saat `If-None-Match` cocok. Daftarkan di `apps/studio_sync/api/urls.py`. Verifikasi: test API untuk 200, 304, auth/scope, dan session web lulus.
- [x] 1.3 Tambah parameter opsional `definitions_revision` di `PullView`/`StudioSyncService.pull`; response selalu menyertakan `definitions_revision`, dan key `definitions` hanya dikirim bila parameter tidak ada atau nilainya berbeda dari revision server. Verifikasi: test pull membuktikan definisi tidak dikirim saat revision sama, dikirim saat berbeda, dan perilaku lama tetap saat parameter tidak dikirim.
- [x] 1.4 Pastikan seluruh mutasi definisi/opsi/deletion menaikkan revision definisi yang dipakai helper 1.1 (perbaiki service bila perlu). Verifikasi: `pytest -q tests/test_studio_sync`, `ruff check apps/studio_sync tests/test_studio_sync`, dan `python manage.py check` lulus.
- [x] 1.5 Update `live_manager/README.md` bagian endpoint studio sync untuk mendokumentasikan `/revision/` dan parameter `definitions_revision` pull. Verifikasi: dokumentasi menyebut endpoint/parameter dengan benar dan sesuai implementasi.

## 2. Desktop Rust & sync trigger

- [x] 2.1 Tambah kolom `definitions_revision INTEGER NOT NULL DEFAULT 0` pada `sync_meta` (via `ensure_column` di `src-tauri/src/db.rs`) dan fieldterkait di `SyncMeta` (`src-tauri/src/cloud.rs`), load/update di `build_status`/helper. Verifikasi: `cargo test --lib` test migrasi schema idempoten lulus.
- [x] 2.2 Ubah `perform_sync`/`pull_cache_delta` agar memeriksa `GET /api/v1/studio-sync/revision/` dulu (bearer + `X-Device-Id`, `If-None-Match` bila tersedia); jika revision dan definitions revision sama, return tanpa pull. Jika berubah, pull dengan `since_revision` + `definitions_revision`, lalu simpan `definitions_revision` dari response/header. Tangani server lama (404 revision → fallback pull langsung). Verifikasi: test mock HTTP membuktikan skip saat unchanged, pull saat changed, dan definisi hanya di-apply saat disertakan.
- [x] 2.3 Ubah `src/routes/+layout.svelte`: hapus `setInterval` 5 detik, startup timer berulang, focus debounce, dan listener `swaloka:local-changed` untuk sync cloud; tambahkan trigger startup sekali, `window` focus, `visibilitychange` visible, dan single-flight/coalescing (`inFlight` + `pending`). Verifikasi: `pnpm run check` 0 error dan `grep` memastikan tidak ada timer polling sync 5 detik di layout.
- [x] 2.4 Pastikan tombol **Sync Sekarang** manual dan event `swaloka:cloud-synced` tetap berfungsi, serta edit command tetap pull delta sendiri di dalam `CLOUD_OP_LOCK` tanpa memicu schedule tambahan. Verifikasi: `cargo test --manifest-path src-tauri/Cargo.toml --lib` lulus dan build frontend sukses.
- [x] 2.5 Update `docs/cloud-sync.md` bagian sinkronisasi delta agar mendokumentasikan trigger-based sync, endpoint revision, dan pull definisi kondisional. Verifikasi: dokumentasi tidak lagi menyebut sync otomatis polling/interval tetap.

## 3. Web server `/studio-sync/`

- [x] 3.1 Hapus `setInterval(refreshAll, 10000)` dari template `apps/studio_sync/templates/studio_sync/index.html`; simpan revision terakhir di JS, cek `GET /api/v1/studio-sync/revision/` pada page load/focus/visibility visible, dan panggil `refreshAll` hanya jika revision berubah atau saat tombol Refresh manual/CRUD. Pertahankan guard modal terbuka dan input aktif. Verifikasi: test_ui_session memastikan HTML tidak memuat interval 10 detik dan skenario refresh tetap lulus.
- [x] 3.2 Update dokumentasi web server (README atau komentar/halaman) bila perlu untuk menjelaskan refresh berbasis revision/trigger. Verifikasi: catatan dokumentasi sesuai implementasi template.

## 4. Integrasi & verifikasi akhir

- [x] 4.1 Jalankan verifikasi end-to-end lokal: backend `pytest`, `ruff`, `manage.py check`; desktop `cargo check` dengan `RUSTFLAGS="-D warnings"`, `cargo test`, `pnpm run check`, `pnpm run build`. Verifikasi: semua perintah lulus tanpa warning/error.
- [x] 4.2 Verifikasi perilaku idle: buka desktop/web, pastikan tidak ada request `/pull/` atau `/catalog/` berkala dalam 1–2 menit tanpa trigger; lalu picu focus/edit/manual dan pastikan sync berjalan. Verifikasi: log server menunjukkan request hanya saat trigger.
- [x] 4.3 Validasi OpenSpec strict dan perbarui `rencana.md` bila ada perbedaan kecil dengan implementasi. Verifikasi: `openspec validate trigger-based-sync --strict` lulus.
