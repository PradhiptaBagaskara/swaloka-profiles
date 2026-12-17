# Proposal

## Why

Halaman manajemen filter saat ini berupa grid kartu datar: form tambah, kartu field, opsi,
dan tombol hapus tercampur; menambah banyak opsi satu per satu melelahkan dan sulit
menemukan field saat jumlahnya banyak. Perlu layout master-detail dengan drawer kanan agar
peralihan antar filter terasa jelas dan pengelolaan opsi lebih efisien.

## What Changes

- Halaman `/filters` menjadi **master-detail**:
  - Kiri: daftar filter dengan pencarian; section `Bawaan` di atas (`Pengelola`, `Label`)
    lalu `Filter Buatan Saya`; tiap item menampilkan ikon tipe, nama, dan jumlah opsi; item
    aktif ditandai jelas.
  - Kanan: **drawer detail** yang muncul (slide-in) saat item filter diklik, bisa ditutup
    dengan tombol `×`/Escape, dan kontennya berganti dengan animasi saat berpindah filter.
  - Isi drawer: edit nama (simpan Enter/blur, Escape batal), badge tipe + deskripsi tipe,
    daftar opsi dengan jumlah profil pemakai + hapus opsi, form tambah opsi **massal**
    (pisahkan koma/baris baru), tombol `Hapus Filter` untuk non-bawaan (dialog in-app),
    field bawaan tidak dapat dihapus.
- Tombol `+ Filter Baru` membuka dialog: nama, pilih tipe, dan opsi awal (opsional, muncul
  untuk tipe `option`/`multioption`/`label`); setelah dibuat langsung terpilih dan drawer
  terbuka.
- Jumlah profil per opsi diambil dari facet filter.

## Capabilities

### New Capabilities
- (tidak ada)

### Modified Capabilities
- `profile-management-ui`: halaman manajemen filter memakai layout master-detail dengan
  drawer detail yang bisa dibuka/ditutup dan animasi saat switch filter.

## Impact

- Frontend saja: komponen baru `FilterFieldDrawer.svelte`, perubahan
  `src/routes/filters/+page.svelte`, CSS master-detail/drawer, hapus `FieldCard.svelte` yang
  tidak dipakai. Backend tidak berubah.
