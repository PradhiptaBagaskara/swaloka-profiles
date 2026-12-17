# Design

## Context

Halaman daftar profile (`src/routes/+page.svelte`) saat ini menampilkan panel filter berisi
semua facet dan chip opsi sekaligus. Change ini mengganti panel tersebut dengan tombol
`Filter (n)` + popover accordion dan baris pill filter aktif. Backend (`list_filter_facets`
dan `list_profiles` dengan `filters`) tidak berubah.

## Decisions

- **Komponen baru `FilterPopover.svelte`** (dirender dari halaman `/` saat popover terbuka di
  dalam wrapper `position: relative` di samping tombol):
  - Props: `facets`, `selectedFilters`, `onToggle(fieldId, value)`,
    `onResetField(fieldId)`, `onClose`.
  - State lokal: `search` (pencarian opsi), `expandedFieldIds` (accordion; diinisialisasi
    dengan field yang punya pilihan aktif).
  - Pencarian `case-insensitive`: bila query cocok dengan nama field → tampilkan semua opsi
    field; jika tidak → saring opsi berdasarkan nama; field yang cocok saat pencarian
    otomatis terbuka.
  - Header field: chevron, nama field, badge jumlah terpilih, tombol `Reset` (bila ada
    pilihan aktif di field tersebut).
  - Baris opsi: tombol dengan kotak checkbox visual, nama opsi/label/tag, jumlah profile;
    status aktif memakai `aria-pressed` dan color accent.
  - Popover menutup lewat klik backdrop transparan, Escape (`svelte:window` di top-level
    komponen), atau toggle tombol `Filter`.
- **Halaman `/`**:
  - Toolbar: search profil (flex 1) + wrapper tombol `Filter (n) ▾`.
  - Hapus panel filter lama.
  - Baris pill filter aktif (hanya jika ada pilihan): tiap pill `NamaField: nilai ×`
    memanggil `toggleFilterValue`; tombol `Atur ulang filter` memanggil `clearFilters`.
  - Helper `facetName(fieldId)` mengambil nama field dari `facets`.
- **CSS**: tambah style popover (position absolute di kanan bawah tombol, width ~360px,
  max-height 70vh scroll, z-index di atas backdrop fixed), accordion header, checkbox rows,
  pill aktif. Responsif: lebar popover dibatasi `calc(100vw - 32px)`.

## Risks / Trade-offs

- [Popover tertutup saat klik opsi] → tidak, popover tetap terbuka saat memilih agar multi
  select mudah; tertutup via klik luar/Escape/toggle.
- [Facet tanpa opsi] → tidak ditampilkan di popover; bila semua kosong tampil petunjuk ke
  `/filters`.
- [Posisi popover di layar sempit] → lebar dibatasi dan anchor kanan; toolbar wrap bila perlu.
