# profile-custom-data Specification

## Purpose
Menyimpan data custom per profile berupa pasangan single key-value serta satu tabel dinamis dengan kolom dan baris yang dapat dikelola user.

## Requirements

### Requirement: Field key-value bertipe global
Sistem SHALL menyediakan field key-value pada level aplikasi yang dikelola melalui halaman manajemen atribut: membuat field dengan nama unik case-insensitive dan tipe, mengganti nama field, menghapus field non-bawaan, serta mengelola pilihan opsi untuk field bertipe `option`, `multioption`, dan `label`. Tipe yang didukung SHALL meliputi `str` (teks), `angka` (number), `date`, `datetime`, `option` (pilihan tunggal), `multioption` (pilihan banyak dari opsi terdefinisi), `tags` (daftar tag teks bebas comma-separated), dan `label` (pilihan banyak dari opsi label umum terdefinisi). Setiap profile SHALL mengisi nilai untuk tiap Atribut Profil sesuai tipenya; setiap baris channel SHALL mengisi nilai untuk tiap Atribut Channel sesuai tipenya; nilai tidak valid SHALL ditolak. Menghapus field SHALL menghapus nilai field tersebut di semua profile (dan nilai field pada baris channel bila scope channel); menghapus opsi SHALL membersihkan nilai opsi tersebut dari profile maupun baris channel yang memakainya.

#### Scenario: Membuat field bertipe
- **WHEN** user membuat field `Tanggal Lahir` bertipe `date` dan field `Status` bertipe `option` dengan opsi `Aktif` dan `Nonaktif`
- **THEN** kedua field tersedia untuk diisi pada detail semua profile dan field `Status` menampilkan pilihan `Aktif` serta `Nonaktif`

#### Scenario: Menolak nama field duplikat
- **WHEN** user membuat field dengan nama yang sudah ada (berbeda kapitalisasi)
- **THEN** sistem menolak dan tidak membuat field duplikat

#### Scenario: Validasi nilai angka dan tanggal
- **WHEN** user mengisi field bertipe `angka` dengan `12.5` dan field bertipe `date` dengan tanggal valid, lalu mencoba mengisi `angka` dengan `abc`
- **THEN** nilai valid tersimpan dan nilai `abc` ditolak dengan pesan error

#### Scenario: Validasi option dan multioption
- **WHEN** user memilih opsi `Aktif` pada field `option` dan memilih opsi `Shopee` serta `TikTok` pada field `multioption`
- **THEN** kedua nilai tersimpan sesuai pilihan; memilih opsi yang tidak terdaftar SHALL ditolak

#### Scenario: Validasi tags
- **WHEN** user membuat field `Tags` bertipe `tags` lalu mengisi nilai `" Shopee, promo, Shopee , , VIP "` pada sebuah profile
- **THEN** nilai tersimpan ternormalisasi sebagai `Shopee, promo, VIP` dan nilai kosong atau hanya koma menghapus nilai tags

#### Scenario: Validasi label
- **WHEN** user membuat field `Label Lain` bertipe `label` dengan opsi `promo` dan `vip`, lalu memilih `promo` serta `vip` pada sebuah profile
- **THEN** nilai tersimpan sesuai opsi terdefinisi dan memilih label yang tidak terdaftar SHALL ditolak

#### Scenario: Menghapus opsi membersihkan nilai
- **WHEN** user menghapus opsi `Aktif` dari field `Status` atau opsi label `promo`
- **THEN** nilai opsi tersebut pada field terkait di semua profile dan baris channel dibersihkan

#### Scenario: Menghapus field dan profile
- **WHEN** user menghapus sebuah field atau menghapus profile yang memiliki nilai field
- **THEN** nilai field atau baris channel terkait ikut terhapus tanpa memengaruhi field atau profile lain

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

### Requirement: Atribut Channel sebagai kolom tabel channel
Sistem SHALL menyimpan baris channel per profile di tabel `channel_rows` (profile, posisi) dan nilai atribut channel per baris di tabel `channel_row_values` (row, atribut, nilai). Kolom tabel channel di detail profile SHALL berupa seluruh Atribut Channel terurut berdasarkan posisi atribut (dengan atribut bawaan `Nama Channel` paling kiri), tanpa tabel/kolom custom terpisah dan tanpa halaman Master Channel. Menambah channel SHALL membuat baris baru di posisi paling bawah dengan nilai awal `Nama Channel` berupa `Channel N`. Mengisi sel channel SHALL memvalidasi tipe atribut: `angka` angka valid, `date`/`datetime` sesuai format, `tags` dinormalisasi comma-separated, `option`/`multioption`/`label` harus opsi terdaftar pada atribut channel itu sendiri (kanonik, JSON array untuk multi/label). Menghapus Atribut Channel non-bawaan SHALL menghapus kolom dan seluruh nilai kolom tersebut di semua baris channel; menghapus profile SHALL menghapus baris channel miliknya tanpa memengaruhi definisi atribut channel.

#### Scenario: Menambah channel ke bawah
- **WHEN** user menekan `+ Channel` di detail profile
- **THEN** baris channel baru ditambahkan di bawah baris terakhir dengan `Nama Channel` default `Channel N` dan sel atribut channel lain kosong

