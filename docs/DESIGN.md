# Cat Password — precision in a private space

English | [繁體中文](DESIGN.zh-TW.md)

## Research and critique

The first version's three-pane layout was practical but uniformly green, visually
dense, and too similar to a generic dashboard. The redesign draws principles,
not source code, artwork or identities, from these references:

- [Anthropic Frontend Design Skill](https://github.com/anthropics/skills/tree/main/skills/frontend-design): distinguish the product visually instead of repeating template surfaces.
- [UI/UX Pro Max](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill): establish an intentional system for a security/productivity tool; verify focus, contrast, RTL and responsive states.
- [Impeccable](https://github.com/pbakaus/impeccable): critique hierarchy and friction, remove gratuitous card chrome, and test real interaction details.
- [Things 3's macOS design](https://culturedcode.com/things/blog/2025/09/things-for-os-26/) and [Apple's 2026 App Store Awards](https://developer.apple.com/app-store/app-store-awards-2026/): generous yet efficient spacing, understated navigation, a recognizable interaction pattern.
- [Apple Design Awards 2024](https://developer.apple.com/design/awards/2024/): Crouton demonstrates clear information organization and task-centered interactions; [2025 finalists](https://developer.apple.com/design/awards/2025/) include iA Writer's distraction-free workflow.
- [Paste's Mac redesign](https://pasteapp.io/blog/paste-in-liquid-glass) and [Apple's macOS design guidance](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos): direct access to frequently used actions, restraint in decorative elements, keyboard-first behavior.

## Direction: Midnight / Porcelain

A private, precision-made utility. The accent is an understated mineral blue;
the selected record and password well are the focal points rather than the sidebar.
The hand-drawn cat/keyhole symbol conveys the product identity without copying
a commercial logo. Neutral surface colors, system typography and generous
horizontal padding make the data itself readable.

- Canvas `#F4F6F9`, list `#FAFBFD`, paper `#FFFFFF`.
- Ink `#1C263B`, secondary `#56647B`, quiet detail `#5D6B80`.
- Focus/primary `#3159BF`, selection `#E8EEFC`.
- Credential well `#17243F`, high-contrast text `#F1F5FF`.
- Dark mode graphite `#121924` and muted mineral-blue accent `#A5BDFF`.
- Typography: native system font, readable 13–15 px UI, differentiated 28–32 px
  titles, tabular monospaced numerals only for secret data.
- Surfaces: minimal shadow, restrained borders, consistent 8/12/16/22 radius
  hierarchy; purposeful selected-item fill and a single dark secret well.
- A visible, labeled New item action, accessible copy controls, TOTP countdown
  and progress, keyboard shortcuts, system appearance preference and RTL support.
- Keep the offline Rust backend, local assets and 17 locale catalogs. No network
  images, no decorative fake features or claims of security audit.

## Verification

Use the UI fixture at 1280×820 and the minimum application window, light/dark,
Traditional Chinese and Arabic RTL. Validate keyboard navigation, 17 language
switches, reveal/copy, TOTP, editing, generator, security report, backup and lock.
Native macOS rendering and security review remain release gates.

## Journey and QA

[End-to-end quality checks and fixes](QA.md)
