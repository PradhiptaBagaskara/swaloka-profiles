# Spec Delta

## MODIFIED Requirements

### Requirement: Tampilan filter pada daftar profile ramah pengguna
Halaman daftar profile SHALL menampilkan tombol `Filter (n)` di toolbar samping pencarian yang membuka popover filter. Filter yang sedang aktif SHALL ditampilkan sebagai pill (`NamaField: nilai` dengan tombol hapus) di baris terpisah bersama tombol `Atur ulang filter`; pilihan filter yang tidak aktif SHALL tidak memenuhi halaman. Popover filter SHALL memuat pencarian opsi, daftar field sebagai accordion dengan jumlah terpilih, daftar opsi berbentuk checkbox beserta jumlah profile, tombol reset per field, dan tautan `Kelola filter`. Popover SHALL menutup saat klik di luar, menekan Escape, atau menekan tombol toggle.

#### Scenario: Panel filter menampilkan filter terbaru
- **WHEN** user menambah opsi label baru atau nilai tag baru lalu kembali ke halaman daftar profile
- **THEN** popover filter menampilkan field dan opsi terbaru beserta jumlah profile

#### Scenario: Toggle opsi filter
- **WHEN** user menekan opsi `Shopee` di popover filter
- **THEN** opsi ditandai aktif, pill `Platform: Shopee` tampil di baris filter aktif, dan daftar profile terfilter sesuai aturan filter; menekan `Atur ulang filter` menghapus semua pilihan

## ADDED Requirements

### Requirement: Popover filter dengan pencarian dan accordion
Popover filter SHALL memiliki input pencarian yang menyaring field atau opsi berdasarkan nama secara case-insensitive, menampilkan field yang cocok dalam keadaan terbuka. Setiap field SHALL dapat dilipat/dibuka (accordion), menampilkan jumlah opsi terpilih pada header-nya, dan menyediakan tombol reset untuk menghapus semua pilihan pada field tersebut. Pill filter aktif SHALL dapat dihapus satu per satu dengan tombol `×`.

#### Scenario: Mencari opsi di popover
- **WHEN** user mengetik `shop` di pencarian popover filter
- **THEN** popover hanya menampilkan opsi yang namanya mengandung `shop` (mis. `Shopee`) dalam keadaan terbuka

#### Scenario: Accordion field
- **WHEN** user menekan header field `Pengelola` yang tertutup
- **THEN** daftar opsi field `Pengelola` terbuka dan header menampilkan jumlah opsi terpilih

#### Scenario: Hapus satu pill filter aktif
- **WHEN** user menekan tombol `×` pada pill `Pengelola: Budi`
- **THEN** filter `Budi` terhapus, pill hilang, dan daftar profile diperbarui

#### Scenario: Reset per field
- **WHEN** user menekan tombol reset pada field `Label` yang memiliki dua opsi terpilih
- **THEN** semua pilihan pada field `Label` terhapus tanpa memengaruhi pilihan field lain
