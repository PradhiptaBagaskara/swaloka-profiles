# Spec Delta

## REMOVED Requirements

### Requirement: Halaman manajemen tabel
**Reason**: Master Channel dihapus; definisi kolom tabel channel sekarang adalah Atribut Channel yang dikelola di halaman `/attributes` tab Atribut Channel.

**Migration**: Kelola kolom tabel channel melalui halaman Atribut tab Atribut Channel; tambahkan, ubah, atau hapus Atribut Channel untuk mengubah kolom tabel.

## MODIFIED Requirements

### Requirement: Navigasi sidebar yang dapat di-collapse
Sistem SHALL menampilkan sidebar navigasi dengan menu `Profil` dan `Atribut` (menu `Master Channel` dihapus). Sidebar SHALL dapat di-collapse menjadi tampilan ikon saja dan di-expand kembali, menandai halaman aktif, serta mengingat status collapse antar sesi.

#### Scenario: Berpindah halaman lewat sidebar
- **WHEN** user mengklik menu `Atribut` di sidebar
- **THEN** sistem membuka halaman manajemen atribut dan menu `Atribut` ditandai aktif

#### Scenario: Collapse dan expand sidebar
- **WHEN** user menekan tombol collapse lalu menekan tombol expand
- **THEN** sidebar menyempit menjadi ikon saja dan kembali melebar dengan label menu

#### Scenario: Status collapse diingat
- **WHEN** user men-collapse sidebar lalu menutup dan membuka kembali aplikasi
- **THEN** sidebar tetap dalam keadaan ter-collapse

### Requirement: Halaman detail profile terpisah
Sistem SHALL menyediakan halaman terpisah untuk detail profile pada rute `/profiles/[id]` yang menampilkan identitas profile, input nilai **Atribut Profil** bertipe, serta tabel **channel** yang kolom-kolomnya berasal dari seluruh **Atribut Channel** (kolom paling kiri adalah atribut bawaan `Nama Channel`; kolom di atas; baris channel ditambahkan ke bawah). Halaman SHALL menyediakan tombol Filter baris channel, input pencarian di dalam tabel, aksi buka Chrome dan hapus profile, tautan ke halaman manajemen atribut (termasuk tab channel), serta konfirmasi sebelum menghapus profile dan kembali ke daftar setelah penghapusan.

#### Scenario: Membuka halaman detail profile
- **WHEN** user membuka `/profiles/<id>` untuk profile yang ada
- **THEN** halaman detail menampilkan data profile, input Atribut Profil, dan tabel channel dengan kolom dari Atribut Channel serta editor sel sesuai tipe

#### Scenario: Menghapus profile dari halaman detail
- **WHEN** user mengonfirmasi hapus di halaman detail profile
- **THEN** profile terhapus dan sistem kembali ke halaman daftar profile

#### Scenario: Tautan ke halaman manajemen
- **WHEN** user menekan tautan `Kelola atribut` atau `Kelola atribut channel` di halaman detail profile
- **THEN** sistem membuka halaman manajemen atribut (tab Profil atau tab Channel)

### Requirement: Tampilan filter pada daftar profile ramah pengguna
Halaman daftar profile SHALL menampilkan tombol `Filter (n)` di toolbar samping pencarian yang membuka popover filter. Popover SHALL memuat facet Atribut Profil dan facet Atribut Channel yang `showInFilter`-nya aktif (facet channel ditandai scope `Channel`), pencarian filter, accordion per field, checkbox opsi beserta jumlah profile, reset per field, dan tautan `Kelola atribut`. Filter aktif SHALL tampil sebagai pill (`NamaField: nilai`) di baris terpisah bersama tombol `Atur ulang filter`. Popover SHALL menutup saat klik di luar, menekan Escape, atau menekan tombol toggle.

#### Scenario: Panel filter menampilkan filter terbaru
- **WHEN** user menambah opsi label baru atau nilai tag baru lalu kembali ke halaman daftar profile
- **THEN** popover filter menampilkan field dan opsi terbaru beserta jumlah profile

#### Scenario: Toggle opsi filter
- **WHEN** user menekan opsi `Shopee` di popover filter
- **THEN** opsi ditandai aktif, pill `Platform: Shopee` tampil di baris filter aktif, dan daftar profile terfilter sesuai aturan filter; menekan `Atur ulang filter` menghapus semua pilihan

