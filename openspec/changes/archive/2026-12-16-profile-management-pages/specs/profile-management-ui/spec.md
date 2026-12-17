# Spec Delta

## Purpose

Menyediakan navigasi multi-halaman dengan sidebar collapsible, daftar profile dengan pintasan buka Chrome, halaman detail profile terpisah, serta halaman manajemen untuk label, grup, dan tabel custom.

## ADDED Requirements

### Requirement: Navigasi sidebar yang dapat di-collapse
Sistem SHALL menampilkan sidebar navigasi dengan menu `Profil`, `Grup`, `Label`, dan `Tabel`. Sidebar SHALL dapat di-collapse menjadi tampilan ikon saja dan di-expand kembali, menandai halaman aktif, serta mengingat status collapse antar sesi.

#### Scenario: Berpindah halaman lewat sidebar
- **WHEN** user mengklik menu `Label` di sidebar
- **THEN** sistem membuka halaman manajemen label dan menu `Label` ditandai aktif

#### Scenario: Collapse dan expand sidebar
- **WHEN** user menekan tombol collapse lalu menekan tombol expand
- **THEN** sidebar menyempit menjadi ikon saja dan kembali melebar dengan label menu

#### Scenario: Status collapse diingat
- **WHEN** user men-collapse sidebar lalu menutup dan membuka kembali aplikasi
- **THEN** sidebar tetap dalam keadaan ter-collapse

### Requirement: Pintasan buka Chrome di daftar profile
Daftar profile SHALL menampilkan informasi nama, email, label, dan item grup tiap profile, serta menyediakan tombol pintasan buka Chrome pada setiap item yang menjalankan profile tersebut tanpa membuka halaman detail. Klik pada item profile itu sendiri SHALL membuka halaman detail profile.

#### Scenario: Buka Chrome dari daftar
- **WHEN** user menekan tombol pintasan buka Chrome pada sebuah kartu profile
- **THEN** Chrome dijalankan untuk profile tersebut dan user tetap berada di halaman daftar

#### Scenario: Membuka detail dari daftar
- **WHEN** user mengklik kartu profile
- **THEN** sistem membuka halaman detail profile tersebut

#### Scenario: Gagal membuka Chrome
- **WHEN** Chrome tidak tersedia atau data profile hilang saat tombol pintasan ditekan
- **THEN** sistem menampilkan pesan error tanpa berpindah halaman

### Requirement: Halaman detail profile terpisah
Sistem SHALL menyediakan halaman terpisah untuk detail profile pada rute `/profiles/[id]` yang menampilkan identitas profile, pengaturan label (dari label level aplikasi), pengaturan grup/item, single key-value, dan baris tabel custom memakai kolom global, serta aksi buka Chrome dan hapus profile. Halaman SHALL menyediakan tautan ke halaman manajemen label dan tabel, serta konfirmasi sebelum menghapus profile dan kembali ke daftar setelah penghapusan.

#### Scenario: Membuka halaman detail profile
- **WHEN** user membuka `/profiles/<id>` untuk profile yang ada
- **THEN** halaman detail menampilkan data profile, label, grup, key-value, dan tabel dengan kolom global

#### Scenario: Menghapus profile dari halaman detail
- **WHEN** user mengonfirmasi hapus di halaman detail profile
- **THEN** profile terhapus dan sistem kembali ke halaman daftar profile

#### Scenario: Tautan ke halaman manajemen
- **WHEN** user menekan tautan `Kelola label` atau `Kelola tabel` di halaman detail profile
- **THEN** sistem membuka halaman manajemen label atau tabel

### Requirement: Halaman manajemen label
Sistem SHALL menyediakan halaman `/labels` untuk menampilkan daftar label beserta jumlah pemakaian, membuat label baru, mengganti nama label, dan menghapus label dengan konfirmasi.

#### Scenario: Membuat dan mengganti nama label
- **WHEN** user membuat label `client-a` lalu mengganti namanya menjadi `client-utama` di halaman label
- **THEN** daftar label menampilkan `client-utama` dengan jumlah pemakaian yang benar

#### Scenario: Menghapus label dari halaman manajemen
- **WHEN** user menghapus label setelah konfirmasi
- **THEN** label hilang dari daftar dan tidak lagi terpasang pada profile mana pun

### Requirement: Halaman manajemen grup
Sistem SHALL menyediakan halaman `/groups` untuk mengelola group dan item: membuat group, menambah item, menghapus item, dan menghapus group, beserta jumlah profile per item.

#### Scenario: Mengelola group dan item
- **WHEN** user membuat group `Users`, menambah item `User A`, lalu membuka halaman profil
- **THEN** group `Users` dengan item `User A` tersedia untuk dipasang ke profile dan menampilkan jumlah profile

### Requirement: Halaman manajemen tabel
Sistem SHALL menyediakan halaman `/table` untuk mengelola kolom tabel custom level aplikasi: menambah kolom, mengganti nama kolom, dan menghapus kolom dengan konfirmasi bahwa perubahan berlaku untuk semua profile.

#### Scenario: Mengubah kolom tabel global
- **WHEN** user menambah kolom `Bank` di halaman tabel lalu membuka detail profile mana pun
- **THEN** kolom `Bank` tampil sebagai header tabel profile tersebut

#### Scenario: Menghapus kolom global
- **WHEN** user menghapus kolom `Bank` setelah konfirmasi
- **THEN** kolom hilang dari halaman tabel dan dari tabel semua profile
