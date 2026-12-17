# Design

## Context

Melanjutkan `filters-and-typed-fields`: field key-value global sudah mendukung `str`,
`angka`, `date`, `datetime`, `option`, `multioption`, dengan nilai per profile di
`profile_field_values`. Change ini menambah tipe `tags`.

## Goals / Non-Goals

**Goals:**
- Tipe `tags` tersimpan comma-separated ternormalisasi.
- UI input tag seperti komponen tag umum (chip + input inline, tambah via koma/Enter, hapus ×).

**Non-Goals:**
- Opsi/pilihan predefined untuk tags (tags bebas).
- Rename tag dari chip langsung (hapus lalu tambah).

## Decisions

- **Penyimpanan**: nilai tipe `tags` adalah string comma-separated di
  `profile_field_values.value`, mis. `promo, vip`.
- **Validasi backend** (`db::set_profile_field_value`, cabang `tags`): split dengan `,`, trim
  tiap bagian, buang kosong, dedupe case-insensitive (mempertahankan kapitalisasi kemunculan
  pertama), lalu join `", "`. Jika hasil kosong → hapus nilai.
- **Pencarian**: tidak berubah; pencarian teks `LIKE` pada `profile_field_values.value` sudah
  mencocokkan nama tag.
- **Frontend**: `KvFieldType` ditambah `"tags"`; label `FIELD_TYPE_LABELS.tags = "Tags"`.
  Halaman `/fields` otomatis menampilkan opsi tipe `tags` pada select (tanpa opsi predefined).
  Di `/profiles/[id]`, field `tags` dirender sebagai container chip + input inline:
  - `parseTags(value)` = split koma + trim + filter kosong.
  - Event `oninput`: bila input mengandung koma, ambil bagian sebelum koma terakhir sebagai
    tag siap tambah, sisanya tetap di input.
  - `Enter` menambah tag dari input; `Backspace` saat input kosong menghapus tag terakhir.
  - Klik `×` pada chip menghapus tag.
  - Simpan dengan `set_profile_field_value(profileId, field.id, tags.join(", "))` lalu reload.

## Risks / Trade-offs

- [Tag mengandung koma] → tidak didukung karena format comma-separated; perilaku normal
  komponen tag (koma = pemisah).
- [Duplikat kapitalisasi berbeda] → dedupe case-insensitive, kapitalisasi pertama dipakai.

## Migration Plan

Tidak ada migrasi data; fitur baru aditif.
