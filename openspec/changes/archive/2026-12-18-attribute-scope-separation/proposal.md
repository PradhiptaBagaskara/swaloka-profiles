# Proposal

## Why

Kebutuhan opsi untuk kolom Master Channel (mis. Status Channel) saat ini memaksa user membuat
atribut global yang juga muncul di detail profile — padahal nilainya tidak relevan untuk
profile. Atribut perlu dipisahkan scope-nya: Atribut Profil dan Atribut Channel.

## What Changes

- Menambahkan `scope` pada atribut: `profile` (default) dan `channel`.
  - **Atribut Profil**: tampil di detail profile, popover filter, kartu profile (`showInFilter`/
    `showInCard`), dan pencarian profile.
  - **Atribut Channel**: tidak pernah tampil di detail profile, filter, kartu, atau pencarian
    profile; dipakai sebagai **sumber opsi** kolom Master Channel bertipe `option`/`multioption`/
    `label`. `showInFilter`/`showInCard` diabaikan/nonaktif untuk atribut channel.
- Field bawaan `Pengelola` dan `Label` tetap Atribut Profil (tidak dapat dihapus).
- Halaman `/attributes` mendapat tab/segmen **Atribut Profil** dan **Atribut Channel** dengan
  UI/UX yang sama (master-detail + drawer kanan, pencarian, kelola opsi massal, rename, hapus);
  pembuatan atribut memilih scope (default tab aktif); scope atribut non-bawaan dapat dipindah
  di drawer.
- Kolom Master Channel bertipe opsi/label wajib memilih sumber opsi dari **Atribut Channel**
  (atribut profile ditolak).
- Migrasi: atribut non-bawaan yang sudah dipakai sebagai sumber opsi kolom Master Channel
  otomatis dipindahkan ke scope `channel` (dan flag filter/kartu dimatikan). Atribut lain
  tetap `profile`.

## Capabilities

### New Capabilities
- (tidak ada)

### Modified Capabilities
- `profile-custom-data`: atribut memiliki scope `profile`/`channel`; sumber opsi kolom Master
  Channel hanya dari Atribut Channel.
- `profile-search`: pencarian profile hanya mencocokkan Atribut Profil (nama/nilai), tidak
  dengan Atribut Channel.
- `profile-management-ui`: halaman `/attributes` memiliki tab scope Profil/Channel dengan UX
  sama; Master Channel memilih sumber opsi dari Atribut Channel.

## Impact

- Backend: kolom `kv_fields.scope` + migrasi inference dari `custom_table_columns`; query
  profile (detail, facet, card, search) memfilter `scope = 'profile'`; command
  `list_filter_fields(scope?)`, `create_filter_field(..., scope)`, `set_filter_field_scope`;
  validasi sumber opsi `create_table_column` hanya scope channel.
- Frontend: tipe/API scope; halaman `/attributes` tabs + scope selector di drawer + modal;
  halaman `/master-channel` memuat sumber opsi scope channel; README.
