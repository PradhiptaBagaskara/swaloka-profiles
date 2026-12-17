# Spec Delta

## ADDED Requirements

### Requirement: Sinkronisasi metadata profile dari file Chrome
Sistem SHALL membaca metadata profile terisolasi dari `Local State`
(`profile.info_cache.Default`: `name`, `user_name`) dan `Default/Preferences`
(`account_info[].email`, `profile.name`) saat daftar atau detail profile dimuat. Sistem SHALL
memperbarui `name` dan/atau `email` di database hanya bila Chrome menyediakan nilai
non-kosong dan berbeda dari nilai tersimpan. Bila email atau nama tidak ada/kosong di file
Chrome, sistem SHALL mempertahankan nilai yang sudah tersimpan di aplikasi (tidak
mengosongkan atau menimpa dengan fallback). Sinkronisasi SHALL idempoten dan kegagalan
membaca file Chrome SHALL tidak menggagalkan tampilan daftar/detail profile. Tampilan daftar
dan detail profile SHALL memuat ulang data saat jendela aplikasi kembali fokus.

#### Scenario: Email dan nama terbarui setelah login Google
- **WHEN** profile dibuat dengan email awal `random@example.com`, lalu user login Google asli sehingga `Default/Preferences` memiliki `account_info[].email = real@gmail.com` dan `Local State` memiliki nama profil baru
- **THEN** saat daftar/detail profile dimuat ulang, detail profile menampilkan `real@gmail.com` dan nama dari Chrome yang non-kosong

#### Scenario: Nilai lama dipertahankan saat Chrome kosong
- **WHEN** profile memiliki email tersimpan `random@example.com`, tetapi file Chrome `Local State` berisi `user_name` kosong dan `Preferences` tidak memiliki `account_info` email
- **THEN** sinkronisasi tidak mengubah email maupun nama yang sudah tersimpan di database

#### Scenario: File Chrome tidak tersedia
- **WHEN** direktori/file profil Chrome tidak memiliki `Local State` atau `Preferences`
- **THEN** sinkronisasi tidak mengubah metadata dan daftar/detail profile tetap tampil normal

#### Scenario: Sinkronisasi idempoten
- **WHEN** sinkronisasi dijalankan berulang kali dengan data Chrome yang sama
- **THEN** database tidak berubah lagi setelah sinkronisasi pertama dan tidak terjadi duplikasi data

#### Scenario: Refresh saat kembali fokus
- **WHEN** user kembali ke jendela aplikasi setelah login di Chrome
- **THEN** daftar atau detail profile yang sedang terbuka memuat ulang metadata hasil sinkronisasi
