# Spec Delta

## MODIFIED Requirements

### Requirement: Halaman detail profile terpisah
Sistem SHALL menyediakan halaman terpisah untuk detail profile pada rute `/profiles/[id]` yang menampilkan identitas profile, input nilai atribut/filter bertipe, serta semua tabel custom global (masing-masing section dengan nama tabel). Untuk layout `row_key`, tabel ditampilkan secara transpose: kolom-kolom tabel sebagai baris di kiri dan baris data/entri sebagai kolom di kanan dengan header key atas editable; untuk layout `grid`, tabel ditampilkan sebagai grid kolom di atas × baris di bawah. Halaman SHALL menyediakan aksi buka Chrome dan hapus profile, tautan ke halaman manajemen atribut dan tabel, serta konfirmasi sebelum menghapus profile dan kembali ke daftar setelah penghapusan.

#### Scenario: Membuka halaman detail profile
- **WHEN** user membuka `/profiles/<id>` untuk profile yang ada
- **THEN** halaman detail menampilkan data profile, atribut bertipe, dan semua tabel custom dengan nama masing-masing serta editor sel sesuai tipe

#### Scenario: Menghapus profile dari halaman detail
- **WHEN** user mengonfirmasi hapus di halaman detail profile
- **THEN** profile terhapus dan sistem kembali ke halaman daftar profile

#### Scenario: Tautan ke halaman manajemen
- **WHEN** user menekan tautan `Kelola atribut` atau `Kelola tabel` di halaman detail profile
- **THEN** sistem membuka halaman manajemen atribut atau tabel

### Requirement: Tampilan baris tabel berwarna dan editor sel bertipe
Halaman detail profile SHALL menampilkan tabel custom dengan warna latar berbeda antar baris/entri (palet lembut berulang): pada layout `grid` warna diterapkan per baris, dan pada layout `row_key` warna diterapkan per kolom entri. Sel tabel SHALL dirender sesuai tipe kolom: input teks/angka/tanggal/datetime, select untuk `option`, chip pilihan untuk `multioption`/`label`, dan input tag untuk `tags`. Perubahan sel, judul key atas, tambah/hapus baris langsung tersimpan dan tabel diperbarui. Tombol `+ Baris` tersedia per tabel: pada layout `grid` menambah baris ke bawah, pada layout `row_key` menambah entri/kolom baru ke kanan dengan judul key atas default `Key N`.

#### Scenario: Baris berbeda warna
- **WHEN** user menambah beberapa baris/entri pada tabel custom di detail profile
- **THEN** setiap baris (grid) atau kolom entri (row_key) tampil dengan warna latar berbeda sehingga mudah dibedakan

#### Scenario: Editor sel sesuai tipe
- **WHEN** user mengisi sel pada kolom bertipe `option` dengan sumber opsi atribut global dan sel pada kolom bertipe `date`
- **THEN** kolom `option` menampilkan pilihan dari atribut sumber dan kolom `date` menampilkan input tanggal; nilai tersimpan sesuai validasi tipe

#### Scenario: Key kiri pada layout row_key
- **WHEN** user menambah baris pada tabel layout `row_key` lalu mengubah judul key atas entri menjadi `Rekening Utama`
- **THEN** entri baru muncul sebagai kolom di kanan dengan judul key atas yang dapat diedit, tersimpan sebagai `row_key`, dan ikut dapat dicari di pencarian daftar profile
