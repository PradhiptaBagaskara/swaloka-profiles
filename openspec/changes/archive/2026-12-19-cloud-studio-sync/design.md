# Design

## Temuan backend `live_manager` (app Django terpisah)

- Django 5.2 + DRF + SimpleJWT (`/api/v1/`, app `apps.users`) + PostgreSQL + pytest.
- Custom `Users` model: email unique, `is_superuser`/`is_staff`; login web session via
  `apps/users/auth`, API JWT via `/api/v1/auth/token/` + `/refresh/`.
- Pola domain owner-scoped: `apps/channels/models/channel.py` (`owner = FK(Users)`),
  service `ChannelService` memfilter `owner=request.user`, DRF view + serializer; app
  terdaftar di `core/settings.py` (`INSTALLED_APPS`) dan `core/urls.py`.
- Belum ada SSO/OIDC/allauth/oauth provider dan belum ada fitur studio_sync.
- Test tersedia di `tests/` dengan pytest-django, factory-boy, fixture `operator`,
  `client_operator`, `client_superuser`, `_no_celery_dispatch`.

## Backend plan (di `live_manager/`)

### App baru `apps/studio_sync`
- Tambah `"apps.studio_sync"` di `core/settings.py`; include
  `apps.studio_sync.api.urls` di `core/urls.py` dengan prefix `api/v1/`; migrations.
- Model (semua owner FK `Users`, satu akun = satu studio):
  - `AttributeDefinition`: `owner`, `scope` (`profile`/`channel`), `name`, `normalized_name`,
    `field_type`, `show_in_filter`, `show_in_card`, `position`, `deleted_at`, timestamps;
    unique `(owner, scope, normalized_name)`. Opsi disimpan `AttributeOption` (name,
    normalized_name, position) atau JSON list.
  - `LogicalProfile`: `cloud_id UUID` (PK), `owner`, `gaia_id` nullable, `normalized_email`,
    `gmail` nullable, `name`, `pengelola` JSONField (denormalisasi dari nilai atribut
    Pengelola untuk query import), `profile_values` JSONField/atau `ProfileAttributeValue`
    EAV, `deleted_at`, `revision`, `updated_at`; unique constraint
    `(owner, account_key)` / `(owner, gaia_id)` sesuai kunci.
  - `ChannelRow`: `cloud_id UUID`, `profile FK`, `name`, `normalized_name`, `position`,
    `cells` JSONField keyed canonical attribute ID/name, `updated_at`, `deleted_at`;
    unique `(profile, normalized_name)` (atau conflict review jika menghadapi duplikat).
  - `StudioRevision`: `owner` one-to-one, `revision` integer (naik setiap perubahan sukses).
  - `Device`: `owner`, `device_id UUID`, `name`, `platform`, `app_version`,
    `last_seen_at`, `last_revision`, `revoked_at`; unique `(owner, device_id)`.
  - `BootstrapSnapshot`: `owner`, `device`, `payload JSONField`, `created_at`, `status`
    (`staged`/`merged`/`applied`), `conflict_count`.
  - `SyncConflict`: `owner`, `entity_type`, `entity_key`, `local_value`, `server_value`,
    `device`, `resolved_at`, `resolution`.
- API (Bearer SimpleJWT, semua query owner-scoped):
  - OAuth2 server memakai endpoint standar `oauth2_provider`: `/o/authorize/` (session
    login Django existing + PKCE) dan `/o/token/` (exchange code/refresh), `/o/revoke_token/`.
    Existing `/api/v1/auth/token/` SimpleJWT tetap ada untuk API lama.
  - `POST/GET /api/v1/studio-sync/devices/`, `DELETE .../devices/<uuid>/` (revoke);
    semua device berada di bawah akun studio bersama; request wajib device aktif.
  - `POST /api/v1/studio-sync/bootstrap/snapshots/` — upload snapshot per device;
    `GET .../bootstrap/snapshots/`; endpoint preview/merge/publish canonical definitions
    dan logical profiles (admin UI server-rendered di manager atau API + halaman).
  - `GET /api/v1/studio-sync/catalog/?pengelola=&gmail=&gaia_id=&since=` — definisi + profile
    terpilih + channel rows; pagination/delta.
  - `POST /api/v1/studio-sync/push/` — `{device_id, base_revision, changes[]}`; server
    menerapkan dengan optimistic revision, menghasilkan `{revision, conflicts, changes[]}`.
  - `GET /api/v1/studio-sync/pull/?since=&pengelola=&gmail=` — perubahan server + revision.
