# Spec Delta

## MODIFIED Requirements

### Requirement: Daftar profile menampilkan Gmail
Sistem SHALL menampilkan daftar profile terkelola dengan nama profile dan email Google (Gmail) bila tersedia, beserta nilai field/filter yang relevan.

#### Scenario: Menampilkan email profile
- **WHEN** profile hasil import memiliki email `user@example.com`
- **THEN** daftar profile menampilkan nama profile dan `user@example.com`

#### Scenario: Email tidak tersedia
- **WHEN** profile tidak memiliki email terbaca
- **THEN** daftar profile tetap tampil tanpa email dan tanpa error

### Requirement: Pencarian teks lintas metadata
Sistem SHALL menyediakan pencarian teks yang memecah query berdasarkan spasi menjadi token yang semuanya (AND) harus cocok secara substring case-insensitive pada salah satu dari: nama profile, email, nama field key-value atau nilai field (termasuk label dan tag), dan isi sel tabel custom. Query kosong SHALL mengembalikan semua profile yang lolos filter aktif.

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
Sistem SHALL menerapkan pencarian teks dan filter nilai field secara bersamaan sebagai irisan (AND) atas hasil.

#### Scenario: Pencarian dengan filter aktif
- **WHEN** user memilih nilai filter `Shopee` lalu mencari `BCA`
- **THEN** hasil hanya berisi profile dengan nilai field `Shopee` yang juga cocok dengan pencarian `BCA`

## REMOVED Requirements

### Requirement: Filter berdasarkan Filter dan Opsi Filter
**Reason**: Filter kini berbasis field key-value bertipe; opsi filter lama tidak ada lagi.

**Migration**: Gunakan filter berdasarkan nilai field (`filters: [{ fieldId, values }]`) pada daftar profile.

## ADDED Requirements

### Requirement: Filter berdasarkan nilai field key-value
Sistem SHALL memfilter profile berdasarkan nilai field key-value terpilih dengan aturan: nilai dalam field yang sama bersifat OR, nilai dari field berbeda bersifat AND. Nilai yang didukung pada filter daftar profile SHALL mencakup opsi field `option`/`multioption` serta tag/label utuh pada field `tags`/`label`.

#### Scenario: Dua nilai dalam field yang sama
- **WHEN** user memilih nilai `Shopee` dan `TikTok` dari field `Platform`
- **THEN** sistem menampilkan profile yang memiliki minimal salah satu dari `Shopee` atau `TikTok`

#### Scenario: Nilai dari field berbeda
- **WHEN** user memilih `Budi` dari field `Pengelola` dan `Shopee` dari field `Platform`
- **THEN** sistem hanya menampilkan profile yang memiliki `Budi` dan juga memiliki `Shopee`

#### Scenario: Nilai field tidak dikenal
- **WHEN** user memfilter memakai field atau nilai yang tidak ada di data
- **THEN** sistem mengembalikan daftar kosong
