# Design

## Context

Melanjutkan `filter-management-master-detail`: atribut memiliki `showInFilter`; sekarang
menambah `showInCard` agar nilai atribut dapat tampil di kartu profil daftar profile.
Backend `list_profiles` mengembalikan `ProfileSummary`; kartu profil saat ini hanya
menampilkan nama + email.

## Decisions

### Backend
- Kolom `kv_fields.show_in_card INTEGER NOT NULL DEFAULT 0`; migrasi menambah kolom jika
  belum ada (default 0 untuk semua field lama dan baru).
- `create_kv_field` menyertakan `show_in_card = 0`; seed field bawaan otomatis 0.
- Model:
  - `KvField.show_in_card: bool`.
  - `ProfileCardField { field_id, name, field_type, value }`.
  - `ProfileSummary.card_fields: Vec<ProfileCardField>`.
- `card_fields_for_profile(conn, profile_id)`:
  - Query `kv_fields JOIN profile_field_values` di mana `show_in_card = 1` dan
    `value <> ''`, urut bawaan dulu lalu posisi.
  - Format nilai: `multioption`/`label` → parse JSON array string lalu `join(", ")`; tipe
    lain → nilai mentah (termasuk `tags` yang sudah comma-separated). Bila hasil kosong →
    lewati.
- `summary_from_row(conn, row)` menjadi fallible dan memuat `card_fields`.
- Fungsi `set_kv_field_show_in_card(conn, id, bool)`; command
  `set_filter_field_show_in_card(id, show_in_card)`.

### Frontend
- `types.ts`: `KvField.showInCard`, `ProfileCardField`, `ProfileSummary.cardFields`.
- `api.ts`: `setFilterFieldShowInCard(id, showInCard)`.
- `AttributeDrawer.svelte`: tambah toggle switch `Tampilkan di kartu profil` (mirip
  `showInFilter`) dengan deskripsi; fungsi `toggleShowInCard`.
- `/attributes` daftar kiri: tampilkan penanda kecil `Filter` dan `Kartu` yang aktif (CSS
  `.mini-flag`) agar status cepat terlihat.
- `ProfileList.svelte`: di bawah nama/email tampilkan `.chips` berisi chip
  `card-attr-chip` (`Nama` + `nilai`) dari `profile.cardFields`; nilai panjang di-truncate
  dengan ellipsis dan `title` lengkap.
- CSS untuk `.card-attr-chip`, `.mini-flag`.

### Test
- `show_in_card` default false; set true; `list_profiles`/`get_profile_summary` mengembalikan
  `card_fields` terformat (multioption/label joined, tags/teks/opsi mentah); nilai kosong
  dilewati; toggle off menghapus dari kartu; id tidak ada error; migrasi menambah kolom.

## Risks / Trade-offs

- [Kartu profil penuh jika banyak atribut aktif] → chip wrap dan nilai di-truncate; user dapat
  menonaktifkan `showInCard` per atribut.
- [Query N+1 `card_fields` per profile] → data lokal kecil; tetap sederhana.
