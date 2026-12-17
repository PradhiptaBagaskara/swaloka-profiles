# Spec Delta

## MODIFIED Requirements

### Requirement: Halaman manajemen field key-value
Sistem SHALL menyediakan halaman `/fields` untuk mengelola field key-value global: membuat field dengan nama dan tipe (`str`, `angka`, `date`, `datetime`, `option`, `multioption`, `tags`), mengganti nama field, menghapus field, serta menambah dan menghapus opsi untuk field bertipe `option` dan `multioption`.

#### Scenario: Membuat field dengan tipe
- **WHEN** user membuat field `Status` bertipe `option` lalu menambah opsi `Aktif` dan `Nonaktif`
- **THEN** field `Status` tampil di halaman field beserta opsinya dan tersedia di detail semua profile

#### Scenario: Menghapus field
- **WHEN** user menghapus field setelah konfirmasi
- **THEN** field hilang dari daftar dan nilainya di semua profile terhapus

## ADDED Requirements

### Requirement: Input tags pada detail profile
Sistem SHALL menampilkan field bertipe `tags` pada halaman detail profile sebagai input tag: setiap tag tampil sebagai chip, user dapat menambah tag dengan mengetik lalu menekan koma atau Enter (beberapa tag dapat ditambahkan sekaligus dengan pemisah koma), tombol `×` pada chip menghapus tag, tag duplikat case-insensitive diabaikan, dan Backspace pada input kosong menghapus tag terakhir.

#### Scenario: Menambah beberapa tag dengan koma
- **WHEN** user mengetik `promo, vip,` pada field tags di detail profile
- **THEN** tag `promo` dan `vip` tampil sebagai chip dan tersimpan sebagai nilai comma-separated

#### Scenario: Tag duplikat diabaikan
- **WHEN** user menambahkan tag `Promo` saat tag `promo` sudah ada
- **THEN** tidak ada chip duplikat yang ditambahkan

#### Scenario: Menghapus tag
- **WHEN** user menekan tombol `×` pada chip tag `vip`
- **THEN** tag `vip` hilang dari chip dan nilai field tersimpan tanpa tag tersebut
