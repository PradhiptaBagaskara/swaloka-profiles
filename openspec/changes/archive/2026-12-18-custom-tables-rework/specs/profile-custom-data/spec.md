# Spec Delta

## REMOVED Requirements

### Requirement: Satu tabel custom dinamis per profile
**Reason**: Diganti menjadi multiple tabel custom bernama dengan dua layout dan kolom bertipe value.

**Migration**: Data tabel lama dibuang sesuai keputusan user; tabel custom baru dibuat ulang di halaman `/table`.

## ADDED Requirements

### Requirement: Tabel custom global bernama dengan dua layout
Sistem SHALL menyediakan multiple tabel custom di level aplikasi yang berlaku untuk semua profile. Setiap tabel SHALL memiliki nama unik case-insensitive yang dapat diubah dan ditampilkan sebagai judul section di halaman detail profile, serta `layout` berupa `row_key` (Opsi 1: setiap baris memiliki key kiri berupa teks + sel typed value) atau `grid` (Opsi 2: grid biasa tanpa key baris). Setiap profile SHALL memiliki baris dan sel sendiri pada tiap tabel. Menghapus tabel SHALL menghapus seluruh kolom, baris, dan selnya di semua profile; menghapus profile SHALL menghapus baris dan sel miliknya tanpa menghapus definisi tabel/kolom global.

#### Scenario: Membuat tabel dengan layout key kiri
- **WHEN** user membuat tabel bernama `Rekening` dengan layout `row_key` lalu menambah kolom `Bank` dan `No Rek`
- **THEN** semua profile menampilkan section tabel `Rekening` dengan kolom `Bank` dan `No Rek` serta key kiri untuk setiap baris

#### Scenario: Membuat tabel grid biasa
- **WHEN** user membuat tabel bernama `Riwayat` dengan layout `grid`
- **THEN** tabel ditampilkan sebagai grid kolom × baris di detail profile tanpa kolom key kiri

#### Scenario: Nama tabel unik
- **WHEN** user membuat tabel dengan nama yang sudah ada (berbeda kapitalisasi)
- **THEN** sistem menolak dan tidak membuat tabel duplikat

#### Scenario: Baris terpisah per profile
- **WHEN** profile A menambah baris dan mengisi sel `Bank` dengan `BCA`
- **THEN** profile B tidak memiliki baris tersebut dan datanya tetap kosong

#### Scenario: Menghapus tabel
- **WHEN** user menghapus tabel `Rekening` setelah konfirmasi
- **THEN** tabel beserta kolom, baris, dan selnya di semua profile terhapus

### Requirement: Kolom tabel bertipe value dengan sumber opsi atribut global
Sistem SHALL menyimpan tipe value pada setiap kolom tabel custom dengan tipe yang sama seperti atribut: `str`, `angka`, `date`, `datetime`, `option`, `multioption`, `tags`, dan `label`. Untuk kolom bertipe `option`, `multioption`, dan `label`, daftar pilihannya SHALL bersumber dari opsi atribut global (atribut bertipe `option`/`multioption`/`label`) yang dipilih saat membuat kolom, bukan opsi per kolom. Nilai sel SHALL divalidasi sesuai tipe kolom: `angka` harus angka valid, `date`/`datetime` sesuai format, `tags` dinormalisasi comma-separated, `option`/`multioption`/`label` harus opsi terdaftar pada atribut sumber (kanonik, JSON array untuk multi/label). Kolom dapat diganti nama dan dihapus; menghapus kolom SHALL menghapus sel kolom tersebut di semua profile.

#### Scenario: Kolom teks dan angka
- **WHEN** user membuat kolom `Nama` bertipe `str` dan `Saldo` bertipe `angka`, lalu mengisi `BCA` dan `12.5` pada sebuah baris
- **THEN** nilai tersimpan; mengisi `Saldo` dengan `abc` SHALL ditolak

#### Scenario: Kolom option dengan sumber opsi atribut global
- **WHEN** atribut `Platform` bertipe `multioption` memiliki opsi `Shopee` dan `TikTok`, lalu user membuat kolom tabel `Platform` bertipe `multioption` dengan sumber opsi atribut `Platform`
- **THEN** kolom menampilkan opsi `Shopee`/`TikTok` dari atribut tersebut; memilih opsi di luar daftar SHALL ditolak

#### Scenario: Kolom option tanpa sumber opsi ditolak
- **WHEN** user membuat kolom bertipe `option`/`multioption`/`label` tanpa memilih sumber opsi atribut global
- **THEN** sistem menolak pembuatan kolom

#### Scenario: Menghapus kolom
- **WHEN** user menghapus kolom `No Rek`
- **THEN** kolom beserta sel-selnya di semua profile hilang
