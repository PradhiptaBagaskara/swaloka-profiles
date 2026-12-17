# profile-management-ui Specification

## Purpose
Menyediakan navigasi multi-halaman dengan sidebar collapsible, daftar profile dengan pintasan buka Chrome, halaman detail profile terpisah, serta halaman manajemen untuk label, grup, dan tabel custom.

## Requirements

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

### Requirement: Pintasan buka Chrome di daftar profile
Daftar profile SHALL menampilkan informasi nama dan email tiap profile, serta menyediakan tombol pintasan buka Chrome pada setiap item yang menjalankan profile tersebut tanpa membuka halaman detail. Klik pada item profile itu sendiri SHALL membuka halaman detail profile.

#### Scenario: Buka Chrome dari daftar
- **WHEN** user menekan tombol pintasan buka Chrome pada sebuah kartu profile
- **THEN** Chrome dijalankan untuk profile tersebut dan user tetap berada di halaman daftar

#### Scenario: Membuka detail dari daftar
- **WHEN** user mengklik kartu profile
- **THEN** sistem membuka halaman detail profile tersebut

#### Scenario: Gagal membuka Chrome
- **WHEN** Chrome tidak tersedia atau data profile hilang saat tombol pintasan ditekan
- **THEN** sistem menampilkan pesan error tanpa berpindah halaman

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

### Requirement: Input tags pada detail profile
Sistem SHALL menampilkan field bertipe `tags` pada halaman detail profile sebagai input tag: setiap tag tampil sebagai chip, user dapat menambah dengan mengetik lalu menekan koma atau Enter (beberapa sekaligus dengan pemisah koma), tombol `×` pada chip menghapus tag, duplikat case-insensitive diabaikan, dan Backspace pada input kosong menghapus tag terakhir.

#### Scenario: Menambah beberapa tag dengan koma
- **WHEN** user mengetik `promo, vip,` pada field tags di detail profile
- **THEN** tag `promo` dan `vip` tampil sebagai chip dan tersimpan sebagai nilai comma-separated

#### Scenario: Tag duplikat diabaikan
- **WHEN** user menambahkan tag `Promo` saat tag `promo` sudah ada
- **THEN** tidak ada chip duplikat yang ditambahkan

#### Scenario: Menghapus tag
- **WHEN** user menekan tombol `×` pada chip tag `vip`
- **THEN** tag `vip` hilang dari chip dan nilai field tersimpan tanpa tag tersebut

### Requirement: Dialog konfirmasi in-app untuk aksi hapus
Sistem SHALL menampilkan dialog konfirmasi di dalam aplikasi (bukan `window.confirm` browser/webview) sebelum menjalankan aksi hapus seperti menghapus profile, baris tabel, kolom tabel, field/filter, opsi, dan nilai. Dialog SHALL memiliki tombol `Batal` dan `Hapus`; aksi hanya dijalankan bila user menekan `Hapus`.

#### Scenario: Konfirmasi hapus berhasil
- **WHEN** user menekan tombol hapus pada field/filter lalu menekan `Hapus` di dialog konfirmasi
- **THEN** field/filter terhapus dan daftar diperbarui

#### Scenario: Batal menghapus
- **WHEN** user menekan tombol hapus lalu menekan `Batal` (atau tombol Escape) di dialog konfirmasi
- **THEN** dialog tertutup dan data tidak berubah

### Requirement: Pemilihan label dari opsi umum pada detail profile
Sistem SHALL menampilkan field bertipe `label` pada halaman detail profile sebagai pilihan chip dari opsi label yang terdefinisi di halaman manajemen filter. User SHALL dapat memilih atau melepas label dengan menekan chip label; label yang dipilih tersimpan sebagai nilai field dan ikut tampil di facet filter daftar profile. Bila field label belum memiliki opsi, halaman detail menampilkan petunjuk untuk mengelola label di halaman filter.

#### Scenario: Memilih label dari opsi
- **WHEN** field `Label` memiliki opsi `promo` dan `vip`, lalu user menekan chip `promo` di detail profile
- **THEN** label `promo` terpilih dan jumlah profile pada label `promo` di panel filter bertambah

#### Scenario: Melepas label
- **WHEN** user menekan kembali chip label `promo` yang aktif
- **THEN** label `promo` terlepas dari profile tersebut

#### Scenario: Label belum memiliki opsi
- **WHEN** field label belum memiliki opsi apa pun
- **THEN** detail profile menampilkan petunjuk untuk menambah opsi label di halaman filter

