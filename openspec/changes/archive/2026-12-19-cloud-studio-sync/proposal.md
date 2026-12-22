# Proposal

## Why

Studio memiliki beberapa komputer (sebagian berbagi akun Google/Gmail yang sama, sebagian
berbeda), satu komputer OS account dipakai bergantian shift oleh beberapa operator, data
Master Channel sudah terisi sebagian di beberapa komputer, dan definisi atribut masih
berbeda antar komputer. Backend `live_manager` sudah online (Django 5.2 + DRF + SimpleJWT +
PostgreSQL, custom `Users` email-based) tetapi belum punya auth SSO atau fitur sinkronisasi
metadata Swaloka Profiles.

Saat ini Swaloka Profiles menyimpan metadata di SQLite lokal (`metadata.db`) dan data Chrome
di folder `profiles/<uuid>` per komputer. Chrome profile login harus tetap lokal; folder
path lama tidak boleh berubah agar Chrome tidak meminta login ulang.

## What Changes

- **Backend `live_manager`** (repo/app Django backend terpisah):
  - Tambah app Django baru `apps/studio_sync` (owner-scoped terhadap `Users`, mengikuti
    pola `apps.channels`) berisi model definisi atribut/opsi, logical profile, channel row,
    device, revision/sync, dan staging snapshot bootstrap.
  - Endpoint `/api/v1/studio-sync/...` untuk katalog/import per Pengelola/Gmail, device
    registration/list/revoke, bootstrap snapshot, merge/conflict review, pull/push delta.
  - Auth SSO ke server: desktop app melakukan login/SSO ke server `live_manager` memakai
    **akun studio yang sudah ada** (bukan Google OAuth) melalui **`django-oauth-toolkit`
    (app `oauth2_provider`)**: browser sistem membuka `/o/authorize/` (memakai sesi/login
    Django existing), lalu alur OAuth2 Authorization Code + PKCE di `/o/token/`. Satu akun
    `Users` = **akun bersama satu studio** yang dipakai semua komputer/operator di studio
    tersebut (bukan akun per operator); identitas operator untuk audit dicatat terpisah lewat
    operator aktif/Pengelola. Login cloud bersifat opsional di desktop (tidak memaksa login
    saat update app). OAuth Application public default (client_id desktop, redirect loopback,
    scope, PKCE, skip consent) dibuat otomatis lewat data migration sehingga tidak ada setup
    manual OAuth app/scope/consent di admin server.
- **Swaloka Profiles desktop**:
  - Migrasi lokal SQLite dengan mapping cloud: `cloud_profile_id`, `gaia_id`, `account_key`,
    `device_id`, `sync_revision/state`, tanpa mengubah `id` UUID lokal, `data_dir`, atau
    folder Chrome lama.
  - Device identity persisten lintas uninstall/reinstall: simpan UUID di OS keychain, fallback
    UUIDv5 dari OS machine ID, tidak ikut backup.
  - UI Cloud Import/Setup: login SSO akun studio on-demand, pilih operator aktif/Pengelola
    atau Gmail (bisa kombinasi), auto-match Gmail/GAIA dengan Chrome profile lokal, preview,
    import/merge hanya logical profile terpilih, status profile tanpa Chrome lokal, serta
    bootstrap wizard. Operator aktif dipakai untuk atribusi/audit, bukan untuk login.
  - Sinkronisasi delta (push/pull) untuk perubahan channel/atribut dengan revision dan
    conflict handling; trigger saat startup/focus/edit; filter/search tetap dieksekusi lokal
    di SQLite sehingga performa dan perilaku filter tidak berubah.
- **Bootstrap data lama**: setiap komputer upload snapshot lokal ke staging Django; definisi
  atribut di-merge menjadi canonical (review konflik tipe/opsi); profile di-merge berdasarkan
  `gaia_id`/Gmail; baris channel di-merge berdasarkan nama channel ter-normalisasi dengan
  aturan non-empty merge dan review untuk nilai bentrok; admin approve sebelum publish.
- **Export/import backup lokal** tetap dipertahankan sebagai backup offline/fallback (bukan
  bagian utama change ini).

## Capabilities

### New Capabilities
- `studio-cloud-sync`: identity device, SSO cloud, bootstrap/merge, import per Pengelola/Gmail,
  sinkronisasi metadata channel/atribut tanpa memindahkan data Chrome.

### Modified Capabilities
- (tidak ada; perilaku filter lokal dipertahankan)

## Impact

- Backend: tambah dependency `django-oauth-toolkit` (`oauth2_provider`, PKCE wajib untuk
  public client), app `studio_sync`, migration PostgreSQL termasuk seed OAuth Application
  default, endpoint di `core/urls.py`, settings `INSTALLED_APPS`/scope OAuth2 default di kode.
  Tidak perlu Google OAuth/allauth dan tidak ada langkah admin manual.
- Desktop: dependency OAuth/keyring/HTTP client, migrasi SQLite, command/API sync, halaman
  Cloud/Sync, keychain token, test Rust.
- Tidak ada upload folder Chrome/cookie; path lokal dan login Chrome tidak tersentuh.
- Rilis bertahap: plan ini belum mengubah kode apa pun.
