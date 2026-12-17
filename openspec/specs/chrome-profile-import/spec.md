# chrome-profile-import Specification

## Purpose
Mendeteksi profile Chrome lokal, mengimpornya sebagai salinan penuh terisolasi dengan direktori data sendiri, menyediakan root data `--data-dir`, serta meluncurkan dan menghapus profile tanpa memengaruhi data Chrome bawaan.

## Requirements

### Requirement: Deteksi profile Chrome lokal
Sistem SHALL memindai direktori user data Chrome sesuai platform (macOS: `~/Library/Application Support/Google/Chrome`; Windows: `%LOCALAPPDATA%\Google\Chrome\User Data`) dan menampilkan daftar profile yang memiliki file `Preferences`, tidak termasuk `System Profile` dan `Guest Profile`. Setiap item SHALL memuat nama directory, nama tampilan, email bila tersedia, dan path direktori.

#### Scenario: Menemukan profile Chrome
- **WHEN** user membuka dialog import dan direktori user data Chrome berisi folder `Default` dan `Profile 1` yang memiliki `Preferences`
- **THEN** sistem menampilkan kedua profile dengan nama dan email yang terbaca dari `Local State` atau `Preferences`

#### Scenario: Data Chrome tidak tersedia
- **WHEN** direktori user data Chrome tidak ada atau tidak dapat dibaca
- **THEN** sistem menampilkan daftar kosong beserta pesan error yang jelas tanpa crash

### Requirement: Import salinan penuh profile
Sistem SHALL menyalin seluruh isi folder profile yang dipilih user ke `<data-dir>/profiles/<id>/Default`, mengecualikan folder cache (`Cache`, `Code Cache`, `GPUCache`, `DawnCache`, `DawnGraphiteCache`, `DawnWebGPUCache`, `GrShaderCache`, `ShaderCache`, `GraphiteDawnCache`) dan file lock (`SingletonLock`, `SingletonCookie`, `SingletonSocket`, `LOCK`, `LOG`), serta SHALL menyimpan metadata profile ke database tanpa mengubah folder Chrome sumber. Kegagalan menyalin file tunggal SHALL dicatat sebagai warning dan tidak membatalkan import.

#### Scenario: Import berhasil
- **WHEN** user memilih profile `Profile 1` lalu menekan tombol import
- **THEN** isi profile tersalin ke `<data-dir>/profiles/<id>/Default` tanpa folder cache, metadata tersimpan, dan profile muncul di daftar dengan nama dan email-nya

#### Scenario: Sebagian file gagal disalin
- **WHEN** satu file profile terkunci sehingga gagal disalin
- **THEN** sisa file tetap tersalin, profile tetap dibuat, dan sistem mengembalikan warning yang menyebut file tersebut

#### Scenario: Folder sumber tidak berubah
- **WHEN** import selesai
- **THEN** isi folder profile Chrome sumber tetap utuh seperti sebelum import

### Requirement: Isolasi user-data-dir per profile
Setiap profile terkelola SHALL memiliki direktori `user-data-dir` terpisah di `<data-dir>/profiles/<id>`. Saat import, sistem SHALL membentuk `Local State` baru yang `profile.info_cache`-nya hanya berisi satu entri dengan key `Default` (berasal dari entri profile sumber), dengan `profile.last_used` dan `profile.last_active_profiles` menunjuk ke `Default`, sambil mempertahankan key lain seperti `os_crypt` dari `Local State` sumber. Bila `Local State` sumber tidak dapat dibaca, sistem SHALL membuat `Local State` minimal dari metadata profile.

#### Scenario: Local State hanya berisi satu profile
- **WHEN** user mengimport profile `Profile 1` dari Chrome yang memiliki beberapa profile
- **THEN** `Local State` profile baru hanya memiliki satu entri `profile.info_cache` yaitu `Default`, dan `last_used` serta `last_active_profiles` bernilai `Default`

#### Scenario: Key enkripsi cookie dipertahankan
- **WHEN** `Local State` sumber memiliki key `os_crypt`
- **THEN** `Local State` hasil import tetap memiliki key `os_crypt` yang sama sehingga cookie dapat didekripsi