### Requirement: Popover filter dengan pencarian dan accordion
Popover filter SHALL memiliki input pencarian yang menyaring field atau opsi berdasarkan nama secara case-insensitive, menampilkan field yang cocok dalam keadaan terbuka. Setiap field SHALL dapat dilipat/dibuka (accordion), menampilkan jumlah opsi terpilih pada header-nya, dan menyediakan tombol reset untuk menghapus semua pilihan pada field tersebut. Pill filter aktif SHALL dapat dihapus satu per satu dengan tombol `×`.

#### Scenario: Mencari opsi di popover
- **WHEN** user mengetik `shop` di pencarian popover filter
- **THEN** popover hanya menampilkan opsi yang namanya mengandung `shop` (mis. `Shopee`) dalam keadaan terbuka

#### Scenario: Accordion field
- **WHEN** user menekan header field `Pengelola` yang tertutup
- **THEN** daftar opsi field `Pengelola` terbuka dan header menampilkan jumlah opsi terpilih

#### Scenario: Hapus satu pill filter aktif
- **WHEN** user menekan tombol `×` pada pill `Pengelola: Budi`
- **THEN** filter `Budi` terhapus, pill hilang, dan daftar profile diperbarui

#### Scenario: Reset per field
- **WHEN** user menekan tombol reset pada field `Label` yang memiliki dua opsi terpilih
- **THEN** semua pilihan pada field `Label` terhapus tanpa memengaruhi pilihan field lain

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

### Requirement: Opsi showInCard dan tampilan atribut di kartu profil
Sistem SHALL menyimpan opsi boolean `showInCard` pada tiap atribut (default nonaktif) dan menyediakan toggle `Tampilkan di kartu profil` di drawer atribut. Kartu profil pada halaman daftar profile SHALL menampilkan atribut yang `showInCard`-nya aktif dan memiliki nilai tidak kosong dalam bentuk chip `Nama: nilai`; nilai `multioption` dan `label` ditampilkan digabung koma, nilai kosong dilewati. Mengubah `showInCard` SHALL langsung memperbarui tampilan kartu profil.

#### Scenario: Menampilkan atribut di kartu profil
- **WHEN** atribut `Pengelola` dengan opsi `Budi` diaktifkan `showInCard`-nya dan profil memilih `Budi`
- **THEN** kartu profil menampilkan chip `Pengelola: Budi`

#### Scenario: Nilai kosong tidak ditampilkan
- **WHEN** atribut dengan `showInCard` aktif tidak memiliki nilai pada sebuah profil
- **THEN** chip atribut tersebut tidak ditampilkan pada kartu profil

#### Scenario: Multioption dan label digabung koma
- **WHEN** atribut `Label` bertipe `label` dengan `showInCard` aktif bernilai `promo` dan `vip` pada profil
- **THEN** kartu profil menampilkan chip `Label: promo, vip`

#### Scenario: Menonaktifkan showInCard
- **WHEN** user menonaktifkan toggle `Tampilkan di kartu profil` pada atribut `Pengelola`
- **THEN** chip `Pengelola` hilang dari kartu profil dan penanda `Kartu` di daftar atribut berubah

### Requirement: Pencarian dan filter daftar profile dipertahankan saat navigasi
Halaman daftar profile SHALL menyimpan query pencarian dan filter yang dipilih pada store sesi aplikasi, sehingga saat user membuka halaman detail profile lalu menekan tombol kembali (atau kembali lewat navigasi), query pencarian, filter aktif, pill filter, dan hasil daftar profile SHALL tetap sama seperti sebelum membuka detail. State SHALL disinkronkan ke `sessionStorage` sehingga tetap bertahan saat halaman dimuat ulang dalam sesi yang sama, dan tombol `Atur ulang filter` SHALL mengosongkan pencarian serta filter sekaligus memperbarui store.

#### Scenario: Kembali dari detail mempertahankan filter dan pencarian
- **WHEN** user mencari `alice` dan memilih filter `Pengelola: Budi`, membuka detail profile, lalu menekan `Kembali ke daftar`
- **THEN** halaman daftar profile menampilkan kembali query `alice`, pill `Pengelola: Budi`, dan daftar hasil yang sama

#### Scenario: Reload dalam sesi mempertahankan state
- **WHEN** user memuat ulang halaman daftar profile dalam sesi yang sama
- **THEN** query pencarian dan filter aktif masih terpasang

#### Scenario: Atur ulang filter membersihkan store
- **WHEN** user menekan `Atur ulang filter`
- **THEN** pencarian dan semua filter terhapus dari tampilan dan store sesi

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
