# Security model and release gates

English | [繁體中文](SECURITY.zh-TW.md)

## Storage format v1
All items and metadata including titles, usernames, notes, tags and TOTP seeds live in one encrypted payload. The public header is the 8-byte magic/version `CATVLT01`, 16-byte random KDF salt, and 24-byte random AEAD nonce. Argon2id version 19 uses 64 MiB, three iterations, one lane, and a 32-byte key. The header is authenticated as associated data for RustCrypto XChaCha20-Poly1305; the payload has a 16-byte authentication tag. Each save generates a fresh random nonce. A failed authentication never opens the vault. File size is bounded to 16 MiB.

Atomic same-directory temporary writes and a process-exclusive lock avoid partially written files and competing writers. Key buffers and core Entry/Vault data are zeroized on drop on a best-effort basis. OS file permissions restrict newly created files on Unix. All networking is intentionally absent from core; renderer uses a restrictive CSP and local bundled assets only.

## Boundaries, not claims
- Protects a stolen encrypted-at-rest vault when the master passphrase is strong. Does not protect an unlocked machine, malware, screen capture, keyboard logging, debugger access, swap, hostile extensions, or OS-level compromise.
- Webview/IPC may contain transient plaintext during explicit reveal, editing or TOTP display. JavaScript strings cannot guarantee zeroization; OS memory dumps and clipboard history may retain data.
- Clipboard expiry is best effort and does not remove third-party clipboard history or data already pasted. It should not erase unrelated clipboard contents.
- No online breach detection. Weak/reused checks are heuristic, not a password strength guarantee.
- No verified production Touch ID, passkeys, SSH agent, hardware keys, signed update or security-audited import in this version.
- Backup snapshots retain old entries and old master passphrase; delete does not erase historical snapshots.
- TOTP supports common SHA-1/6-digit/30-second codes only; validate additional variants before claiming broad compatibility.

## Experimental integrations (0.2.0 source)

- Chrome companion is explicitly enabled in each desktop session; site permission is granted per HTTPS origin for save suggestions, and every save/update/fill requires a separate desktop confirmation. A matching account update preserves other fields. The Unix-domain socket is private to the current OS user and only the selected account's username/password is returned after approval. No persistent extension credential store or remote service. A malicious same-user process or hostile browser/page can still compromise a user-approved request; the unpacked extension identity is not a security sandbox. No automatic submit, no cross-origin fill, no production-security claim.
- Touch ID requires hardware with enrolled biometrics and an appropriately signed/provisioned application access group. Explicit master-passphrase reauthentication precedes storing the passphrase in device-only Data Protection Keychain protected by the current biometric set. It is never returned to the renderer; no generic Keychain fallback. Changing fingerprint enrollment can invalidate the item. The ad-hoc preview cannot use the feature and master-passphrase recovery remains essential. Real Mac behavior and independent security review are outstanding.

## Before real secrets
1. Build and run the native macOS app; test Apple Silicon and Intel on real machines, Keychain and clipboard behavior, background/sleep/lock, corruption, concurrent process protection, filesystem errors and recovery.
2. Review renderer IPC, allowed navigation, CSP and all untrusted string handling; exercise lock races and rapid input.
3. Run dependency advisory scans and platform-hardening review. Reproduce and sign builds; notarize using Developer ID, verify installer and update chain.
4. Threat model security-sensitive future features including passkeys, SSH signing, Touch ID, local extension IPC, importing and exporting.
5. Independent cryptographic and app-security audit. Resolve findings before calling the product production-ready.

References: RustCrypto Argon2 and AEAD crate documentation; RFC 6238 (TOTP); Tauri V2 security and macOS distribution documentation.
