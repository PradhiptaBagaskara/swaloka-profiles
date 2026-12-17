# Spec Delta

## MODIFIED Requirements

### Requirement: Halaman detail profile terpisah
Sistem SHALL menyediakan halaman terpisah untuk detail profile pada rute `/profiles/[id]` yang menampilkan identitas profile, input nilai atribut/filter bertipe, serta satu tabel custom global dengan judul nama tabel: kolom-kolom di atas, kolom paling kiri `Nama Channel` (key kiri editable), dan baris data/channel di bawah. Halaman SHALL menyediakan input pencarian di dalam tabel, aksi buka Chrome dan hapus profile, tautan ke halaman manajemen atribut dan tabel, serta konfirmasi sebelum menghapus profile dan kembali ke daftar setelah penghapusan.

#### Scenario: Membuka halaman detail profile
- **WHEN** user membuka `/profiles/<id>` untuk profile yang ada
- **THEN** halaman detail menampilkan data profile, atribut bertipe, dan tabel custom dengan nama tabel serta editor sel sesuai tipe

#### Scenario: Menghapus profile dari halaman detail
- **WHEN** user mengonfirmasi hapus di halaman detail profile
- **THEN** profile terhapus dan sistem kembali ke halaman daftar profile

#### Scenario: Tautan ke halaman manajemen
- **WHEN** user menekan tautan `Kelola atribut` atau `Kelola tabel` di halaman detail profile
- **THEN** sistem membuka halaman manajemen atribut atau tabel

### Requirement: Halaman manajemen tabel
Sistem SHALL menyediakan halaman `/master-channel` untuk mengelola satu tabel custom tetap level aplikasi: mengganti nama tabel, serta mengelola kolom tabel (nama, tipe value `str`/`angka`/`date`/`datetime`/`option`/`multioption`/`tags`/`label`, sumber opsi atribut global untuk tipe `option`/`multioption`/`label`, rename, dan hapus kolom). Halaman SHALL tidak menyediakan aksi membuat/menghapus tabel atau memilih layout. Perubahan definisi tabel/kolom SHALL berlaku untuk semua profile dan langsung tercermin di halaman detail profile.

#### Scenario: Mengubah kolom tabel global
- **WHEN** user menambah kolom `Bank` bertipe `str` di halaman tabel lalu membuka detail profile mana pun
- **THEN** tabel di detail profile menampilkan kolom `Bank` sebagai header kolom di atas

#### Scenario: Menghapus kolom global
- **WHEN** user menghapus kolom `Bank` setelah konfirmasi
- **THEN** kolom hilang dari halaman tabel dan dari tabel semua profile

### Requirement: Tampilan baris tabel berwarna dan editor sel bertipe
Halaman detail profile SHALL menampilkan tabel custom dengan pembeda baris netral tanpa mewarnai nilai: zebra striping halus pada baris genap, border grid jelas, dan highlight hover sepanjang baris (`tbody tr`) sehingga sel yang sejajar mudah diikuti. Kolom paling kiri (`Nama Channel`) SHALL menampilkan key kiri editable per baris dengan latar netral. Sel tabel SHALL dirender sesuai tipe kolom: input teks/angka/tanggal/datetime, select untuk `option`, chip pilihan untuk `multioption`/`label`, dan input tag untuk `tags`. Perubahan sel, key kiri, tambah/hapus baris langsung tersimpan dan tabel diperbarui. Tombol `+ Baris` menambah baris baru ke bawah dengan key kiri default `Key N`.

#### Scenario: Baris berbeda warna
- **WHEN** user menambah beberapa baris pada tabel custom di detail profile
- **THEN** baris genap memiliki latar netral halus (zebra), border memisahkan sel, dan hover satu baris men-highlight seluruh sel baris tersebut; nilai sel tidak memiliki warna latar mencolok

#### Scenario: Editor sel sesuai tipe
- **WHEN** user mengisi sel pada kolom bertipe `option` dengan sumber opsi atribut global dan sel pada kolom bertipe `date`
- **THEN** kolom `option` menampilkan pilihan dari atribut sumber dan kolom `date` menampilkan input tanggal; nilai tersimpan sesuai validasi tipe

#### Scenario: Key kiri pada layout row_key
- **WHEN** user menambah baris pada tabel lalu mengubah key kiri/nama channel menjadi `Channel Utama`
- **THEN** key kiri tersimpan di kolom paling kiri, dapat diedit, dan ikut dapat dicari di pencarian daftar profile

## ADDED Requirements

### Requirement: Pencarian di dalam tabel profile
Halaman detail profile SHALL menyediakan input pencarian di dalam tabel custom yang menyaring baris yang ditampilkan berdasarkan kecocokan substring case-insensitive pada key kiri/nama channel atau salah satu nilai sel baris tersebut. Pencarian SHALL menampilkan jumlah baris yang cocok dari total baris, menampilkan state kosong bila tidak ada baris yang cocok, dan mengosongkan query mengembalikan semua baris. Pencarian ini hanya memfilter tampilan (tidak menghapus data).

#### Scenario: Mencari channel berdasarkan nama
- **WHEN** user mengetik `gaming` di pencarian tabel saat ada baris dengan key kiri `Gaming ID`
- **THEN** tabel hanya menampilkan baris yang cocok beserta jumlah baris yang cocok

#### Scenario: Mencari berdasarkan nilai sel
- **WHEN** user mengetik `Aktif` di pencarian tabel dan ada baris dengan sel `Status Channel` bernilai `Aktif`
- **THEN** baris tersebut ditampilkan

#### Scenario: Tidak ada hasil di tabel
- **WHEN** user mengetik kata yang tidak cocok dengan baris mana pun
- **THEN** tabel menampilkan state kosong "tidak ada baris yang cocok" dan data tidak berubah saat query dihapus
