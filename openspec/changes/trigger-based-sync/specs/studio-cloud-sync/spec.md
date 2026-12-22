# Spec Delta

## MODIFIED Requirements

### Requirement: Sinkronisasi perubahan channel dan atribut dengan konflik
Sistem SHALL menyimpan perubahan metadata/channel di Django dengan `revision`/`updated_at`
dan `deleted_at`; desktop SHALL menjalankan sinkronisasi delta berbasis trigger nyata
(startup, window focus, kembali visible, setelah edit lokal, dan tombol Sync manual) dan
SHALL NOT memakai polling periodik tetap saat idle. Sinkronisasi SHALL bersifat single-flight
dan menggabungkan beberapa trigger berdekatan menjadi satu pull. Perubahan yang dilakukan
saat online SHALL dikirim langsung ke API server (server-first); saat offline desktop SHALL
tetap dapat membaca cache dan membuka Chrome tetapi tidak melakukan edit data cloud. Konflik
perubahan pada field/cell yang sama SHALL dikembalikan ke client atau ditandai untuk review;
data yang dihapus SHALL memakai tombstone agar tidak muncul kembali. Filter/search tetap
dijalankan di SQLite lokal memakai data sync terakhir; kegagalan jaringan SHALL tidak merusak
data lokal.

#### Scenario: Dua komputer mengubah cell yang sama
- **WHEN** komputer A dan B mengubah nilai field/cell channel yang sama sebelum sync
- **THEN** server mendeteksi konflik dan tidak menimpa diam-diam; client menerima konflik (HTTP 409 atau daftar konflik) untuk direview

#### Scenario: Sync saat kembali fokus
- **WHEN** user kembali ke app dan window mendapat focus/visible setelah komputer lain mengubah data
- **THEN** app memeriksa revision server dan hanya melakukan pull delta jika revision berubah, lalu menampilkan data terbaru

#### Scenario: Tidak ada polling saat idle
- **WHEN** desktop atau halaman web dibiarkan terbuka tanpa interaksi dan tidak ada perubahan data
- **THEN** tidak ada request pull/catalog berkala; hanya trigger eksplisit (focus/visible/manual/edit) yang memicu pengecekan

#### Scenario: Trigger beruntun digabung
- **WHEN** focus, edit lokal, dan tombol sync terpicu dalam rentang singkat
- **THEN** hanya satu sinkronisasi/pull berjalan pada satu waktu dan trigger tambahan digabung ke putaran berikutnya setelah selesai

#### Scenario: Edit saat input sedang difokuskan
- **WHEN** notifikasi perubahan atau trigger sync masuk saat user sedang mengetik di input
- **THEN** UI tidak melakukan full reload yang menimpa input; refresh ditunda sampai fokus keluar atau disimpan lokal secara optimistik

#### Scenario: Offline
- **WHEN** server tidak dapat dijangkau saat app dipakai
- **THEN** data lokal, filter, dan buka Chrome tetap berjalan; perubahan Chrome lokal dicatat sebagai pending dan akan dikirim saat sync online berikutnya

## ADDED Requirements

### Requirement: Revision check ringan dan pull definisi kondisional
Server SHALL menyediakan endpoint revisi ringan yang mengembalikan revision data studio saat
ini dan revision definisi atribut tanpa mengembalikan katalog/profil, serta mendukung
`ETag`/`304 Not Modified`. Sebelum pull pada trigger focus/visible/manual, klien SHALL
memeriksa revision ringan ini dan SHALL hanya memanggil pull delta jika revision berubah.
Pull delta SHALL menyertakan definisi atribut shared hanya ketika revision definisi yang
diketahui klien berbeda dari server; jika tidak berubah, definisi SHALL tidak dikirim ulang.

#### Scenario: Revision tidak berubah
- **WHEN** klien memeriksa revision dengan `If-None-Match` yang cocok dengan revision server
- **THEN** server mengembalikan `304 Not Modified` tanpa payload data dan klien tidak melakukan pull

#### Scenario: Revision berubah
- **WHEN** klien memeriksa revision dan mendapat revision lebih baru dari yang tersimpan
- **THEN** klien melakukan satu pull delta dengan `since_revision` terakhir dan memperbarui cache lokal

#### Scenario: Definisi tidak berubah
- **WHEN** klien pull delta karena profil/channel berubah tetapi revision definisi sama dengan yang diketahui klien
- **THEN** response pull tidak menyertakan daftar definisi atribut shared dan klien mempertahankan cache definisi yang ada

#### Scenario: Definisi berubah
- **WHEN** definisi atribut/opsi berubah sejak revision definisi yang diketahui klien
- **THEN** response pull menyertakan definisi terbaru dan klien memperbarui cache definisi serta revision definisinya
