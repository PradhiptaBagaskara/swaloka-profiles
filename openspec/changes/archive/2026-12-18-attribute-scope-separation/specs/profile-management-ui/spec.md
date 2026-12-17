# Spec Delta

## MODIFIED Requirements

### Requirement: Halaman manajemen atribut yang ramah pengguna
Sistem SHALL menyediakan halaman `/attributes` berlayout master-detail dengan tab/segmen scope **Atribut Profil** dan **Atribut Channel**. Kedua tab memakai UI/UX yang sama: daftar atribut di kiri dengan pencarian (pada tab Profil, section `Bawaan` di atas berisi `Pengelola` dan `Label`, lalu `Atribut Profil Buatan Saya`; pada tab Channel, section `Atribut Channel`), dan drawer detail di kanan yang muncul saat item diklik serta dapat ditutup. Drawer SHALL menyediakan edit nama (Enter/blur menyimpan, Escape membatalkan), daftar opsi dengan jumlah profil pemakai untuk scope profil, hapus opsi, form tambah opsi massal (koma/baris baru), pemilihan scope untuk atribut non-bawaan, serta toggle `Tampilkan di filter profil` (`showInFilter`) dan `Tampilkan di kartu profil` (`showInCard`) hanya untuk atribut scope `profile` (untuk scope `channel` kedua toggle disembunyikan dengan catatan bahwa atribut channel tidak tampil di profile). Halaman SHALL mendukung pembuatan atribut baru melalui dialog (nama, tipe, scope Profil/Channel default tab aktif, opsi awal opsional). Atribut bawaan `Pengelola` dan `Label` SHALL ditandai bawaan, selalu scope `profile`, dan tidak memiliki aksi hapus.

#### Scenario: Membuat atribut dan opsi
- **WHEN** user membuat atribut `Platform` bertipe `multioption` dengan opsi awal `Shopee, TikTok` pada tab Atribut Profil
- **THEN** atribut `Platform` langsung terpilih, drawer terbuka menampilkan opsi `Shopee` dan `TikTok`, dan opsinya tersedia di popover filter halaman daftar profile

#### Scenario: Atribut bawaan ditandai dan tidak bisa dihapus
- **WHEN** user membuka halaman `/attributes` tab Atribut Profil
- **THEN** section `Bawaan` menampilkan atribut `Pengelola` dan `Label` dengan tanda bawaan dan drawer-nya tidak memiliki tombol hapus atribut

#### Scenario: Menghapus atribut memperbarui pilihan filter
- **WHEN** user menghapus atribut non-bawaan `Platform` dari drawer setelah konfirmasi
- **THEN** drawer tertutup, item atribut hilang dari daftar, dan opsinya tidak lagi muncul di popover filter halaman daftar profile

### Requirement: Halaman manajemen tabel
Sistem SHALL menyediakan halaman `/master-channel` untuk mengelola satu Master Channel tetap level aplikasi: mengganti nama tabel, serta mengelola kolom (nama, tipe value `str`/`angka`/`date`/`datetime`/`option`/`multioption`/`tags`/`label`, rename, dan hapus kolom). Untuk kolom bertipe `option`/`multioption`/`label`, pilihan sumber opsi SHALL hanya menampilkan **Atribut Channel** bertipe opsi/label (atribut scope `profile` tidak ditampilkan dan ditolak backend). Halaman SHALL tidak menyediakan aksi membuat/menghapus tabel atau memilih layout. Perubahan definisi kolom SHALL berlaku untuk semua profile dan langsung tercermin di detail profile.

#### Scenario: Mengubah kolom tabel global
- **WHEN** user menambah kolom `Bank` bertipe `str` di halaman Master Channel lalu membuka detail profile mana pun
- **THEN** tabel di detail profile menampilkan kolom `Bank` sebagai header kolom di atas

#### Scenario: Menghapus kolom global
- **WHEN** user menghapus kolom `Bank` setelah konfirmasi
- **THEN** kolom hilang dari halaman Master Channel dan dari tabel semua profile

## ADDED Requirements

### Requirement: Tab scope dan pemilihan scope pada halaman Atribut
Halaman `/attributes` SHALL menampilkan tab `Atribut Profil` dan `Atribut Channel`; memilih tab mengganti daftar atribut yang ditampilkan. Membuat atribut saat tab Channel aktif SHALL membuat atribut scope `channel` (dan tab Profil aktif membuat scope `profile`), dengan dialog juga menampilkan pilihan scope. Drawer atribut non-bawaan SHALL menampilkan pemilihan scope Profil/Channel; mengganti scope memanggil penyimpanan dan memperbarui daftar; atribut bawaan tidak dapat dipindah scope.

#### Scenario: Berpindah tab scope
- **WHEN** user membuka tab Atribut Channel di halaman `/attributes`
- **THEN** daftar hanya menampilkan atribut ber-scope channel dan pencarian berlaku pada tab tersebut

#### Scenario: Membuat atribut channel
- **WHEN** user membuat atribut `Status Channel` bertipe `option` saat tab Atribut Channel aktif
- **THEN** atribut tersimpan dengan scope `channel`, tampil di tab Channel, dan tidak tampil di detail profile

#### Scenario: Drawer atribut channel
- **WHEN** user membuka drawer atribut ber-scope channel
- **THEN** toggle `Tampilkan di filter profil` dan `Tampilkan di kartu profil` tidak ditampilkan dan muncul catatan bahwa atribut channel dipakai sebagai sumber opsi Master Channel

#### Scenario: Memindahkan scope lewat drawer
- **WHEN** user memilih scope `Channel` untuk atribut non-bawaan profil `Jenis Konten` di drawer
- **THEN** atribut berpindah ke daftar Atribut Channel, hilang dari detail/filter/kartu profile, dan flag filter/kartu menjadi nonaktif
