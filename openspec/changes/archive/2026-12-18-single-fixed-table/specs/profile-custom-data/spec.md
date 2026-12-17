# Spec Delta

## REMOVED Requirements

### Requirement: Tabel custom global bernama dengan dua layout
**Reason**: Diganti menjadi satu tabel custom tetap dengan layout tunggal (kolom di atas, key/nama channel di kiri, baris ke bawah).

**Migration**: Jika ada beberapa tabel, sistem mempertahankan satu tabel (yang paling banyak barisnya lalu kolomnya) dan menghapus tabel lain; layout dipaksa `row_key`. Jika belum ada tabel, dibuat tabel default `Master Channel`.

## ADDED Requirements

### Requirement: Tabel custom tunggal tetap
Sistem SHALL menyediakan satu tabel custom global yang berlaku untuk semua profile dan tidak dapat dibuat atau dihapus (selalu ada otomatis; jika belum ada dibuat dengan nama default `Master Channel`). Nama tabel SHALL dapat diubah dan ditampilkan sebagai judul section di halaman detail profile. Layout tabel SHALL tetap: kolom-kolom tabel ditampilkan di baris atas, kolom paling kiri menampilkan key kiri/nama channel berupa teks yang dapat diedit (nilai default `Key N` saat baris baru dibuat), dan baris data/channel ditambahkan ke bawah. Setiap profile SHALL memiliki baris dan sel sendiri pada tabel; menghapus profile SHALL menghapus baris dan sel miliknya tanpa menghapus definisi tabel/kolom global.

#### Scenario: Tabel tunggal tersedia otomatis
- **WHEN** aplikasi dijalankan pada database baru
- **THEN** satu tabel custom bernama `Master Channel` tersedia dan halaman `/master-channel` hanya menampilkan tabel tersebut tanpa aksi tambah/hapus tabel

#### Scenario: Kolom di atas dan nama channel di kiri
- **WHEN** user menambah kolom `Jenis Konten` dan `Jam Tayang` pada tabel lalu membuka detail profile
- **THEN** tabel menampilkan `Jenis Konten` dan `Jam Tayang` sebagai header kolom di atas, dan kolom kiri berjudul `Nama Channel` berisi key kiri per baris

#### Scenario: Tambah baris ke bawah
- **WHEN** user menekan `+ Baris` di detail profile
- **THEN** baris baru ditambahkan di bawah baris terakhir dengan key kiri default `Key N` yang dapat diedit dan seluruh sel kosong

#### Scenario: Nama tabel dapat diubah
- **WHEN** user mengganti nama tabel di halaman `/master-channel` menjadi `Master Channel Baru`
- **THEN** judul section tabel di semua detail profile menampilkan nama baru

#### Scenario: Baris terpisah per profile
- **WHEN** profile A menambah baris dan mengisi sel `Jenis Konten` dengan `Gaming`
- **THEN** baris tersebut hanya muncul di profile A dan profile B tetap tanpa baris itu
