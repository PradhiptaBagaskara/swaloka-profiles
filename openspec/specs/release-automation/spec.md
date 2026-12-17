# release-automation Specification

## Purpose
TBD - created by archiving change auto-update-release-ci. Update Purpose after archive.

## Requirements

### Requirement: Pembaruan aplikasi otomatis di dalam aplikasi
Aplikasi SHALL memeriksa endpoint pembaruan Tauri (`latest.json` pada rilis terbaru GitHub)
secara otomatis saat aplikasi dibuka tanpa menampilkan error bila pemeriksaan gagal (mis.
mode dev). Aplikasi SHALL menyediakan tombol `Cek pembaruan` manual di sidebar yang
menampilkan toast "Sudah versi terbaru" bila tidak ada pembaruan atau pesan error bila
gagal. Bila pembaruan tersedia, aplikasi SHALL membuka dialog pembaruan yang menampilkan
versi baru, catatan rilis, progres unduh, dan pesan error; tombol `Perbarui` SHALL mengunduh
serta memasang pembaruan bertanda tangan lalu menjalankan ulang aplikasi (di Windows
installer menangani relaunch sendiri). Konfigurasi updater SHALL memakai pubkey signing
aplikasi dan endpoint rilis repository `PradhiptaBagaskara/swaloka-profiles`.

#### Scenario: Pemeriksaan otomatis saat aplikasi dibuka
- **WHEN** aplikasi dijalankan dan endpoint `latest.json` memiliki versi lebih baru
- **THEN** dialog pembaruan tampil dengan versi dan catatan rilis; bila tidak ada versi baru
  atau pemeriksaan gagal saat mode dev, tidak ada error yang mengganggu

#### Scenario: Cek pembaruan manual
- **WHEN** user menekan tombol `Cek pembaruan` di sidebar
- **THEN** bila sudah terbaru tampil toast "Sudah versi terbaru."; bila gagal tampil toast
  error; bila ada versi baru dialog pembaruan tampil

#### Scenario: Memasang pembaruan
- **WHEN** user menekan `Perbarui` pada dialog pembaruan
- **THEN** aplikasi mengunduh installer sambil menampilkan progres persen, memasangnya, lalu
  relaunch (atau installer Windows melanjutkan sendiri)

### Requirement: GitHub Actions build dan rilis otomatis
Repository SHALL menyediakan workflow reusable `build-linux.yml`, `build-macos.yml`,
`build-windows.yml`, serta `release.yml` yang dipicu push ke `main` dan `workflow_dispatch`.
Release Please SHALL membuat/memperbarui Release PR dari Conventional Commits, menaikkan
versi `package.json` dan `src-tauri/Cargo.toml`, lalu saat PR dirilis membuat tag `v<versi>`
dan GitHub Release. Workflow SHALL membangun installer Windows (`msi`, `nsis`), macOS
(`aarch64` dan `x86_64`, `dmg` + updater `.app.tar.gz`), dan Linux (`deb`, `rpm`, `AppImage`)
dengan signing key dari secrets `TAURI_SIGNING_PRIVATE_KEY` dan
`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Tahap publish SHALL menghapus nomor versi dari nama
aset, menyusun `latest.json` lewat `scripts/latest-json.mjs` berisi signature + URL keempat
platform, lalu melampirkan semua installer dan `latest.json` ke GitHub Release. Mode
`workflow_dispatch` SHALL hanya membangun artifact tanpa publikasi rilis.

#### Scenario: Push ke main membuat Release PR
- **WHEN** commit Conventional Commit di-push ke branch `main`
- **THEN** job Release Please membuat atau memperbarui Release PR dengan versi baru di
  `package.json` dan `src-tauri/Cargo.toml`

#### Scenario: Rilis dipublikasikan dengan latest.json
- **WHEN** Release PR di-merge sehingga release dibuat
- **THEN** workflow membangun installer keempat platform, menghasilkan `latest.json` dengan
  signature dan URL aset, lalu mengunggahnya bersama installer ke GitHub Release

#### Scenario: Build manual tanpa publikasi
- **WHEN** user menjalankan workflow Release lewat `workflow_dispatch`
- **THEN** installer dibangun dan tersedia sebagai artifact run tanpa membuat GitHub Release

### Requirement: README pendek dengan tombol download versi terbaru
README SHALL ringkas dan menampilkan tombol download langsung ke aset rilis terbaru untuk
Windows 64-bit, macOS Apple Silicon, dan macOS Intel, menggunakan nama aset stabil tanpa
nomor versi (`Swaloka.Profiles_x64-setup.exe`, `Swaloka.Profiles_aarch64.dmg`,
`Swaloka.Profiles_x64.dmg`) pada URL `releases/latest/download/<nama>`, beserta tautan ke
halaman Releases.

#### Scenario: Tombol download mengarah ke rilis terbaru
- **WHEN** user membuka README dan menekan tombol Windows atau macOS
- **THEN** browser mengunduh installer dari rilis GitHub terbaru melalui URL
  `releases/latest/download/Swaloka.Profiles_<platform>` yang namanya sama di setiap rilis
