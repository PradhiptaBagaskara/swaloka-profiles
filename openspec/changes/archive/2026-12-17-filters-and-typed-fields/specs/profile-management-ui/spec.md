# Spec Delta

## MODIFIED Requirements

### Requirement: Navigasi sidebar yang dapat di-collapse
Sistem SHALL menampilkan sidebar navigasi dengan menu `Profil`, `Filter`, `Field`, dan `Tabel`. Sidebar SHALL dapat di-collapse menjadi tampilan ikon saja dan di-expand kembali, menandai halaman aktif, serta mengingat status collapse antar sesi.

#### Scenario: Berpindah halaman lewat sidebar
- **WHEN** user mengklik menu `Filter` di sidebar
- **THEN** sistem membuka halaman manajemen filter dan menu `Filter` ditandai aktif

#### Scenario: Collapse dan expand sidebar
- **WHEN** user menekan tombol collapse lalu menekan tombol expand
- **THEN** sidebar menyempit menjadi ikon saja dan kembali melebar dengan label menu

#### Scenario: Status collapse diingat
- **WHEN** user men-collapse sidebar lalu menutup dan membuka kembali aplikasi
- **THEN** sidebar tetap dalam keadaan ter-collapse

### Requirement: Pintasan buka Chrome di daftar profile
Daftar profile SHALL menampilkan informasi nama, email, dan opsi filter tiap profile, serta menyediakan tombol pintasan buka Chrome pada setiap item yang menjalankan profile tersebut tanpa membuka halaman detail. Klik pada item profile itu sendiri SHALL membuka halaman detail profile.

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
Sistem SHALL menyediakan halaman terpisah untuk detail profile pada rute `/profiles/[id]` yang menampilkan identitas profile, pengaturan opsi filter, nilai field key-value bertipe, dan baris tabel custom memakai kolom global, serta aksi buka Chrome dan hapus profile. Halaman SHALL menyediakan tautan ke halaman manajemen filter, field, dan tabel, serta konfirmasi sebelum menghapus profile dan kembali ke daftar setelah penghapusan.

#### Scenario: Membuka halaman detail profile
- **WHEN** user membuka `/profiles/<id>` untuk profile yang ada
- **THEN** halaman detail menampilkan data profile, opsi filter, field key-value bertipe, dan tabel dengan kolom global

#### Scenario: Menghapus profile dari halaman detail
- **WHEN** user mengonfirmasi hapus di halaman detail profile
- **THEN** profile terhapus dan sistem kembali ke halaman daftar profile

#### Scenario: Tautan ke halaman manajemen
- **WHEN** user menekan tautan `Kelola filter`, `Kelola field`, atau `Kelola tabel` di halaman detail profile
- **THEN** sistem membuka halaman manajemen filter, field, atau tabel

### Requirement: Halaman manajemen tabel
Sistem SHALL menyediakan halaman `/table` untuk mengelola kolom tabel custom level aplikasi: menambah kolom, mengganti nama kolom, dan menghapus kolom dengan konfirmasi bahwa perubahan berlaku untuk semua profile.

#### Scenario: Mengubah kolom tabel global
- **WHEN** user menambah kolom `Bank` di halaman tabel lalu membuka detail profile mana pun
- **THEN** kolom `Bank` tampil sebagai header tabel profile tersebut

#### Scenario: Menghapus kolom global
- **WHEN** user menghapus kolom `Bank` setelah konfirmasi
- **THEN** kolom hilang dari halaman tabel dan dari tabel semua profile

## REMOVED Requirements

### Requirement: Halaman manajemen label
**Reason**: Fitur label dihapus dan diganti filter bawaan `Label`; pengelolaan label dilakukan sebagai opsi pada filter `Label` di halaman filter.

**Migration**: Gunakan halaman `/filters` untuk mengelola opsi pada filter bawaan `Label`.

### Requirement: Halaman manajemen grup
**Reason**: Halaman `/groups` diganti menjadi halaman manajemen filter di `/filters`.

**Migration**: Buka halaman `/filters` untuk mengelola filter dan opsi filter.

## ADDED Requirements

### Requirement: Halaman manajemen filter yang ramah pengguna
Sistem SHALL menyediakan halaman `/filters` untuk mengelola filter dan opsi filter: menambah filter, menambah opsi, menghapus opsi, dan menghapus filter non-bawaan. Filter bawaan `Pengelola` dan `Label` SHALL ditandai sebagai bawaan dan tidak memiliki aksi hapus. Setiap filter ditampilkan sebagai kartu dengan nama, tanda bawaan, daftar opsi beserta jumlah profile, aksi hapus opsi, dan form tambah opsi yang selalu terlihat. Perubahan filter/opsi SHALL langsung memperbarui tampilan daftar filter dan opsi filter.

#### Scenario: Menambah filter dan opsi
- **WHEN** user membuat filter `Platform` lalu menambah opsi `Shopee` pada kartu filter tersebut
- **THEN** kartu filter `Platform` menampilkan opsi `Shopee` dan opsi tersebut langsung tersedia di pilihan filter halaman daftar profile

#### Scenario: Filter bawaan ditandai dan tidak bisa dihapus
- **WHEN** user membuka halaman `/filters`
- **THEN** filter `Pengelola` dan `Label` tampil dengan tanda bawaan dan tidak menampilkan tombol hapus filter

#### Scenario: Menghapus filter memperbarui pilihan filter
- **WHEN** user menghapus filter non-bawaan `Platform`
- **THEN** kartu filter hilang dan opsi-opsinya tidak lagi muncul di pilihan filter halaman daftar profile

### Requirement: Halaman manajemen field key-value
Sistem SHALL menyediakan halaman `/fields` untuk mengelola field key-value global: membuat field dengan nama dan tipe (`str`, `angka`, `date`, `datetime`, `option`, `multioption`), mengganti nama field, menghapus field, serta menambah dan menghapus opsi untuk field bertipe `option` dan `multioption`.

#### Scenario: Membuat field dengan tipe
- **WHEN** user membuat field `Status` bertipe `option` lalu menambah opsi `Aktif` dan `Nonaktif`
- **THEN** field `Status` tampil di halaman field beserta opsinya dan tersedia di detail semua profile

#### Scenario: Menghapus field
- **WHEN** user menghapus field setelah konfirmasi
- **THEN** field hilang dari daftar dan nilainya di semua profile terhapus

### Requirement: Tampilan filter pada daftar profile ramah pengguna
Halaman daftar profile SHALL menampilkan panel filter yang dapat dibuka/ditutup, mengelompokkan opsi per filter dengan nama filter yang jelas, menampilkan jumlah profile per opsi, menandai opsi terpilih, dan menyediakan tombol atur ulang filter. Panel filter SHALL menampilkan filter terbaru setiap kali halaman dimuat, termasuk filter bawaan `Pengelola` dan `Label`.

#### Scenario: Panel filter menampilkan filter terbaru
- **WHEN** user menambah opsi baru pada filter lalu kembali ke halaman daftar profile
- **THEN** panel filter menampilkan filter dan opsi terbaru beserta jumlah profile

#### Scenario: Toggle opsi filter
- **WHEN** user menekan opsi `Shopee` di panel filter
- **THEN** opsi ditandai aktif dan daftar profile terfilter sesuai aturan filter; menekan `Atur ulang filter` menghapus semua pilihan
