# Tasks

- [x] 1.1 Backend skema channel_rows/channel_row_values, builtin Nama Channel, hapus custom table & command lama, migrasi legacy Master Channel, channel row/cell commands, option cleanup, facet & filter & search profile+channel; update model/commands/lib.
- [x] 1.2 Test backend: perbarui test custom table → channel, tambah test filter channel (row detail semantics lewat facet & profile list), search channel, migrasi legacy; `cargo test && cargo check`.
- [x] 1.3 Frontend types/api, TableCellEditor, helper channelTableFilter, FilterPopover scope badge/countUnit/manageHref; detail profile tabel channel + filter baris + search + pill; hapus route Master Channel & sidebar item; halaman Atribut channel builtin Nama Channel + filter toggle + copy; `pnpm run check`.
- [x] 1.4 Update README; verifikasi `cargo test`, `cargo check`, `pnpm run check`, `pnpm run build`; validasi `openspec validate channel-attributes-table --strict`, arsipkan change, cek spec utama.
