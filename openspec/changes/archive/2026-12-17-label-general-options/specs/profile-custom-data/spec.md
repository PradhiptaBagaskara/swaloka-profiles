# Spec Delta

## MODIFIED Requirements

### Requirement: Field key-value bertipe global
Sistem SHALL menyediakan field key-value pada level aplikasi yang dikelola melalui halaman manajemen filter: membuat field dengan nama unik case-insensitive dan tipe, mengganti nama field, menghapus field non-bawaan, serta mengelola pilihan opsi untuk field bertipe `option`, `multioption`, dan `label`. Tipe yang didukung SHALL meliputi `str` (teks), `angka` (number), `date`, `datetime`, `option` (pilihan tunggal), `multioption` (pilihan banyak dari opsi terdefinisi), `tags` (daftar tag teks bebas comma-separated), dan `label` (pilihan banyak dari opsi label umum terdefinisi). Setiap profile SHALL mengisi nilai untuk tiap field sesuai tipenya; nilai tidak valid SHALL ditolak. Menghapus field SHALL menghapus nilai field tersebut di semua profile; menghapus opsi SHALL membersihkan nilai opsi tersebut dari profile yang memakainya.

#### Scenario: Membuat field bertipe
- **WHEN** user membuat field `Tanggal Lahir` bertipe `date` dan field `Status` bertipe `option` dengan opsi `Aktif` dan `Nonaktif`
- **THEN** kedua field tersedia untuk diisi pada detail semua profile dan field `Status` menampilkan pilihan `Aktif` serta `Nonaktif`

#### Scenario: Menolak nama field duplikat
- **WHEN** user membuat field dengan nama yang sudah ada (berbeda kapitalisasi)
- **THEN** sistem menolak dan tidak membuat field duplikat

#### Scenario: Validasi nilai angka dan tanggal
- **WHEN** user mengisi field bertipe `angka` dengan `12.5` dan field bertipe `date` dengan tanggal valid, lalu mencoba mengisi `angka` dengan `abc`
- **THEN** nilai valid tersimpan dan nilai `abc` ditolak dengan pesan error

#### Scenario: Validasi option dan multioption
- **WHEN** user memilih opsi `Aktif` pada field `option` dan memilih opsi `Shopee` serta `TikTok` pada field `multioption`
- **THEN** kedua nilai tersimpan sesuai pilihan; memilih opsi yang tidak terdaftar SHALL ditolak

#### Scenario: Validasi tags
- **WHEN** user membuat field `Tags` bertipe `tags` lalu mengisi nilai `" Shopee, promo, Shopee , , VIP "` pada sebuah profile
- **THEN** nilai tersimpan ternormalisasi sebagai `Shopee, promo, VIP` dan nilai kosong atau hanya koma menghapus nilai tags

#### Scenario: Validasi label
- **WHEN** user membuat field `Label Lain` bertipe `label` dengan opsi `promo` dan `vip`, lalu memilih `promo` serta `vip` pada sebuah profile
- **THEN** nilai tersimpan sesuai opsi terdefinisi dan memilih label yang tidak terdaftar SHALL ditolak

#### Scenario: Menghapus opsi membersihkan nilai
- **WHEN** user menghapus opsi `Aktif` dari field `Status` atau opsi label `promo`
- **THEN** nilai opsi tersebut pada field terkait di semua profile dibersihkan

#### Scenario: Menghapus field dan profile
- **WHEN** user menghapus sebuah field atau menghapus profile yang memiliki nilai field
- **THEN** nilai field terkait ikut terhapus tanpa memengaruhi field atau profile lain
