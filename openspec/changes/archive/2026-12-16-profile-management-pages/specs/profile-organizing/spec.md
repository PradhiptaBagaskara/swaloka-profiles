# Spec Delta

## MODIFIED Requirements

### Requirement: Label per profile
Sistem SHALL menyediakan pengelolaan label pada level aplikasi melalui halaman manajemen label: membuat label baru, mengganti nama label, dan menghapus label. Nama label SHALL unik secara case-insensitive dan label yang belum ada tidak dibuat otomatis dari halaman detail profile. Menghapus label SHALL melepas label tersebut dari semua profile. Setiap profile SHALL dapat memasang dan melepas label yang sudah ada, dan daftar label SHALL menampilkan jumlah profile yang memakai tiap label.

#### Scenario: Menambahkan label baru
- **WHEN** user membuat label `client-a` di halaman manajemen label
- **THEN** label `client-a` tersimpan dan tersedia untuk dipasang di profile mana pun

#### Scenario: Menambahkan label yang sudah ada
- **WHEN** user memasang label `client-a` yang sudah ada pada profile lain
- **THEN** label yang sama dipakai ulang dan terpasang pada profile lain tanpa duplikasi

#### Scenario: Melepas label
- **WHEN** user melepas label `client-a` dari sebuah profile
- **THEN** label tidak lagi terpasang pada profile tersebut dan jumlah pemakaian label berkurang

#### Scenario: Menolak label duplikat
- **WHEN** user membuat label `Client-A` di halaman manajemen saat label `client-a` sudah ada
- **THEN** sistem menolak dan tidak membuat label duplikat

#### Scenario: Mengganti nama label
- **WHEN** user mengganti nama label `client-a` menjadi `client-utama`
- **THEN** label tampil dengan nama baru pada halaman manajemen dan semua profile yang memakainya

#### Scenario: Menghapus label
- **WHEN** user menghapus label `client-a`
- **THEN** label terhapus dan tidak lagi terpasang pada profile mana pun
