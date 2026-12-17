# Proposal

## Why

Aplikasi perlu rilis otomatis lintas platform (Windows, macOS Apple Silicon/Intel, Linux) dan
pembaruan dari dalam aplikasi. Project referensi `swaloka-ez-loop` sudah memiliki alur
Release Please + workflow Tauri build + manifest `latest.json` + plugin updater; alur yang
sama dipakai di sini dengan nama produk `Swaloka Profiles` dan repository `swaloka-profiles`.

## What Changes

- **Auto update in-app**: plugin `tauri-plugin-updater` + `tauri-plugin-process`; pengecekan
  otomatis saat aplikasi dibuka (diam-diam, error diabaikan di mode dev), tombol
  `Cek pembaruan` manual di sidebar dengan toast, dialog pembaruan (versi, catatan rilis,
  progres unduh, error, tombol Nanti/Perbarui/Coba lagi), unduh+pasang lalu relaunch di
  non-Windows. Konfigurasi updater memakai endpoint
  `https://github.com/PradhiptaBagaskara/swaloka-profiles/releases/latest/download/latest.json`
  dan pubkey signing yang sama dengan referensi.
- **GitHub Actions**: reusable workflow `build-linux.yml`, `build-macos.yml`,
  `build-windows.yml`, dan `release.yml` berbasis Release Please + publish rilis; `pnpm@10`,
  `TAURI_SIGNING_PRIVATE_KEY`/password dari secrets, artifact updater `.sig`, `latest.json`.
- **Release Please**: `release-please-config.json` + `.release-please-manifest.json`; versi
  `package.json` dinaikkan, `src-tauri/Cargo.toml` ikut lewat extra-files (announcement
  `x-release-please-version`), `tauri.conf.json` memakai `version: "../package.json"`.
- **Build config**: `bundle.createUpdaterArtifacts`, macOS `signingIdentity: "-"`,
  `src-tauri/.cargo/config.toml` crt-static Windows, strip version dari nama aset rilis agar
  tautan download/latest stabil, `scripts/latest-json.mjs`.
- **README**: versi pendek dan sederhana berisi tombol download latest untuk Windows x64,
  macOS Apple Silicon, dan macOS Intel.

## Capabilities

### New Capabilities
- `release-automation`: auto update in-app, GitHub Actions build/release, dan README download
  latest.

### Modified Capabilities
- (tidak ada)

## Impact

- `package.json` + `pnpm-lock.yaml` (plugin process/updater, lockfile pnpm 10), `Cargo.toml`,
  `Cargo.lock`, `src-tauri/tauri.conf.json`, capabilities, `lib.rs`.
- File baru: `src/lib/updater.ts`, `src/lib/updateStore.svelte.ts`,
  `src/lib/components/UpdateDialog.svelte`, `.github/workflows/*`, release-please config,
  `scripts/latest-json.mjs`, `src-tauri/.cargo/config.toml`, `CHANGELOG.md`.
- Repo GitHub perlu secrets `TAURI_SIGNING_PRIVATE_KEY` dan
  `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` yang sama seperti referensi.
