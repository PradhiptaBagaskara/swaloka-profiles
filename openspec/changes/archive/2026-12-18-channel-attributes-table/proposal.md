# Proposal

## Why

Master Channel saat ini adalah entitas tabel terpisah dengan manajemen kolom sendiri yang
menduplikasi konsep Atribut Channel. User menginginkan **Master Channel dihapus** dan seluruh
logika kolom tabel dipindahkan ke **Atribut Channel**: setiap Atribut Channel adalah kolom
tabel channel di detail profile, dan setiap Atribut Channel punya fungsionalitas filter
seperti Atribut Profil — dipakai untuk menyaring baris channel di detail profile **dan**
menyaring daftar profile.

## What Changes

- **Hapus Master Channel**: menu/halaman `/master-channel`, tabel `custom_tables*`, dan command
  terkait dihapus. Tabel channel tetap ada di detail profile, tetapi kolomnya berasal dari
  seluruh Atribut Channel (urut posisi), dengan `Nama Channel` sebagai **Atribut Channel
  bawaan** (tipe teks, tidak dapat dihapus, kolom paling kiri).
- **Data channel per profile**: baris channel disimpan di `channel_rows` per profile dan
  nilainya di `channel_row_values` per `(row, atribut channel)`. Nilai tervalidasi sesuai tipe
  atribut; opsi didefinisikan langsung pada atribut channel (bukan sumber opsi kolom).
- **Filter di dua tempat**:
  - Popover filter + pill aktif di dalam tabel channel pada detail profile; menyaring baris
    channel berdasarkan nilai atribut channel yang `showInFilter`-nya aktif, digabung dengan
    pencarian tabel.
  - Atribut Channel yang `showInFilter`-nya aktif juga muncul di popover filter halaman daftar
    profile; profile cocok bila memiliki minimal satu channel yang memenuhi seluruh filter
    atribut channel terpilih (OR dalam satu atribut, AND antar atribut pada baris channel yang
    sama), digabung AND dengan filter Atribut Profil.
- **Atribut Channel seperti Atribut Profil**: drawer atribut channel punya toggle
  `Tampilkan di filter channel` (showInFilter); `showInCard` hanya relevan untuk scope profile.
  Opsi dikelola langsung di atribut channel, jumlah profil pemakai tetap ditampilkan.
- **Migrasi data**: kolom Master Channel lama diubah menjadi Atribut Channel (opsi dari atribut
  sumber disalin bila perlu), `row_key` lama menjadi nilai atribut bawaan `Nama Channel`, dan
  sel lama dipetakan ke `channel_row_values`. Setelah migrasi tabel legacy dibuang.
- **Pencarian**: pencarian daftar profile mencocokkan nama Atribut Channel dan nilai sel channel
  (termasuk Nama Channel), menggantikan nama tabel custom/key/kolom lama.

## Capabilities

### New Capabilities
- (tidak ada)

### Modified Capabilities
- `profile-custom-data`: scope atribut, Atribut Channel sebagai kolom tabel channel, Nama
  Channel bawaan, filter channel, migrasi Master Channel.
- `profile-search`: pencarian mencakup Atribut Channel & sel channel; filter daftar profile
  mencakup filter channel row-level.
- `profile-management-ui`: hapus halaman Master Channel; detail profile menampilkan tabel
  channel + filter baris; filter daftar profile + badge scope channel; halaman Atribut channel
  toggle filter & builtin Nama Channel; pencarian/pill.

## Impact

- Backend Rust: skema `channel_rows`/`channel_row_values`, hapus tabel/fungsi custom table,
  migrasi legacy Master Channel, builtin `channel_name`, command channel row/cell, facet
  profile+channel, filter & search SQL.
- Frontend Svelte: hapus route `/master-channel` & sidebar item; tipe/API channel row/cell;
  detail profile tabel channel dengan filter popover/pill; `FilterPopover` badge scope +
  count unit; halaman Atribut tab Channel builtin & toggle filter; helper filter channel.
- README/spec diperbarui; test backend/frontend diperbarui.