### Requirement: Halaman manajemen atribut yang ramah pengguna
Sistem SHALL menyediakan halaman `/attributes` berlayout master-detail dengan tab/segmen scope **Atribut Profil** dan **Atribut Channel** (tab dapat dibuka lewat `/attributes?scope=channel`). Kedua tab memakai UI/UX yang sama: daftar atribut di kiri dengan pencarian (tab Profil: section `Bawaan` berisi `Pengelola` dan `Label`, lalu `Atribut Profil Buatan Saya`; tab Channel: section `Bawaan` berisi `Nama Channel`, lalu `Atribut Channel Buatan Saya`), dan drawer detail di kanan yang muncul saat item diklik serta dapat ditutup. Drawer SHALL menyediakan edit nama, daftar opsi dengan jumlah profil pemakai dan hapus opsi, form tambah opsi massal (koma/baris baru), pemilihan scope untuk atribut non-bawaan, toggle `Tampilkan di filter` untuk atribut scope `profile` maupun `channel`, serta toggle `Tampilkan di kartu profil` hanya untuk atribut scope `profile`. Atribut bawaan `Pengelola`, `Label`, dan `Nama Channel` SHALL ditandai bawaan, scope-nya tetap, dan tidak memiliki aksi hapus. Halaman SHALL mendukung pembuatan atribut baru melalui dialog (nama, tipe, scope Profil/Channel default tab aktif, opsi awal opsional).

#### Scenario: Membuat atribut dan opsi
- **WHEN** user membuat atribut `Platform` bertipe `multioption` dengan opsi awal `Shopee, TikTok` pada tab Atribut Profil
- **THEN** atribut `Platform` langsung terpilih, drawer terbuka menampilkan opsi `Shopee` dan `TikTok`, dan opsinya tersedia di popover filter halaman daftar profile

#### Scenario: Atribut bawaan ditandai dan tidak bisa dihapus
- **WHEN** user membuka halaman `/attributes` tab Atribut Profil
- **THEN** section `Bawaan` menampilkan atribut `Pengelola` dan `Label` dengan tanda bawaan dan drawer-nya tidak memiliki tombol hapus atribut; tab Atribut Channel menampilkan `Nama Channel` sebagai bawaan non-deletable

#### Scenario: Menghapus atribut memperbarui pilihan filter
- **WHEN** user menghapus atribut non-bawaan `Platform` dari drawer setelah konfirmasi
- **THEN** drawer tertutup, item atribut hilang dari daftar, dan opsinya tidak lagi muncul di popover filter halaman daftar profile

### Requirement: Drawer detail atribut dengan animasi dan status aktif
Halaman `/attributes` SHALL menandai item atribut yang sedang dipilih pada daftar kiri, menampilkan drawer detail di kanan dengan animasi slide-in, dan mengganti isi drawer dengan animasi saat user berpindah memilih atribut lain. Drawer SHALL dapat ditutup melalui tombol tutup atau tombol Escape. Penanda status `Filter` dan `Kartu` pada daftar kiri SHALL mencerminkan status `showInFilter` dan `showInCard` atribut (penanda `Kartu` hanya relevan untuk scope `profile`).

#### Scenario: Membuka drawer dengan klik item
- **WHEN** user mengklik item atribut `Pengelola` di daftar kiri
- **THEN** item `Pengelola` ditandai aktif dan drawer detail muncul di kanan dengan animasi slide-in

#### Scenario: Berpindah atribut mengganti isi drawer
- **WHEN** drawer menampilkan `Pengelola` lalu user mengklik item `Label` di daftar kiri
- **THEN** penanda aktif berpindah ke `Label` dan isi drawer berganti menampilkan detail `Label`

#### Scenario: Menutup drawer
- **WHEN** user menekan tombol tutup atau menekan Escape saat drawer terbuka
- **THEN** drawer tertutup dan tidak ada item atribut yang ditandai aktif

#### Scenario: Tambah opsi massal
- **WHEN** user memasukkan `Budi, Siti, Andi` (atau dipisahkan baris baru) di form tambah opsi massal lalu menyimpan
- **THEN** ketiga opsi ditambahkan (duplikat diabaikan) dan daftar opsi di drawer langsung menampilkannya beserta jumlah profil

#### Scenario: Toggle Tampilkan di filter profil
- **WHEN** user menekan toggle `Tampilkan di filter` pada atribut di drawer (scope profil atau channel)
- **THEN** nilai `showInFilter` atribut tersimpan, penanda di daftar kiri berubah, dan facet filter yang relevan (daftar profile dan filter baris channel untuk scope channel) mengikuti status terbaru

