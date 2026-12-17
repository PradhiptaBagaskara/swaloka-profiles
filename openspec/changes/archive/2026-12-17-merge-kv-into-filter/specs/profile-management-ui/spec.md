# Spec Delta

## MODIFIED Requirements

### Requirement: Navigasi sidebar yang dapat di-collapse
Sistem SHALL menampilkan sidebar navigasi dengan menu `Profil`, `Filter`, dan `Tabel`. Sidebar SHALL dapat di-collapse menjadi tampilan ikon saja dan di-expand kembali, menandai halaman aktif, serta mengingat status collapse antar sesi.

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
Daftar profile SHALL menampilkan informasi nama dan email tiap profile, serta menyediakan tombol pintasan buka Chrome pada setiap item yang menjalankan profile tersebut tanpa membuka halaman detail. Klik pada item profile itu sendiri SHALL membuka halaman detail profile.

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
Sistem SHALL menyediakan halaman terpisah untuk detail profile pada rute `/profiles/[id]` yang menampilkan identitas profile, input nilai field/filter bertipe, dan baris tabel custom memakai kolom global, serta aksi buka Chrome dan hapus profile. Halaman SHALL menyediakan tautan ke halaman manajemen filter dan tabel, serta konfirmasi sebelum menghapus profile dan kembali ke daftar setelah penghapusan.

#### Scenario: Membuka halaman detail profile
- **WHEN** user membuka `/profiles/<id>` untuk profile yang ada
- **THEN** halaman detail menampilkan data profile, field/filter bertipe, dan tabel dengan kolom global

#### Scenario: Menghapus profile dari halaman detail
- **WHEN** user mengonfirmasi hapus di halaman detail profile
- **THEN** profile terhapus dan sistem kembali ke halaman daftar profile

#### Scenario: Tautan ke halaman manajemen
- **WHEN** user menekan tautan `Kelola filter` atau `Kelola tabel` di halaman detail profile
- **THEN** sistem membuka halaman manajemen filter atau tabel

### Requirement: Halaman manajemen filter yang ramah pengguna
Sistem SHALL menyediakan halaman `/filters` untuk mengelola definisi filter/field key-value bertipe: membuat field dengan nama dan tipe (`str`, `angka`, `date`, `datetime`, `option`, `multioption`, `tags`, `label`), mengganti nama field, menghapus field non-bawaan, serta menambah dan menghapus opsi untuk field bertipe `option` dan `multioption`. Field bawaan `Pengelola` (multioption) dan `Label` (label) SHALL ditandai sebagai bawaan dan tidak memiliki aksi hapus. Setiap field ditampilkan sebagai kartu dengan nama, tipe, tanda bawaan, daftar opsi (bila ada), dan form tambah opsi untuk tipe option/multioption. Perubahan field/opsi SHALL langsung memperbarui tampilan daftar field dan facet filter.

#### Scenario: Menambah filter dan opsi
- **WHEN** user membuat field `Platform` bertipe `multioption` lalu menambah opsi `Shopee` pada kartu tersebut
- **THEN** kartu menampilkan opsi `Shopee` dan opsi tersebut langsung tersedia di panel filter halaman daftar profile

#### Scenario: Filter bawaan ditandai dan tidak bisa dihapus
- **WHEN** user membuka halaman `/filters`
- **THEN** field `Pengelola` dan `Label` tampil dengan tanda bawaan dan tidak memiliki tombol hapus

#### Scenario: Menghapus filter memperbarui pilihan filter
- **WHEN** user menghapus field non-bawaan `Platform` setelah konfirmasi
- **THEN** kartu field hilang dan opsinya tidak lagi muncul di panel filter halaman daftar profile

