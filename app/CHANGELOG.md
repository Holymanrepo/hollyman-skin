# Hollyman Skin Companion Changelog

## [Unreleased]

## [2.0.0-alpha.2] - 2026-12-13

### Multi-Resolution & License
- **FM27 Multi-Resolution & DPI Optimization (`hm-responsive.uss`):** Clean-room Unity USS responsive layer supporting 720p, 768p, 900p, 1080p, 16:10 MacBook Retina, 1440p, 21:9 Ultrawide, 4K, and 80%–160% FM27 UI scaling without text clipping or aspect-ratio distortion.
- **Responsive Companion UI:** Lowered minimum window size (`680×500`) and added responsive grids, wrap-safe rows, and adaptive hero/titlebar breakpoints for compact laptops through 4K monitors.
- **MIT License:** Standard MIT `LICENSE` added to the repository root.

## [2.0.0-alpha.1] - 2026-12-13

### Clean-Room Rebuild
- **Complete Third-Party Cleanup:** Permanently removed all third-party lookup tables (`stadium-clubs.txt`, `nation-ids.txt`, `league-ids.txt`), binary patch modules (`club_patch.rs`, `club-overview.hmpatch`), custom `comp/nation` media-pack mapping (`media_packs.rs`), and all external stylesheets/classes from both the skin and the Companion app.
- **Hollyman 2.0 "Tactical Broadcast Slate" Foundation:** Ships the clean-room, modular Hollyman 2.0 USS architecture (`hm-surfaces.uss`, `hm-controls.uss`, `hm-screens.uss`, `pitch.uss`) built strictly from vanilla FM27's native CSS token system, alongside 17 theme variants, 7 original tactics grass presets, official FM27 trophy pack setup, and 25-league fixture art.
