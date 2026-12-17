# Design

## Context

Change ini melanjutkan implementasi `chrome-profile-manager` (sudah diarsipkan). Kode saat
ini: backend Rust (`db.rs`, `chrome.rs`, `commands.rs`), frontend SvelteKit SPA satu halaman
(`src/routes/+page.svelte` + komponen di `src/lib/components/`). Motivasi ada di
`proposal.md`; perilaku yang diwajibkan ada di delta `specs/`.

## Goals / Non-Goals

**Goals:**
- Label dan kolom tabel custom menjadi definisi level aplikasi yang dikelola di halaman
  manajemen terpisah.
- Mendukung pembuatan profile baru fresh yang terisolasi tanpa import.
- Routing multi-halaman SvelteKit dengan sidebar collapsible dan halaman detail profile.
- Migrasi otomatis database lama (kolom tabel per-profile → kolom global).

**Non-Goals:**
- Rename group/item (tetap create/delete seperti sebelumnya).
- Sinkronisasi otomatis email profile baru setelah login di Chrome.
- Reorder manual kolom tabel.
- Multi-tabel bernama (tetap satu tabel global).

## Decisions

### Routing & layout multi-halaman
- SvelteKit SSR false; rute:
  - `/` daftar profil + pencarian/filter + tombol Import/Profil Baru + modal.
  - `/profiles/[id]` halaman detail profil.
  - `/groups` manajemen group/item.
  - `/labels` manajemen label.
  - `/table` manajemen kolom tabel global.
- `+layout.svelte` merender `Sidebar` (collapsible, state disimpan di `localStorage`)
  + konten halaman + toast global.
- Navigasi memakai `<a href>` SvelteKit; halaman aktif dideteksi dari `page.url.pathname`.
- Toast global via modul runes `src/lib/toast.svelte.ts` (`$state` dalam `.svelte.ts`).
- Filter label/group-item dipindah dari sidebar ke halaman daftar profil (panel filter).

### Kolom tabel global
- Tabel baru `table_columns(id, name TEXT NOT NULL COLLATE NOCASE UNIQUE, position)`.
- `profile_table_rows` tetap per profile; `profile_table_cells(row_id, column_id, value)`
  dengan `column_id` FK ke `table_columns(id) ON DELETE CASCADE`.
- `create_table_column`/`rename_table_column`/`delete_table_column` global; validasi nama
  kosong dan duplikat case-insensitive.
- `get_profile` mengembalikan matriks penuh `rows × global columns`.
- `set_table_cell` memvalidasi baris dan kolom ada (tanpa cek pemilik kolom karena global).
- Hapus profile cascade menghapus baris & sel miliknya; kolom global tetap.

### Migrasi database lama
- `init_schema` menjalankan `PRAGMA foreign_keys = ON`, lalu mendeteksi keberadaan tabel lama
  `profile_table_columns` (dan belum ada `table_columns`).
- Jika ada: rename `profile_table_cells` → `legacy_profile_table_cells` dan
  `profile_table_columns` → `legacy_profile_table_columns`; buat `table_columns` dan
  `profile_table_cells` baru.
- Untuk tiap kolom lama, buat/pakai kolom global dengan nama sama (case-insensitive) dan
  catat mapping id lama → id baru; salin sel dengan `INSERT OR REPLACE ... SELECT` sesuai
  mapping; lalu drop tabel legacy (cells dulu).
- Setelah migrasi, jalankan `CREATE TABLE IF NOT EXISTS` untuk seluruh skema baru
  (idempoten).

### Label level aplikasi
- Tabel `labels` & `profile_labels` tidak berubah.
- Query/command baru: `create_label(name)`, `rename_label(id, name)`, `delete_label(id)`
  (cascade melepas dari profile), `set_profile_labels(profile_id, label_ids)` (replace
  assignment, validasi id ada).
- Command lama `add_profile_label`/`remove_profile_label` dihapus dari backend & API frontend.
- Halaman detail profile menampilkan semua label sebagai chip toggle; pembuatan label hanya
  di `/labels`.

