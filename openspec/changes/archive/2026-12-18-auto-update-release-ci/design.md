# Design

## Auto update

- Rust: tambah `tauri-plugin-process = "2"` dan `tauri-plugin-updater = "2"` di
  `src-tauri/Cargo.toml`; register `.plugin(tauri_plugin_process::init())` dan
  `.plugin(tauri_plugin_updater::Builder::new().build())` di `lib.rs`.
- Capability `default.json`: tambah `updater:default` dan `process:default`.
- `tauri.conf.json`: `version: "../package.json"`, `bundle.createUpdaterArtifacts: true`,
  `bundle.macOS.signingIdentity: "-"`, `plugins.updater.pubkey` (sama referensi), endpoint
  `https://github.com/PradhiptaBagaskara/swaloka-profiles/releases/latest/download/latest.json`,
  `windows.installMode: "passive"`; window label `main`.
- Frontend:
  - `src/lib/updater.ts` mengikuti referensi (`checkUpdate`, `installUpdate` via
    `@tauri-apps/plugin-updater` + `relaunch` dari `@tauri-apps/plugin-process`, progres
    persen, skip relaunch di Windows).
  - `src/lib/updateStore.svelte.ts`: state `available/open/checking/installing/percent/error`;
    `check(manual)` auto-senyap vs toast manual (pakai `showToast` aplikasi); `install()`.
  - `src/lib/components/UpdateDialog.svelte`: dialog modal gaya aplikasi (versi, catatan rilis
    `<pre>`, progress bar, error, tombol Nanti/Perbarui/Coba lagi; Escape/klik backdrop saat
    tidak installing).
  - `+layout.svelte`: memanggil `update.check()` otomatis di `onMount` dan merender
    `<UpdateDialog />`.
  - `Sidebar.svelte`: menampilkan versi dari `getVersion()` dan tombol `Cek pembaruan` yang
    memanggil `update.check(true)`.
- CSS: tambah `.update-notes`, `.update-progress*`, `.footer-version`, `.sidebar-update-btn`.

## CI & Release

- Salin persis workflow referensi:
  - `build-linux.yml`: ubuntu-22.04, pnpm 10, Node 22, deps webkit/rpm, build `pnpm tauri
    build`, upload deb/rpm/AppImage + sig.
  - `build-macos.yml`: matrix arm64 (aarch64-apple-darwin) + x64 (x86_64-apple-darwin),
    rename `.app.tar.gz` + `.sig` dengan suffix arch, upload dmg + updater.
  - `build-windows.yml`: windows-latest, upload msi + nsis setup + sig.
  - `release.yml`: Release Please action v4 → detect output → build jobs → download artifacts →
    strip `_<version>` dari nama file → `node scripts/latest-json.mjs` → `gh release upload`.
    Nama artifact disesuaikan menjadi `swaloka-profiles-*`.
- `release-please-config.json` sama referensi; `.release-please-manifest.json` berisi
  `{ ".": "0.1.0" }`; `src-tauri/Cargo.toml` versi diberi `# x-release-please-version`.
- `scripts/latest-json.mjs` sama referensi (notes default `Swaloka Profiles`), memetakan
  `darwin-aarch64`, `darwin-x86_64`, `windows-x86_64`, `linux-x86_64`; nama URL memakai
  normalisasi aset GitHub (spasi/karakter khusus → titik).
- `src-tauri/.cargo/config.toml` crt-static Windows sama referensi.
- `package.json`: tambah `@tauri-apps/plugin-process` ^2.4.0 dan
  `@tauri-apps/plugin-updater` ^2.14.0; lockfile di-upgrade ke pnpm 10 (lockfileVersion 9).
- `README.md` diganti versi pendek dengan tabel tombol download latest sesuai pola referensi,
  nama aset `Swaloka.Profiles_*` di repo `PradhiptaBagaskara/swaloka-profiles`.

## Verifikasi

- `cargo check`, `cargo test` (27), `pnpm run check`, `pnpm run build`.
- Uji `scripts/latest-json.mjs` dengan simulasi artifact berspasi untuk 4 platform.
- Secrets repo yang diperlukan: `TAURI_SIGNING_PRIVATE_KEY`,
  `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (sama referensi).
