# Proposal

## Why

Pada layout Opsi 1 (`row_key`), tabel dirender horizontal dengan header `Key` + nama kolom di
atas. Sesuai `contoh-table.md`, Opsi 1 seharusnya transpose: kolom-kolom tabel tampil di kiri
sebagai baris, sedangkan tiap baris data (entri) tampil sebagai kolom di kanan dengan header
key atas yang dapat diedit. Menambah baris berarti menambah entri/kolom ke kanan.

## What Changes

- **Layout `row_key` (Opsi 1) menjadi transpose**:
  - kolom tabel custom ditampilkan di kolom kiri sebagai label baris (dengan badge tipe);
  - baris data tetap disimpan sebagai `custom_table_rows` per profile, tetapi dirender
    sebagai kolom-kolom di kanan; `row_key` menjadi judul **Key atas** tiap kolom entri
    (input editable, dapat dihapus dengan tombol ×);
  - nilai sel dirender sesuai tipe kolom di perpotongan kolom-kiri × entri-kanan;
  - tombol `+ Baris` menambah entri baru (kolom) ke kanan; `row_key` default `Key N` untuk
    layout `row_key` (kosong untuk grid).
  - setiap kolom entri diberi warna latar berbeda agar mudah dibedakan.
- **Layout `grid` (Opsi 2) tidak berubah**: kolom di atas, baris data di bawah.
- Preview/deskripsi layout di halaman `/table` disesuaikan dengan transpose.
- Tidak ada perubahan skema database (baris/sel/key atas tetap memakai tabel yang sama).

## Capabilities

### New Capabilities
- (tidak ada)

### Modified Capabilities
- `profile-custom-data`: arti layout `row_key` menjadi transpose (kolom di kiri, entri/baris
  data di kanan dengan key atas; tambah baris = tambah entri di kanan).
- `profile-management-ui`: rendering detail profile untuk layout `row_key` transpose,
  warna per kolom entri, tombol tambah baris di kanan, serta preview layout di /table.

## Impact

- Backend kecil: `add_table_row` mengisi `row_key` default `Key N` untuk layout `row_key`.
- Frontend: render tabel transpose di detail profile, CSS warna kolom entri, update
  deskripsi/preview Opsi 1 di halaman `/table`, README.