### Pembuatan profile baru
- Fungsi backend `chrome::create_profile(db, profiles_root, name, email) -> ProfileSummary`:
  - Validasi nama tidak kosong; email optional di-trim.
  - id UUID; buat `<profiles_root>/<id>/Default`.
  - Tulis `Local State` via `build_local_state(None, "Default", name, email)` (info_cache
    hanya `Default`) dan file `First Run`.
  - Insert DB (`source_dir` NULL, `data_dir` = `profiles/<id>`), kembalikan summary.
  - Bila insert gagal, hapus folder yang sudah dibuat.
- Command `create_profile(name, email: Option<String>) -> ProfileSummary`.
- Frontend: tombol `+ Profil Baru` di halaman daftar membuka `CreateProfileModal`
  (nama wajib, email opsional); setelah dibuat, refresh daftar dan arahkan ke detail profile.

### Pintasan buka Chrome di daftar
- Kartu profile dipecah menjadi area link (`<a href="/profiles/<id>">`) dan tombol aksi
  terpisah (sibling, bukan nested) `Buka Chrome`.
- Halaman daftar menyimpan `launchingId`; memanggil `launch_profile`, toast sukses/error,
  lalu refresh daftar untuk memperbarui `last_launched_at`.
- Halaman detail juga menyediakan tombol buka Chrome & hapus.

### Komponen frontend
- `Sidebar.svelte`: brand, tombol collapse, nav item dengan ikon SVG inline + label/tooltip,
  footer info data dir (diambil layout via `get_app_info`).
- `ProfileList.svelte`: kartu dengan anchor detail + tombol pintasan buka.
- `ImportModal.svelte`: tidak berubah alur, dipakai halaman daftar.
- `CreateProfileModal.svelte`: form nama/email.
- Halaman detail: `ProfileDetail` logic dipindah ke `routes/profiles/[id]/+page.svelte`
  (atau komponen `ProfileDetailView.svelte`); kolom tabel read-only (tanpa tombol edit/hapus)
  dengan tautan `Kelola tabel`; label berupa toggle chip dari daftar label global + tautan
  `Kelola label`; group chips + tautan `Kelola grup`; KV tetap CRUD.
- Halaman manajemen: `/labels`, `/groups`, `/table` masing-masing memuat data dari API,
  form tambah, aksi edit/hapus dengan konfirmasi, dan refresh setelah mutasi.

### Perubahan kontrak command
- Baru: `create_profile`, `create_label`, `rename_label`, `delete_label`,
  `set_profile_labels`, `list_table_columns`, `create_table_column`.
- Dihapus: `add_profile_label`, `remove_profile_label`, `add_table_column(profileId, name)`.
- Tetap: `rename_table_column`, `delete_table_column`, `add_table_row`, `delete_table_row`,
  `set_table_cell`, command group dan KV.

## Risks / Trade-offs

- [Migrasi kolom lama dengan nama sama di beberapa profile] → digabung menjadi satu kolom
  global; sel dipetakan dengan `INSERT OR REPLACE`; nama kolom unik case-insensitive.
- [Data sel lama yang menunjuk kolom lama] → mapping id lama→baru sebelum drop tabel legacy;
  drop legacy cells sebelum legacy columns agar cascade tidak menghapus data baru.
- [Halaman detail di-refresh manual setelah mutasi] → panggil reload detail + metadata
  sidebar/management terkait; operasi lokal cepat.
- [Collapse state di localStorage] → SSR dimatikan (`ssr=false`), baca di `onMount`.
- [Profile baru belum punya email setelah login Chrome] → email bisa diisi saat pembuatan;
  dapat dikembangkan nanti tanpa mengubah spec.

## Migration Plan

Migrasi skema berjalan otomatis di `db::init_schema` saat aplikasi start. Tidak ada migrasi
frontend/data eksternal. Rollback: hapus data root (default / `--data-dir`).
