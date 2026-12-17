# Design

## Context

CSS tabel saat ini mewarnai tiap baris (grid) / kolom entri (transpose) dengan 5 warna
berbeda (`nth-child(5n+...)`). User meminta nilai tidak dibuat warna-warni; cukup pembeda
netral agar baris mudah diikuti/lurus.

## Decisions

- Hapus aturan `.custom-table tbody tr:nth-child(5n + ...)` dan
  `.transposed-table ... nth-child(5n + ...)` yang memberi warna latar berwarna.
- Tambah style netral:
  - `.custom-table tbody tr:nth-child(even) { background: var(--surface-muted); }` sebagai
    zebra halus (berlaku untuk grid per baris dan transposed per baris kolom kiri).
  - `.custom-table tbody tr:hover { background: var(--accent-soft); }` untuk highlight baris
    sejajar; pastikan `td`/input transparan agar highlight terlihat, dan `row-label-cell` /
    header tetap netral.
  - Border grid sudah ada (`th, td` border kanan/bawah); pertahankan, tambah border outer
    tetap dari `.table-wrap`.
  - Header `entry-head` dan `row-label-head` memakai `var(--surface-muted)` netral tanpa
    warna aksen; nilai sel tidak diberi background.
  - Fokus input tetap memakai aksen (`.cell-input:focus`, `.cell-select:focus`, `.cell-tags`).
- Untuk transposed table, zebra via `tbody tr:nth-child(even)` menyorot baris nama kolom
  kiri + seluruh sel entri di kanan, cocok untuk membaca alignment horizontal.

## Risks / Trade-offs

- [Kontras zebra terlalu lemah di dark mode] → memakai `var(--surface-muted)` yang sudah
  berbeda di tema gelap/terang.
- [Hover pada input mengganggu fokus] → background hover pada `tr`; input tetap transparan
  dan fokus tetap memakai aksen.
