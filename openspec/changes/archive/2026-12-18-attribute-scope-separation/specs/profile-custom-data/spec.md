# Spec Delta

## MODIFIED Requirements

### Requirement: Kolom tabel bertipe value dengan sumber opsi atribut global
Sistem SHALL menyimpan tipe value pada setiap kolom tabel custom dengan tipe yang sama seperti atribut: `str`, `angka`, `date`, `datetime`, `option`, `multioption`, `tags`, dan `label`. Untuk kolom bertipe `option`, `multioption`, dan `label`, daftar pilihannya SHALL bersumber dari opsi **Atribut Channel** (atribut ber-scope `channel` bertipe `option`/`multioption`/`label`) yang dipilih saat membuat kolom; atribut ber-scope `profile` SHALL ditolak sebagai sumber opsi. Nilai sel SHALL divalidasi sesuai tipe kolom: `angka` harus angka valid, `date`/`datetime` sesuai format, `tags` dinormalisasi comma-separated, `option`/`multioption`/`label` harus opsi terdaftar pada atribut channel sumber (kanonik, JSON array untuk multi/label). Kolom dapat diganti nama dan dihapus; menghapus kolom SHALL menghapus sel kolom tersebut di semua profile.

#### Scenario: Kolom teks dan angka
- **WHEN** user membuat kolom `Nama` bertipe `str` dan `Saldo` bertipe `angka`, lalu mengisi `BCA` dan `12.5` pada sebuah baris
- **THEN** nilai tersimpan; mengisi `Saldo` dengan `abc` SHALL ditolak

#### Scenario: Kolom option dengan sumber opsi atribut global
- **WHEN** Atribut Channel `Platform` bertipe `multioption` memiliki opsi `Shopee` dan `TikTok`, lalu user membuat kolom tabel `Platform` bertipe `multioption` dengan sumber opsi atribut channel `Platform`
- **THEN** kolom menampilkan opsi `Shopee`/`TikTok` dari atribut tersebut; memilih opsi di luar daftar SHALL ditolak

#### Scenario: Kolom option tanpa sumber opsi ditolak
- **WHEN** user membuat kolom bertipe `option`/`multioption`/`label` tanpa memilih sumber opsi Atribut Channel, atau memilih Atribut Profil sebagai sumber
- **THEN** sistem menolak pembuatan kolom

#### Scenario: Menghapus kolom
- **WHEN** user menghapus kolom `No Rek`
- **THEN** kolom beserta sel-selnya di semua profile hilang

## ADDED Requirements

### Requirement: Scope atribut Atribut Profil dan Atribut Channel
Sistem SHALL menyimpan `scope` pada setiap atribut dengan nilai `profile` (default) atau `channel`. Atribut ber-scope `profile` (Atribut Profil) SHALL tampil di detail profile, popover filter, kartu profile (sesuai `showInFilter`/`showInCard`), dan ikut pencarian profile. Atribut ber-scope `channel` (Atribut Channel) SHALL tidak tampil di detail profile, popover filter, kartu profile, maupun pencarian profile; nilainya tidak diisi per profile, dan hanya dipakai sebagai sumber opsi kolom Master Channel. Flag `showInFilter` dan `showInCard` SHALL nonaktif untuk Atribut Channel. Field bawaan `Pengelola` dan `Label` SHALL selalu ber-scope `profile`. Scope atribut non-bawaan SHALL dapat dipindahkan lewat halaman Atribut; memindahkan ke `channel` SHALL mematikan flag filter/kartu.

#### Scenario: Default scope adalah profile
- **WHEN** user membuat atribut baru tanpa menentukan scope
- **THEN** atribut tersebut ber-scope `profile` dan tampil di detail profile

#### Scenario: Atribut channel tidak muncul di profile
- **WHEN** user membuat Atribut Channel `Status Channel` bertipe `option` lalu membuka detail profile dan popover filter
- **THEN** `Status Channel` tidak tampil di detail profile maupun popover filter, dan tidak muncul di kartu profile atau hasil pencarian nama atribut

#### Scenario: Atribut channel dipakai sebagai sumber opsi Master Channel
- **WHEN** user membuat kolom Master Channel bertipe `option` dan memilih `Status Channel` sebagai sumber opsi
- **THEN** kolom menampilkan opsi milik Atribut Channel tersebut di detail profile

#### Scenario: Memindahkan scope atribut
- **WHEN** user memindahkan atribut non-bawaan dari scope `profile` ke `channel`
- **THEN** atribut hilang dari detail/filter/kartu/pencarian profile dan flag filter/kartu menjadi nonaktif; atribut bawaan SHALL ditolak untuk dipindah

#### Scenario: Migrasi inference scope
- **WHEN** database lama memiliki atribut non-bawaan yang sudah dipakai sebagai sumber opsi kolom Master Channel
- **THEN** saat migrasi atribut tersebut otomatis ber-scope `channel` dengan flag filter/kartu nonaktif; atribut lain tetap `profile`
