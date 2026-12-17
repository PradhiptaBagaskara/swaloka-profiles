# Proposal

## Why

Tipe `label` saat ini berperilaku seperti `tags` (teks bebas per profile). Label seharusnya
menjadi opsi umum: label dibuat/dikelola terpusat di halaman manajemen Filter (base menu),
lalu diterapkan (dipilih) pada tiap profile. Ini memastikan penamaan label konsisten dan
bisa difilter dengan rapi.

## What Changes

- Tipe `label` berubah semantik: opsi label didefinisikan di halaman `/filters` (seperti
  `option`/`multioption`), dan tiap profile memilih satu atau banyak label dari opsi tersebut.
- Nilai field `label` disimpan sebagai JSON array nama opsi kanonik (sama seperti
  `multioption`), bukan teks comma-separated bebas.
- Facet filter dan pencarian label memakai opsi terdefinisi (semua opsi tampil dengan jumlah
  profile); filter label mencocokkan opsi terdefinisi (case-insensitive).
- Di halaman detail profile, `label` ditampilkan sebagai chip pilihan dari daftar opsi label
  (bukan input tag bebas); `tags` tetap input tag bebas comma-separated.
- Migrasi data lama: nilai field bertipe `label` yang masih comma-separated diubah menjadi
  JSON array, dan setiap label unik yang sudah dipakai otomatis dibuatkan opsi pada field
  tersebut.
- Field bawaan `Label` (tipe `label`) kini memiliki pengelolaan opsi di halaman `/filters`.

## Capabilities

### New Capabilities
- (tidak ada)

### Modified Capabilities
- `profile-custom-data`: tipe `label` memakai opsi terdefinisi dan validasi opsi seperti
  option/multioption.
- `profile-organizing`: facet/filter/field bawaan Label memakai opsi umum terdefinisi.
- `profile-management-ui`: halaman `/filters` mengelola opsi untuk tipe `label`; detail
  profile menampilkan pemilihan label dari opsi (bukan input tag).

## Impact

- Backend: `create_kv_field_option` mengizinkan tipe `label`; validasi & penyimpanan nilai
  `label` sebagai JSON array opsi; facet & filter `label` memakai opsi; pembersihan nilai
  saat opsi label dihapus; migrasi nilai label lama (comma-separated → JSON + buat opsi).
- Frontend: `FieldCard` menampilkan kelola opsi untuk tipe `label`; halaman detail
  menampilkan chip pilihan label; input tag hanya untuk `tags`; copy halaman filter/README.
