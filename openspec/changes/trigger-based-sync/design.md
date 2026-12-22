# Design

## Context

Lihat `proposal.md` untuk motivasi. Kondisi kode saat ini yang relevan:

- Desktop `src/routes/+layout.svelte` menjalankan `setInterval` 5 detik, startup timer, focus debounce, dan listener `swaloka:local-changed`; semuanya memanggil `cloud_sync_now(true)`.
- Rust `perform_sync` selalu memanggil `pull_cache_delta(state, last_revision, true)` tanpa cek revision lebih dulu; operasi cloud lain diserialisasi dengan `CLOUD_OP_LOCK`.
- Backend `PullView`/`StudioSyncService.pull` selalu mengembalikan semua `AttributeDefinition` aktif; filter `revision__gt` sudah dipakai untuk profil/tombstone.
- Halaman web `/studio-sync/` memanggil `setInterval(refreshAll, 10000)`; `refreshAll` memuat status, devices, employees, dan catalog lengkap.
- Backend production memakai gunicorn sync worker; SSE/long-lived connection belum aman tanpa perubahan worker.

## Goals / Non-Goals

**Goals:**
- Menghilangkan seluruh polling periodik tetap di desktop dan web.
- Sync hanya berjalan saat trigger nyata dan digabung single-flight.
- Revision check murah (`/revision/`) dengan ETag/304 sebagai pintu sebelum pull.
- Pull definisi atribut kondisional agar definisi tidak dikirim ulang saat tidak berubah.
- Kompatibel dengan backend gunicorn sync saat ini dan rilis bertahap (backend dulu, desktop kemudian).

**Non-Goals:**
- SSE/WebSocket/Redis pubsub atau jaminan propagasi <2 detik.
- Pagination/batch API besar, split payload channel rows, atau perubahan skema utama.
- Mengubah alur edit server-first, optimistic concurrency, atau auth/OAuth2.

## Decisions

### 1. Trigger-based sync di desktop, bukan polling

Trigger yang diizinkan:

- app start selesai inisialisasi (sekali),
- `window` focus,
- `document.visibilitychange` → visible,
- setelah edit lokal yang memanggil command write cloud (command menangani pull delta sendiri di dalam `CLOUD_OP_LOCK`),
- tombol **Sync Sekarang** manual.

Tidak ada timer periodik. `swaloka:local-changed` tidak lagi menjadwalkan sync cloud karena command lokal yang relevan (import/create profile) sudah memanggil migrasi/claim cloud sendiri; event `swaloka:cloud-synced` tetap dipakai untuk refresh UI setelah sync.

**Coalescing:** di layout desktop simpan state `syncInFlight` + `syncPending`. Trigger saat sync berjalan hanya menandai pending; setelah selesai jalankan satu putaran lagi. `CLOUD_OP_LOCK` di Rust tetap menjadi pengaman terakhir terhadap operasi tulis/pull paralel.

**Pause:** trigger focus/visible diabaikan bila app tidak logged in; saat halaman web hidden, tidak ada pengecekan. Guard input yang sudah ada di profile detail tetap dipertahankan.

Alternatif event-driven (SSE/WebSocket) ditolak untuk change ini karena butuh Redis pubsub + worker async/ASGI dan kompleksitas operasional; dicatat sebagai rencana lanjutan.

### 2. Endpoint revision ringan

Endpoint baru: `GET /api/v1/studio-sync/revision/` (auth dan header device sama dengan endpoint studio sync lain; session web juga boleh).

Response JSON:

```json
{"revision": 27, "definitions_revision": 9}
```

- `revision` berasal dari `StudioRevision` owner (query satu baris).
- `definitions_revision` berasal dari nilai agregat revision definisi owner (mis. `MAX(AttributeDefinition.revision)` termasuk yang terhapus, fallback `0`).
- Header `ETag: "<revision>-<definitions_revision>"`. Bila request membawa `If-None-Match` yang cocok, return `304 Not Modified` tanpa body; tetap `Cache-Control: no-store` agar tidak di-cache proxy/browser.
- Endpoint hanya melakukan query ringan (tidak menyentuh profil, channel, atau definisi lengkap).

Alternatif: memakai `HEAD /pull/` atau respons pull kosong—ditolak karena tetap memicu serialisasi data yang tidak perlu dan tidak bisa dibedakan dari 304 dengan jelas.

### 3. Pull definisi kondisional

- `GET /pull/` menerima parameter opsional `definitions_revision`.
- Server menghitung `definitions_revision` saat ini dan selalu menyertakannya di response (`definitions_revision`).
- Jika parameter `definitions_revision` dikirim dan nilainya sama dengan current, key `definitions` **tidak disertakan** di response (atau array kosong; pilih omit agar hemat bytes). Jika parameter tidak dikirim, perilaku lama dipertahankan: `definitions` selalu dikirim (kompatibilitas mundur dengan client lama).
- Tombstone atribut terhapus tetap dikirim sesuai mekanisme `since_revision` yang ada.
- Desktop menambah kolom `definitions_revision INTEGER NOT NULL DEFAULT 0` pada tabel SQLite `sync_meta` (lewat `ensure_column`), menyimpannya setelah pull sukses, dan mengirimkannya sebagai query param. Saat `0`, definisi penuh dikirim sekali (initial sync).
- Service `pull` mengembalikan `definitions_revision`; `apply_pull_response` di Rust meng-update `sync_meta.definitions_revision` dari response (hanya jika lebih besar/berubah; jangan menurunkan).

