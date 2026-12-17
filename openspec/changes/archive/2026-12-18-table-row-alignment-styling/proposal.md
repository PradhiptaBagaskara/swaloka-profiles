# Proposal

## Why

Warna latar berbeda per baris/kolom pada tabel membuat nilai terlihat berwarna-warni dan
mengganggu keterbacaan. User hanya perlu pembeda netral agar mudah melihat baris mana yang
sejajar/lurus saat membaca tabel.

## What Changes

- Menghapus palet warna-warni pada baris tabel layout `grid` dan kolom entri layout
  `row_key`.
- Mengganti dengan pembeda netral:
  - zebra striping halus (baris genap memakai warna permukaan netral) yang konsisten di tema
    terang/gelap;
  - border grid yang jelas antar sel/kolom;
  - highlight hover sepanjang baris (`tbody tr:hover`) sehingga pembaca bisa melihat sel
    mana saja yang sejajar dalam satu baris;
  - label kiri/header key atas tetap netral (`surface-muted`) tanpa warna aksen pada nilai.
- Nilai sel tetap tampil di atas latar netral; fokus input tetap memakai aksen seperti
  sebelumnya.

## Capabilities

### New Capabilities
- (tidak ada)

### Modified Capabilities
- `profile-management-ui`: tampilan tabel custom tidak lagi mewarnai nilai/kolom; memakai
  zebra netral, border, dan highlight hover baris untuk menunjukkan alignment.

## Impact

- Frontend saja: perubahan CSS di `src/app.css` (hapus aturan nth-child berwarna, tambah
  zebra/hover/border netral); update README/teks terkait warna baris. Backend tidak berubah.