### Requirement: Tampilan filter pada daftar profile ramah pengguna
Halaman daftar profile SHALL menampilkan panel filter yang dapat dibuka/ditutup, berisi field bertipe `option`, `multioption`, `tags`, dan `label` yang memiliki pilihan; tiap field mengelompokkan pilihannya dengan nama yang jelas, menampilkan jumlah profile per pilihan, menandai pilihan terpilih, dan menyediakan tombol atur ulang filter. Panel filter SHALL menampilkan data terbaru setiap halaman dimuat, termasuk field bawaan `Pengelola` dan `Label`.

#### Scenario: Panel filter menampilkan filter terbaru
- **WHEN** user menambah opsi atau nilai tag/label baru lalu kembali ke halaman daftar profile
- **THEN** panel filter menampilkan field dan pilihan terbaru beserta jumlah profile

#### Scenario: Toggle opsi filter
- **WHEN** user menekan pilihan `Shopee` di panel filter
- **THEN** pilihan ditandai aktif dan daftar profile terfilter sesuai aturan filter; menekan `Atur ulang filter` menghapus semua pilihan

### Requirement: Input tags pada detail profile
Sistem SHALL menampilkan field bertipe `tags` dan `label` pada halaman detail profile sebagai input tag: setiap tag/label tampil sebagai chip, user dapat menambah dengan mengetik lalu menekan koma atau Enter (beberapa sekaligus dengan pemisah koma), tombol `×` pada chip menghapus tag/label, duplikat case-insensitive diabaikan, dan Backspace pada input kosong menghapus item terakhir.

#### Scenario: Menambah beberapa tag dengan koma
- **WHEN** user mengetik `promo, vip,` pada field tags di detail profile
- **THEN** tag `promo` dan `vip` tampil sebagai chip dan tersimpan sebagai nilai comma-separated

#### Scenario: Tag duplikat diabaikan
- **WHEN** user menambahkan tag `Promo` saat tag `promo` sudah ada
- **THEN** tidak ada chip duplikat yang ditambahkan

#### Scenario: Menghapus tag
- **WHEN** user menekan tombol `×` pada chip tag `vip`
- **THEN** tag `vip` hilang dari chip dan nilai field tersimpan tanpa tag tersebut

### Requirement: Halaman manajemen tabel
Sistem SHALL menyediakan halaman `/table` untuk mengelola kolom tabel custom level aplikasi: menambah kolom, mengganti nama kolom, dan menghapus kolom dengan konfirmasi bahwa perubahan berlaku untuk semua profile.

#### Scenario: Mengubah kolom tabel global
- **WHEN** user menambah kolom `Bank` di halaman tabel lalu membuka detail profile mana pun
- **THEN** kolom `Bank` tampil sebagai header tabel profile tersebut

#### Scenario: Menghapus kolom global
- **WHEN** user menghapus kolom `Bank` setelah konfirmasi
- **THEN** kolom hilang dari halaman tabel dan dari tabel semua profile

## REMOVED Requirements

### Requirement: Halaman manajemen field key-value
**Reason**: Halaman `/fields` digabung ke halaman `/filters` karena field key-value kini menjadi definisi filter.

**Migration**: Kelola field/filter di halaman `/filters`.

## ADDED Requirements

### Requirement: Dialog konfirmasi in-app untuk aksi hapus
Sistem SHALL menampilkan dialog konfirmasi di dalam aplikasi (bukan `window.confirm` browser/webview) sebelum menjalankan aksi hapus seperti menghapus profile, baris tabel, kolom tabel, field/filter, opsi, dan nilai. Dialog SHALL memiliki tombol `Batal` dan `Hapus`; aksi hanya dijalankan bila user menekan `Hapus`.

#### Scenario: Konfirmasi hapus berhasil
- **WHEN** user menekan tombol hapus pada field/filter lalu menekan `Hapus` di dialog konfirmasi
- **THEN** field/filter terhapus dan daftar diperbarui

#### Scenario: Batal menghapus
- **WHEN** user menekan tombol hapus lalu menekan `Batal` (atau tombol Escape) di dialog konfirmasi
- **THEN** dialog tertutup dan data tidak berubah