- Merge bootstrap (service khusus + test):
  - Definitions: match `(scope, normalized_name)`; type conflict → conflict/tidak auto;
    options union; flags/pilihan diputuskan admin sebelum publish.
  - Profiles: match `(owner, gaia_id)` lalu `(owner, normalized_email)`; gabungkan nilai
    `ProfileAttributeValue`/cells: non-empty menang, kedua non-empty beda → `SyncConflict`.
  - Channel rows: match `(profile, normalized_name)`; union baris; merge cell field-by-field
    dengan aturan yang sama; row name default (`Key N`/`Channel N`) dapat diberi flag conflict.
  - Mapping device/local profile disimpan di sisi desktop; server cukup menyimpan logical
    profile + device yang meng-upload; server tidak menyimpan `data_dir`.
- Keamanan: endpoint wajib `IsAuthenticated`; semua `get`/query filter `owner=request.user`;
  tidak ada upload file Chrome; payload hanya metadata + nilai channel/atribut; rate limit
  sederhana/validasi ukuran; CSRF hanya untuk session web, JWT untuk desktop.

### Auth SSO detail — `django-oauth-toolkit` (`oauth2_provider`), bukan Google
- Login tetap memakai `Users` existing (`apps.users`) dan halaman login/session Django
  existing (email+password studio). Tidak menambah Google OAuth/`django-allauth`.
- **Satu akun studio bersama**: semua komputer dan operator shift login memakai `Users`
  account studio yang sama pada `live_manager`; tidak ada akun SSO per operator. Semua data
  studio_sync tetap `owner = FK(Users)` akun bersama tersebut.
- Gunakan **`django-oauth-toolkit`** (`oauth2_provider` app):
  - Tambah dependency, `"oauth2_provider"` ke `INSTALLED_APPS`, include
    `path("o/", include("oauth2_provider.urls", namespace="oauth2_provider"))`, migrate.
  - Settings `OAUTH2_PROVIDER`: scope `studio_sync` (dan scope read/write bila perlu),
    PKCE required untuk public client (default DOT 3.4 / set `PKCE_REQUIRED=True`), izinkan
    redirect loopback; scopes/metadata sesuai kebutuhan.
  - **Auto-provision Application (tanpa setup manual)**: data migration di app
    `studio_sync` (dependent ke migrasi `oauth2_provider`) membuat/menjaga satu Application
    first-party desktop dengan `client_id` tetap yang ditanam di desktop app (mis.
    `swaloka-profiles-desktop`), `client_type=public` (tanpa client secret),
    `authorization_grant_type=authorization-code`, `skip_authorization=True`, redirect URI
    loopback terdaftar (`http://127.0.0.1:53682/callback`; port tetap exact-match DOT atau
    validator loopback localhost), scope `studio_sync`. Default scope/PKCE required ada di
    settings kode, bukan setup admin/env manual tambahan. Deploy cukup menjalankan `migrate`.
  - Migration idempotent: jika Application dengan client_id itu sudah ada, update field yang
    perlu tanpa membuat duplikat dan tanpa menimpa data user/studio.
  - Flow desktop:
    1. Desktop membuat `state` + `code_verifier`, `code_challenge=S256`, listen loopback,
       buka browser ke `/o/authorize/?response_type=code&client_id=...&redirect_uri=...&scope=studio_sync&state=...&code_challenge=...&code_challenge_method=S256`.
    2. Browser memakai session Django existing: sudah login langsung lanjut; belum login
       tampil halaman login studio existing lalu redirect balik.
    3. `oauth2_provider` mengeluarkan `code` ke loopback.
    4. Desktop `POST /o/token/` (`grant_type=authorization_code`, `code`, `redirect_uri`,
       `client_id`, `code_verifier`) → access token + refresh token DOT.
    5. Refresh via `/o/token/` (`grant_type=refresh_token`) saat access expired; token
       disimpan di OS keychain per device. Revoke token via `/o/revoke_token/` saat logout.
  - Studio_sync DRF views memakai
    `oauth2_provider.contrib.rest_framework.OAuth2Authentication` (authentication_classes
    eksplisit; jangan campur SimpleJWT Bearer di view yang sama karena keduanya membaca
    `Authorization: Bearer`). Existing `/api/v1/auth/token/` SimpleJWT tetap untuk API lama.
  - Device tetap dibedakan lewat `X-Device-Id` + model `Device`; setiap request studio_sync
    menolak device yang belum terdaftar/direvoke. DOT Application tidak perlu satu per device;
    satu public client + device_id cukup untuk membedakan komputer. Device otomatis
    didaftarkan setelah token exchange pertama (tanpa approval admin).
