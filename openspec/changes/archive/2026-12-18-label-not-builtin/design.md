# Design

## Backend

- `BUILTIN_FIELDS` menjadi 2 entri: `pengelola` (`Pengelola`, `multioption`, scope
  `profile`) dan `channel_name` (`Nama Channel`, `str`, scope `channel`). Seed tidak lagi
  membuat `Label`.
- Tambah `clear_label_builtin_flag(conn)`:
  `UPDATE kv_fields SET builtin_key = NULL WHERE builtin_key = 'label'`.
  Dipanggil di `init_schema` setelah `seed_builtin_fields`, idempoten; atribut `Label`,
  opsi, dan `profile_field_values` yang sudah ada tidak disentuh.
- Karena `builtin_key` sudah NULL, atribut `Label` lama otomatis non-bawaan: dapat
  di-rename, dipindah scope (`set_kv_field_scope` hanya menolak scope untuk builtin), dan
  dihapus (`delete_kv_field` hanya menolak builtin).
- `seed_builtin_fields` normalisasi scope builtin tetap: `channel_name` → `channel`, lainnya
  (Pengelola) → `profile`; label tidak lagi termasuk.
- `migrate_channel_scope_from_table_columns` / migrasi legacy tetap mempertahankan atribut
  `Label` yang dirujuk sebagai sumber opsi; bila kolom legacy memakai sumber `Label` profile,
  migrasi Master Channel sudah membuat clone `Label (Channel)` sesuai aturan sebelumnya.
- Test backend:
  - `insert_sample` membuat atribut `Label` manual (`create_kv_field(..., "Label", "label")`).
  - Test builtin: hanya `Pengelola` & `Nama Channel` yang builtin; `Label` tidak ada di DB
    baru; `Label` manual non-builtin dapat dikelola dan dihapus.
  - Test migrasi Label: DB dengan baris `kv_fields` `Label` + `builtin_key='label'` + opsi +
    nilai profile → `init_schema` → `is_builtin == false`, opsi/nilai tetap, `delete_kv_field`
    berhasil.
  - Sesuaikan assertion jumlah field profile (hilangnya builtin Label): detail kosong
    `fields.len()==1`; typed test `10 → 9`; legacy schema `5 → 4`; previous filter `4 → 3`;
    channel rows test `2 → 1`.
  - Test `Label` bawaan lama di `show_in_filter_controls` dan `show_in_card_fields...` dan
    `migrates_label_values...`: buat atribut `Label` manual lebih dulu agar skenario sama.
  - `migrates_legacy_schema...` tidak lagi mengharapkan field Label bawaan.
  - `attribute_scopes_separate_profile_and_channel`: gunakan `Pengelola` sebagai contoh
    atribut bawaan profil yang menolak pindah scope (bukan Label).

## Frontend

- Copy halaman `/attributes` subtitle: atribut bawaan yang disebut hanya `Pengelola` dan
  `Nama Channel`.
- Drawer sudah generik: atribut builtin `Pengelola`/`Nama Channel` tetap non-deletable dan
  scope terkunci; `Label` non-builtin otomatis mendapat tombol hapus dan scope switcher.
- README: daftar atribut bawaan hanya `Pengelola` dan `Nama Channel`; catatan migrasi bahwa
  `Label` lama dipertahankan sebagai atribut non-bawaan.
