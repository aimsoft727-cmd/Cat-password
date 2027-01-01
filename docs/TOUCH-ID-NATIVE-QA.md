# Touch ID development integration: native acceptance
All entries and the master passphrase must be fictitious. A macOS build, compatible signing and appropriate app-specific Keychain access group are prerequisites. Do not install broad Keychain permissions; never use legacy Keychain fallback or unprotected password storage.

- On an enrolled Mac, opt in only after entering the verified master passphrase. Incorrect passphrase must not create an item or change the current vault. Confirm the app clearly discloses that a protected copy of the master passphrase is saved in the system Keychain.
- Lock, then tap Touch ID manually. The protected Keychain retrieve operation should show an OS prompt; cancellation, failed recognition or unavailable biometrics must leave the vault locked. No substitute OS-login-password route is permitted.
- Lock again; use the master passphrase instead. Disable the feature explicitly, lock, relaunch; the master password still works and the biometric item is gone. A disabled or invalidated item must never be recovered silently.
- Change Touch ID enrollment (disposable test environment only); the prior item should no longer release data. Recover by normal master passphrase, then explicitly re-enable.
- With the prompt open, exercise lock/quit/race handling and ensure no late unlock if the user's action was canceled or the app is exiting. Confirm locked renderer has no secrets; check no data crosses a browser IPC, log, telemetry, CLI argument or stdout.
- Test a Mac without Touch ID, unsigned/ad-hoc build and missing entitlement; fail closed without creating an unrestricted item. Cross-target cargo check does not verify macOS signing, Keychain runtime, prompt behavior or these acceptance cases.

References:
- https://developer.apple.com/documentation/security/secaccesscontrolcreateflags/biometrycurrentset
- https://developer.apple.com/documentation/security/ksecusedataprotectionkeychain
- https://developer.apple.com/documentation/localauthentication/accessing-keychain-items-with-face-id-or-touch-id
- https://developer.apple.com/documentation/technotes/tn3137-on-mac-keychains