#### Scenario: Launch memakai direktori terisolasi
- **WHEN** user meluncurkan profile
- **THEN** Chrome dijalankan dengan argumen `--user-data-dir=<data-dir>/profiles/<id>` sehingga profile lain tidak terlihat di menu profile Chrome

### Requirement: Root data dapat dikonfigurasi dengan --data-dir
Sistem SHALL menerima argumen CLI `--data-dir <path>` dan `--data-dir=<path>` sebagai root data aplikasi. Tanpa argumen tersebut, sistem SHALL memakai direktori data aplikasi default. Database metadata (`metadata.db`) dan folder `profiles/` SHALL dibuat di dalam root data bila belum ada.

#### Scenario: Argumen --data-dir dengan spasi
- **WHEN** aplikasi dijalankan dengan `--data-dir /tmp/swaloka-test`
- **THEN** `metadata.db` dan folder `profiles/` dibuat di `/tmp/swaloka-test`

#### Scenario: Argumen --data-dir dengan tanda sama dengan
- **WHEN** aplikasi dijalankan dengan `--data-dir=/tmp/swaloka-test`
- **THEN** root data yang dipakai adalah `/tmp/swaloka-test`

#### Scenario: Tanpa argumen
- **WHEN** aplikasi dijalankan tanpa `--data-dir`
- **THEN** root data yang dipakai adalah direktori data aplikasi default

### Requirement: Launch profile di Chrome
Sistem SHALL menjalankan executable Chrome sesuai platform dengan argumen `--user-data-dir=<direktori profile>` dan mencatat waktu launch terakhir pada profile. Bila executable Chrome tidak ditemukan atau direktori profile hilang, sistem SHALL mengembalikan error yang jelas.

#### Scenario: Launch berhasil
- **WHEN** user menekan aksi launch pada profile yang valid
- **THEN** proses Chrome dimulai dengan `--user-data-dir` profile tersebut dan `last_launched_at` profile diperbarui

#### Scenario: Chrome tidak ditemukan
- **WHEN** executable Chrome tidak tersedia di path yang dikenali
- **THEN** sistem mengembalikan pesan error dan tidak mengubah data profile

### Requirement: Hapus profile
Sistem SHALL menghapus profile beserta seluruh relasi metadata (label terpasang, item group terpasang, single key-value, kolom/baris/sel tabel) dan folder data profile di `<data-dir>/profiles/<id>`, setelah konfirmasi user di UI.

#### Scenario: Hapus profile beserta data
- **WHEN** user mengonfirmasi penghapusan profile
- **THEN** record profile dan relasinya terhapus dari database dan folder direktori profile terhapus dari disk

### Requirement: Membuat profile Chrome baru
Sistem SHALL mengizinkan user membuat profile Chrome baru tanpa import, dengan nama wajib dan email opsional. Pembuatan profile SHALL membuat direktori data terisolasi `<data-dir>/profiles/<id>/Default`, `Local State` minimal yang hanya berisi satu entri `Default` (nama dan email bila diisi), dan file `First Run`, lalu menyimpan metadata ke database dan menampilkan profile di daftar. Nama kosong SHALL ditolak.

#### Scenario: Membuat profile baru dengan nama dan email
- **WHEN** user mengisi nama `Kerja Baru` dan email `kerja@gmail.com` lalu membuat profile baru
- **THEN** profile baru tersimpan dengan nama dan email tersebut, direktori terisolasinya berisi folder `Default` dan `Local State` dengan satu entri `Default`, dan profile muncul di daftar

#### Scenario: Membuat profile baru tanpa email
- **WHEN** user membuat profile baru hanya dengan nama `Test`
- **THEN** profile tersimpan dengan email kosong dan tetap dapat diluncurkan dengan `--user-data-dir` terpisah

#### Scenario: Nama kosong ditolak
- **WHEN** user mencoba membuat profile baru dengan nama kosong atau spasi
- **THEN** sistem menolak dan tidak membuat direktori profile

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
