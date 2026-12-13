# Hollyman Skin Companion Changelog

## [Unreleased]

## [2.0.0-alpha.1] - 2026-12-13

### Clean-Room Rebuild
- **Complete Third-Party Cleanup:** Permanently removed all third-party lookup tables (`stadium-clubs.txt`, `nation-ids.txt`, `league-ids.txt`), binary patch modules (`club_patch.rs`, `club-overview.hmpatch`), custom `comp/nation` media-pack mapping (`media_packs.rs`), and all external stylesheets/classes from both the skin and the Companion app.
- **Hollyman 2.0 "Tactical Broadcast Slate" Foundation:** Ships the clean-room, modular Hollyman 2.0 USS architecture (`hm-surfaces.uss`, `hm-controls.uss`, `hm-screens.uss`, `pitch.uss`) built strictly from vanilla FM27's native CSS token system, alongside 17 theme variants, 7 original tactics grass presets, official FM27 trophy pack setup, and 25-league fixture art.
