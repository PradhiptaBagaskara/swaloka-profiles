# Spec Delta

## REMOVED Requirements

### Requirement: Field bawaan Pengelola dan Label
**Reason**: `Label` bukan lagi atribut bawaan; hanya `Pengelola` (profile) dan `Nama Channel` (channel) yang tetap bawaan.

**Migration**: Atribut `Label` yang sudah ada dipertahankan sebagai atribut non-bawaan biasa; opsi dan nilainya tidak berubah dan sekarang dapat diganti nama/dihapus/dipindah scope.

## MODIFIED Requirements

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

## ADDED Requirements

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
