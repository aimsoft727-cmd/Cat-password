# Cat Password · macOS preview

English | [繁體中文](README.zh-TW.md)

A quiet, offline-first password and secrets vault, designed around macOS. 
Rust owns encryption and persistent storage. Tauri embeds a local HTML/CSS/JS interface inside the operating-system webview, with no Electron runtime, account registration, remote content or cloud sync.

> **Preview only.** The Universal DMG has passed native packaging checks, but real Mac installation and launch testing, Apple notarization, and independent security auditing are still outstanding. Use dummy entries only; do not store real passwords or private keys.

## What's new in 0.2.0 Preview.1

- Dedicated Verification Codes workspace, exact public/private SSH copy actions, stable Unicode-aware search and improved keyboard/IME behavior.
- Experimental Chrome companion: opt-in site permission, a browser-toolbar save suggestion after a supported sign-in form submission, explicit desktop approval to save or update the matching account, and user-triggered fill of the same HTTPS origin. [Setup and limits](browser-extension/README.md).
- Touch ID implementation uses macOS LocalAuthentication and device-only biometric Keychain access, with explicit master-passphrase enrollment. **The ad-hoc signed build cannot enable this feature; a properly provisioned Developer ID build and native biometric validation are still required.** No insecure fallback.
- 17 offline interface languages for the desktop and companion; the vault format is unchanged.

## Current preview

- Nine item types: login, API credential, SSH key, secure note, credit card, identity, Wi-Fi, software license, other.
- Search, tags, favorites, item create/edit/delete, masked secrets with time-limited reveal.
- Cryptographically random password generator, locally computed standard six-digit SHA-1 TOTP, local weak/reused login checks.
- Master passphrase, encrypted-at-rest metadata and fields, 5-minute idle lock, 30-second best-effort clipboard clearing.
- Encrypted local backup snapshots. Manual restore instructions below.
- Refined Midnight / Porcelain interface, original cat/keyhole icon, system-aware light/dark appearance, labeled password copy action, TOTP countdown, and Mac-oriented shortcuts. See [design notes](docs/DESIGN.md).
- 17 offline interface languages, automatic system-locale matching, manual override, localized dates and counts, and Arabic right-to-left layout. See [localization](docs/LOCALIZATION.md).

## Download for macOS

[All releases](https://github.com/aimsoft727-cmd/Cat-password/releases).

**[Download Cat Password v0.2.0-preview.1 (Universal DMG, 6.96 MiB)](https://github.com/aimsoft727-cmd/Cat-password/releases/download/v0.2.0-preview.1/Cat-Password-0.2.0-preview.1-macOS-universal.dmg)** for Apple Silicon and Intel.

**[Download the experimental Chrome companion ZIP](https://github.com/aimsoft727-cmd/Cat-password/releases/download/v0.2.0-preview.1/Cat-Password-0.2.0-preview.1-Chrome-companion.zip)** · [Setup and limits](browser-extension/README.md)

[Release notes](https://github.com/aimsoft727-cmd/Cat-password/releases/tag/v0.2.0-preview.1) · [DMG SHA-256](https://github.com/aimsoft727-cmd/Cat-password/releases/download/v0.2.0-preview.1/Cat-Password-0.2.0-preview.1-macOS-universal.dmg.sha256) · [Chrome SHA-256](https://github.com/aimsoft727-cmd/Cat-password/releases/download/v0.2.0-preview.1/Cat-Password-0.2.0-preview.1-Chrome-companion.zip.sha256)

The published development preview passed native Rust app/browser bridge tests, bundled native host framing, native disk image integrity, both CPU architecture checks, ad-hoc signature verification, and download checksum comparison. The configured macOS 12.0 minimum is not a verified compatibility guarantee; actual installation, launch, installed Chrome end-to-end integration, and system WebView behavior on supported macOS versions remain to be tested. Use fictional data only.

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
The [successful release workflow](https://github.com/aimsoft727-cmd/Cat-password/actions/runs/53148466661) built and verified the Universal DMG on a macOS runner, then uploaded and checked the release files.

For a distribution release, configure an Apple Developer ID certificate and notarization securely in the build environment. Never place credentials or certificate contents in this repository.

## Verification

Rust crypto/storage tests passed on Linux and macOS runners. Chromium tests exercised the renderer with mock IPC and a test-only bridge to the real Rust vault core using dummy entries. Native packaging and signature checks passed separately; native Tauri IPC, system clipboard behavior, accessibility, and real Mac installation/launch remain unverified. See the [QA report](docs/QA.md).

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
