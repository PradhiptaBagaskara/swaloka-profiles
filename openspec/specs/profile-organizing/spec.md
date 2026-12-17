# profile-organizing Specification

## Purpose
Memberi label bebas pada profile dan mengelompokkan profile melalui struktur Group → Item dengan relasi many-to-many agar profile dapat dikaitkan ke banyak kategori dan nilai sekaligus.

## Requirements

### Requirement: Filter berbasis field key-value bertipe
Sistem SHALL menjadikan atribut (field key-value bertipe) sebagai definisi filter. Hanya atribut yang opsi `showInFilter`-nya aktif yang SHALL tampil sebagai pilihan filter di daftar profile. Atribut bertipe `option`, `multioption`, dan `label` SHALL menampilkan opsi terdefinisi sebagai pilihan filter; atribut bertipe `tags` SHALL menampilkan nilai tag unik yang dipakai profile; atribut bertipe `str`, `angka`, `date`, dan `datetime` yang `showInFilter`-nya aktif SHALL menampilkan nilai unik yang dipakai profile beserta jumlahnya. Setiap pilihan filter SHALL menampilkan jumlah profile yang cocok.

#### Scenario: Facet option dan multioption
- **WHEN** atribut `Platform` bertipe `multioption` memiliki opsi `Shopee` dan `TikTok`, dua profile memakai `Shopee`, dan `showInFilter` aktif
- **THEN** facet filter menampilkan `Shopee` dengan jumlah profile 2 dan `TikTok` dengan jumlah profile 0

#### Scenario: Facet tags dan label
- **WHEN** atribut `Label` bertipe `label` memiliki opsi `promo` dan `vip`, profile A memilih `promo` dan `vip`, profile B memilih `promo`
- **THEN** facet atribut `Label` menampilkan `promo` dengan jumlah profile 2 dan `vip` dengan jumlah profile 1

### Requirement: Aturan filter dan nilai field
Sistem SHALL memfilter profile berdasarkan nilai field terpilih dengan aturan: nilai dalam field yang sama bersifat OR, dan nilai dari field berbeda harus semuanya terpenuhi (AND). Nilai field `option`/`multioption`/`label` dicocokkan berdasarkan opsi terdefinisi (case-insensitive), nilai `tags` dicocokkan per tag utuh (bukan substring).

#### Scenario: Dua nilai dalam field yang sama
- **WHEN** user memilih opsi `Shopee` dan `TikTok` dari field `Platform`
- **THEN** sistem menampilkan profile yang memiliki minimal salah satu dari `Shopee` atau `TikTok`

#### Scenario: Nilai dari field berbeda
- **WHEN** user memilih opsi `Budi` dari field `Pengelola` dan opsi `Shopee` dari field `Platform`
- **THEN** sistem hanya menampilkan profile yang memiliki `Budi` dan juga memiliki `Shopee`

#### Scenario: Filter tags bukan substring
- **WHEN** user memilih tag `vip` dan ada profile dengan tag `vip` serta profile dengan tag `vip2`
- **THEN** hanya profile dengan tag utuh `vip` yang tampil

#### Scenario: Filter label memakai opsi terdefinisi
- **WHEN** user memilih label `promo` dari field `Label`
- **THEN** sistem menampilkan profile yang memilih opsi label `promo`

### Requirement: Opsi showInFilter pada atribut
Sistem SHALL menyimpan opsi boolean `showInFilter` pada tiap atribut. Atribut dengan `showInFilter` aktif SHALL muncul di facet panel filter daftar profile dan dapat dipakai untuk memfilter profile; atribut dengan `showInFilter` nonaktif SHALL tidak muncul di facet dan tidak dapat memfilter daftar profile. Default `showInFilter` SHALL aktif untuk tipe `option`, `multioption`, `tags`, `label` dan nonaktif untuk tipe `str`, `angka`, `date`, `datetime`; user SHALL dapat mengubahnya untuk semua tipe. Atribut bawaan `Pengelola` SHALL aktif secara default.

#### Scenario: Default showInFilter berdasarkan tipe
- **WHEN** user membuat atribut `Platform` bertipe `multioption` dan atribut `kota` bertipe `str`
- **THEN** `showInFilter` atribut `Platform` aktif sehingga opsinya muncul di facet, sedangkan `showInFilter` atribut `kota` nonaktif sehingga tidak muncul di facet

#### Scenario: Mengaktifkan filter untuk tipe teks
- **WHEN** user mengaktifkan `showInFilter` pada atribut `kota` bertipe `str` yang memiliki nilai `Jakarta` pada dua profile
- **THEN** facet filter menampilkan `kota: Jakarta` dengan jumlah profile 2 dan memilihnya memfilter profile dengan nilai `Jakarta`

#### Scenario: Menonaktifkan filter
- **WHEN** user menonaktifkan `showInFilter` pada atribut `Platform`
- **THEN** facet atribut `Platform` tidak lagi muncul di panel filter dan memfilter memakai atribut tersebut mengembalikan daftar kosong

### Requirement: Field bawaan Pengelola dan Nama Channel
Sistem SHALL membuat otomatis field bawaan `Pengelola` (tipe `multioption`, scope `profile`) dan `Nama Channel` (tipe `str`, scope `channel`). Field bawaan SHALL selalu tersedia dan menolak penghapusan serta perubahan scope. Opsi pada field `Pengelola` SHALL dapat ditambah dan dihapus di halaman manajemen atribut; nilai `Pengelola` pada tiap profile dipilih dari opsi yang terdefinisi. Atribut `Label` bertipe `label` SHALL bukan bawaan dan tidak dibuat otomatis pada database baru; atribut `Label` lama dipertahankan sebagai atribut non-bawaan yang opsinya tetap dapat dikelola di halaman manajemen atribut. Setiap perubahan field, opsi, atau nilai SHALL tercermin pada facet filter yang dikembalikan sistem.

#### Scenario: Field bawaan tersedia otomatis
- **WHEN** aplikasi dijalankan atau database baru dibuat
- **THEN** field `Pengelola` bertipe `multioption` dan field `Nama Channel` bertipe `str` tersedia sebagai field bawaan; atribut `Label` tidak otomatis dibuat sebagai bawaan

#### Scenario: Field bawaan tidak dapat dihapus
- **WHEN** user mencoba menghapus field bawaan `Pengelola` atau `Nama Channel`
- **THEN** sistem menolak dan field bawaan tetap ada

#### Scenario: Opsi pengelola dapat dikelola
- **WHEN** user menambahkan opsi `Budi` pada field `Pengelola`
- **THEN** opsi `Budi` tersedia sebagai pilihan filter dan dapat dipasang ke profile

#### Scenario: Opsi label dapat dikelola
- **WHEN** user menambahkan opsi `promo` pada atribut `Label` bertipe `label` (non-bawaan)
- **THEN** opsi `promo` tersedia sebagai pilihan filter dan dapat diterapkan ke profile