#### Scenario: Editor sel mengikuti tipe atribut channel
- **WHEN** user mengisi sel untuk Atribut Channel `Saldo` bertipe `angka`, `Status Channel` bertipe `option`, dan `Tags` bertipe `tags`
- **THEN** sel dirender sesuai tipe masing-masing, nilai valid tersimpan, dan nilai `angka` tidak valid atau opsi tidak terdaftar SHALL ditolak

#### Scenario: Menghapus atribut channel menghapus kolom
- **WHEN** user menghapus Atribut Channel non-bawaan `Status Channel` setelah konfirmasi
- **THEN** kolom `Status Channel` hilang dari tabel channel semua profile beserta seluruh nilainya

#### Scenario: Baris channel terpisah per profile
- **WHEN** profile A menambah dua baris channel dan profile B menambah satu baris
- **THEN** profile A menampilkan dua baris channel dan profile B hanya satu baris; menghapus profile A tidak memengaruhi baris profile B

### Requirement: Filter Atribut Channel di detail profile dan daftar profile
Sistem SHALL menyediakan fungsionalitas filter untuk Atribut Channel yang `showInFilter`-nya aktif. Pada detail profile, tabel channel SHALL memiliki tombol `Filter (n)` yang membuka popover filter atribut channel dan pill filter aktif; filter menyaring baris channel yang ditampilkan dengan aturan nilai dalam atribut yang sama OR dan antar atribut AND, digabung dengan pencarian tabel. Pada daftar profile, popover filter SHALL memuat facet Atribut Channel (ditandai scope channel) dengan jumlah profile yang memiliki channel bernilai tersebut; profile SHALL lolos filter bila memiliki minimal satu baris channel yang memenuhi seluruh filter atribut channel terpilih, digabung AND dengan filter Atribut Profil. Nilai filter yang didukung: opsi `option`/`multioption`/`label`, tag utuh `tags`, serta nilai unik `str`/`angka`/`date`/`datetime`.

#### Scenario: Filter baris channel di detail profile
- **WHEN** user membuka popover filter tabel channel, memilih `Status Channel: Aktif`, lalu menekan pill hapus atau atur ulang filter
- **THEN** tabel detail profile hanya menampilkan baris channel berstatus `Aktif` beserta pill filter aktif; menghapus pill mengembalikan semua baris

#### Scenario: Filter channel dan pencarian tabel digabung
- **WHEN** user memilih filter `Status Channel: Aktif` lalu mengetik `Gaming` di pencarian tabel
- **THEN** hanya baris channel yang berstatus `Aktif` dan cocok dengan `Gaming` yang ditampilkan beserta jumlah baris yang cocok

#### Scenario: Filter daftar profile berdasarkan channel
- **WHEN** user memilih `Status Channel: Aktif` di popover filter halaman daftar profile
- **THEN** daftar profile hanya menampilkan profile yang memiliki minimal satu baris channel dengan `Status Channel` bernilai `Aktif`

#### Scenario: Beberapa filter attribut channel harus cocok pada baris yang sama
- **WHEN** user memilih `Status Channel: Aktif` dan `Jenis Konten: Gaming` di filter daftar profile
- **THEN** profile lolos hanya bila ada satu baris channel yang sekaligus berstatus `Aktif` dan berjenis konten `Gaming`

#### Scenario: Filter channel digabung filter atribut profile
- **WHEN** user memilih `Pengelola: Budi` (Atribut Profil) dan `Status Channel: Aktif` (Atribut Channel)
- **THEN** daftar profile hanya menampilkan profile dengan atribut `Pengelola` bernilai `Budi` yang juga memiliki channel `Aktif`

### Requirement: Migrasi data Master Channel ke Atribut Channel
Saat aplikasi membuka database lama yang masih memiliki tabel Master Channel (`custom_tables`, `custom_table_columns`, `custom_table_rows`, `custom_table_cells`), sistem SHALL memigrasikan kolom-kolomnya menjadi Atribut Channel, memindahkan nilai `row_key` setiap baris menjadi nilai atribut bawaan `Nama Channel`, dan memetakan nilai sel lama ke `channel_row_values` dengan atribut hasil pemetaan. Untuk kolom bertipe opsi/label, opsi dari atribut sumber lama SHALL disalin/dipertahankan pada Atribut Channel hasil migrasi. Setelah migrasi berhasil, tabel legacy custom table SHALL dibuang; proses SHALL idempoten dan aman dijalankan ulang.

#### Scenario: Migrasi kolom dan baris Master Channel
- **WHEN** database lama memiliki tabel Master Channel dengan kolom `Bank` bertipe teks dan baris `Utama` berisi sel `BCA`
- **THEN** setelah inisialisasi, `Bank` menjadi Atribut Channel, terbentuk satu baris channel dengan `Nama Channel` `Utama` dan nilai `Bank` `BCA`, dan tabel custom legacy tidak ada lagi

#### Scenario: Migrasi kolom dengan sumber opsi
- **WHEN** database lama memiliki kolom `Platform` bertipe `multioption` dengan sumber opsi Atribut Channel `Platform` beropsi `Shopee` dan `TikTok`
- **THEN** Atribut Channel `Platform` mempertahankan opsi `Shopee` dan `TikTok`, dan nilai sel yang valid tetap tersimpan pada baris channel

#### Scenario: Migrasi idempoten
- **WHEN** aplikasi dijalankan ulang setelah migrasi selesai
- **THEN** tidak ada baris/atribut channel duplikat dan data channel tetap utuh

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
