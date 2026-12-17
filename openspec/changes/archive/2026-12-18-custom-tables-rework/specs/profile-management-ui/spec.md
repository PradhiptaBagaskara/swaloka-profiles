# Spec Delta

## MODIFIED Requirements

### Requirement: Halaman manajemen tabel
Sistem SHALL menyediakan halaman `/table` untuk mengelola multiple tabel custom level aplikasi: membuat tabel (nama + layout `row_key` Opsi 1 dengan key kiri atau `grid` Opsi 2), mengganti nama tabel, menghapus tabel dengan konfirmasi, serta mengelola kolom tiap tabel (nama, tipe value `str`/`angka`/`date`/`datetime`/`option`/`multioption`/`tags`/`label`, sumber opsi atribut global untuk tipe `option`/`multioption`/`label`, rename, dan hapus kolom). Perubahan definisi tabel/kolom SHALL berlaku untuk semua profile dan langsung tercermin di halaman detail profile.

#### Scenario: Mengubah kolom tabel global
- **WHEN** user menambah tabel `Rekening` lalu menambah kolom `Bank` bertipe `str` di halaman tabel lalu membuka detail profile mana pun
- **THEN** section `Rekening` menampilkan kolom `Bank` sebagai header tabel pada profile tersebut

#### Scenario: Menghapus kolom global
- **WHEN** user menghapus kolom `Bank` setelah konfirmasi
- **THEN** kolom hilang dari halaman tabel dan dari tabel semua profile

### Requirement: Halaman detail profile terpisah
Sistem SHALL menyediakan halaman terpisah untuk detail profile pada rute `/profiles/[id]` yang menampilkan identitas profile, input nilai atribut/filter bertipe, serta semua tabel custom global (masing-masing section dengan nama tabel) dengan editor sel sesuai tipe kolom dan baris yang diberi warna latar berbeda agar mudah dibedakan; tabel `row_key` menampilkan kolom key kiri teks yang dapat diedit. Halaman SHALL menyediakan aksi buka Chrome dan hapus profile, tautan ke halaman manajemen atribut dan tabel, serta konfirmasi sebelum menghapus profile dan kembali ke daftar setelah penghapusan.

#### Scenario: Membuka halaman detail profile
- **WHEN** user membuka `/profiles/<id>` untuk profile yang ada
- **THEN** halaman detail menampilkan data profile, atribut bertipe, dan semua tabel custom dengan nama masing-masing serta editor sel sesuai tipe

#### Scenario: Menghapus profile dari halaman detail
- **WHEN** user mengonfirmasi hapus di halaman detail profile
- **THEN** profile terhapus dan sistem kembali ke halaman daftar profile

#### Scenario: Tautan ke halaman manajemen
- **WHEN** user menekan tautan `Kelola atribut` atau `Kelola tabel` di halaman detail profile
- **THEN** sistem membuka halaman manajemen atribut atau tabel

## ADDED Requirements

### Requirement: Tampilan baris tabel berwarna dan editor sel bertipe
Halaman detail profile SHALL menampilkan setiap baris tabel custom dengan warna latar berbeda (berulang dari palet warna lembut) untuk membedakan baris. Sel tabel SHALL dirender sesuai tipe kolom: input teks/angka/tanggal/datetime, select untuk `option`, chip pilihan untuk `multioption`/`label`, dan input tag untuk `tags`; perubahan sel/tambah-hapus baris/key kiri langsung tersimpan dan tabel diperbarui. Tombol `+ Baris` tersedia per tabel.

#### Scenario: Baris berbeda warna
- **WHEN** user menambah beberapa baris pada tabel custom di detail profile
- **THEN** setiap baris tampil dengan warna latar berbeda sehingga mudah dibedakan

#### Scenario: Editor sel sesuai tipe
- **WHEN** user mengisi sel pada kolom bertipe `option` dengan sumber opsi atribut global dan sel pada kolom bertipe `date`
- **THEN** kolom `option` menampilkan pilihan dari atribut sumber dan kolom `date` menampilkan input tanggal; nilai tersimpan sesuai validasi tipe

#### Scenario: Key kiri pada layout row_key
- **WHEN** user mengisi key kiri baris pada tabel layout `row_key`
- **THEN** key kiri tersimpan untuk baris tersebut dan ikut dapat dicari di pencarian daftar profile
