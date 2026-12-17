# Tasks

- [x] 1.1 Backend: `ensure_single_custom_table` + default `Master Channel`, `get_custom_table`, hapus command list/create/delete tabel, `ProfileDetail.table` tunggal, `add_table_row` default `Key N`; update test & migrasi; verifikasi `cargo test` dan `cargo check`.
- [x] 1.2 Frontend `/master-channel` + `TableAdminCard`: satu tabel tetap (rename + kolom CRUD), hapus modal/create/delete/layout; update `types.ts` & `api.ts`; verifikasi `pnpm run check`.
- [x] 1.3 Frontend detail profile: render satu tabel horizontal (kolom di atas, `Nama Channel` di kiri, baris ke bawah), tambah input pencarian tabel (key kiri + nilai sel) dengan count/empty state; CSS row-key col; verifikasi `pnpm run check` dan `pnpm run build`.
- [x] 1.4 Update README (tabel tunggal tetap, layout horizontal key kiri nama channel, baris ke bawah, search tabel); jalankan `cargo test`, `cargo check`, `pnpm run check`, `pnpm run build`; validasi `openspec validate single-fixed-table --strict`, arsipkan change, verifikasi spec utama.
