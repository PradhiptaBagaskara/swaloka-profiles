# Proposal

## Why

Field key-value butuh tipe `tags` untuk menyimpan daftar tag teks bebas per profile (mis.
`promo, vip, prioritas`) dengan pengalaman input seperti komponen tag pada umumnya, tanpa
harus mendefinisikan daftar opsi terlebih dahulu seperti `option`/`multioption`.

## What Changes

- Menambahkan tipe field `tags` pada field key-value global.
- Nilai field `tags` disimpan sebagai teks comma-separated (contoh `promo, vip`), dinormalisasi
  (trim, abaikan kosong, dedupe case-insensitive) dan kosong berarti menghapus nilai.
- Di halaman detail profile, field `tags` ditampilkan sebagai input tag: tag tampil sebagai
  chip, user mengetik lalu menekan koma atau Enter untuk menambah tag (bisa beberapa sekaligus
  dengan koma), tombol `×` pada chip untuk menghapus.
- Pencarian teks tetap mencocokkan nilai tags karena tersimpan di nilai field.

## Capabilities

### New Capabilities
- (tidak ada)

### Modified Capabilities
- `profile-custom-data`: field key-value global mendukung tipe `tags` dengan format nilai
  comma-separated dan normalisasi.
- `profile-management-ui`: halaman detail profile menampilkan field `tags` sebagai input tag
  interaktif (chip, tambah via koma/Enter, hapus via tombol).

## Impact

- Backend: validasi tipe `tags` di `db::set_profile_field_value`, penambahan tipe pada daftar
  tipe valid; test baru.
- Frontend: tipe `KvFieldType` + label tipe `tags`, UI tag editor di halaman detail profile,
  CSS input tag.
- Halaman manajemen field otomatis menampilkan pilihan tipe `tags`; tidak ada opsi yang perlu
  dikelola untuk tipe ini.
