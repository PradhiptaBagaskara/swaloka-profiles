# Proposal

## Why

Setelah pemakaian awal, struktur UI perlu dirapikan: label dan skema tabel custom seharusnya
definisi level aplikasi yang dikelola di halaman manajemen terpisah, bukan dibuat per
profile. Pengguna juga membutuhkan cara membuat profile Chrome baru tanpa import, pintasan
buka Chrome langsung dari daftar, halaman detail profile tersendiri, dan sidebar navigasi
yang bisa di-collapse seperti website.

## What Changes

- **BREAKING** (semantik data tabel): kolom tabel custom menjadi level aplikasi (satu skema
  kolom global untuk semua profile), sedangkan baris dan sel tetap milik masing-masing
  profile. Kolom dikelola di halaman manajemen tabel.
- Label dikelola di level aplikasi melalui halaman manajemen label (buat, ubah nama, hapus);
  profile hanya memasang/melepas label yang sudah ada.
- Menambahkan pembuatan profile Chrome baru (fresh dan terisolasi) tanpa import.
- Menambahkan tombol pintasan "Buka Chrome" pada setiap item daftar profile.
- Detail profile dipindahkan ke halaman terpisah `/profiles/[id]`.
- Navigasi samping menjadi sidebar collapsible dengan menu Profil, Grup, Label, dan Tabel.
- Menambahkan halaman manajemen `/groups`, `/labels`, dan `/table`.
- Migrasi data lama: kolom tabel per-profile digabung menjadi kolom global.

## Capabilities

### New Capabilities
- `profile-management-ui`: navigasi sidebar collapsible, daftar profile dengan pintasan buka Chrome, halaman detail profile terpisah, serta halaman manajemen label, grup, dan tabel.

### Modified Capabilities
- `chrome-profile-import`: menambahkan kemampuan membuat profile Chrome baru yang fresh dan terisolasi.
- `profile-organizing`: label dikelola di level aplikasi lewat halaman manajemen; profile hanya memasang/melepas label yang ada.
- `profile-custom-data`: kolom tabel custom menjadi level aplikasi dan dikelola di halaman manajemen; baris dan sel tetap per profile.

## Impact

- Skema SQLite: tabel baru `table_columns`; `profile_table_cells.column_id` mengarah ke
  `table_columns`; migrasi otomatis dari `profile_table_columns` lama.
- Command Tauri baru/berubah: `create_profile`, `create_label`, `rename_label`,
  `delete_label`, `set_profile_labels`, `list_table_columns`, `create_table_column`; command
  kolom per-profile lama diganti.
- Frontend SvelteKit: routing multi-halaman (`/`, `/profiles/[id]`, `/groups`, `/labels`,
  `/table`), layout dengan sidebar collapsible, toast global, dan komponen modal baru.
