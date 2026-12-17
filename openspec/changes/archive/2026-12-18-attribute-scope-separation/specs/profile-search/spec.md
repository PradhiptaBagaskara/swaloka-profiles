# Spec Delta

## MODIFIED Requirements

### Requirement: Pencarian teks lintas metadata
Sistem SHALL menyediakan pencarian teks yang memecah query berdasarkan spasi menjadi token yang semuanya (AND) harus cocok secara substring case-insensitive pada salah satu dari: nama profile, email, nama atau nilai **Atribut Profil** (termasuk label dan tag), nama tabel custom, key baris tabel, nama kolom tabel, dan isi sel tabel custom. Nama Atribut Channel SHALL tidak dicocokkan dalam pencarian profile. Query kosong SHALL mengembalikan semua profile yang lolos filter aktif.

#### Scenario: Mencari berdasarkan email
- **WHEN** user mencari `example.com`
- **THEN** sistem menampilkan profile yang email-nya mengandung `example.com`

#### Scenario: Mencari berdasarkan key-value
- **WHEN** user mencari `08123` dan profile memiliki nilai atribut profile `08123`
- **THEN** profile tersebut muncul di hasil

#### Scenario: Mencari berdasarkan isi sel tabel
- **WHEN** user mencari `BCA` dan profile memiliki sel tabel custom bernilai `BCA`, atau mencari key baris `Utama`/nama tabel `Rekening`
- **THEN** profile yang cocok muncul di hasil

#### Scenario: Pencarian multi-token
- **WHEN** user mencari `user Shopee`
- **THEN** hanya profile yang cocok dengan token `user` DAN token `Shopee` yang ditampilkan

#### Scenario: Tidak ada hasil
- **WHEN** user mencari teks yang tidak cocok dengan profile mana pun
- **THEN** sistem menampilkan daftar kosong dengan state kosong yang jelas