### Requirement: Tampilan baris tabel berwarna dan editor sel bertipe
Halaman detail profile SHALL menampilkan tabel channel dengan pembeda baris netral tanpa mewarnai nilai: zebra striping halus pada baris genap, border grid jelas, dan highlight hover sepanjang baris (`tbody tr`) sehingga sel yang sejajar mudah diikuti. Kolom tabel channel adalah seluruh Atribut Channel terurut posisi dengan `Nama Channel` (atribut bawaan) sebagai kolom paling kiri; sel dirender sesuai tipe atribut channel: input teks/angka/tanggal/datetime, select untuk `option`, chip pilihan untuk `multioption`/`label`, dan input tag untuk `tags`. Perubahan sel, tambah/hapus baris channel langsung tersimpan dan tabel diperbarui. Tombol `+ Channel` menambah baris channel baru ke bawah dengan nilai awal `Nama Channel` `Channel N`.

#### Scenario: Baris berbeda warna
- **WHEN** user menambah beberapa baris channel pada tabel di detail profile
- **THEN** baris genap memiliki latar netral halus (zebra), border memisahkan sel, dan hover satu baris men-highlight seluruh sel baris tersebut; nilai sel tidak memiliki warna latar mencolok

#### Scenario: Editor sel sesuai tipe
- **WHEN** user mengisi sel pada kolom `Status Channel` bertipe `option` dan sel pada kolom `Tanggal` bertipe `date`
- **THEN** kolom `option` menampilkan pilihan opsi milik Atribut Channel tersebut dan kolom `date` menampilkan input tanggal; nilai tersimpan sesuai validasi tipe

#### Scenario: Key kiri pada layout row_key
- **WHEN** user menambah baris channel lalu mengubah `Nama Channel` menjadi `Channel Utama`
- **THEN** nilai `Nama Channel` tersimpan pada atribut channel bawaan di kolom paling kiri, dapat diedit, dan ikut dapat dicari di pencarian daftar profile serta pencarian tabel

### Requirement: Pencarian di dalam tabel profile
Halaman detail profile SHALL menyediakan input pencarian di dalam tabel channel yang menyaring baris yang ditampilkan berdasarkan kecocokan substring case-insensitive pada nilai sel baris tersebut (termasuk nilai `Nama Channel`). Pencarian SHALL menampilkan jumlah baris yang cocok dari total baris, menampilkan state kosong bila tidak ada baris yang cocok, dan mengosongkan query mengembalikan semua baris. Pencarian ini hanya memfilter tampilan (tidak menghapus data) dan digabung AND dengan filter baris channel.

#### Scenario: Mencari channel berdasarkan nama
- **WHEN** user mengetik `gaming` di pencarian tabel saat ada baris channel dengan `Nama Channel` `Gaming ID`
- **THEN** tabel hanya menampilkan baris yang cocok beserta jumlah baris yang cocok

#### Scenario: Mencari berdasarkan nilai sel
- **WHEN** user mengetik `Aktif` di pencarian tabel dan ada baris dengan sel `Status Channel` bernilai `Aktif`
- **THEN** baris tersebut ditampilkan

#### Scenario: Tidak ada hasil di tabel
- **WHEN** user mengetik kata yang tidak cocok dengan baris mana pun
- **THEN** tabel menampilkan state kosong "tidak ada baris yang cocok" dan data tidak berubah saat query dihapus

### Requirement: Tab scope dan pemilihan scope pada halaman Atribut
Halaman `/attributes` SHALL menampilkan tab `Atribut Profil` dan `Atribut Channel`; memilih tab mengganti daftar atribut yang ditampilkan. Membuat atribut saat tab Channel aktif SHALL membuat atribut scope `channel` (dan tab Profil aktif membuat scope `profile`), dengan dialog juga menampilkan pilihan scope. Drawer atribut non-bawaan SHALL menampilkan pemilihan scope Profil/Channel; mengganti scope memanggil penyimpanan dan memperbarui daftar; atribut bawaan tidak dapat dipindah scope. Atribut Channel SHALL tampil sebagai kolom tabel channel di detail profile dan memiliki toggle filter, bukan toggle kartu.

#### Scenario: Berpindah tab scope
- **WHEN** user membuka tab Atribut Channel di halaman `/attributes`
- **THEN** daftar hanya menampilkan atribut ber-scope channel dan pencarian berlaku pada tab tersebut

#### Scenario: Membuat atribut channel
- **WHEN** user membuat atribut `Status Channel` bertipe `option` saat tab Atribut Channel aktif
- **THEN** atribut tersimpan dengan scope `channel`, tampil di tab Channel, menjadi kolom tabel channel di detail profile, dan tidak tampil sebagai input atribut profile

