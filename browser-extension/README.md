# Cat Password Chrome companion — development preview

**Fictional data only. Not independently audited, and Mac/Chrome native messaging has not been tested on an installed device.** This unpacked extension is a development component, not a Chrome Web Store release or a Safari extension.

1. Run the next compatible Cat Password desktop build and unlock a dummy vault.
2. In Chrome open `chrome://extensions`, enable developer mode and load this `browser-extension` folder unpacked.
3. In Cat Password choose Browser companion → Enable companion. It sets up a native messaging manifest in the current user's Chrome profile for the fixed extension ID; no HTTP server or remote service. The app must remain running. Each app launch requires re-enabling the bridge. If an existing manifest is different, setup refuses to overwrite it.
4. For a fictional HTTPS login, activate the toolbar popup and enable save suggestions for that site (separate site permission). An ordinary same-origin HTTPS POST form submission with a single visible password and identifiable username makes a short-lived **+** badge suggestion. It does not automatically save: open the popup, confirm save, and approve the exact origin/account in Cat Password. If the exact origin and username already exist, explicitly select the existing account to update its password; other fields and other accounts are preserved. No silent overwrite or duplicate. The helper detects form submission, not server-confirmed sign-in; a failed attempt may also offer a suggestion. Approve only after you know the login succeeded.
5. For fill, open the popup on an HTTPS login page, choose Fill login, and confirm the exact site and chosen matching account in the desktop app. It fills the top-level, same-document login form without submitting. Only an unambiguous form with one visible password and identifiable username is supported. Redirects, multi-step, cross-origin or iframe logins, nonstandard HTTPS ports, and Safari are not supported.

## Safety boundary
- No site access is requested until the user grants it; no global content script. No credential persistence in browser extension storage, network requests, or logs. An unaccepted save proposal stays briefly in service-worker memory (up to 60 seconds if the worker remains alive).
- Local native message framing is bounded; the app uses a private user-only Unix socket. All browser actions require a fresh explicit desktop approval. The bridge blocks locked vaults; a fill must match the entry's exact HTTPS origin, not just hostname. Response is restricted to selected login username/password. Browser rechecks the target top document ID and origin; never submits.
- Browser extension identifier is an unpacked development identity, not a security sandbox against malicious same-user processes. Local malware, malicious granted extensions, hostile exact-origin pages, and compromised browser/OS are out of scope. This feature has not undergone independent security review.
- Disable companion or quit the desktop app to shut the bridge down. Revoke site permission in the popup or Chrome settings; remove the extension to unregister its scripts. Never paste real keys or passwords into test reports.

## Tested
`node test-worker.cjs` tests service-worker logic with fictional Chrome API mocks; no live browser native messaging.
The isolated Rust bridge module tests framing, invalid origin, wrong-site rejection, explicit approval, duplicate new-login rejection, exact-account update, and locked-vault rejection on Linux against the real vault core. Native app compile, installed Mac end-to-end flow, actual installed Chrome document/permission capture, and independent security verification are outstanding.

The desktop and popup provide 17 localized interface languages. Browser error details may remain in English. The save offer is a toolbar + badge; pin Cat Password in Chrome to see it. It is not an operating-system or built-in browser save popup. Store a complete HTTPS site origin in Website for exact matching.
