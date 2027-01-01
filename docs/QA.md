# Cat Password | End-to-end journey and quality pass

[繁體中文](QA.zh-TW.md) | English

2026-12-26. All inputs were fictional, using an isolated temporary vault.

## Results

- Seven Rust tests passed, including encrypted roundtrip, tamper detection, idle expiration, backup, standard TOTP vector, nonce rotation and multilingual data with invalid-edit recovery.
- The production renderer ran against the real Rust vault core via a test-only stdio bridge, starting from an absent vault. The journey covered short/mismatched passphrases, nine categories of CRUD, reveal/hide and copy commands, TOTP validation and countdown, favorites, filtering and sorting, discard protection, incorrect unlock, generator and backup. A delayed TOTP response and a simulated native lock event verified that stale details do not reappear after navigation/lock.
- Chromium checks covered 2560×1440, 1440×900 @2x, 900×620, 768×1024, 390×844 @3x and 320×568 with dark/light, touch, reduced motion, RTL, unusually long data and 150% zoom. All 17 locale switches and system-language mapping passed the separate UI fixture. A private browser simulation was also exercised from an empty vault to a first fictional login with a sample authenticator.
- Fixed hidden edited items after search; nonfunctional name sort; stale asynchronous details; accidental loss of unsaved edits; misleading mask on empty secrets; cramped and over-stretched panels; navigation, focus and accessible controls. The Mac clipboard lock/copy race was addressed in source but is still awaiting native verification.

## Follow-up compatibility regression (2026-12-28)

- Older system WebKit may lack `Object.hasOwn` (introduced in [Safari 15.4](https://webkit.org/blog/12445/new-webkit-features-in-safari-15-4/)). The original renderer could stop in localization capture before registering vault onboarding handlers. Replaced the dependency with a local own-property helper without changing the global Object.
- The new Chromium fixture removes that API before navigation, starts from an empty mocked vault at 900×620, verifies locale-specific onboarding and creates a dummy vault in all 17 languages, including Traditional Chinese and Arabic RTL. The regression failed on the original code and all 17 passed after the fix; the existing browser fixture also passed. This is targeted API emulation, not actual older macOS WebKit or native IPC testing.
- The fix is on main for the next preview; the existing v0.1.0-preview.1 DMG has not been replaced. Older WebKit dialog accessibility and on-device first launch remain to be tested.

## Design study

[Taste Skill](https://github.com/Leonxlnx/taste-skill) (~133.7k stars), [Impeccable](https://github.com/pbakaus/impeccable) (~131k stars) and [Apple human interface guidance](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos) informed a restrained, task-led usability pass. The public documentation was studied; no third-party skill scripts were installed or executed.

## Reproduce

```sh
python3 scripts/build-i18n.py
cargo test --locked -p cat-vault
cargo build --locked -p cat-vault --example qa_bridge
CHROMIUM_PATH=/path/to/chromium python3 tests/ui-preview.py
CHROMIUM_PATH=/path/to/chromium python3 tests/qa-journey.py
```

The QA-only example does not start a server or accept a user vault path; it creates a disposable temporary file. Install Python Playwright before browser checks.

## Limits

Browser/stdio tests are not native macOS WebKit, real device, VoiceOver, OS clipboard, Tauri IPC, sleep/wake, signed installation or independent security-audit validation. The [v0.1.0-preview.1 release](https://github.com/aimsoft727-cmd/Cat-password/releases/tag/v0.1.0-preview.1) subsequently passed native packaging, dual-architecture, ad-hoc signature, and downloaded file integrity checks. Native installation and launch, old WebKit compatibility, Apple notarization, and independent audit remain unverified or incomplete. Never store real credentials in the web simulation or unaudited development preview.

## 0.2.0 usability follow-up (2027-01-01)

- Nine Rust core tests passed, including summary TOTP presence without seeds/codes, exact public-key copy and locked-vault rejection, and master-passphrase reauthentication that preserves the session on failure. Existing real-core Chromium journey passed with six viewport/device simulations; separate 17-locale fixture passed, including search selection, Unicode width/kana/accent matching, synthetic IME Escape, Codes, and mocked browser/Touch ID approvals. Native minimum remains 900×620; smaller sizes are browser tests only.
- Browser worker mock, real Chromium trusted dummy-form submit capture (all requests intercepted), and isolated Rust approval/framing/origin/duplicate/exact-account update/locked-vault tests passed. Actual Unix-domain-socket bind was denied by the Linux execution sandbox; the local socket roundtrip is a native CI test, not a passing Linux result. Native installed Chrome messaging remains unverified.
- Touch ID native module type-checked for Apple Silicon and Intel targets; positive enrollment, cancellation, changed fingerprint set, keychain deletion and lock-race checks still require a correctly signed Mac build and a dedicated physical device. The ad-hoc version fails closed and retains master-passphrase unlock. Browser UI and Touch ID fixture approvals are simulations, not native biometric or installed browser results. See [browser setup](../browser-extension/README.md) and [native Touch ID QA](TOUCH-ID-NATIVE-QA.md).
