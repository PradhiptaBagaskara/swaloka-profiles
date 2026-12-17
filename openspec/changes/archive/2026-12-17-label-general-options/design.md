# Design

## Context

Melanjutkan `merge-kv-into-filter`: field key-value bertipe = filter; tipe `label` saat ini
diperlakukan seperti `tags` (comma-separated bebas). Change ini mengubah `label` menjadi opsi
umum seperti `multioption`: opsi dibuat/dikelola di `/filters`, lalu dipilih per profile.

## Goals / Non-Goals

**Goals:**
- Tipe `label` memiliki opsi terdefinisi yang dikelola di halaman `/filters`.
- Nilai label per profile = pilihan banyak dari opsi label (disimpan JSON array nama kanonik).
- Facet/filter label memakai opsi terdefinisi seperti multioption.
- Migrasi data label lama (comma-separated) menjadi JSON array + membuat opsi dari nilai lama.

**Non-Goals:**
- Mengubah `tags` (tetap teks bebas comma-separated).
- Menggabungkan label lintas field (label tetap field `Label` bawaan dengan opsinya).

## Decisions

### Backend
- `create_kv_field_option`: izinkan `field_type` ∈ {`option`, `multioption`, `label`}.
- `set_profile_field_value` cabang `"label"`: terima JSON array string (atau fallback teks
  dipisah koma), validasi tiap nama terhadap `kv_field_options` field tersebut
  (case-insensitive), dedupe, simpan JSON array nama kanonik; kosong → hapus nilai.
- `delete_kv_field_option`: cleanup nilai untuk field tipe `label` sama seperti `multioption`
  (parse JSON array, buang elemen nama opsi, hapus baris bila kosong).
- `list_filter_facets`: `label` diperlakukan seperti `option`/`multioption` (semua opsi
  terdefinisi dengan jumlah profile; nilai JSON array diparse per profile).
- `list_profiles` filter: `label` memakai pencocokan JSON array (`LIKE '%"value"%'`) seperti
  `multioption`; `tags` tetap pencocokan utuh comma-separated.
- Migrasi `migrate_label_field_values(conn)` dijalankan setelah seed field bawaan:
  - Untuk setiap field `field_type = 'label'`: baca nilai per profile; parse sebagai JSON
    array jika bisa, jika tidak split koma; trim, dedupe case-insensitive; untuk tiap nama
    pastikan ada opsi di `kv_field_options` (buat bila belum ada); simpan ulang sebagai JSON
    array (hapus nilai bila kosong).
- `create_kv_field_option` validasi tipe; `delete_kv_field` builtin tetap ditolak.

### Frontend
- `FieldCard.svelte`: tampilkan kelola opsi untuk tipe `option`, `multioption`, dan `label`.
- Halaman detail `/profiles/[id]`: cabang `label` merender chips pilihan dari `field.options`
  (toggle memilih/melepas; menyimpan JSON array via `set_profile_field_value`), sama seperti
  `multioption`; bila opsi kosong tampil hint ke `/filters`. `tags` tetap input tag bebas.
- Copy halaman `/filters` dan README diperbarui: label dibuat di base menu, diterapkan di
  profile.

### Test
- `create_kv_field_option` untuk field `label` berhasil.
- `set_profile_field_value` label: validasi opsi (tolak unknown), dedupe, kosong menghapus.
- Facet label: opsi terdefinisi dengan count (termasuk 0).
- Filter label: memilih opsi menampilkan profile yang memilih label tersebut.
- Delete opsi label membersihkan nilai profile.
- Migrasi nilai label lama comma-separated → JSON array + opsi dibuat.

## Risks / Trade-offs

- [Nilai label lama comma-separated] → dimigrasi otomatis jadi JSON array; label unik yang
  pernah dipakai menjadi opsi.
- [Label yang dihapus opsinya] → nilai di semua profile dibersihkan (sama seperti multioption).

## Migration Plan

Berjalan otomatis di `db::init_schema` setelah seeding field bawaan; idempoten.
