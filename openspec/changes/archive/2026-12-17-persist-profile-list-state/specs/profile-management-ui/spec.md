# Spec Delta

## ADDED Requirements

### Requirement: Pencarian dan filter daftar profile dipertahankan saat navigasi
Halaman daftar profile SHALL menyimpan query pencarian dan filter yang dipilih pada store sesi aplikasi, sehingga saat user membuka halaman detail profile lalu menekan tombol kembali (atau kembali lewat navigasi), query pencarian, filter aktif, pill filter, dan hasil daftar profile SHALL tetap sama seperti sebelum membuka detail. State SHALL disinkronkan ke `sessionStorage` sehingga tetap bertahan saat halaman dimuat ulang dalam sesi yang sama, dan tombol `Atur ulang filter` SHALL mengosongkan pencarian serta filter sekaligus memperbarui store.

#### Scenario: Kembali dari detail mempertahankan filter dan pencarian
- **WHEN** user mencari `alice` dan memilih filter `Pengelola: Budi`, membuka detail profile, lalu menekan `Kembali ke daftar`
- **THEN** halaman daftar profile menampilkan kembali query `alice`, pill `Pengelola: Budi`, dan daftar hasil yang sama

#### Scenario: Reload dalam sesi mempertahankan state
- **WHEN** user memuat ulang halaman daftar profile dalam sesi yang sama
- **THEN** query pencarian dan filter aktif masih terpasang

#### Scenario: Atur ulang filter membersihkan store
- **WHEN** user menekan `Atur ulang filter`
- **THEN** pencarian dan semua filter terhapus dari tampilan dan store sesi
