# Spec Delta

## REMOVED Requirements

### Requirement: Label per profile
**Reason**: Fitur label terpisah digabung ke konsep filter bawaan `Label` agar hanya ada satu mekanisme pengelompokan.

**Migration**: Data label lama dipindahkan menjadi opsi pada filter bawaan `Label`, dan relasi profile-label dipindahkan menjadi relasi profile-opsi filter. Menu dan halaman label dihapus.

### Requirement: Group dan Item
**Reason**: Konsep `Group`/`Item` diganti nama menjadi `Filter`/`Opsi Filter` dengan logic yang sama.

**Migration**: Tabel `groups`, `group_items`, `profile_group_items` dimigrasikan menjadi `filters`, `filter_options`, `profile_filter_options`.

### Requirement: Assign profile ke banyak item
**Reason**: Penamaan item berubah menjadi opsi filter.

**Migration**: Relasi assignment tetap many-to-many dan dipetakan ke `profile_filter_options`; perilaku filter tidak berubah.

## ADDED Requirements

### Requirement: Filter dan opsi filter
Sistem SHALL menyediakan konsep Filter sebagai kategori dengan Opsi Filter sebagai nilai di dalamnya. Nama Filter SHALL unik case-insensitive, nama Opsi Filter SHALL unik case-insensitive di dalam satu Filter, dan menghapus Filter SHALL menghapus seluruh opsi serta relasi assignment profile di dalamnya.

#### Scenario: Membuat filter dan opsi
- **WHEN** user membuat filter `Platform` lalu menambahkan opsi `Shopee` dan `TikTok`
- **THEN** filter `Platform` memiliki opsi `Shopee` dan `TikTok`

#### Scenario: Menolak nama filter duplikat
- **WHEN** user membuat filter dengan nama yang sudah ada (berbeda kapitalisasi)
- **THEN** sistem menolak dan tidak membuat filter duplikat

#### Scenario: Menghapus filter
- **WHEN** user menghapus filter non-bawaan `Platform`
- **THEN** filter dan semua opsinya terhapus, dan profile tidak lagi memiliki assignment ke opsi tersebut

### Requirement: Filter bawaan Pengelola dan Label
Sistem SHALL membuat dan mempertahankan dua filter bawaan bernama `Pengelola` dan `Label` yang selalu ada dan SHALL menolak penghapusan filter bawaan. Opsi di dalam filter bawaan SHALL dapat ditambah dan dihapus oleh user. Setiap penambahan atau penghapusan filter maupun opsi SHALL langsung tercermin pada daftar opsi filter yang dikembalikan sistem.

#### Scenario: Filter bawaan tersedia otomatis
- **WHEN** aplikasi dijalankan atau database baru dibuat
- **THEN** filter `Pengelola` dan `Label` tersedia sebagai filter bawaan

#### Scenario: Filter bawaan tidak dapat dihapus
- **WHEN** user mencoba menghapus filter bawaan `Pengelola` atau `Label`
- **THEN** sistem menolak dan filter bawaan tetap ada

#### Scenario: Opsi pada filter bawaan dapat dikelola
- **WHEN** user menambahkan opsi `Budi` pada filter `Pengelola`
- **THEN** opsi `Budi` tersedia pada filter `Pengelola` dan dapat dipasang ke profile

#### Scenario: Perubahan filter tercermin pada daftar opsi
- **WHEN** user menambah filter baru bernama `Status` atau menghapusnya
- **THEN** daftar filter beserta opsinya yang dikembalikan sistem langsung mencerminkan perubahan tersebut

### Requirement: Assign profile ke banyak opsi filter
Sistem SHALL mengizinkan satu profile di-assign ke banyak Opsi Filter, termasuk opsi dari beberapa Filter berbeda, dan SHALL menyediakan operasi penggantian seluruh assignment opsi milik profile. Daftar filter SHALL menampilkan jumlah profile per Opsi Filter.

#### Scenario: Profile terkait beberapa opsi dalam satu filter
- **WHEN** profile di-assign ke opsi `Shopee` dan `TikTok` pada filter `Platform`
- **THEN** profile tampil saat memfilter `Shopee` maupun `TikTok`

#### Scenario: Profile terkait lintas filter
- **WHEN** profile di-assign ke opsi `Budi` (filter `Pengelola`) dan opsi `Shopee` (filter `Platform`)
- **THEN** profile menampilkan kedua opsi tersebut di daftar dan detail

#### Scenario: Mengganti assignment
- **WHEN** assignment profile diubah dari `[Budi, Shopee]` menjadi `[Siti]`
- **THEN** profile hanya terkait dengan opsi `Siti` dan tidak lagi terkait `Budi` atau `Shopee`
