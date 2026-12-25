# Interface localization

English | [繁體中文](LOCALIZATION.zh-TW.md)

Cat Password bundles 17 UI locale catalogs with 163 source messages. All translations run offline. The locale preference is stored locally; the app never sends vault data or language choices to a translation provider.

## Supported languages

| Locale | Language |
|---|---|
| en | English |
| zh-TW | Traditional Chinese (Taiwan, Hong Kong, Macau / Hant) |
| zh-CN | Simplified Chinese (mainland China, Singapore / Hans) |
| ja | Japanese |
| ko | Korean |
| es | Spanish |
| pt-BR | Brazilian Portuguese |
| fr | French |
| de | German |
| it | Italian |
| ru | Russian |
| ar | Arabic (right-to-left) |
| hi | Hindi |
| id | Indonesian |
| vi | Vietnamese |
| th | Thai |
| tr | Turkish |

By default the interface follows the operating system / webview language preference, resolving supported regional variants to the corresponding catalog. Unsupported preferences fall back to the next supported system language, then English. Choose a different language in the unlock screen or sidebar. Dates and counts use the selected locale. User-supplied titles, credentials, notes, tags and keys are never translated or changed by language switching.

## Maintaining translations

Edit each locale in `i18n/messages.tsv` and run `python3 scripts/build-i18n.py` from the repository root. The generator rejects missing messages, duplicate keys and placeholder mismatches, and regenerates the offline bundled `ui/messages.js`. The macOS CI verifies the generated catalog. New UI strings should be added to the catalog and translated via the explicit i18n API; do not translate user-provided data.

## Verification and limitations

The headless Chromium fixture tested all 17 locale switches, preservation of item IDs and user-entered strings, Arabic RTL layout, system-locale matching, and preference persistence across reloads. The Rust vault format and cryptography are unchanged. These are initial translations and require native-speaker review and macOS WebView/accessibility testing before production release. Unexpected native errors retain their original diagnostic text alongside a localized generic error.

Traditional Chinese and Arabic screenshots demonstrate the actual renderer with dummy data:

![Traditional Chinese interface](ui-zh-TW.png)

![Arabic right-to-left interface](ui-ar.png)
