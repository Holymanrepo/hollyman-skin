# Changelog

All notable changes to **Hollyman Skin** are documented in this file.

## [2.0.0-alpha.2] - 2026-12-13

### Multi-Resolution & License
- **FM27 Multi-Resolution & DPI Responsive Engine (`styles/hm-responsive.uss`):** Added clean-room Unity UI Toolkit responsive rules built exclusively against vanilla FM27 native breakpoints (`.low-res`, `.resolution-low`, `.resolution-high`, `.adaptive-scaling-settings-narrow`, `.compact`, `.scale-*`). Optimizes tile radii, padding, scrollbars, ellipsis overflow safety, tactics dual-pitch spacing, and `scale-and-crop` aspect ratio framing across 720p, 768p, 900p, 1080p, 16:10 MacBook Retina, 1440p, 21:9 Ultrawide, 4K, and 80%–160% UI zoom.
- **Companion Responsive Layout:** Improved window responsiveness across all desktop sizes (`minWidth: 680`, `minHeight: 500`), adaptive 1–4 column Themes grid, wrap-safe TitleBar/Settings/Extras rows, and responsive Home hero scaling.
- **MIT License:** Published standard MIT `LICENSE` at repository root with proper open-source attribution.

## [2.0.0-alpha.1] - 2026-12-13

### Clean-Room Rebuild
- **Complete Third-Party Removal:** Removed all third-party lookup tables, binary patches, stylesheets, and code derived from external skins (`stadium-clubs.txt`, `nation-ids.txt`, `league-ids.txt`, `club-overview.hmpatch`, `club-overview.uss`, `media_packs.rs`, `club_patch.rs`, and all legacy inherited stylesheets).
- **100% Original Hollyman 2.0 "Tactical Broadcast Slate" Architecture:** Built a brand-new, clean-room modular USS system (`hm-surfaces.uss`, `hm-controls.uss`, `hm-screens.uss`, `pitch.uss`, `backdrop.uss`, `main-menu.uss`) authored exclusively against vanilla Football Manager 27 native tokens (`Unity 6000.3.18f1`), with zero third-party resemblance.
- **Phase 1 Clean-Room Foundation:** Original full-screen club wallpapers, 17 theme colour variants, 7 original procedural tactics grass surfaces (`tactics-pitch-1..7.png`), persistent Companion default pitch selector, clean 1–20 attribute & rating palette, and Windows & macOS parity with zero BepInEx.
