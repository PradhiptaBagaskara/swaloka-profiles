# Tasks

- [x] 1.1 Backend: kolom `scope` + migrasi inference atribut sumber opsi → channel; `list_kv_fields_for_scope`, filter scope profile di detail/facet/card/search; `create_kv_field_scoped`, `set_kv_field_scope`, validasi `set_profile_field_value` & `create_table_column` (sumber wajib Atribut Channel); update models/commands/lib; verifikasi `cargo test` dan `cargo check`.
- [x] 1.2 Frontend `types.ts` & `api.ts` (scope, list/create/set scope); halaman `/attributes`: tab Atribut Profil / Atribut Channel, modal scope, drawer scope selector + penyesuaian toggle/catatan/opsi; verifikasi `pnpm run check`.
- [x] 1.3 Frontend `/master-channel`: sumber opsi hanya Atribut Channel + copy; verifikasi `pnpm run check`.
- [x] 1.4 Update README (Atribut Profil vs Atribut Channel); jalankan `cargo test`, `cargo check`, `pnpm run check`, `pnpm run build`; validasi `openspec validate attribute-scope-separation --strict`, arsipkan change, verifikasi spec utama.
