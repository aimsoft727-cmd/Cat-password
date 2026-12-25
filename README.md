# Cat Password · macOS preview

English | [繁體中文](README.zh-TW.md)

A quiet, offline-first password and secrets vault, designed around macOS. 
Rust owns encryption and persistent storage. Tauri embeds a local HTML/CSS/JS interface inside the operating-system webview, with no Electron runtime, account registration, remote content or cloud sync.

> **Preview only.** This code is not audited, the macOS shell still requires a successful native build and on-device testing, and the app is not ready to hold real passwords or private keys. Use dummy entries until the security release gates are complete.

## Current preview

- Nine item types: login, API credential, SSH key, secure note, credit card, identity, Wi-Fi, software license, other.
- Search, tags, favorites, item create/edit/delete, masked secrets with time-limited reveal.
- Cryptographically random password generator, locally computed standard six-digit SHA-1 TOTP, local weak/reused login checks.
- Master passphrase, encrypted-at-rest metadata and fields, 5-minute idle lock, 30-second best-effort clipboard clearing.
- Encrypted local backup snapshots. Manual restore instructions below.
- Refined Midnight / Porcelain interface, original cat/keyhole icon, system-aware light/dark appearance, labeled password copy action, TOTP countdown, and Mac-oriented shortcuts. See [design notes](docs/DESIGN.md).
- 17 offline interface languages, automatic system-locale matching, manual override, localized dates and counts, and Arabic right-to-left layout. See [localization](docs/LOCALIZATION.md).

## Build on a Mac

Install Xcode command-line tools and Rust from their official distributions.
Use a version of Xcode appropriate for your macOS and a current Rust stable toolchain.
From the repository root:

```sh
xcode-select --install
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo install tauri-cli --version '^2' --locked
cargo test -p cat-vault --release --locked
cargo tauri dev
```

Build a universal development disk image:

```sh
APPLE_SIGNING_IDENTITY=- cargo tauri build --target universal-apple-darwin --bundles dmg -- --locked
```

Expected result: `target/universal-apple-darwin/release/bundle/dmg/*.dmg`.
This is an ad-hoc signed development preview, not a Developer ID-signed/notarized distribution.
GitHub Actions configuration in `.github/workflows/macos.yml` is prepared to build a DMG on a real Mac runner, run core tests and upload a checksum. The first native build has not yet been verified.

For a distribution release, configure an Apple Developer ID certificate and notarization securely in the build environment. Never place credentials or certificate contents in this repository.

## Verification

The Rust crypto/storage tests ran in Linux and passed. The renderer was exercised with mock IPC and dummy entries in headless Chromium. This verified the UI flow, not native Tauri IPC, clipboard, signing, packaging or actual macOS launch.

```sh
cargo test -p cat-vault --release --locked
node --check ui/app.js
# Optional browser fixture (requires Python Playwright and a compatible Chromium binary):
CHROMIUM_PATH=/path/to/chromium python3 tests/ui-preview.py
```

## Data and backup

The Tauri shell stores the encrypted vault in the app's dedicated local data directory.
On macOS it is typically under `~/Library/Application Support/com.catpassword.desktop/`.
Never commit `vault.cat`, backup files, or real credentials. Use the app's Backup tool to create an encrypted snapshot. Keep snapshots on a separate trusted drive.

Manual restoration (preview): quit the app; preserve the current encrypted vault file first; copy a trusted snapshot to the vault path as `vault.cat`; launch and unlock with that snapshot's master passphrase. Do not overwrite the only backup. Recovery is impossible if the master passphrase is lost.

See [security notes](docs/SECURITY.md) and [product roadmap](docs/ROADMAP.md).
