# Spec Delta

## MODIFIED Requirements

### Requirement: Tampilan baris tabel berwarna dan editor sel bertipe
Halaman detail profile SHALL menampilkan tabel custom dengan pembeda baris yang netral dan tidak mewarnai nilai sel: zebra striping halus pada baris genap, border grid yang jelas antar sel, serta highlight hover sepanjang baris (`tbody tr`) sehingga pengguna dapat melihat sel mana yang sejajar dalam satu baris. Layout `grid` memakai zebra per baris data; layout `row_key` (transpose) memakai zebra per baris kolom di kiri sehingga tiap nama kolom dan seluruh entri di kanannya terbaca sebagai satu baris yang lurus. Sel tabel SHALL dirender sesuai tipe kolom: input teks/angka/tanggal/datetime, select untuk `option`, chip pilihan untuk `multioption`/`label`, dan input tag untuk `tags`. Perubahan sel, judul key atas, tambah/hapus baris langsung tersimpan dan tabel diperbarui. Tombol `+ Baris` tersedia per tabel: pada layout `grid` menambah baris ke bawah, pada layout `row_key` menambah entri/kolom baru ke kanan dengan judul key atas default `Key N`.

#### Scenario: Baris berbeda warna
- **WHEN** user menambah beberapa baris/entri pada tabel custom di detail profile
- **THEN** baris genap memiliki latar netral halus (zebra), border memisahkan sel, dan saat hover satu baris seluruh sel baris tersebut ter-highlight sehingga mudah dilihat sel yang sejajar; nilai sel tidak memiliki warna latar mencolok

#### Scenario: Editor sel sesuai tipe
- **WHEN** user mengisi sel pada kolom bertipe `option` dengan sumber opsi atribut global dan sel pada kolom bertipe `date`
- **THEN** kolom `option` menampilkan pilihan dari atribut sumber dan kolom `date` menampilkan input tanggal; nilai tersimpan sesuai validasi tipe

#### Scenario: Key kiri pada layout row_key
- **WHEN** user menambah baris pada tabel layout `row_key` lalu mengubah judul key atas entri menjadi `Rekening Utama`
- **THEN** entri baru muncul sebagai kolom di kanan dengan judul key atas yang dapat diedit, tersimpan sebagai `row_key`, dan ikut dapat dicari di pencarian daftar profile
