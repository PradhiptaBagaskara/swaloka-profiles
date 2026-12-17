# Spec Delta

## MODIFIED Requirements

### Requirement: Daftar profile menampilkan Gmail
Sistem SHALL menampilkan daftar profile terkelola dengan nama profile dan email Google (Gmail) bila tersedia, beserta opsi filter yang terpasang.

#### Scenario: Menampilkan email profile
- **WHEN** profile hasil import memiliki email `user@example.com`
- **THEN** daftar profile menampilkan nama profile dan `user@example.com`

#### Scenario: Email tidak tersedia
- **WHEN** profile tidak memiliki email terbaca
- **THEN** daftar profile tetap tampil tanpa email dan tanpa error

### Requirement: Pencarian teks lintas metadata
Sistem SHALL menyediakan pencarian teks yang memecah query berdasarkan spasi menjadi token yang semuanya (AND) harus cocok secara substring case-insensitive pada salah satu dari: nama profile, email, nama filter atau opsi filter yang di-assign, nama field key-value atau nilai field (termasuk opsi terpilih), dan isi sel tabel custom. Query kosong SHALL mengembalikan semua profile yang lolos filter aktif.

#### Scenario: Mencari berdasarkan email
- **WHEN** user mencari `example.com`
- **THEN** sistem menampilkan profile yang email-nya mengandung `example.com`

#### Scenario: Mencari berdasarkan key-value
- **WHEN** user mencari `08123` dan profile memiliki nilai field key-value `08123`
- **THEN** profile tersebut muncul di hasil

#### Scenario: Mencari berdasarkan isi sel tabel
- **WHEN** user mencari `BCA` dan profile memiliki sel custom table bernilai `BCA`
- **THEN** profile tersebut muncul di hasil

#### Scenario: Pencarian multi-token
- **WHEN** user mencari `user Shopee`
- **THEN** hanya profile yang cocok dengan token `user` DAN token `Shopee` yang ditampilkan

#### Scenario: Tidak ada hasil
- **WHEN** user mencari teks yang tidak cocok dengan profile mana pun
- **THEN** sistem menampilkan daftar kosong dengan state kosong yang jelas

### Requirement: Kombinasi pencarian dan filter
Sistem SHALL menerapkan pencarian teks dan filter opsi filter secara bersamaan sebagai irisan (AND) atas hasil.

#### Scenario: Pencarian dengan filter aktif
- **WHEN** user memilih filter opsi `Shopee` lalu mencari `BCA`
- **THEN** hasil hanya berisi profile dengan opsi `Shopee` yang juga cocok dengan pencarian `BCA`

## REMOVED Requirements

### Requirement: Filter label
**Reason**: Fitur label dihapus; label lama menjadi opsi pada filter bawaan `Label` sehingga penyaringan label dilakukan melalui filter opsi filter.

**Migration**: Gunakan filter bawaan `Label` dan pilih opsinya pada filter daftar profile.

### Requirement: Filter Group dan Item
**Reason**: Nama Group/Item diganti menjadi Filter/Opsi Filter dengan logic penyaringan yang sama.

**Migration**: Gunakan filter opsi filter (`optionIds`) dengan aturan OR dalam satu filter dan AND antar filter.

## ADDED Requirements

### Requirement: Filter berdasarkan Filter dan Opsi Filter
Sistem SHALL memfilter profile berdasarkan Opsi Filter terpilih dengan aturan: opsi dalam Filter yang sama bersifat OR, dan opsi dari Filter berbeda harus semuanya terpenuhi (AND).

#### Scenario: Dua opsi dalam filter yang sama
- **WHEN** user memilih opsi `Shopee` dan `TikTok` dari filter `Platform`
- **THEN** sistem menampilkan profile yang terkait minimal salah satu dari `Shopee` atau `TikTok`

#### Scenario: Opsi dari filter berbeda
- **WHEN** user memilih opsi `Budi` dari filter `Pengelola` dan opsi `Shopee` dari filter `Platform`
- **THEN** sistem hanya menampilkan profile yang terkait `Budi` dan juga terkait `Shopee`
