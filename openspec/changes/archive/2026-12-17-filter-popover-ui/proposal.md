# Proposal

## Why

Panel filter saat ini menumpuk semua field dan chip opsi dalam satu blok besar di atas daftar
profile. Ketika jumlah filter/opsi banyak, tampilan menjadi penuh dan sulit dipindai.
Dibutuhkan tampilan filter yang ringkas: hanya filter aktif yang tampil di halaman, sisanya
masuk ke popover yang terorganisasi.

## What Changes

- Toolbar daftar profile: input pencarian + tombol `Filter (n)` yang membuka popover filter.
- Filter aktif ditampilkan sebagai pill (`NamaField: nilai ×`) di baris terpisah, dengan
  tombol `Atur ulang filter`.
- Popover filter berisi:
  - kotak pencarian opsi filter;
  - daftar field sebagai accordion (nama field + jumlah terpilih);
  - tiap field berisi daftar opsi dengan checkbox, jumlah profil, dan tombol reset per field;
  - tautan `Kelola filter`.
- Popover menutup saat klik di luar, Escape, atau setelah memilih? (tetap terbuka saat memilih
  agar bisa multi-select; tutup via klik luar/Escape/tombol).
- Panel filter lama (blok chip di atas daftar) dihapus dari halaman daftar profile.

## Capabilities

### New Capabilities
- (tidak ada)

### Modified Capabilities
- `profile-management-ui`: tampilan filter daftar profile memakai tombol Filter + popover
  accordion dengan pencarian, serta pill filter aktif.

## Impact

- Frontend saja: komponen baru `FilterPopover.svelte`, perubahan halaman `/`
  (`+page.svelte`), dan CSS terkait popover/pill. Backend tidak berubah.
