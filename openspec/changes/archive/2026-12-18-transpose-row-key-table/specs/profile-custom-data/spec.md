# Spec Delta

## MODIFIED Requirements

### Requirement: Tabel custom global bernama dengan dua layout
Sistem SHALL menyediakan multiple tabel custom di level aplikasi yang berlaku untuk semua profile. Setiap tabel SHALL memiliki nama unik case-insensitive yang dapat diubah dan ditampilkan sebagai judul section di halaman detail profile, serta `layout` berupa `row_key` (Opsi 1, transpose: kolom-kolom tabel ditampilkan di kiri sebagai baris; setiap baris data/entri milik profile tampil sebagai kolom di kanan dengan judul key atas teks yang dapat diedit, dan menambah baris berarti menambah entri/kolom di kanan) atau `grid` (Opsi 2: grid biasa tanpa key baris, kolom di atas dan baris data di bawah). Setiap profile SHALL memiliki baris dan sel sendiri pada tiap tabel; saat baris baru ditambahkan pada layout `row_key`, judul key atas default SHALL berupa `Key N`. Menghapus tabel SHALL menghapus seluruh kolom, baris, dan selnya di semua profile; menghapus profile SHALL menghapus baris dan sel miliknya tanpa menghapus definisi tabel/kolom global.

#### Scenario: Membuat tabel dengan layout key kiri
- **WHEN** user membuat tabel bernama `Rekening` dengan layout `row_key` lalu menambah kolom `Bank` dan `No Rek`
- **THEN** semua profile menampilkan section tabel `Rekening` dengan `Bank` dan `No Rek` sebagai baris di kiri; setiap baris data/entri tampil sebagai kolom di kanan dengan judul key atas yang dapat diedit

#### Scenario: Membuat tabel grid biasa
- **WHEN** user membuat tabel bernama `Riwayat` dengan layout `grid`
- **THEN** tabel ditampilkan sebagai grid kolom × baris di detail profile tanpa kolom key kiri

#### Scenario: Nama tabel unik
- **WHEN** user membuat tabel dengan nama yang sudah ada (berbeda kapitalisasi)
- **THEN** sistem menolak dan tidak membuat tabel duplikat

#### Scenario: Baris terpisah per profile
- **WHEN** profile A menambah baris/entri dan mengisi sel `Bank` dengan `BCA`
- **THEN** entri tersebut tampil sebagai kolom di kanan hanya pada profile A, dan profile B tidak memilikinya

#### Scenario: Menghapus tabel
- **WHEN** user menghapus tabel `Rekening` setelah konfirmasi
- **THEN** tabel beserta kolom, baris, dan selnya di semua profile terhapus
