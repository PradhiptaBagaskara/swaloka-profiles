# Spec Delta

## ADDED Requirements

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
