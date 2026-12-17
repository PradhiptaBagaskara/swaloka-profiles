# Spec Delta

## MODIFIED Requirements

### Requirement: Halaman manajemen filter yang ramah pengguna
Sistem SHALL menyediakan halaman `/filters` untuk mengelola definisi filter/field key-value bertipe: membuat field dengan nama dan tipe (`str`, `angka`, `date`, `datetime`, `option`, `multioption`, `tags`, `label`), mengganti nama field, menghapus field non-bawaan, serta menambah dan menghapus opsi untuk field bertipe `option`, `multioption`, dan `label`. Field bawaan `Pengelola` (multioption) dan `Label` (label) SHALL ditandai sebagai bawaan dan tidak memiliki aksi hapus. Setiap field ditampilkan sebagai kartu dengan nama, tipe, tanda bawaan, daftar opsi (bila ada), dan form tambah opsi untuk tipe option/multioption/label. Perubahan field/opsi SHALL langsung memperbarui tampilan daftar field dan facet filter.

#### Scenario: Menambah filter dan opsi
- **WHEN** user membuat field `Platform` bertipe `multioption` lalu menambah opsi `Shopee` pada kartu tersebut
- **THEN** kartu menampilkan opsi `Shopee` dan opsi tersebut langsung tersedia di panel filter halaman daftar profile

#### Scenario: Filter bawaan ditandai dan tidak bisa dihapus
- **WHEN** user membuka halaman `/filters`
- **THEN** field `Pengelola` dan `Label` tampil dengan tanda bawaan dan tidak memiliki tombol hapus

#### Scenario: Menghapus filter memperbarui pilihan filter
- **WHEN** user menghapus field non-bawaan `Platform` setelah konfirmasi
- **THEN** kartu field hilang dan opsinya tidak lagi muncul di panel filter halaman daftar profile

### Requirement: Tampilan filter pada daftar profile ramah pengguna
Halaman daftar profile SHALL menampilkan panel filter yang dapat dibuka/ditutup, berisi field bertipe `option`, `multioption`, `label` (dari opsi terdefinisi), dan `tags` (dari tag yang dipakai) yang memiliki pilihan; tiap field mengelompokkan pilihannya dengan nama yang jelas, menampilkan jumlah profile per pilihan, menandai pilihan terpilih, dan menyediakan tombol atur ulang filter. Panel filter SHALL menampilkan data terbaru setiap halaman dimuat, termasuk field bawaan `Pengelola` dan `Label`.

#### Scenario: Panel filter menampilkan filter terbaru
- **WHEN** user menambah opsi label baru atau nilai tag baru lalu kembali ke halaman daftar profile
- **THEN** panel filter menampilkan field dan pilihan terbaru beserta jumlah profile

#### Scenario: Toggle opsi filter
- **WHEN** user menekan pilihan `Shopee` di panel filter
- **THEN** pilihan ditandai aktif dan daftar profile terfilter sesuai aturan filter; menekan `Atur ulang filter` menghapus semua pilihan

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

## ADDED Requirements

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
