# Spec Delta

## REMOVED Requirements

### Requirement: Filter dan opsi filter
**Reason**: Fitur filter terpisah dihapus karena digabung ke dalam field key-value bertipe.

**Migration**: Tidak ada migrasi data; data filter lama dibuang. Definisi filter dibuat ulang sebagai field key-value di halaman `/filters`.

### Requirement: Filter bawaan Pengelola dan Label
**Reason**: Filter bawaan lama digantikan oleh field key-value bawaan.

**Migration**: Field bawaan `Pengelola` dan `Label` dibuat otomatis pada fitur field/filter.

### Requirement: Assign profile ke banyak opsi filter
**Reason**: Assignment filter lama dihapus; nilai filter kini diisi sebagai nilai field key-value per profile.

**Migration**: Isi nilai field `option`/`multioption`/`tags`/`label` di detail profile.

## ADDED Requirements

### Requirement: Filter berbasis field key-value bertipe
Sistem SHALL menjadikan field key-value bertipe sebagai definisi filter. Field bertipe `option` dan `multioption` SHALL menampilkan opsi terdefinisi sebagai pilihan filter; field bertipe `tags` dan `label` SHALL menampilkan nilai tag/label unik yang dipakai profile sebagai pilihan filter. Setiap pilihan filter SHALL menampilkan jumlah profile yang cocok. Field bertipe `str`, `angka`, `date`, dan `datetime` tidak tampil sebagai pilihan filter namun tetap dapat dicari.

#### Scenario: Facet option dan multioption
- **WHEN** field `Platform` bertipe `multioption` memiliki opsi `Shopee` dan `TikTok`, dan dua profile memakai `Shopee`
- **THEN** facet filter menampilkan `Shopee` dengan jumlah profile 2 dan `TikTok` dengan jumlah profile 0

#### Scenario: Facet tags dan label
- **WHEN** profile A memiliki label `promo, vip` pada field `Label` dan profile B memiliki label `promo`
- **THEN** facet field `Label` menampilkan `promo` dengan jumlah profile 2 dan `vip` dengan jumlah profile 1

### Requirement: Field bawaan Pengelola dan Label
Sistem SHALL membuat otomatis dua field bawaan: `Pengelola` bertipe `multioption` dan `Label` bertipe `label`. Field bawaan SHALL selalu tersedia dan SHALL menolak penghapusan field bawaan. Opsi pada field `Pengelola` SHALL dapat ditambah dan dihapus; nilai `Label` SHALL diisi sebagai tag bebas per profile. Setiap perubahan field, opsi, atau nilai SHALL tercermin pada facet filter yang dikembalikan sistem.

#### Scenario: Field bawaan tersedia otomatis
- **WHEN** aplikasi dijalankan atau database baru dibuat
- **THEN** field `Pengelola` bertipe `multioption` dan field `Label` bertipe `label` tersedia sebagai field bawaan

#### Scenario: Field bawaan tidak dapat dihapus
- **WHEN** user mencoba menghapus field bawaan `Pengelola` atau `Label`
- **THEN** sistem menolak dan field bawaan tetap ada

#### Scenario: Opsi pengelola dapat dikelola
- **WHEN** user menambahkan opsi `Budi` pada field `Pengelola`
- **THEN** opsi `Budi` tersedia sebagai pilihan filter dan dapat dipasang ke profile

### Requirement: Aturan filter dan nilai field
Sistem SHALL memfilter profile berdasarkan nilai field terpilih dengan aturan: nilai dalam field yang sama bersifat OR, dan nilai dari field berbeda harus semuanya terpenuhi (AND). Nilai field `option`/`multioption` dicocokkan berdasarkan opsi terdefinisi (case-insensitive), nilai `tags`/`label` dicocokkan per tag/label utuh (bukan substring).

#### Scenario: Dua nilai dalam field yang sama
- **WHEN** user memilih opsi `Shopee` dan `TikTok` dari field `Platform`
- **THEN** sistem menampilkan profile yang memiliki minimal salah satu dari `Shopee` atau `TikTok`

#### Scenario: Nilai dari field berbeda
- **WHEN** user memilih opsi `Budi` dari field `Pengelola` dan opsi `Shopee` dari field `Platform`
- **THEN** sistem hanya menampilkan profile yang memiliki `Budi` dan juga memiliki `Shopee`

#### Scenario: Filter tags bukan substring
- **WHEN** user memilih tag `vip` dan ada profile dengan tag `vip` serta profile dengan tag `vip2`
- **THEN** hanya profile dengan tag utuh `vip` yang tampil
