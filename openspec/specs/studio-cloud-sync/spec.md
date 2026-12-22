# studio-cloud-sync Specification

## Purpose
TBD - created by archiving change cloud-studio-sync. Update Purpose after archive.

## Requirements

### Requirement: SSO ke server dengan akun studio bersama
Backend `live_manager` SHALL menyediakan SSO/OAuth2 Authorization Code + PKCE menggunakan
**`django-oauth-toolkit` (`oauth2_provider`)** untuk desktop app dengan **akun studio
existing di server** (bukan Google OAuth): desktop membuka browser sistem ke endpoint
`/o/authorize/`, user memakai sesi/login Django existing (email+password studio) bila belum
login, lalu server mengembalikan kode ke loopback desktop, dan desktop menukarnya di `/o/token/`
untuk mendapatkan access token OAuth2 (scope studio sync).
Satu `Users` account SHALL dipetakan ke satu studio owner dan akun tersebut SHALL dipakai
bersama oleh semua komputer dan operator shift di studio, bukan akun SSO per operator.
Seluruh data studio_sync SHALL di-scope ke owner akun bersama tersebut. Operator yang sedang
bekerja SHALL dicatat terpisah (operator aktif/Pengelola) untuk atribusi dan audit, bukan
dari identitas login. Token disimpan di OS keychain desktop. Login cloud SHALL opsional:
update app atau pemakaian lokal tidak boleh memaksa login; akses cloud baru meminta login
saat user membuka fitur cloud. Server SHALL auto-provision OAuth Application public desktop
(client_id tetap, redirect loopback, scope studio_sync, PKCE wajib, skip authorization) lewat
data migration saat `migrate`; tidak boleh ada setup manual OAuth app/scope/consent di admin
server, dan registrasi device SHALL otomatis.

#### Scenario: Login SSO pertama untuk fitur cloud
- **WHEN** user membuka fitur Cloud Import/Sync di desktop dan belum punya token
- **THEN** app membuka browser ke `/o/authorize/` `live_manager`; user login dengan akun studio (atau memakai sesi yang sudah aktif), server mengarahkan kode ke loopback app, app menukar kode+code_verifier+PKCE di `/o/token/`, menyimpan access+refresh token OAuth2 di OS keychain, dan menampilkan studio milik akun tersebut

#### Scenario: Sesi server sudah login
- **WHEN** browser sudah memiliki sesi login `live_manager` dan user memulai SSO dari desktop
- **THEN** server langsung mengeluarkan kode authorization tanpa meminta email/password lagi, lalu desktop mendapat token sync

#### Scenario: Bukan Google OAuth
- **WHEN** desktop memulai login sync
- **THEN** tidak ada redirect ke Google/IdP eksternal; verifikasi login sepenuhnya memakai `Users`/session `live_manager` dan server OAuth2 `oauth2_provider`

#### Scenario: Server langsung siap tanpa setup OAuth app
- **WHEN** backend baru di-deploy lalu menjalankan `migrate` tanpa membuat Application/scope manual di admin
- **THEN** OAuth Application public desktop default sudah tersedia dengan client_id yang sama dengan yang ditanam di app, sehingga desktop bisa langsung login SSO

#### Scenario: Tanpa consent screen manual
- **WHEN** user sudah login studio dan desktop memulai SSO pertama di device baru
- **THEN** server langsung mengeluarkan authorization code tanpa layar persetujuan OAuth terpisah; device otomatis terdaftar setelah token exchange

#### Scenario: Update app tanpa login paksa
- **WHEN** user meng-update app di komputer yang sudah punya data lokal tanpa pernah login cloud
- **THEN** app tetap bisa dibuka, migrasi DB lokal berjalan, dan data/filter local tetap dapat digunakan; banner login cloud bersifat opsional

#### Scenario: Data terisolasi antar studio
- **WHEN** user A dan user B memiliki studio berbeda dan memanggil endpoint studio_sync
- **THEN** setiap endpoint hanya mengembalikan/mengubah resource dengan `owner = request.user`; akses lintas studio SHALL ditolak

#### Scenario: Beberapa komputer memakai akun studio bersama
- **WHEN** komputer A dan B login dengan akun studio yang sama
- **THEN** keduanya terdaftar sebagai device berbeda di bawah studio yang sama; device_id dan nama device membedakan keduanya, bukan akun login

#### Scenario: Operator shift berbeda memakai satu akun studio
- **WHEN** operator Budi dan Siti bergantian memakai komputer dengan akun studio bersama
- **THEN** perubahan dapat diatribusikan ke operator aktif/Pengelola yang dipilih tanpa membuat akun SSO terpisah per operator

### Requirement: Identitas device persisten dan terdaftar
Desktop app SHALL membuat `device_id` sekali per komputer yang tetap sama setelah update,
uninstall, dan reinstall pada OS user yang sama: simpan di OS keychain; jika belum ada,
derive UUIDv5 dari OS machine ID (fallback UUID acak). `device_id` SHALL diregistrasikan ke
Django setelah login SSO dengan nama/platform/app version, dapat direvoke, dan setiap request
sync SHALL menyertakan identitas device. Device ID/token SHALL tidak disertakan dalam file
backup ZIP.

#### Scenario: Uninstall lalu reinstall di komputer yang sama
- **WHEN** app di-uninstall dan dipasang ulang di komputer/user OS yang sama
- **THEN** device identity yang dipakai tetap sama (dari keychain atau derivasi machine ID)

