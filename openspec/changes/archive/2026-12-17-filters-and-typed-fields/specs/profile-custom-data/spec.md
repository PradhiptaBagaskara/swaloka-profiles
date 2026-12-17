# Spec Delta

## REMOVED Requirements

### Requirement: Single key-value per profile
**Reason**: Key-value teks bebas diganti menjadi field global bertipe agar nilai terstruktur, tervalidasi, dan konsisten antar profile.

**Migration**: Setiap key unik pada data `profile_kv` lama dibuatkan field global bertipe `str` (teks), lalu nilai tiap profile dipindahkan ke nilai field tersebut.

## ADDED Requirements

### Requirement: Field key-value bertipe global
Sistem SHALL menyediakan field key-value pada level aplikasi yang dikelola melalui halaman manajemen field: membuat field dengan nama unik case-insensitive dan tipe, mengganti nama field, menghapus field, serta mengelola pilihan opsi untuk field bertipe `option` dan `multioption`. Tipe yang didukung SHALL meliputi `str` (teks), `angka` (number), `date`, `datetime`, `option` (pilihan tunggal), dan `multioption` (pilihan banyak). Setiap profile SHALL mengisi nilai untuk tiap field sesuai tipenya; nilai tidak valid SHALL ditolak. Menghapus field SHALL menghapus nilai field tersebut di semua profile; menghapus opsi SHALL membersihkan nilai opsi tersebut dari profile yang memakainya.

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

#### Scenario: Menghapus opsi membersihkan nilai
- **WHEN** user menghapus opsi `Aktif` dari field `Status`
- **THEN** nilai `Aktif` pada field tersebut di semua profile dibersihkan

#### Scenario: Menghapus field dan profile
- **WHEN** user menghapus sebuah field atau menghapus profile yang memiliki nilai field
- **THEN** nilai field terkait ikut terhapus tanpa memengaruhi field atau profile lain