Catatan implementasi: definisi yang berubah/dihapus harus selalu menaikkan revision definisi. Jika ternyata revision definisi tidak ter-update saat opsi/deletion, tambahkan penyesuaian di service mutasi definisi atau simpan counter terpisah; ini diverifikasi pada task backend.

### 4. Rust `perform_sync` memakai revision check

- `perform_sync` membaca `last_revision` dan `definitions_revision` dari `load_meta`.
- Sebelum pull, panggil `GET /revision/` (dengan bearer + `X-Device-Id`; kirim `If-None-Match` dari nilai lokal bila ada). Bila `304` atau revision server sama dengan lokal (dan definitions revision sama), langsung return `CloudSyncResult { skipped: false, revision: last_revision, pushed: 0, pulled: 0, conflicts: 0, ... }` tanpa pull.
- Jika berubah, panggil `pull_cache_delta` dengan `since_revision` lokal dan `definitions_revision` lokal; response pull membawa revision terbaru dan apakah definisi disertakan.
- `cloud_sync_now(true)` dari trigger otomatis memakai jalur ini; manual tetap memakai jalur yang sama (pull hanya bila perlu; tombol manual tersedia untuk memaksa refresh UI).
- Edit command (PATCH/POST/DELETE) tetap melakukan satu pull delta setelah write di dalam lock yang sama; ini bukan polling idle dan menjaga konsistensi cache relasi/channel. Trigger layout tidak menjadwalkan sync tambahan setelah edit.
- `CloudSyncResult` tidak perlu field baru; `pulled = 0` berarti UI tidak dispatch `swaloka:cloud-synced`.

### 5. Web server `/studio-sync/`

- Hapus `setInterval(refreshAll, 10000)`.
- Simpan `lastKnownRevision` (dan `lastDefinitionsRevision`) di JS; gunakan `GET /revision/` dengan `If-None-Match`/perbandingan nilai.
- Trigger refresh: initial page load, window focus, `visibilitychange` → visible, setelah CRUD/aksi modal, tombol Refresh manual.
- `refreshAll` hanya dipanggil jika revision berubah (kecuali tombol manual yang selalu refresh); pertahankan guard Existing: jangan refresh saat modal terbuka atau user mengetik di input.
- Tidak ada long-lived connection; aman untuk gunicorn sync worker.

## Risks / Trade-offs

- **Remote change tidak muncul saat app dibiarkan visible tanpa interaksi** → diterima untuk Phase 0; tombol Sync manual dan trigger focus/visible tetap tersedia. SSE bisa ditambahkan di change lanjutan.
- **Revision check menerima ETag tetapi proxy/server salah cache** → pakai `Cache-Control: no-store`, verifikasi header, dan jangan mengandalkan cache intermediate.
- **Race antara cek revision dan pull** → pull tetap memakai `since_revision` lokal; perubahan baru sesudah cek tetap terambil pada pull atau trigger berikutnya.
- **Definitions revision tidak berubah saat opsi/definisi dihapus** → verifikasi semua mutasi definisi; tambah test backend yang memastikan definisi terkirim ulang saat opsi berubah dan tidak terkirim saat hanya profil berubah.
- **Trigger focus berulang (alt-tab cepat)** → coalescing single-flight di JS + lock di Rust; tidak ada request pull jika revision sama.
- **Web refresh menghilangkan data form yang sedang diedit** → pakai guard modal/active input yang sudah ada dan hanya refresh saat revision berubah.
- **Kompatibilitas client lama** → `definitions_revision` opsional; tanpa parameter, pull mengembalikan definisi seperti sebelumnya; endpoint `/revision/` hanya tambahan.

## Migration Plan

1. Backend dulu: tambah endpoint `/revision/` dan parameter `definitions_revision` di pull (backward compatible), tambah test.
2. Desktop: tambah kolom `sync_meta.definitions_revision` via `ensure_column`, implement revision check di `perform_sync`, hapus timer polling di layout, ubah trigger; test Rust/svelte.
3. Web: hapus interval 10 detik, tambah trigger focus/visible/manual + revision check.
4. Rollback aman: client lama tetap berfungsi karena endpoint/parameter baru opsional; desktop baru tanpa server baru akan fallback pull biasa (404 revision dianggap revision berubah / pull langsung). Tidak ada migration server yang perlu di-rollback.

## Open Questions

- Perlu dipastikan pada implementasi apakah `AttributeDefinition.revision` selalu naik untuk perubahan opsi dan penghapusan definisi; bila tidak, tambahkan counter definisi terpisah di `StudioRevision` dan migration ringan.
