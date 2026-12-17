# Spec Delta

## MODIFIED Requirements

### Requirement: Atribut Profil dan Atribut Channel
Sistem SHALL menyimpan `scope` pada setiap atribut dengan nilai `profile` (default) atau `channel`. Atribut ber-scope `profile` (Atribut Profil) SHALL tampil sebagai input nilai di detail profile, di popover filter daftar profile, di kartu profile sesuai `showInFilter`/`showInCard`, dan dalam pencarian profile. Atribut ber-scope `channel` (Atribut Channel) SHALL menjadi kolom pada tabel channel di detail profile dengan nilai per baris channel, serta memiliki toggle `showInFilter` yang membuatnya muncul dan dapat memfilter di popover filter baris channel detail profile dan popover filter daftar profile. `showInCard` hanya berlaku untuk Atribut Profil. Field bawaan `Pengelola` SHALL selalu ber-scope `profile` dan tidak dapat dihapus; field bawaan `Nama Channel` SHALL selalu ber-scope `channel`, bertipe `str`, tidak dapat dihapus, dan tampil sebagai kolom paling kiri tabel channel. Atribut `Label` SHALL bukan atribut bawaan: atribut bertipe `label` dibuat manual seperti atribut lain, dapat diganti nama, dipindah scope, dan dihapus; bila database lama sudah memiliki atribut `Label` yang ditandai bawaan, atribut tersebut dipertahankan sebagai atribut non-bawaan dengan opsi dan nilainya tetap utuh. Scope atribut bawaan tidak dapat diubah; scope atribut non-bawaan dapat dipindahkan lewat halaman Atribut. Memindahkan atribut ke `channel` SHALL mematikan `showInCard` dan mempertahankan/menyesuaikan `showInFilter` sesuai tipe.

#### Scenario: Default scope adalah profile
- **WHEN** user membuat atribut baru tanpa menentukan scope
- **THEN** atribut tersebut ber-scope `profile` dan tampil sebagai input di detail profile

#### Scenario: Atribut channel menjadi kolom tabel channel
- **WHEN** user membuat Atribut Channel `Status Channel` bertipe `option` dengan opsi `Aktif` dan `Libur`
- **THEN** `Status Channel` muncul sebagai kolom tabel channel di detail profile (tidak sebagai input atribut profile), dan opsinya dapat dipilih pada sel tiap baris channel

#### Scenario: Atribut channel bawaan Nama Channel
- **WHEN** user membuka tab Atribut Channel dan detail profile
- **THEN** `Nama Channel` tampil sebagai atribut bawaan bertipe teks yang tidak dapat dihapus dan menjadi kolom paling kiri tabel channel

#### Scenario: Toggle filter atribut channel
- **WHEN** user mengaktifkan `Tampilkan di filter channel` pada Atribut Channel `Status Channel`
- **THEN** `Status Channel` muncul di popover filter baris channel pada detail profile dan di popover filter daftar profile

#### Scenario: Memindahkan scope atribut
- **WHEN** user memindahkan atribut non-bawaan dari scope `profile` ke `channel`
- **THEN** atribut berhenti tampil sebagai input Atribut Profil, menjadi kolom tabel channel, dan `showInCard` menjadi nonaktif; pemindahan atribut bawaan SHALL ditolak

#### Scenario: Label bukan atribut bawaan
- **WHEN** database baru dibuat atau user membuka halaman Atribut
- **THEN** atribut `Label` tidak dibuat otomatis sebagai bawaan; bila `Label` sudah ada dari database lama, `Label` tampil sebagai atribut non-bawaan yang dapat diganti nama, dipindah scope, dan dihapus beserta opsinya tetap tersedia

## ADDED Requirements

### Requirement: Label sebagai atribut biasa
Sistem SHALL memperlakukan atribut bertipe `label` (termasuk atribut bernama `Label`) sebagai atribut non-bawaan seperti atribut buatan user lainnya: dapat dibuat manual, diganti nama, dihapus, dipindah scope, serta opsi dan nilainya dikelola seperti atribut biasa. Saat aplikasi membuka database lama, flag `builtin_key = 'label'` SHALL dibersihkan tanpa menghapus atribut, opsi, atau nilai profile yang sudah ada; proses SHALL idempoten.

#### Scenario: Membuat atribut label manual
- **WHEN** user membuat atribut `Status Label` bertipe `label` dengan opsi `promo` dan `vip`
- **THEN** atribut tersimpan sebagai atribut non-bawaan dan opsinya dapat dipilih di detail profile

#### Scenario: Migrasi Label bawaan lama menjadi non-bawaan
- **WHEN** database lama memiliki atribut `Label` bertipe `label` dengan `builtin_key = 'label'`, opsi `promo`, dan nilai profile yang memakainya
- **THEN** setelah inisialisasi, atribut `Label` tetap ada sebagai non-bawaan dengan opsi dan nilai tetap utuh, serta dapat dihapus tanpa ditolak sebagai atribut bawaan

#### Scenario: Menghapus atribut Label non-bawaan
- **WHEN** user menghapus atribut `Label` setelah konfirmasi
- **THEN** atribut `Label` beserta opsinya terhapus dan tidak lagi muncul di daftar atribut maupun filter
