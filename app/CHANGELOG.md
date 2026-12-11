# Hollyman Skin Companion Changelog

## [Unreleased]

## [1.1.1] - 2026-12-11

### Fixed
- **Main Menu Logo, Banner & Frankenstein Wallpaper Paths:** Fixed relative `../../assets/` URLs in `styles/screens/main-menu.uss` (and `variants.rs` wallpaper switcher) so `#FM27Logo`, `#ClickableBannerButton`, and `#intro-panel` (both Hollyman Crown Gold and Frankenstein — Fenerbahçe) render immediately in vanilla FM27.
- **High-Contrast Sarı-Lacivert Primary Buttons:** Replaced washed-out white-on-yellow gradients on `.buttons-button-primary-default`, `.dropdown-primary-default`, and `.inputs-combobox-default-default-primary` with crisp Deep Royal Navy bold text & icons on vibrant Yellow (and Yellow on Navy on hover).

## [1.1.0] - 2026-12-11

### Added
- **FM27 Main Menu Redesign (`X: Holyymann3`):** Custom top-left `#FM27Logo` lockup with the HOLYMAN 3 crest, deep royal navy & gold `#intro-panel` wallpaper, and custom `#ClickableBannerButton` strip.
- **Frankenstein — Fenerbahçe Edition:** New signature variant featuring bold Royal Navy, Pure White, and Electric Yellow styling plus the custom Frankenstein stadium main-menu wallpaper with dynamic automatic wallpaper switching.
- **Real Vanilla FM27 UI Selectors:** Upgraded navigation bar, Continue button, tiles, cards, portraits, attribute legends, and gauges to match native FM27 Unity UI Toolkit classes.

## [1.0.0] - 2026-12-11

### Added
- Initial cross-platform release of **Hollyman Skin Companion** for Windows (NSIS installer & Portable EXE) and macOS (Universal Intel + Apple Silicon `.dmg`).
- Built-in **Themes & Club Variants** tab with 16 live-preview colour & club themes synced directly to `skins/hollyman-27/styles/theme.uss`.
- Built-in offline/bundled pure-skin installer (works out of the box without touching game bundle files).
- **Extras** tab with **25-League Fixture Art** toggle + custom competitions folder shortcut and full **Trophy Pack** setup/undo engine.
- Security hardening: parsed URL allowlist, Win32 `ShellExecuteW` elevation, ZIP bomb & symlink guards, poison-safe state locking, and WCAG AA dark-mode contrast improvements.
