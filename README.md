# Swaloka Profiles

## 📥 Download

Pilih installer yang sesuai dengan sistem operasi dan arsitektur perangkat Anda. Setiap tombol
selalu mengunduh **versi terbaru**:

| Sistem Operasi / Arsitektur | Download |
| :--- | :---: |
| **Windows** <br><sub>64-bit</sub> | <a href="https://github.com/PradhiptaBagaskara/swaloka-profiles/releases/latest/download/Swaloka.Profiles_x64-setup.exe"><img src="https://img.shields.io/badge/Download-Windows-0078D6?style=for-the-badge" alt="Download Windows"></a> |
| **macOS** <br><sub>Apple Silicon (M1/M2/M3/M4)</sub> | <a href="https://github.com/PradhiptaBagaskara/swaloka-profiles/releases/latest/download/Swaloka.Profiles_aarch64.dmg"><img src="https://img.shields.io/badge/Download-macOS%20(Apple%20Silicon)-000000?style=for-the-badge&logo=apple&logoColor=white" alt="Download macOS M-Chip"></a> |
| **macOS** <br><sub>Intel Processor</sub> | <a href="https://github.com/PradhiptaBagaskara/swaloka-profiles/releases/latest/download/Swaloka.Profiles_x64.dmg"><img src="https://img.shields.io/badge/Download-macOS%20(Intel)-555555?style=for-the-badge&logo=apple&logoColor=white" alt="Download macOS Intel"></a> |

---

💡 **Catatan:** tautan di atas langsung mengunduh installer versi terbaru. Aplikasi juga
mengecek pembaruan otomatis saat dibuka. Sinkronisasi metadata studio tersedia di menu
**Cloud** — lihat [docs/cloud-sync.md](docs/cloud-sync.md). Untuk melihat catatan perubahan
tiap rilis, buka halaman [Releases](https://github.com/PradhiptaBagaskara/swaloka-profiles/releases).
## macOS local code signing

Development builds on macOS use a local self-signed certificate named `Swaloka Profiles Dev`
stored in the login Keychain. `pnpm dev` automatically codesigns the debug binary with that
certificate through the linker wrapper (`src-tauri/scripts/macos-codesign-linker.sh`) on every
rebuild, so its signature stays stable and Keychain access does not prompt on every launch.

Recreate the certificate if it is removed:

```bash
openssl req -x509 -newkey rsa:2048 -nodes -days 3650 \
  -keyout key.pem -out cert.pem -subj "/CN=Swaloka Profiles Dev/O=Swaloka Local Development" \
  -addext "basicConstraints=critical,CA:FALSE" \
  -addext "keyUsage=critical,digitalSignature" \
  -addext "extendedKeyUsage=codeSigning"
openssl pkcs12 -export -inkey key.pem -in cert.pem -out cert.p12 -name "Swaloka Profiles Dev"
security import cert.p12 -k ~/Library/Keychains/login.keychain-db -P <password> -T /usr/bin/codesign -A
security add-trusted-cert -p codeSign -r trustRoot -k ~/Library/Keychains/login.keychain-db cert.pem
rm -f key.pem cert.pem cert.p12
```

CI macOS releases force ad-hoc signing with `APPLE_SIGNING_IDENTITY="-"` because they do not have
the local certificate.