#### Scenario: Restore backup ke komputer lain
- **WHEN** backup ZIP (berisi metadata/profil) di-import di komputer berbeda
- **THEN** komputer tersebut memakai device_id miliknya sendiri, bukan device_id dari backup

### Requirement: Bootstrap data lokal yang sudah ada
Sebelum sync rutin, sistem SHALL menyediakan alur bootstrap satu kali: setiap komputer
meng-upload snapshot metadata lokal (definisi atribut/opsi/label, profile dengan
`gaia_id`/Gmail/Pengelola/nilai atribut, channel rows/cells Master Channel) ke staging
Django; admin/owner SHALL menyetujui canonical definisi atribut (merge opsi; resolve tipe
bentrok), lalu merge logical profile berdasarkan `gaia_id`/Gmail dan channel row berdasarkan
nama channel ter-normalisasi. Nilai cell non-kosong SHALL memenangkan kosong; jika dua nilai
non-kosong berbeda, sistem SHALL membuat conflict yang harus direview, bukan overwrite
berdasarkan urutan upload. Folder Chrome lokal dan `data_dir` lama SHALL tidak diubah.

#### Scenario: Definisi atribut berbeda antar komputer
- **WHEN** komputer A dan B memiliki atribut/opsi berbeda di snapshot bootstrap
- **THEN** Django menampilkan perbedaan untuk di-merge menjadi definisi canonical; setelah publish, semua device memetakan atribut lokal berdasarkan scope+nama ke ID canonical

#### Scenario: Gmail sama di beberapa komputer
- **WHEN** Gmail yang sama ada di komputer A dan B dengan channel sebagian terisi
- **THEN** sistem membuat satu logical profile, menyimpan mapping device/local profile terpisah, dan menggabungkan channel rows per nama channel; cell yang kosong diisi dari yang terisi, conflict non-kosong dibuka untuk review

#### Scenario: Path profile lama tidak berubah
- **WHEN** migrasi/bootstrap dijalankan pada profile yang sudah punya folder `profiles/<uuid>` dan Chrome login aktif
- **THEN** `data_dir`/folder tetap sama sehingga Chrome tidak meminta login ulang

### Requirement: Import cloud berdasarkan Pengelola dan Gmail
Endpoint dan UI Cloud Import SHALL mendukung pemilihan logical profile berdasarkan
`pengelola` (operator), `gmail`/`gaia_id`, atau kombinasi keduanya (OR dalam satu daftar,
AND antar jenis filter). Import SHALL selalu menyertakan definisi shared studio dan hanya
meng-update/menambah logical profile terpilih beserta channel rows-nya; data lokal milik
operator/profile lain SHALL tidak ikut terhapus. Profile yang sudah ada lokal dicocokkan via
`gaia_id`/Gmail dan mempertahankan UUID/path lokal; profile cloud yang belum punya folder
Chrome lokal ditampilkan sebagai metadata-only (launch dinonaktifkan). Auto-match Gmail dari
Chrome profile lokal SHALL tersedia.

#### Scenario: Import per Pengelola
- **WHEN** user memilih Pengelola `A` lalu import
- **THEN** hanya profile yang Pengelola-nya mengandung `A` yang di-upsert beserta channel rows; profile dengan Pengelola `B` di lokal tetap utuh

#### Scenario: Import per Gmail
- **WHEN** user memilih Gmail `x@gmail.com` meskipun Pengelola-nya berbeda-beda
- **THEN** hanya logical profile dengan Gmail tersebut (dan channel rows-nya) yang di-import

#### Scenario: Profile cloud belum ada Chrome lokal
- **WHEN** logical profile Gmail `y@gmail.com` di-import tetapi di komputer tidak ada folder Chrome untuk akun itu
- **THEN** metadata/channel tetap tampil, tombol buka Chrome dinonaktifkan, dan tidak ada folder Chrome baru yang dibuat

### Requirement: Sinkronisasi perubahan channel dan atribut dengan konflik
Sistem SHALL menyimpan perubahan metadata/channel di Django dengan `revision`/`updated_at`
dan `deleted_at`; desktop SHALL melakukan push dirty changes dan pull changes baru secara
bertahap (startup/focus/setelah edit/debounce + tombol Sync manual). Konflik perubahan pada
field/cell yang sama SHALL dikembalikan ke client atau ditandai untuk review; data yang
dihapus SHALL memakai tombstone agar tidak muncul kembali. Filter/search tetap dijalankan di
SQLite lokal memakai data sync terakhir; kegagalan jaringan SHALL tidak merusak data lokal.

#### Scenario: Dua komputer mengubah cell yang sama
- **WHEN** komputer A dan B mengubah nilai cell channel yang sama sebelum sync
- **THEN** server mendeteksi konflik dan tidak menimpa diam-diam; client menerima daftar konflik untuk direview

#### Scenario: Sync saat kembali fokus
- **WHEN** user kembali ke app dan window mendapat focus setelah komputer lain mengubah channel
- **THEN** app pull delta dan tabel/filter lokal menampilkan data terbaru

#### Scenario: Offline
- **WHEN** server tidak dapat dijangkau saat app dipakai
- **THEN** data lokal dan filter tetap berjalan, perubahan ditandai dirty, dan push dicoba lagi saat sync berikutnya
