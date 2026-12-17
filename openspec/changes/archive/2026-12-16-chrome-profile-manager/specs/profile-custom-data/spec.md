# Spec Delta

## Purpose

Menyimpan data custom per profile berupa pasangan single key-value serta satu tabel dinamis dengan kolom dan baris yang dapat dikelola user.

## ADDED Requirements

### Requirement: Single key-value per profile
Sistem SHALL mengizinkan user menambah, mengubah, dan menghapus pasangan key-value bebas pada satu profile. Setiap entri SHALL terkait ke profile tersebut dan SHALL ikut terhapus saat profile dihapus.

#### Scenario: Menambah key-value
- **WHEN** user menambahkan key `phone` dengan value `08123` pada profile
- **THEN** entri `phone = 08123` tersimpan dan tampil di detail profile

#### Scenario: Mengubah key-value
- **WHEN** user mengubah value dari entri `phone` menjadi `08999`
- **THEN** nilai tersimpan menjadi `08999`

#### Scenario: Menghapus key-value
- **WHEN** user menghapus entri `phone`
- **THEN** entri tersebut tidak lagi tampil dan terhapus dari database

### Requirement: Satu tabel custom dinamis per profile
Sistem SHALL menyimpan satu tabel custom untuk setiap profile. User SHALL dapat menambah, mengganti nama, dan menghapus kolom; menambah dan menghapus baris; serta mengisi atau mengubah nilai setiap sel. Menghapus kolom SHALL menghapus sel pada kolom tersebut; menghapus baris SHALL menghapus seluruh sel pada baris tersebut. Data tabel SHALL tampil sebagian matriks baris × kolom dengan nilai sel kosong apabila belum diisi, dan SHALL ikut terhapus saat profile dihapus.

#### Scenario: Menambah kolom dan baris
- **WHEN** user menambah kolom `Bank` dan `No Rek` lalu menambah satu baris dan mengisi `BCA` pada kolom `Bank`
- **THEN** tabel menampilkan baris dengan sel `Bank` bernilai `BCA` dan sel `No Rek` bernilai kosong

#### Scenario: Mengganti nama dan menghapus kolom
- **WHEN** user mengganti nama kolom `Bank` menjadi `Nama Bank` lalu menghapus kolom `No Rek`
- **THEN** header tampil sebagai `Nama Bank` dan kolom `No Rek` beserta sel-selnya hilang

#### Scenario: Menghapus baris
- **WHEN** user menghapus sebuah baris
- **THEN** baris beserta seluruh selnya hilang dan baris lain tetap utuh

#### Scenario: Mengisi sel baru pada kombinasi yang belum ada
- **WHEN** user mengisi sel pada baris dan kolom yang belum memiliki record sel
- **THEN** sistem membuat record sel tersebut dan nilainya tersimpan

## REMOVED Requirements
