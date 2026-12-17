# Proposal

## Why

Fitur Filter lama (Filter → Opsi Filter) duplikatif dengan fitur key-value/field bertipe.
Key-value bertipe lebih fleksibel untuk dijadikan filter: satu definisi field bisa menyimpan
nilai dan sekaligus menjadi kriteria filter daftar profile. Selain itu dialog `window.confirm`
tidak didukung webview Tauri sehingga tombol hapus tidak berfungsi.

## What Changes

- **BREAKING**: menghapus fitur Filter lama (halaman `/filters` lama, tabel `filters`,
  `filter_options`, `profile_filter_options` beserta datanya dibuang tanpa migrasi).
- **BREAKING**: fitur key-value/Field menjadi fitur **Filter**:
  - Halaman `/filters` mengelola definisi field/filter bertipe (`str`, `angka`, `date`,
    `datetime`, `option`, `multioption`, `tags`, `label`) dan opsi untuk `option`/`multioption`.
  - `/fields` dihapus; sidebar menjadi `Profil`, `Filter`, `Tabel`.
  - Nilai diisi per profile di halaman detail profile (section `Filter`).
- Menambah tipe field baru **`label`** (daftar label teks bebas comma-separated, perilaku
  seperti `tags`, dipakai field bawaan `Label`).
- Field bawaan `Pengelola` (tipe `multioption`) dan `Label` (tipe `label`) dibuat otomatis
  dan tidak dapat dihapus; opsi `Pengelola` dan nilai label per profile tetap bisa dikelola.
- Panel filter di daftar profile dibangun dari field bertipe `option`, `multioption`, `tags`,
  dan `label`: opsi/tag/label unik tampil dengan jumlah profile; memilih nilai memfilter
  profile (OR dalam satu field, AND antar field).
- Command filter lama dihapus; command field key-value menjadi command filter; `list_profiles`
  menerima `filters: [{ fieldId, values }]`; API baru `list_filter_facets` untuk panel filter.
- Semua aksi hapus memakai dialog konfirmasi in-app (bukan `window.confirm`).

## Capabilities

### New Capabilities
- (tidak ada)

### Modified Capabilities
- `profile-organizing`: filter lama dihapus; filter berasal dari field key-value bertipe;
  field bawaan Pengelola dan Label tidak dapat dihapus; aturan filter OR/AND.
- `profile-custom-data`: tipe field bertambah `label`; field bertipe menjadi definisi filter.
- `profile-search`: daftar profile menampilkan nilai field; filter daftar profile berdasarkan
  nilai field (option/multioption/tags/label).
- `profile-management-ui`: navigasi `Profil`, `Filter`, `Tabel`; halaman `/filters` mengelola
  field/filter bertipe; detail profile menampilkan input field (termasuk tags & label);
  panel filter daftar profile dari facet field; dialog konfirmasi in-app.

## Impact

- Backend: hapus tabel/filter lama; tambah kolom `builtin_key` + seed field bawaan pada
  `kv_fields`; tipe `label` di validasi; query facet & filter baru; hapus command filter lama
  dan command field diganti nama menjadi command filter.
- Frontend: hapus rute `/fields` dan komponen FilterCard lama; `/filters` memakai kartu field
  bertipe (FilterCard baru/FieldCard yang diadaptasi); detail profile satu section `Filter`;
  panel filter daftar profile dari `list_filter_facets`; tambah dialog konfirmasi global.
