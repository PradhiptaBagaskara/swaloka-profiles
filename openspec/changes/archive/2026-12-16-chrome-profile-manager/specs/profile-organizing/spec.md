# Spec Delta

## Purpose

Memberi label bebas pada profile dan mengelompokkan profile melalui struktur Group → Item dengan relasi many-to-many agar profile dapat dikaitkan ke banyak kategori dan nilai sekaligus.

## ADDED Requirements

### Requirement: Label per profile
Sistem SHALL mengizinkan user menambahkan satu atau banyak label teks bebas pada profile. Label yang belum ada SHALL dibuat otomatis; pencocokan nama label bersifat case-insensitive. User SHALL dapat melepas label dari profile, dan daftar label SHALL menampilkan jumlah profile yang memakai tiap label.

#### Scenario: Menambahkan label baru
- **WHEN** user menambahkan label `client-a` pada profile yang belum memilikinya
- **THEN** label `client-a` dibuat dan terpasang pada profile tersebut

#### Scenario: Menambahkan label yang sudah ada
- **WHEN** user menambahkan label `Client-A` pada profile lain saat label `client-a` sudah ada
- **THEN** label yang sama dipakai ulang dan terpasang pada profile lain tanpa duplikasi

#### Scenario: Melepas label
- **WHEN** user melepas label `client-a` dari sebuah profile
- **THEN** label tidak lagi terpasang pada profile tersebut dan jumlah pemakaian label berkurang

### Requirement: Group dan Item
Sistem SHALL mengizinkan user membuat Group (kategori) dengan nama unik case-insensitive, serta Item (nilai) di dalam Group dengan nama unik case-insensitive per Group. Menghapus Group SHALL menghapus seluruh Item dan relasi assign profile di dalamnya.

#### Scenario: Membuat group dan item
- **WHEN** user membuat group `Users` lalu menambahkan item `User A` dan `User B`
- **THEN** group `Users` memiliki item `User A` dan `User B`

#### Scenario: Menolak nama group duplikat
- **WHEN** user membuat group dengan nama yang sudah ada (berbeda kapitalisasi)
- **THEN** sistem menolak dan tidak membuat group duplikat

#### Scenario: Menghapus group
- **WHEN** user menghapus group `Users`
- **THEN** group dan semua item-nya terhapus, dan semua profile tidak lagi memiliki assignment ke item tersebut

### Requirement: Assign profile ke banyak item
Sistem SHALL mengizinkan satu profile di-assign ke banyak Item, termasuk Item dari beberapa Group berbeda, dan SHALL menyediakan operasi penggantian seluruh assignment item milik profile. Daftar group SHALL menampilkan jumlah profile per Item.

#### Scenario: Profile terkait beberapa user
- **WHEN** profile di-assign ke item `User A` (group `Users`) dan `User B` (group `Users`)
- **THEN** profile tampil saat memfilter `User A` maupun `User B`

#### Scenario: Profile terkait lintas group
- **WHEN** profile di-assign ke item `User A` (group `Users`) dan item `Shopee` (group `Platform`)
- **THEN** profile menampilkan kedua item tersebut di daftar dan detail

#### Scenario: Mengganti assignment
- **WHEN** assignment profile diubah dari `[User A, Shopee]` menjadi `[User B]`
- **THEN** profile hanya terkait dengan `User B` dan tidak lagi terkait `User A` atau `Shopee`

## REMOVED Requirements
