# Product vision: Cat Password

English | [繁體中文](ROADMAP.zh-TW.md)

**Positioning:** a Mac-first, local-first professional secrets manager, without a cloud account prerequisite.

**Visual language:** Midnight / Porcelain surfaces, mineral blue accent, a single dark credential well, clear information hierarchy, native system typography, original cat/keyhole mark and system-aware light/dark mode. Primary interactions remain close to their values: copy, reveal, edit, favorite. Native system dialogs and accessibility remain priorities.

## Phased implementation

| Area | Preview | Next professional milestone |
|---|---|---|
| Passwords | Encrypted CRUD and random generator | Passphrases, configurable policy, password history |
| Keys and secrets | API token, SSH key storage with explicit public/private copy, dedicated TOTP view, notes, card and identity templates | QR-code authenticator import, structured custom fields, SSH Ed25519 generation/import, public-key fingerprint, expiry and rotation reminders |
| Organization | Categories, tags, favorites, local search | Multiple vaults, folders, archived/deleted items, deduplication |
| Authentication | Master passphrase and timed lock; Touch ID source gated on valid signing and enrolled biometrics | Properly signed and native-verified Touch ID, change passphrase, secure recovery workflow |
| Security center | Weak/reused login heuristics | Entropy estimator, expiring secrets, optional privacy-preserving breach checks only with consent |
| Backups | Encrypted snapshots | Verified restore UI, import dry run, encrypted export, tested schema migration; 1Password/Bitwarden/CSV import with secure handling and no plaintext default export |
| Browser | Experimental unpacked Chrome companion: per-site save/update suggestions, exact-origin fill and explicit desktop approval | Native browser validation and security review; official Safari and Firefox integrations, broader supported forms |
| Developer | Storage only | SSH agent with per-use authorization, command line access with local token policy, hardware-key support |
| Passkeys | Not implemented | System-level passkey integration after review, standards compliance and compatibility testing |
| Sharing | Not implemented | Optional user-controlled encrypted export; no required server or automatic sync |
| Internationalization | 17 offline interface languages, system preference, RTL and regional formatting | Native-speaker review, expanded locale coverage and Mac accessibility/layout checks |
| Mac experience | Window, theme, keyboard shortcuts, DMG recipe | Keychain and LocalAuthentication, accessibility audit, menu bar, system appearance, native dialogs, polished signed DMG |
| Releases | Tested Rust core and UI fixture | Reproducible CI, notarized disk image, independent audit, secure update channel, changelog |

**Release principle:** no decorative buttons for missing functionality; capabilities remain visibly honest. A full competitor to established password managers requires multiple carefully audited milestones, not one unreviewed release.
