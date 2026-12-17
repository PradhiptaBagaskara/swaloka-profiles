# Spec Delta

## MODIFIED Requirements

### Requirement: Halaman manajemen atribut yang ramah pengguna
Sistem SHALL menyediakan halaman `/attributes` berlayout master-detail dengan tab/segmen scope **Atribut Profil** dan **Atribut Channel** (tab dapat dibuka lewat `/attributes?scope=channel`). Kedua tab memakai UI/UX yang sama: daftar atribut di kiri dengan pencarian (tab Profil: section `Bawaan` berisi `Pengelola`, lalu `Atribut Profil Buatan Saya`; tab Channel: section `Bawaan` berisi `Nama Channel`, lalu `Atribut Channel Buatan Saya`), dan drawer detail di kanan yang muncul saat item diklik serta dapat ditutup. Drawer SHALL menyediakan edit nama, daftar opsi dengan jumlah profil pemakai dan hapus opsi, form tambah opsi massal (koma/baris baru), pemilihan scope untuk atribut non-bawaan, toggle `Tampilkan di filter` untuk atribut scope `profile` maupun `channel`, serta toggle `Tampilkan di kartu profil` hanya untuk atribut scope `profile`. Atribut bawaan `Pengelola` dan `Nama Channel` SHALL ditandai bawaan, scope-nya tetap, dan tidak memiliki aksi hapus. Atribut `Label` bertipe `label` (bila ada) SHALL tampil sebagai atribut non-bawaan biasa di `Atribut Profil Buatan Saya` atau `Atribut Channel Buatan Saya` sesuai scope-nya. Halaman SHALL mendukung pembuatan atribut baru melalui dialog (nama, tipe, scope Profil/Channel default tab aktif, opsi awal opsional).

#### Scenario: Membuat atribut dan opsi
- **WHEN** user membuat atribut `Platform` bertipe `multioption` dengan opsi awal `Shopee, TikTok` pada tab Atribut Profil
- **THEN** atribut `Platform` langsung terpilih, drawer terbuka menampilkan opsi `Shopee` dan `TikTok`, dan opsinya tersedia di popover filter halaman daftar profile

#### Scenario: Atribut bawaan ditandai dan tidak bisa dihapus
- **WHEN** user membuka halaman `/attributes`
- **THEN** tab Atribut Profil section `Bawaan` menampilkan `Pengelola` dan tab Atribut Channel section `Bawaan` menampilkan `Nama Channel`, masing-masing dengan tanda bawaan dan drawer-nya tidak memiliki tombol hapus atribut; atribut `Label` bila ada tampil di daftar buatan saya sebagai non-bawaan

#### Scenario: Menghapus atribut memperbarui pilihan filter
- **WHEN** user menghapus atribut non-bawaan `Platform` dari drawer setelah konfirmasi
- **THEN** drawer tertutup, item atribut hilang dari daftar, dan opsinya tidak lagi muncul di popover filter halaman daftar profile

#### Scenario: Label bukan bawaan di halaman atribut
- **WHEN** database memiliki atribut `Label` bertipe `label`
- **THEN** `Label` tampil di daftar atribut non-bawaan tanpa tanda bawaan dan drawer-nya memiliki tombol hapus atribut
