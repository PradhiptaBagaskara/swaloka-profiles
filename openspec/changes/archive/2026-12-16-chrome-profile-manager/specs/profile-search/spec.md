# Spec Delta

## Purpose

Menampilkan daftar profile beserta Gmail-nya dan menyediakan pencarian lintas metadata serta filter label dan group/item yang dapat dikombinasikan.

## ADDED Requirements

### Requirement: Daftar profile menampilkan Gmail
Sistem SHALL menampilkan daftar profile terkelola dengan nama profile dan email Google (Gmail) bila tersedia, beserta label dan item group yang terpasang.

#### Scenario: Menampilkan email profile
- **WHEN** profile hasil import memiliki email `user@example.com`
- **THEN** daftar profile menampilkan nama profile dan `user@example.com`

#### Scenario: Email tidak tersedia
- **WHEN** profile tidak memiliki email terbaca
- **THEN** daftar profile tetap tampil tanpa email dan tanpa error

### Requirement: Pencarian teks lintas metadata
Sistem SHALL menyediakan pencarian teks yang memecah query berdasarkan spasi menjadi token yang semuanya (AND) harus cocok secara substring case-insensitive pada salah satu dari: nama profile, email, nama label terpasang, nama group atau item yang di-assign, key atau value single key-value, dan isi sel tabel custom. Query kosong SHALL mengembalikan semua profile yang lolos filter aktif.

#### Scenario: Mencari berdasarkan email
- **WHEN** user mencari `example.com`
- **THEN** sistem menampilkan profile yang email-nya mengandung `example.com`

#### Scenario: Mencari berdasarkan key-value
- **WHEN** user mencari `08123` dan profile memiliki single key-value dengan value `08123`
- **THEN** profile tersebut muncul di hasil

#### Scenario: Mencari berdasarkan isi sel tabel
- **WHEN** user mencari `BCA` dan profile memiliki sel custom table bernilai `BCA`
- **THEN** profile tersebut muncul di hasil

#### Scenario: Pencarian multi-token
- **WHEN** user mencari `user client-a`
- **THEN** hanya profile yang cocok dengan token `user` DAN token `client-a` yang ditampilkan

#### Scenario: Tidak ada hasil
- **WHEN** user mencari teks yang tidak cocok dengan profile mana pun
- **THEN** sistem menampilkan daftar kosong dengan state kosong yang jelas

### Requirement: Filter label
Sistem SHALL memfilter profile berdasarkan label terpilih dengan semantik OR: profile lolos bila memiliki minimal satu dari label yang dipilih.

#### Scenario: Filter dua label
- **WHEN** user memilih label `client-a` dan `client-b`
- **THEN** sistem menampilkan profile yang memiliki `client-a` atau `client-b`

### Requirement: Filter Group dan Item
Sistem SHALL memfilter profile berdasarkan item terpilih dengan aturan: item dalam group yang sama bersifat OR, dan item dari group berbeda harus semuanya terpenuhi (AND).

#### Scenario: Dua item dalam group yang sama
- **WHEN** user memilih item `User A` dan `User B` dari group `Users`
- **THEN** sistem menampilkan profile yang terkait minimal salah satu dari `User A` atau `User B`

#### Scenario: Item dari group berbeda
- **WHEN** user memilih item `User A` dari group `Users` dan `Shopee` dari group `Platform`
- **THEN** sistem hanya menampilkan profile yang terkait `User A` dan juga terkait `Shopee`

### Requirement: Kombinasi pencarian dan filter
Sistem SHALL menerapkan pencarian teks, filter label, dan filter group/item secara bersamaan sebagai irisan (AND) atas hasil.

#### Scenario: Pencarian dengan filter aktif
- **WHEN** user memilih filter label `client-a` lalu mencari `BCA`
- **THEN** hasil hanya berisi profile berlabel `client-a` yang juga cocok dengan pencarian `BCA`

## REMOVED Requirements
