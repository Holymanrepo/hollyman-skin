# Hollyman Skin Companion Changelog

## [Unreleased]

## [1.2.5] - 2026-12-12

### Added & Improved
- **Tactics · 8 Selectable Pitches (FM Default + 7 Grass Styles) + Bottom-Right Switcher:** Cycle seamlessly through 8 pitch styles (FM Default + Emerald Stripes, Classic Vertical, Premier Checkered, Night Floodlight, Summer Stadium, European Diagonal, Tactical Board) directly from the themed bottom-right switcher button on the tactics pitch — zero BepInEx, 100% identical on Windows & macOS.
- **Tactics · Effective Foot Boot Indicators (All 4 Views):** Preserves the side-by-side Player Face Portrait + Club Kit card layout while displaying 6-tier traffic-light colour-coded left and right boot icons (`assets/foot-left.png`, `assets/foot-right.png`) across **All**, **In Possession**, **Out of Possession**, and **Both** views.
- **Companion → Themes: Persistent Default Tactics Pitch Picker:** Pick your preferred default grass style inside the Companion app (`pitch.uss`), persisted automatically across FM27 launches and skin updates without BepInEx.
- **Global Top Sub-Bar · Quick Time-Skip (`7 Days | 30 Days | Next Match`):** Adds theme-adaptive quick-advance buttons across all screens with a built-in *"Don't show again"* safety confirmation modal, automatically localized in FM27's language (zero BepInEx, Windows & macOS byte-identical).
- **Club Overview · 3D Equal-Height Stadium & City Frames + Swapped Columns:** Refines Stadium and City cards to equal 50/50 height with theme-adaptive 3D beveled frames (`assets/card-3d-overlay.png`), clears header overlap, and swaps the middle/right columns so **First Team Squad / League Table / Fixtures** sit in the centre and **Trophy Showcase / Club Vision / Finances** sit on the right (`club-overview.hmpatch` upgraded to 33 verified objects across 3 bundles with clean vanilla-backup re-derivation on upgrades).

## [1.2.4] - 2026-12-12

### Added & Improved
- **Portal → Overview: Vintage Retro CRT TV Upcoming Match Hero:** Framed the Portal home screen's upcoming match hero exclusively inside an original walnut-cabinet **Retro CRT Television** (`assets/retro-tv-frame.png`) with subtle CRT scanline glass overlay (`assets/retro-tv-glass.png`), rotary VHF/UHF dials, glowing `CH 27` indicator, speaker grille, live stadium backdrop, 2-line wrap-safe club names, crisp 5-match form badges, win odds, weather, referee, and off-season summary fallback.
- **Calendar → Fixtures & Match Detail Card (All 17 Themes):** Added the horizontal Competition/Venue filter bar, clean 46px fixtures table (unclipped crests, scorers/countdown sub-rows, colour-coded result pills, theme-tinted selected indicator), and wide 11+9 split **Match Detail Card** featuring home stadium header, symmetric scorers, non-truncating match stats, theme-accented Player of the Match card, and full-height player ratings.
- **Tactics Screen Overhaul (Green Mowed Grass Pitch + Player Faces + Theme-Adaptive Chrome):** Replaced FM27's hardcoded teal Tactics chrome with theme-adaptive frames across all 17 variants, added an original dark-emerald mowed grass pitch (`assets/tactics-pitch.png`), muted readable position badges, and side-by-side **Player Face Portraits + Club Kits** on the tactics pitch (`club-overview.hmpatch` expanded to 23 verified objects across 3 bundles, zero BepInEx, Windows & macOS).

## [1.2.3] - 2026-12-12

### Fixed
- **Club Profile → Facilities Stadium Card Layout:** Fixed the stadium image (`#single-stadium-container > .fmu-stad-resim`) overlapping the stadium details rows on the Facilities screen by framing it as a crisp `200px` rounded top banner with full vertical room for capacity, pitch, and stadium metadata underneath.

## [1.2.2] - 2026-12-12

### Added & Fixed
- **Club History → Trophies (4-Column Theme-Adaptive Trophy Museum):** Fixed the duplicate stacked trophies on Club History → Trophies by including `ClubHistoryHonoursBlock` (6th object in `club-overview.hmpatch`) and adding full 4-column dark modern showcase styling in `club-overview.uss` that adapts automatically to all 17 Hollyman themes.
- **Safe Upgrade Backup Preservation:** Upgrading from `1.2.0` to `1.2.2` preserves the original vanilla FM27 bundle backup hash for clean Restore/Uninstall.

## [1.2.1] - 2026-12-12

### Updated
- **Extras → Cities Download Link:** Updated the sortitoutsi City Pack download button to point directly to the City Pictures Mega Pack (`https://sortitoutsi.net/content/44650/city-pictures-mega-pack`).