#### Scenario: Drawer atribut channel
- **WHEN** user membuka drawer atribut ber-scope channel
- **THEN** drawer menampilkan toggle `Tampilkan di filter`, tidak menampilkan toggle `Tampilkan di kartu profil`, dan menampilkan catatan bahwa atribut channel menjadi kolom tabel channel

#### Scenario: Memindahkan scope lewat drawer
- **WHEN** user memilih scope `Channel` untuk atribut non-bawaan profil `Jenis Konten` di drawer
- **THEN** atribut berpindah ke daftar Atribut Channel, berhenti tampil sebagai input Atribut Profil, menjadi kolom tabel channel, dan flag kartu menjadi nonaktif

## ADDED Requirements

### Requirement: Filter baris channel di detail profile dengan pill aktif
Tabel channel di detail profile SHALL menampilkan tombol `Filter (n)` yang membuka popover filter berisi facet Atribut Channel dengan `showInFilter` aktif dan nilai yang ada pada baris channel profile tersebut (opsi terdefinisi/opsi yang dipakai, nilai unik tipe teks/angka/tanggal/datetime, tag utuh). Popover SHALL mendukung pencarian, accordion, checkbox, jumlah channel, reset per field, dan menutup saat klik di luar/Escape; filter aktif SHALL tampil sebagai pill `NamaField: nilai` dengan tombol hapus dan tombol `Atur ulang filter`. Filter SHALL hanya memfilter tampilan baris (tidak mengubah data).

#### Scenario: Membuka popover filter channel
- **WHEN** user menekan tombol `Filter` pada tabel channel di detail profile
- **THEN** popover menampilkan Atribut Channel yang `showInFilter`-nya aktif beserta nilai dan jumlah channel pemakai

#### Scenario: Menyaring baris channel
- **WHEN** user memilih `Status Channel: Aktif`
- **THEN** tabel hanya menampilkan baris channel berstatus `Aktif`, pill `Status Channel: Aktif` tampil, dan jumlah baris yang cocok ditampilkan

#### Scenario: Menghapus pill filter channel
- **WHEN** user menekan tombol `×` pada pill `Status Channel: Aktif`
- **THEN** filter tersebut dihapus dan baris channel yang sebelumnya tersembunyi tampil kembali sesuai pencarian tabel

### Requirement: Filter daftar profile berdasarkan Atribut Channel
Popover filter halaman daftar profile SHALL menampilkan facet Atribut Channel yang `showInFilter`-nya aktif, ditandai scope `Channel`, dengan jumlah profile yang memiliki minimal satu baris channel bernilai tersebut. Memilih opsi Atribut Channel SHALL menambahkan filter aktif pada daftar profile dan memfilter profile sesuai aturan baris channel pada capaian pencarian; pill filter SHALL menampilkan nama atribut channel dan nilainya.

#### Scenario: Atribut channel muncul di popover filter daftar profile
- **WHEN** Atribut Channel `Status Channel` dengan opsi `Aktif` diaktifkan filter-nya dan ada profile dengan channel berstatus `Aktif`
- **THEN** popover filter daftar profile menampilkan facet `Status Channel` dengan tanda scope channel dan jumlah profile yang cocok

#### Scenario: Menyaring daftar profile lewat atribut channel
- **WHEN** user memilih `Status Channel: Aktif` di filter daftar profile
- **THEN** daftar hanya menampilkan profile yang memiliki minimal satu channel berstatus `Aktif`

### Requirement: Atribut channel bawaan Nama Channel pada UI
Aplikasi SHALL menampilkan `Nama Channel` sebagai Atribut Channel bawaan pada tab Atribut Channel (section `Bawaan`) dan sebagai kolom paling kiri tabel channel di detail profile. Nilai sel `Nama Channel` dapat diedit per baris channel; atribut ini tidak dapat dihapus dan scope-nya tidak dapat dipindah. Saat baris channel baru dibuat, nilai awalnya adalah `Channel N` sesuai posisi baris.

#### Scenario: Nama Channel tampil sebagai bawaan dan kolom pertama
- **WHEN** user membuka tab Atribut Channel dan detail profile
- **THEN** `Nama Channel` tampil dengan tanda bawaan pada tab Channel dan menjadi header kolom paling kiri tabel channel

#### Scenario: Nama Channel tidak dapat dihapus
- **WHEN** user membuka drawer `Nama Channel`
- **THEN** drawer tidak menampilkan tombol hapus atribut dan scope tidak dapat diubah

#### Scenario: Nilai awal baris channel baru
- **WHEN** user menekan `+ Channel` untuk menambah channel pertama dan kedua
- **THEN** baris pertama memiliki `Nama Channel` `Channel 1` dan baris kedua `Channel 2`, keduanya dapat diedit