- Keamanan: PKCE wajib, state wajib, redirect loopback hanya localhost/127.0.0.1, token
  disimpan keychain, rate limit login/authorize, HTTPS di produksi.
- Identitas operator: karena akun SSO sama, pilih **operator aktif** di app (opsi mis.
  `Pengelola` A/B) atau ambil dari atribut Pengelola profile; sertakan `operator_id/label` +
  `device_id` pada audit/push. Ini atribusi operasional, bukan batas keamanan akses studio;
  kalau nanti butuh isolasi keamanan per operator harus ditambah auth/otorisasi terpisah.

## Desktop Swaloka Profiles plan

### Local SQLite migration (tanpa merusak folder Chrome)
- `profiles.id` UUID lokal dan `data_dir` tetap. Tambah kolom/tabel:
  - `profiles`: `cloud_profile_id TEXT NULL`, `gaia_id TEXT NULL`, `account_key TEXT NULL`
    (normalized Gmail/GAIA), `device_id TEXT`, `cloud_revision INTEGER DEFAULT 0`,
    `sync_state TEXT DEFAULT 'local'` (`local`/`cloud_dirty`/`synced`/`conflict`).
  - tabel `sync_meta(device_id, studio_id, last_revision, last_sync_at, token_key_ref)`.
  - tabel mapping channel row local→cloud row (jika local row ID integer tidak dijadikan
    UUID; mapping by cloud_id + profile + normalized name).
- Migrasi path: profile lama **tidak di-rename**; profile baru boleh memakai folder
  `profiles/gaia_<id>` (atau sanitized Gmail), tetapi `data_dir` selalu disimpan relatif di
  DB. Jika identitas baru diketahui setelah login, jangan rename folder; hanya update mapping.
- Device ID: keychain OS; fallback UUIDv5(dari OS machine ID) / random; tidak ikut backup.

### OAuth + cloud client (Rust)
- Tambah HTTP client (reqwest/ureq) + keyring/secret storage; endpoint base URL config.
- PKCE flow: buka browser ke `/o/authorize/` server `live_manager` → loopback callback →
  `POST /o/token/` (authorization_code + code_verifier) → simpan DOT access/refresh token
  keychain; refresh via `/o/token/` grant_type=refresh_token. Refresh otomatis; 401 → refresh → jika gagal minta login
  hanya saat aksi cloud/manual. Tidak memblokir startup/local feature.
- Device register otomatis setelah login: kirim `device_id`, hostname, platform, app version.
- Semua request cloud pakai `Authorization: Bearer` + `X-Device-Id`.

### UI & sync behavior
- Menu/tombol **Cloud** (sidebar atau halaman `/cloud`):
  - status login/studio/device/last sync; tombol Login SSO, Sync Sekarang, Logout.
  - **Cloud Import**: mode Per Pengelola (multi select operator) / Per Gmail (searchable
    checklist) / kombinasi; auto-match Gmail/GAIA dari Chrome profile lokal; preview jumlah
    profile & channel; tombol Import; status profile tanpa Chrome lokal (launch disabled).
  - **Bootstrap wizard** untuk kondisi awal: upload snapshot lokal ke staging Django,
    tampilkan status menunggu publish canonical, lalu pull hasil merge/conflict.
  - Tampilkan conflict list & pilihan nilai bila ada; tidak auto-timpa nilai non-kosong.
- Sync triggers: startup, window focus, setelah perubahan relevan (debounce), manual Sync.
- Local filter/search tetap memakai SQLite lokal (kolom/tabel yang sama) sehingga perilaku
  filter identik; data hasil pull meng-update SQLite dalam transaksi.
- Backup/restore ZIP lokal tetap fitur terpisah; jangan sertakan token/device credentials.
- Profil tanpa Chrome lokal: metadata tetap ada; tombol buka Chrome disabled sampai
  folder/profile lokal di-import/ditautkan.

## Pengujian & validasi

- Backend pytest (`tests/test_studio_sync/`): owner isolation, auth SSO exchange
  (browser session + code exchange), device register/revoke, bootstrap merge definitions/profiles/channels +
  conflict non-overwrite, import filter Pengelola/Gmail, push/pull revision/conflict,
  tombstone, offline not server-side.
- Desktop Rust tests: migrasi SQLite mapping tanpa mengubah data_dir; merge laporan conflict;
  mock HTTP sync; device ID stability fallback/UUID; tidak menyertakan device credential di
  backup.
- Desktop svelte-check/build; backend ruff/mypy/pytest.
- Tahap implementasi terpisah: backend model + auth + bootstrap service dulu, lalu desktop
  mapping + SSO + import/sync UI; rilis bertahap dengan `workflow_dispatch` manual bila perlu.
