# Spec Delta

## MODIFIED Requirements

### Requirement: Halaman manajemen atribut yang ramah pengguna
Sistem SHALL menyediakan halaman `/attributes` berlayout master-detail: daftar atribut di kiri dengan pencarian (section `Bawaan` di atas berisi `Pengelola` dan `Label`, lalu `Atribut Buatan Saya`) dan drawer detail di kanan yang muncul saat item atribut diklik serta dapat ditutup. Drawer SHALL menyediakan toggle `Tampilkan di filter profil` (`showInFilter`) dan toggle `Tampilkan di kartu profil` (`showInCard`), edit nama (Enter/blur menyimpan, Escape membatalkan), daftar opsi dengan jumlah profil pemakai, hapus opsi, form tambah opsi massal (koma/baris baru), dan hapus atribut non-bawaan. Halaman SHALL mendukung pembuatan atribut baru melalui dialog (nama, tipe `str`, `angka`, `date`, `datetime`, `option`, `multioption`, `tags`, `label`, dan opsi awal opsional untuk tipe yang memiliki opsi). Atribut bawaan `Pengelola` (multioption) dan `Label` (label) SHALL ditandai sebagai bawaan dan tidak memiliki aksi hapus.

#### Scenario: Membuat atribut dan opsi
- **WHEN** user membuat atribut `Platform` bertipe `multioption` dengan opsi awal `Shopee, TikTok`
- **THEN** atribut `Platform` langsung terpilih, drawer terbuka menampilkan opsi `Shopee` dan `TikTok`, dan opsinya tersedia di popover filter halaman daftar profile

#### Scenario: Atribut bawaan ditandai dan tidak bisa dihapus
- **WHEN** user membuka halaman `/attributes`
- **THEN** section `Bawaan` menampilkan atribut `Pengelola` dan `Label` dengan tanda bawaan dan drawer-nya tidak memiliki tombol hapus atribut

#### Scenario: Menghapus atribut memperbarui pilihan filter
- **WHEN** user menghapus atribut non-bawaan `Platform` dari drawer setelah konfirmasi
- **THEN** drawer tertutup, item atribut hilang dari daftar, dan opsinya tidak lagi muncul di popover filter halaman daftar profile

### Requirement: Drawer detail atribut dengan animasi dan status aktif
Halaman `/attributes` SHALL menandai item atribut yang sedang dipilih pada daftar kiri, menampilkan drawer detail di kanan dengan animasi slide-in, dan mengganti isi drawer dengan animasi saat user berpindah memilih atribut lain. Drawer SHALL dapat ditutup melalui tombol tutup atau tombol Escape. Penanda status `Filter` dan `Kartu` pada daftar kiri SHALL mencerminkan status `showInFilter` dan `showInCard` atribut.

#### Scenario: Membuka drawer dengan klik item
- **WHEN** user mengklik item atribut `Pengelola` di daftar kiri
- **THEN** item `Pengelola` ditandai aktif dan drawer detail muncul di kanan dengan animasi slide-in

#### Scenario: Berpindah atribut mengganti isi drawer
- **WHEN** drawer menampilkan `Pengelola` lalu user mengklik item `Label` di daftar kiri
- **THEN** penanda aktif berpindah ke `Label` dan isi drawer berganti menampilkan detail `Label`

#### Scenario: Menutup drawer
- **WHEN** user menekan tombol tutup atau menekan Escape saat drawer terbuka
- **THEN** drawer tertutup dan tidak ada item atribut yang ditandai aktif

#### Scenario: Tambah opsi massal
- **WHEN** user memasukkan `Budi, Siti, Andi` (atau dipisahkan baris baru) di form tambah opsi massal lalu menyimpan
- **THEN** ketiga opsi ditambahkan (duplikat diabaikan) dan daftar opsi di drawer langsung menampilkannya beserta jumlah profil

#### Scenario: Toggle Tampilkan di filter profil
- **WHEN** user menekan toggle `Tampilkan di filter profil` pada atribut di drawer
- **THEN** nilai `showInFilter` atribut tersimpan, penanda di daftar kiri berubah, dan facet filter daftar profile mengikuti status terbaru

## ADDED Requirements

### Requirement: Opsi showInCard dan tampilan atribut di kartu profil
Sistem SHALL menyimpan opsi boolean `showInCard` pada tiap atribut (default nonaktif) dan menyediakan toggle `Tampilkan di kartu profil` di drawer atribut. Kartu profil pada halaman daftar profile SHALL menampilkan atribut yang `showInCard`-nya aktif dan memiliki nilai tidak kosong dalam bentuk chip `Nama: nilai`; nilai `multioption` dan `label` ditampilkan digabung koma, nilai kosong dilewati. Mengubah `showInCard` SHALL langsung memperbarui tampilan kartu profil.

#### Scenario: Menampilkan atribut di kartu profil
- **WHEN** atribut `Pengelola` dengan opsi `Budi` diaktifkan `showInCard`-nya dan profil memilih `Budi`
- **THEN** kartu profil menampilkan chip `Pengelola: Budi`

#### Scenario: Nilai kosong tidak ditampilkan
- **WHEN** atribut dengan `showInCard` aktif tidak memiliki nilai pada sebuah profil
- **THEN** chip atribut tersebut tidak ditampilkan pada kartu profil

#### Scenario: Multioption dan label digabung koma
- **WHEN** atribut `Label` bertipe `label` dengan `showInCard` aktif bernilai `promo` dan `vip` pada profil
- **THEN** kartu profil menampilkan chip `Label: promo, vip`

#### Scenario: Menonaktifkan showInCard
- **WHEN** user menonaktifkan toggle `Tampilkan di kartu profil` pada atribut `Pengelola`
- **THEN** chip `Pengelola` hilang dari kartu profil dan penanda `Kartu` di daftar atribut berubah
