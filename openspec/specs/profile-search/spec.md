# profile-search Specification

## Purpose
Menampilkan daftar profile beserta Gmail-nya dan menyediakan pencarian lintas metadata serta filter label dan group/item yang dapat dikombinasikan.

## Requirements

### Requirement: Daftar profile menampilkan Gmail
Sistem SHALL menampilkan daftar profile terkelola dengan nama profile dan email Google (Gmail) bila tersedia, beserta nilai field/filter yang relevan.

#### Scenario: Menampilkan email profile
- **WHEN** profile hasil import memiliki email `user@example.com`
- **THEN** daftar profile menampilkan nama profile dan `user@example.com`

#### Scenario: Email tidak tersedia
- **WHEN** profile tidak memiliki email terbaca
- **THEN** daftar profile tetap tampil tanpa email dan tanpa error

### Requirement: Pencarian teks lintas metadata
Sistem SHALL menyediakan pencarian teks yang memecah query berdasarkan spasi menjadi token yang semuanya (AND) harus cocok secara substring case-insensitive pada salah satu dari: nama profile, email, nama atau nilai **Atribut Profil** (termasuk label dan tag), nama **Atribut Channel**, dan nilai sel channel pada baris channel profile (termasuk nilai `Nama Channel`). Query kosong SHALL mengembalikan semua profile yang lolos filter aktif.

#### Scenario: Mencari berdasarkan email
- **WHEN** user mencari `example.com`
- **THEN** sistem menampilkan profile yang email-nya mengandung `example.com`

#### Scenario: Mencari berdasarkan key-value
- **WHEN** user mencari `08123` dan profile memiliki nilai atribut profile `08123`
- **THEN** profile tersebut muncul di hasil

#### Scenario: Mencari berdasarkan isi sel tabel
- **WHEN** user mencari `BCA` dan profile memiliki sel channel bernilai `BCA`, atau mencari nama channel `Utama`/nama Atribut Channel `Bank`
- **THEN** profile yang cocok muncul di hasil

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

### Requirement: Filter berdasarkan nilai field key-value
Sistem SHALL memfilter profile berdasarkan nilai field key-value terpilih dengan aturan: nilai dalam field yang sama bersifat OR, nilai dari field berbeda bersifat AND. Untuk Atribut Profil, filter mencocokkan nilai field profile tersebut. Untuk Atribut Channel yang `showInFilter`-nya aktif, filter SHALL mencocokkan baris channel milik profile: profile lolos bila ada minimal satu baris channel yang memenuhi seluruh filter Atribut Channel terpilih pada baris yang sama (OR dalam satu atribut, AND antar atribut), lalu digabung AND dengan filter Atribut Profil. Nilai yang didukung pada filter SHALL mencakup opsi field `option`/`multioption` serta tag/label utuh pada field `tags`/`label` dan nilai unik tipe teks/angka/tanggal/datetime.

#### Scenario: Dua nilai dalam field yang sama
- **WHEN** user memilih nilai `Shopee` dan `TikTok` dari field `Platform`
- **THEN** sistem menampilkan profile yang memiliki minimal salah satu dari `Shopee` atau `TikTok`

#### Scenario: Nilai dari field berbeda
- **WHEN** user memilih `Budi` dari field `Pengelola` dan `Shopee` dari field `Platform`
- **THEN** sistem hanya menampilkan profile yang memiliki `Budi` dan juga memiliki `Shopee`

#### Scenario: Nilai field tidak dikenal
- **WHEN** user memfilter memakai field atau nilai yang tidak ada di data
- **THEN** sistem mengembalikan daftar kosong

#### Scenario: Filter atribut channel pada daftar profile
- **WHEN** user memilih `Status Channel: Aktif` yang merupakan Atribut Channel ber-`showInFilter` aktif
- **THEN** sistem hanya menampilkan profile yang memiliki minimal satu baris channel dengan `Status Channel` bernilai `Aktif`

#### Scenario: Filter beberapa atribut channel pada baris channel yang sama
- **WHEN** user memilih `Status Channel: Aktif` dan `Jenis Konten: Gaming`
- **THEN** profile lolos hanya bila ada satu baris channel yang sekaligus berstatus `Aktif` dan berjenis konten `Gaming`

#### Scenario: Filter atribut channel nonaktif diabaikan/ditolak
- **WHEN** field Atribut Channel yang `showInFilter`-nya nonaktif dipakai dalam filter
- **THEN** sistem mengembalikan daftar kosong
