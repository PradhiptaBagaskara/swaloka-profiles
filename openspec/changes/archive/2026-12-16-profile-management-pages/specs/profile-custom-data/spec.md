# Spec Delta

## MODIFIED Requirements

### Requirement: Satu tabel custom dinamis per profile
Sistem SHALL menyimpan satu skema tabel custom pada level aplikasi yang dipakai bersama oleh semua profile. Kolom tabel SHALL dikelola melalui halaman manajemen tabel: menambah kolom, mengganti nama kolom, dan menghapus kolom; perubahan kolom SHALL berlaku untuk semua profile. Setiap profile SHALL memiliki baris sendiri pada tabel tersebut; user SHALL dapat menambah dan menghapus baris serta mengisi atau mengubah nilai setiap sel. Menghapus kolom SHALL menghapus sel pada kolom tersebut di semua profile; menghapus baris SHALL menghapus seluruh sel pada baris tersebut. Data tabel per profile SHALL tampil sebagai matriks baris × kolom dengan nilai sel kosong apabila belum diisi. Menghapus profile SHALL menghapus baris dan sel miliknya tanpa menghapus kolom global.

#### Scenario: Menambah kolom dan baris
- **WHEN** user menambah kolom `Bank` dan `No Rek` di halaman manajemen tabel lalu menambah satu baris di detail profile dan mengisi `BCA` pada kolom `Bank`
- **THEN** tabel menampilkan baris dengan sel `Bank` bernilai `BCA` dan sel `No Rek` bernilai kosong

#### Scenario: Mengganti nama dan menghapus kolom
- **WHEN** user mengganti nama kolom `Bank` menjadi `Nama Bank` lalu menghapus kolom `No Rek` di halaman manajemen tabel
- **THEN** header tampil sebagai `Nama Bank` dan kolom `No Rek` beserta sel-selnya di semua profile hilang

#### Scenario: Menghapus baris
- **WHEN** user menghapus sebuah baris pada satu profile
- **THEN** baris beserta seluruh selnya hilang dan baris pada profile lain tetap utuh

#### Scenario: Mengisi sel baru pada kombinasi yang belum ada
- **WHEN** user mengisi sel pada baris dan kolom yang belum memiliki record sel
- **THEN** sistem membuat record sel tersebut dan nilainya tersimpan

#### Scenario: Baris terpisah per profile
- **WHEN** profile A menambah baris dan mengisi sel `Bank` dengan `BCA`
- **THEN** profile B tidak memiliki baris tersebut dan datanya tetap kosong

#### Scenario: Menghapus profile tidak menghapus kolom global
- **WHEN** user menghapus sebuah profile yang memiliki baris tabel
- **THEN** baris dan sel milik profile tersebut terhapus, sedangkan kolom tabel global tetap ada untuk profile lain
