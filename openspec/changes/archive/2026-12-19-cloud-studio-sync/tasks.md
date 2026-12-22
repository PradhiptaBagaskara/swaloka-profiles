# Tasks

## Fase 1 — Backend `live_manager`: fondasi data & auth
- [x] 1.1 Buat app `apps/studio_sync` di backend `live_manager` (`apps/studio_sync/{models,api,services,migrations}`), daftarkan di `core/settings.py` dan `core/urls.py`; ikuti pola owner-scoped `apps/channels`.
- [x] 1.2 Model + migration: `AttributeDefinition`, `AttributeOption`, `LogicalProfile` (`cloud_id`, `gaia_id`, `normalized_email`, `gmail`, `pengelola`, `profile_values`, `revision`, `deleted_at`), `ChannelRow` (`cloud_id`, normalized name, cells JSON, `deleted_at`), `StudioRevision`, `Device`, `BootstrapSnapshot`, `SyncConflict`.
- [x] 1.3 Auth SSO server: pasang `django-oauth-toolkit` (`oauth2_provider`), include `/o/` URLs, setting default scope `studio_sync` + PKCE wajib di kode, data migration auto-seed/update Application public first-party (client_id tetap, authorization-code, redirect loopback, skip_authorization), konfigurasi `OAuth2Authentication` pada view studio_sync; tidak ada setup admin manual; tidak pakai Google OAuth/allauth; pertahankan `/api/v1/auth/token/` SimpleJWT existing.
- [x] 1.4 Endpoint device: register/list/revoke (`/api/v1/studio-sync/devices/`) dengan `X-Device-Id`; semua endpoint wajib auth + owner filter `request.user`; beberapa device memakai akun studio bersama, request ditolak bila device direvoke. Operator aktif dicatat terpisah untuk audit (bukan akun SSO per operator).
- [x] 1.5 Test backend: migrate dari DB kosong langsung menyediakan Application default; owner isolation; OAuth2 authorization code + PKCE via `oauth2_provider` (session login/redirect/token exchange/refresh, skip consent); device auto-register/revoke + cek device aktif; model constraints.

## Fase 2 — Bootstrap & merge data lama
- [x] 2.1 Endpoint staging snapshot per device (`POST/GET /api/v1/studio-sync/bootstrap/snapshots/`): payload definisi atribut/opsi/label, profile (`gaia_id`/Gmail/Pengelola/nilai), channel rows/cells.
- [x] 2.2 Service merge canonical definisi (match `scope+normalized name`, union opsi, conflict tipe/flag) + endpoint publish canonical + halaman/endpoint review konflik.
- [x] 2.3 Service merge logical profile (key `gaia_id` lalu Gmail) dan channel rows (normalized `Nama Channel`): non-empty wins, non-empty beda → `SyncConflict`, idempoten; test kasus Gmail sama antar device, channel parsial, atribut berbeda, duplikat nama channel.
- [x] 2.4 Endpoint publish bootstrap + summary hasil; tidak pernah menyimpan/merename `data_dir` lokal.

## Fase 3 — Cloud import & delta sync API
- [x] 3.1 `GET /api/v1/studio-sync/catalog` dengan filter `pengelola[]`, `gmail[]`, `gaia_id[]`, `since_revision`; OR dalam daftar, AND antar jenis; kembalikan definisi shared + profile terpilih + channel rows.
- [x] 3.2 `POST /api/v1/studio-sync/push` dengan `device_id`, `base_revision`, dirty changes; optimistic revision/tombstone; return revision baru + conflicts/changes server.
- [x] 3.3 `GET /api/v1/studio-sync/pull` delta; test push/pull, conflict cell non-overwrite, tombstone, cross-studio 403/404.
- [x] 3.4 Audit opsional: `updated_by` (operator/Pengelola/device) di revision log.

## Fase 4 — Desktop: migrasi lokal, identitas & SSO
- [x] 4.1 Migrasi SQLite lokal: kolom mapping `cloud_profile_id`, `gaia_id`, `account_key`, `device_id`, `cloud_revision`, `sync_state`, tabel `sync_meta` + mapping channel row; `data_dir`/folder lama tidak berubah; profile baru boleh folder `gaia_<id>`; identity update setelah login tidak rename folder.
- [x] 4.2 Device identity persisten: keychain OS + fallback UUIDv5 machine ID/random; registrasi ke Django; backup ZIP exclude device id/token.
- [x] 4.3 Rust OAuth2 PKCE client ke server `live_manager` (`/o/authorize/` + `/o/token/`, client_id default tertanam, browser sistem + loopback fixed-port callback) + keychain access/refresh token + refresh otomatis + endpoint base URL config; login cloud tidak memaksa saat startup/update; tidak ada Google OAuth.
- [x] 4.4 Test migrasi lokal, mapping identity, device ID fallback, client HTTP mock.

## Fase 5 — Desktop UI Cloud Import/Bootstrap/Sync
- [x] 5.1 Halaman/menu Cloud: status login akun studio bersama/device/last sync; pilihan operator aktif (atribusi) di halaman/setting; tombol Login SSO ke server, Sync Sekarang, Logout; banner opsional tanpa memblokir mode lokal.
- [x] 5.2 Dialog Cloud Import: mode Per Pengelola / Per Gmail / kombinasi, auto-match Gmail/GAIA dengan Chrome profile lokal, preview jumlah profile/channel, import upsert hanya logical profile terpilih; profile tanpa Chrome lokal launch disabled.
- [x] 5.3 Bootstrap wizard upload snapshot lokal ke staging, status menunggu canonical publish, pull hasil merge; tampilkan conflict review (profile/channel/atribut) dengan pilihan nilai, tidak auto-timpa non-kosong.
- [x] 5.4 Sync delta: trigger startup/window focus/debounce setelah edit + tombol manual; queue dirty saat offline; apply pull transaksi SQLite; filter/search tetap lokal.
- [x] 5.5 UI conflict list + tombol resolve; test frontend check/build.

## Fase 6 — Verifikasi & rilis bertahap
- [x] 6.1 Backend: `uv run pytest` (test_studio_sync + existing regression), `ruff`, `mypy`; migration check.
- [x] 6.2 Desktop: `cargo test`, `cargo check`, `pnpm run check`, `pnpm run build`; test round-trip bootstrap/sync dengan server dev.
- [x] 6.3 Dokumentasi singkat alur SSO ke server (browser session + PKCE)/bootstrap/import/sync, catatan deploy cukup `migrate` tanpa setup OAuth app manual, dan catatan keamanan (token keychain, folder Chrome tidak diupload, backup lokal fallback).
- [x] 6.4 Validasi OpenSpec strict lalu arsipkan setelah implementasi selesai.

## Catatan keputusan terbuka
- Provider SSO sudah diputuskan: `django-oauth-toolkit` (`oauth2_provider`) di server `live_manager` dengan akun studio existing — bukan Google OAuth; port loopback terdaftar (mis. 53682) vs validator loopback dinamis dipilih saat implementasi.
- Apakah channel studio perlu bisa diedit realtime bersamaan atau cukup optimistic revision/last-write-wins + review conflict.
- Apakah operator shift cukup memakai pilihan operator aktif di app untuk audit atau perlu login terpisah (di luar akun studio bersama); plan default: pilihan operator aktif, bukan SSO per operator.
