# Tasks

- [x] 1.1 Backend: hapus `label` dari `BUILTIN_FIELDS`; tambah migrasi pembersihan `builtin_key='label'` di `init_schema`; update test backend yang bergantung pada Label bawaan + tambah test Label non-bawaan & migrasi; jalankan `cargo test`.
- [x] 1.2 Frontend & README: perbarui copy atribut bawaan di halaman Atribut dan README; jalankan `pnpm run check` & `pnpm run build`.
- [x] 1.3 Validasi `openspec validate label-not-builtin --strict`, arsipkan change, cek spec utama.