## [1.2.0] - 2026-12-11

### Added
- **Club Overview: Stadium, City & Theme-Adaptive Dark Modern Trophy Showcase (Zero BepInEx):** Built a clean-room cross-platform Rust object-level UnityFS patcher (`club_patch.rs`) that patches only 5 Club Overview body objects across 2 bundles (~33 KB embedded patch, leaving the Club Header and all other screens untouched) with full backup & one-click Restore/Uninstall on both Windows & macOS.
- **Extras: Stadiums & Cities Pack Managers:** Upgraded the Companion Extras screen with a 3-tab graphics manager (**Trophies | Stadiums | Cities**) supporting ZIP install, folder selection, one-click **Scan & link** from existing `graphics/` packs via hard links (supporting sortitoutsi, RR-Skin `stadium_*`/`rrc_*`, and Vitrex/Flut formats), automatic league/nation ID collision protection, trophy silhouettes, and clean Undo.

## [1.1.5] - 2026-12-11

### Updated
- **Bundled `v1.1.5` Clean Full-Bleed Stadium Wallpapers:** Ships the new Galatasaray (RAMS Park / ultrAslan), Beşiktaş (Çarşı), Trabzonspor (Papara Park), Fenerbahçe 120. Yıl, Frankenstein — Fenerbahçe, and Hollyman Crown Gold wallpapers directly inside the Windows `.exe` & macOS `.dmg` installers, with the bottom-left X/Discord box removed from all in-game menus.
- **Always Latest on GitHub Releases:** Companion `.exe` / `.dmg` releases now publish directly as the **Latest** GitHub release so users find the installer in one click.

## [1.1.4] - 2026-12-11

### Added & Fixed
- **Fenerbahçe 120. Yıl + Süper Lig Club Wallpapers:** Renamed `Fenerbahce Kadikoy` to **`Fenerbahçe 120. Yıl`** with the custom 120. Yıl Stadium wallpaper, and added dedicated 1920×1080 PNG wallpapers with team-recolored HOLYMAN 3 crests for **Galatasaray**, **Beşiktaş Kara Kartal**, and **Trabzonspor**.
- **Clean Main Menu Brand Layout:** Hidden the small top-left FM27 logo and external FM27 tutorials promo button; moved the HOLYMAN 3 + `X: Holyymann3` + **`Discord Hollyman`** card cleanly to the bottom-left tile slot and kept the bottom-right corner unobstructed.
- **Fixed External Browser Links in Companion:** Added `opener:default` capability and native Windows `ShellExecuteW` / macOS `open` browser launch inside `open_link` so clicking **`X: Holyymann3`** and **`Discord Hollyman`** reliably opens the user's default browser.

## [1.1.3] - 2026-12-11

### Added & Fixed
- **Direct Root USS Architecture (`backdrop.uss` + `main-menu.uss`):** Removed `@import` indirection and verified live on FM27 `v27.2.0` — HOLYMAN 3 logo (`204x48px`), Hollyman Crown Gold & Frankenstein — Fenerbahçe 32-bit PNG wallpapers, and full team-matched in-game backgrounds (top bar, left Messages, center Portal, right cards, zero fixed FM27 blue).
- **X & Discord Community Links:** Added clickable **X (`https://x.com/Holyymann3`)** and **Discord (`https://discord.gg/jFnycHRdt`)** pill buttons with official icons on the Companion Home screen (strictly allowlisted in `open_link`), updated `hollyman-banner.png` with Discord info, and removed the bottom-right corner badge overlap on `hollyman-menu-bg.png`.

## [1.1.2] - 2026-12-11

### Fixed
- **Root USS Architecture for Main Menu Logo, Banner & Wallpapers:** Moved `main.uss` and `main-menu.uss` to the skin root (`"Sheets": ["main.uss", "main-menu.uss"]`) with root-relative `url("assets/...")` paths and converted `frankenstein-menu-bg.png` to full 32-bit PNG so `#FM27Logo`, `#ClickableBannerButton`, and `#intro-panel` render reliably on both Windows & macOS vanilla FM27.
- **Dynamic Team-Matched In-Game & Main Menu Backgrounds:** Suppressed FM27's fixed blue texture (`#GameWorldBackground #background_image`, `#Card-frame`, `.tool-background-image`, `.ios-messages-content-block`, header `.sigradient` / `#EntityGradient`) and added a tintable floodlit stadium canvas (`assets/hollyman-stadium-bg.png`) so switching between any of the 17 club & special variants dynamically transforms both the Main Menu and every in-game screen's background while preserving 3D match pitch transparency.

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
