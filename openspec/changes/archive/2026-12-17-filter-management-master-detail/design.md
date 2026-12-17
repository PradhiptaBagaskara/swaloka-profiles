# Design

## Context

Halaman `/filters` saat ini memakai `FieldCard` dalam grid datar. Change ini mengganti
menjadi layout master-detail: daftar field di kiri + drawer detail di kanan. Backend tetap
(`list_filter_fields` untuk definisi field/opsi dan `list_filter_facets` untuk count profil
per opsi).

## Decisions

- **State halaman `/filters`**:
  - `fields: KvField[]`, `facets: FilterFacet[]` (dimuat paralel di `load()`);
  - `optionCounts`: map `${fieldId}:${optionName}` → profileCount dari facet;
  - `search`, `selectedFieldId`, `createOpen` + form dialog states;
  - `selectedField = $derived(fields.find(f => f.id === selectedFieldId) ?? null)`.
- **Daftar kiri**:
  - Input pencarian menyaring nama field atau nama opsi (case-insensitive).
  - Section `Bawaan` (isBuiltin) dan `Filter Buatan Saya`.
  - Item berupa `<button>` dengan ikon tipe (SVG inline per tipe), nama, meta jumlah opsi;
    class `.active` saat `selectedFieldId === field.id`; klik memilih dan membuka drawer.
- **Drawer detail (`FilterFieldDrawer.svelte`)**:
  - Props: `field`, `optionCounts`, `onChanged`, `onDeleted`, `onClose`.
  - Dirender dari halaman dalam `{#if selectedField}` + `{#key selectedField.id}` agar
    berpindah filter memicu animasi masuk; gunakan `svelte/transition` `fly` (x: 32 → 0)
    untuk drawer.
  - Header: ikon/tipe badge, badge `Bawaan` (bila builtin), tombol tutup (`×`).
  - Nama: input lokal `nameDraft` (diinisialisasi dari field.name); Enter/blur memanggil
    `renameFilterField` bila berubah & valid; Escape mereset ke `field.name`. Error → toast.
  - Deskripsi singkat tipe.
  - Opsi (untuk `option`/`multioption`/`label`): daftar opsi dengan count profil pemakai
    dan tombol hapus (askConfirm); form tambah massal `textarea` (split koma/baris baru,
    trim, buang kosong, dedupe case-insensitive terhadap opsi yang ada), memanggil
    `createFilterFieldOption` per item lalu `onChanged()` dan toast jumlah berhasil.
    Untuk tipe `tags` tampil catatan bahwa tag diisi bebas di detail profil.
  - Hapus field: hanya non-bawaan; `askConfirm` → `deleteFilterField` → `onDeleted()`.
- **Dialog `+ Filter Baru`**:
  - Modal sederhana (`.modal-backdrop` + `.modal`): input nama, select tipe, textarea opsi
    awal yang muncul hanya untuk `option`/`multioption`/`label`.
  - Submit: `createFilterField(name, type)`; jika ada opsi awal, `createFilterFieldOption`
    untuk tiap opsi; `load()`; pilih field baru (`selectedFieldId = field.id`); tutup modal.
  - Escape/backdrop menutup modal saat tidak submitting.
- **Toggle `showInFilter`**:
  - Backend: kolom `kv_fields.show_in_filter INTEGER NOT NULL DEFAULT 0`; migrasi menambah
    kolom dan mengisi 1 untuk tipe `option`/`multioption`/`tags`/`label`; `create_kv_field`
    menetapkan default sesuai tipe; seed field bawaan = 1; command
    `set_filter_field_show_in_filter(id, show_in_filter)`.
  - `list_filter_facets` hanya memproses field dengan `show_in_filter = 1`; untuk tipe
    `str`/`angka`/`date`/`datetime` facet berisi nilai unik yang dipakai profile + count.
  - `list_profiles` hanya menerima filter dari field dengan `show_in_filter = 1`; tipe teks/
    angka/tanggal mencocokkan nilai persis (`COLLATE NOCASE`).
  - UI drawer: toggle `Tampilkan di filter profil`; daftar kiri menampilkan indikator aktif.
- **Animasi/UX switch**:
  - Item aktif jelas (border/akna warna aksen + background accent-soft).
  - Drawer `transition:fly` masuk dari kanan; `{#key selectedField.id}` membuat isi drawer
    berganti dengan animasi saat klik item lain.
  - Escape menutup drawer (handler global di komponen drawer).
- **Hapus komponen lama**: `FieldCard.svelte` dihapus (tidak dipakai lagi).

## Risks / Trade-offs

- [Animasi keluar saat key berganti] → `{#key}` mengganti elemen drawer; animasi masuk
  dipakai untuk efek switch; saat ditutup, drawer unmount dengan transisi fly.
- [Banyak opsi ditambah massal] → panggilan API berurutan; duplikat/error tiap opsi
  dikumpulkan; reload sekali di akhir; toast meringkas hasil.
- [Count opsi] → diambil dari `list_filter_facets`; opsi yang belum dipakai tetap tampil
  dengan 0 profil.
