# Spec Delta

## MODIFIED Requirements

### Requirement: Filter berbasis field key-value bertipe
Sistem SHALL menjadikan atribut (field key-value bertipe) sebagai definisi filter. Hanya atribut yang opsi `showInFilter`-nya aktif yang SHALL tampil sebagai pilihan filter di daftar profile. Atribut bertipe `option`, `multioption`, dan `label` SHALL menampilkan opsi terdefinisi sebagai pilihan filter; atribut bertipe `tags` SHALL menampilkan nilai tag unik yang dipakai profile; atribut bertipe `str`, `angka`, `date`, dan `datetime` yang `showInFilter`-nya aktif SHALL menampilkan nilai unik yang dipakai profile beserta jumlahnya. Setiap pilihan filter SHALL menampilkan jumlah profile yang cocok.

#### Scenario: Facet option dan multioption
- **WHEN** atribut `Platform` bertipe `multioption` memiliki opsi `Shopee` dan `TikTok`, dua profile memakai `Shopee`, dan `showInFilter` aktif
- **THEN** facet filter menampilkan `Shopee` dengan jumlah profile 2 dan `TikTok` dengan jumlah profile 0

#### Scenario: Facet tags dan label
- **WHEN** atribut `Label` bertipe `label` memiliki opsi `promo` dan `vip`, profile A memilih `promo` dan `vip`, profile B memilih `promo`
- **THEN** facet atribut `Label` menampilkan `promo` dengan jumlah profile 2 dan `vip` dengan jumlah profile 1

## ADDED Requirements

### Requirement: Opsi showInFilter pada atribut
Sistem SHALL menyimpan opsi boolean `showInFilter` pada tiap atribut. Atribut dengan `showInFilter` aktif SHALL muncul di facet panel filter daftar profile dan dapat dipakai untuk memfilter profile; atribut dengan `showInFilter` nonaktif SHALL tidak muncul di facet dan tidak dapat memfilter daftar profile. Default `showInFilter` SHALL aktif untuk tipe `option`, `multioption`, `tags`, `label` dan nonaktif untuk tipe `str`, `angka`, `date`, `datetime`; user SHALL dapat mengubahnya untuk semua tipe. Atribut bawaan `Pengelola` dan `Label` SHALL aktif secara default.

#### Scenario: Default showInFilter berdasarkan tipe
- **WHEN** user membuat atribut `Platform` bertipe `multioption` dan atribut `kota` bertipe `str`
- **THEN** `showInFilter` atribut `Platform` aktif sehingga opsinya muncul di facet, sedangkan `showInFilter` atribut `kota` nonaktif sehingga tidak muncul di facet

#### Scenario: Mengaktifkan filter untuk tipe teks
- **WHEN** user mengaktifkan `showInFilter` pada atribut `kota` bertipe `str` yang memiliki nilai `Jakarta` pada dua profile
- **THEN** facet filter menampilkan `kota: Jakarta` dengan jumlah profile 2 dan memilihnya memfilter profile dengan nilai `Jakarta`

#### Scenario: Menonaktifkan filter
- **WHEN** user menonaktifkan `showInFilter` pada atribut `Platform`
- **THEN** facet atribut `Platform` tidak lagi muncul di panel filter dan memfilter memakai atribut tersebut mengembalikan daftar kosong
