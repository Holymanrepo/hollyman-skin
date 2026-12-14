# Hollyman Skin Companion Changelog

## [Unreleased]

## [2.0.0-alpha.5] - 2026-12-14

### Companion & Skin Highlights
- **FEA TV Stadium Backgrounds Auto-Configurator (Extras):** Added a dedicated **FEA TV Stadium Backgrounds** card in Extras (linking to the `sortitoutsi-backgrounds-megapack`) backed by `hollyman-core`'s new `stadiums.rs` engine and a 47,781-club FM27 ID mapping table. Automatically configures `graphics/Stadium/config.xml` for both Club-ID (`sortitoutsi-backgrounds-megapack`) and Stadium-ID (`stadium_<ID>.jpg`) packs with zero file renaming, automatic backup, 1-click Undo, and automatic setup during skin install — localized across all 7 languages.
- **Multi-Bundle Schema-3 Clean-Room Patcher:** Upgraded `quick_advance.rs` & `state.rs` to apply, back up, and restore multi-bundle clean-room VTA/TilesLayout deltas across all 3 FM27 bundles (`gameworld`, `tileslayouts`, `global`) on Windows & macOS, powering the new Portal **Boxy Retro CRT `FEA TV`**, synced **League Fixtures + League Table**, **22 Official Club TV Channel Logos**, and the swapped **Calendar → Fixtures** layout with **Compact Square `FEA TV`**.

## [2.0.0-alpha.4] - 2026-12-14

### Hotfix
- **Preserve Main Menu `FEA SKIN` Logo Across Theme Switches:** Fixed `swap_intro_panel_bg` in `hollyman-core` so switching club/signature themes in Companion updates only `#intro-panel` wallpaper and never overwrites `#intro-panel #MarketingBanner` (`assets/fea-skin-logo.png`).
- **Preserve Cyclic Tactics Pitch Switcher (`pitch.uss`):** Stopped `write_variant_files` from overwriting the skin's cyclic `.hm-pitch-1..5` & `.hm-pitch-switch` rules when applying a theme variant.

## [2.0.0-alpha.3] - 2026-12-14

### Companion & Skin Highlights
- **Leagues Browser with 6 League Logos & 42 Club Crests:** Rebuilt the Club Themes section into 6 League folders (*Bundesliga, Premier League, Serie A, La Liga, Süper Lig, Brasileirão Série A*) featuring distortion-free dark-mode league emblems and all 42 club crests across 47 total theme variants.
- **Dynamic FEA SKIN Brand Signature:** Added a theme-aware **FEA SKIN** brand mark to the Companion Home screen that automatically adapts its colors to whichever skin/club variant is active.
- **Built-In Quick Advance & Cyclic Tactics Pitch Switcher:** Integrated pure-Rust clean-room UnityFS delta installation & automatic SHA-256 backup/restore for the in-game `7D | 30D | Next Fixture` Quick Advance bar and the live 6-state cyclic Tactics pitch switcher (`FM → 1/5 .. 5/5`) on both Windows & macOS — simplifying the Companion UI by removing redundant manual pitch/advance toggles.
- **Clean-Room & Stability Fixes:** Cleaned `fixture-art.uss` for zero FM27 USS decoder warnings, polished FM27 dark transition screens, and verified 60/60 Rust core tests and TypeScript/Vite production builds.

## [2.0.0-alpha.2] - 2026-12-13

### Multi-Resolution & License
- **FM27 Multi-Resolution & DPI Optimization (`hm-responsive.uss`):** Clean-room Unity USS responsive layer supporting 720p, 768p, 900p, 1080p, 16:10 MacBook Retina, 1440p, 21:9 Ultrawide, 4K, and 80%–160% FM27 UI scaling without text clipping or aspect-ratio distortion.
- **Responsive Companion UI:** Lowered minimum window size (`680×500`) and added responsive grids, wrap-safe rows, and adaptive hero/titlebar breakpoints for compact laptops through 4K monitors.
- **MIT License:** Standard MIT `LICENSE` added to the repository root.

## [2.0.0-alpha.1] - 2026-12-13

### Clean-Room Rebuild
- **Complete Clean-Room Reset:** Permanently removed all legacy and external skin files, lookup tables, binary patch modules, and stylesheets from both the skin and the Companion app.
- **Hollyman 2.0 "Tactical Broadcast Slate" Foundation:** Ships the clean-room, modular Hollyman 2.0 USS architecture (`hm-surfaces.uss`, `hm-controls.uss`, `hm-screens.uss`, `pitch.uss`) built strictly from vanilla FM27's native CSS token system, alongside 17 theme variants, 7 original tactics grass presets, official FM27 trophy pack setup, and 25-league fixture art.
