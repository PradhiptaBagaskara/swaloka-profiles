# Design

## Context

Atribut global saat ini semuanya ber-scope implisit `profile` sekaligus menjadi sumber opsi
kolom Master Channel. Perlu scope eksplisit `profile` vs `channel` agar opsi channel tidak
mencemari detail profile, sementara UI/UX halaman Atribut tetap sama untuk keduanya.

## Decisions

### Backend
- `kv_fields.scope TEXT NOT NULL DEFAULT 'profile'`; migrasi di
  `ensure_kv_fields_builtin_column` (kini return `bool` apakah kolom scope baru ditambahkan).
- Jika scope baru ditambahkan, jalankan `migrate_channel_scope_from_table_columns`:
  pindahkan atribut non-bawaan yang id-nya ada di `custom_table_columns.options_source_field_id`
  menjadi `scope='channel'`, `show_in_filter=0`, `show_in_card=0`.
- Seed field bawaan tetap `profile` (`ensure_single_custom_table`/seed tidak berubah; default
  kolom `scope='profile'`).
- `list_kv_fields_for_scope(conn, Option<&str>)`; `list_kv_fields(conn)` = semua (untuk halaman
  Atribut); `fields_for_profile` & `list_filter_facets` memakai `Some("profile")`.
- `card_fields_for_profile`: tambah `kf.scope = 'profile'`.
- `list_profiles` search: subquery `kv_fields` tambah `kf.scope = 'profile'`.
- `create_kv_field_scoped(conn, name, field_type, scope)`:
  scope valid `profile|channel`; untuk `channel`: `show_in_filter=false`, `show_in_card=false`;
  untuk `profile`: `show_in_filter = matches!(type option|multioption|tags|label)`, card false.
  Wrapper `create_kv_field` tetap default profile.
- `set_kv_field_scope(conn,id,scope)`: validasi scope; tolak ubah scope untuk builtin (`builtin_key`
  tidak null dan scope != profile); set scope; jika `channel` matikan `show_in_filter`/`show_in_card`.
- `set_profile_field_value`: tolak jika field scope != profile ("Atribut channel tidak dapat
  diisi di profile").
- `create_table_column`: validasi sumber opsi harus `scope='channel'` dan field_type ∈
  option/multioption/label; pesan error menyebut Atribut Channel.
- Commands: `list_filter_fields(scope: Option<String>)`, `create_filter_field(name, field_type,
  scope: Option<String>)`, `set_filter_field_scope(id, scope)`; daftarkan di `lib.rs`.
- Models: `KvField.scope: String`.

### Frontend
- `types.ts`: `AttributeScope = "profile" | "channel"`, `KvField.scope`.
- `api.ts`: `listFilterFields(scope?: AttributeScope)`, `createFilterField(name, fieldType,
  scope)`, `setFilterFieldScope(id, scope)`.
- `/attributes` page:
  - State `scopeTab: AttributeScope = "profile"`.
  - Tab/segmen di kartu kiri: `Atribut Profil` | `Atribut Channel`.
  - `filteredFields` berdasarkan search semua fields; `tabFields` filter sesuai scopeTab;
    `builtinFields` & `customFields`; heading: tab Profil: `Bawaan` + `Atribut Profil Buatan
    Saya`; tab Channel: `Atribut Channel`.
  - Modal buat atribut: tambah state `newScope` (default scopeTab); pilihan scope Profil/Channel;
    submit `createFilterField(name, newType, newScope)`; setelah sukses `scopeTab = newScope`.
  - Item list: flags Filter/Kartu hanya untuk scope profile (channel flag false).
  - AttributeDrawer:
    - Tampilkan scope badge/label.
    - Untuk non-bawaan: kontrol pilih scope `Profil`/`Channel` (segmented buttons) →
      `setFilterFieldScope`, reload, toast; untuk builtin tampil "Bawaan · Profil".
    - Toggle showInFilter/showInCard hanya jika `field.scope === "profile"`; jika channel
      tampil catatan: "Atribut Channel tidak tampil di detail/filter/kartu profil; dipakai
      sebagai sumber opsi kolom Master Channel."
    - Jumlah profil pada opsi hanya ditampilkan untuk scope profile (channel tidak punya nilai
      profil).
    - Rename/delete/options massal tetap sama untuk kedua scope (builtin tetap tidak bisa hapus).
- `/master-channel` page: load `api.listFilterFields("channel")` untuk `sourceFields`;
  copy sumber opsi = Atribut Channel; hint bila belum ada.
- README update (dua scope atribut, perilaku, sumber opsi Master Channel).

### Test backend
- Unit test baru `attribute_scopes_separate_profile_and_channel`:
  - builtins scope profile; create profile & channel attrs; scopes benar; show flags channel
    false; get_profile fields tidak memuat channel attrs; set_profile_field_value channel attr
    error; set_kv_field_scope pindah non-builtin & tolak builtin; create_table_column hanya
    terima channel source (tolak profile source); search "Status Channel" tidak cocok via attr
    name tetapi sel tabel tetap searchable.
- Test migrasi inference scope: simulasi DB dengan `kv_fields` tanpa kolom scope (atau drop
  kolom scope) + table column mereferensikan atribut non-bawaan → init_schema → atribut
  berpindah channel, builtins/lainnya profile.
- Update test yang memakai atribut sebagai sumber kolom tabel: buat dengan scope channel
  (`create_kv_field_scoped`), termasuk atribut label channel pengganti builtin Label.
