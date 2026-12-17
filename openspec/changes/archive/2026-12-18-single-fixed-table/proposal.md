# Proposal

## Why

Dengan banyak channel per profile (hingga 99), layout transpose yang menambah channel ke
kanan tidak scalable dan sulit dibaca. Multi tabel plus pilihan layout juga membingungkan.
Tabel perlu dibuat **satu tabel tetap** dengan kolom di atas dan nama channel di kolom kiri,
baris ditambah ke bawah, serta pencarian di dalam tabel.

## What Changes

- **BREAKING**: tabel custom menjadi **satu tabel tetap global** (tidak ada multi tabel,
  tidak ada pilihan layout, tidak ada membuat/menghapus tabel). Nama tabel tetap dapat
  diubah dan ditampilkan di detail profile.
  - Layout tetap: **kolom-kolom di atas**, kolom paling kiri = **Nama Channel / key kiri**
    (teks editable, default `Key N`), baris data/channel ditambahkan **ke bawah**.
  - Definisi kolom bertipe value tetap seperti sekarang (`str`, `angka`, `date`, `datetime`,
    `option`, `multioption`, `tags`, `label`) dengan sumber opsi atribut global untuk tipe
    opsi/label.
- **Pencarian di dalam tabel**: halaman detail profile punya input pencarian untuk tabel yang
  menyaring baris channel berdasarkan key kiri/nama channel atau nilai sel (case-insensitive,
  substring), menampilkan jumlah hasil, dan state kosong bila tidak ada yang cocok.
- Migrasi database: jika ada beberapa `custom_tables`, hanya satu yang dipertahankan (yang
  paling banyak barisnya, lalu kolomnya); tabel lain dihapus; layout dipaksa `row_key`.
  Jika belum ada tabel, dibuat tabel default bernama `Master Channel`.
- Tampilan baris tabel tetap netral: zebra halus, border, hover highlight (tanpa warna-warni
  pada nilai).

## Capabilities

### New Capabilities
- (tidak ada)

### Modified Capabilities
- `profile-custom-data`: tabel custom global bernama dua layout diganti satu tabel tetap
  dengan layout kolom di atas + key kiri nama channel + baris ke bawah.
- `profile-management-ui`: halaman `/master-channel` mengelola satu tabel tetap (nama + kolom);
  detail profile menampilkan tabel horizontal dengan search di dalam tabel; `+ Baris`
  menambah baris ke bawah.

## Impact

- Backend: `ensure_single_custom_table` dipanggil di `init_schema`; command tabel menjadi
  `get_custom_table`, `rename_custom_table(id, name)`, kolom/baris/sel tetap;
  `ProfileDetail.tables` menjadi `ProfileDetail.table`.
- Frontend: hapus UI multi tabel/layout di `/master-channel`; detail profile render satu tabel
  horizontal (kolom di atas, key kiri di kiri), tambah search tabel; CSS kolom key kiri.
