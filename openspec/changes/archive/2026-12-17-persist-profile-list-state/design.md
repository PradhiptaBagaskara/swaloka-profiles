# Design

## Context

`src/routes/+page.svelte` menyimpan `searchQuery` dan `selectedFilters` sebagai `$state`
lokal. Navigasi ke `/profiles/[id]` meng-unmount halaman sehingga state hilang.

## Decisions

- Buat `src/lib/profileListState.svelte.ts`:
  - Tipe `SelectedFilter { fieldId: number; value: string }`.
  - Inisialisasi dari `sessionStorage` key `swaloka.profileList.state` (guard try/catch;
    validasi bentuk data).
  - Export objek reaktif `$state`: `profileListState = { searchQuery, selectedFilters }`.
  - Export `persistProfileListState()` yang menyimpan snapshot ke `sessionStorage`.
- `src/routes/+page.svelte`:
  - Ganti state lokal dengan `profileListState.searchQuery` dan
    `profileListState.selectedFilters` (bind input pencarian, fungsi toggle/reset/clear
    memperbarui store).
  - `$effect` memanggil `persistProfileListState()` agar setiap perubahan tersimpan.
  - `$effect` pemuatan profil tetap membaca query/selectedFilters dari store.
- Navigasi kembali via `<a href="/">` atau browser back akan me-mount ulang halaman daftar
  dengan state store yang sama.

## Risks / Trade-offs

- [sessionStorage tidak tersedia] → dibungkus try/catch; state tetap hidup di memori selama
  sesi SPA.
- [Filter lama menunjuk opsi/atribut yang sudah dihapus] → backend mengembalikan daftar
  kosong sampai user mengatur ulang; tidak crash.
