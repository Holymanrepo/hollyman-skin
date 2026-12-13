# Changelog

All notable changes to **Hollyman Skin** are documented in this file.

## [2.0.0-alpha.1] - 2026-12-13

### Clean-Room Rebuild
- **Complete Third-Party Removal:** Removed all third-party lookup tables, binary patches, stylesheets, and code derived from external skins (`stadium-clubs.txt`, `nation-ids.txt`, `league-ids.txt`, `club-overview.hmpatch`, `club-overview.uss`, `media_packs.rs`, `club_patch.rs`, and all legacy inherited stylesheets).
- **100% Original Hollyman 2.0 "Tactical Broadcast Slate" Architecture:** Built a brand-new, clean-room modular USS system (`hm-surfaces.uss`, `hm-controls.uss`, `hm-screens.uss`, `pitch.uss`, `backdrop.uss`, `main-menu.uss`) authored exclusively against vanilla Football Manager 27 native tokens (`Unity 6000.3.18f1`), with zero third-party resemblance.
- **Phase 1 Clean-Room Foundation:** Original full-screen club wallpapers, 17 theme colour variants, 7 original procedural tactics grass surfaces (`tactics-pitch-1..7.png`), persistent Companion default pitch selector, clean 1–20 attribute & rating palette, and Windows & macOS parity with zero BepInEx.
