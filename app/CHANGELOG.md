# Hollyman Skin Companion Changelog

## [Unreleased]

### Companion
- **Manual graphics slots:** Extras now shows four independent slots (Stadium Backgrounds, Stadium Insides, City Pictures, Trophies) instead of the five-category auto hub. Nothing is scanned on startup or during skin install; a slot runs only after the user picks a folder or `config.xml`. Faces and kits leave the Companion flow.
- **Safety checks:** selections inside `graphics/logos`, `faces`, `kits` or old `Hollyman * Links` are rejected, a running FM27 blocks writes, and each slot reports mapped / unresolved / `conflicting pack(s)` before it can look ready.
- **External link roots:** stadium and city output is staged under `%LocalAppData%\HollymanSkin\2.0.0-alpha.13\links\...` plus an isolated `_links` config copy in the skin, never inside `graphics`. FM27 cannot read external link roots, so those slots show `engineReadable: false` with a fallback warning instead of a silent Ready.
- **Stadium and city packs from any folder or drive:** a folder picked outside `graphics` is used in place. Companion configures that pack's `config.xml` (original kept as `config.xml.hollyman-backup`) and links only the matched photos into the central `Hollyman Stadium Links` / `Hollyman City Links` folder, so the pack is never copied twice. Hard links are used on the same drive; Windows cannot hard-link across drives, so only the matched photos are copied there.
- **`config.xml` decides the paths:** root and nested configs under `graphics` are read with case-insensitive `from=` matching (with or without extension, `\` or `/`) and `to=` targets such as `pictures/team|club|stadium/<id>/...`.
- **FM27 binding note:** FM27 resolves each `to=` target and the folder it loads last wins when several packs map the same slot; Companion therefore keeps one owner and lists the others as conflicts. External folders are sources only and never compete for the slot.
- **Single pack:** with exactly one stadium/city pack inside `graphics` and no external folder, that pack's `config.xml` owns the slot and no link folder is created; the merged link folder returns for several packs or an external folder.
- **Link names:** link-folder images are `hmstad_<id>` / `hmcity_<id>`, so they no longer share a filename stem with each other or with logo/face packs (a stem clash made FM27 drop them and draw the default kit on the stadium and city cards).

## [2.0.0-alpha.18] - 2026-12-19

### Companion
- **Conflict detection hardened:** normalised `(channel, club)` keys are compared, so case differences, `\` vs `/`, stadium-id→club resolution and several stadiums for one club no longer create false conflicts. Unresolvable ids get their own counter.
- **Bounded subfolder scan:** slot configs are read from the slot root and bounded subfolders, skipping `.bak`, `recovery`, `snapshot`, `disabled` and reserved graphics roots.
- **Native backgrounds are information only:** `pictures/club|stadium/<id>/background` records no longer block Ready; they are shown as a separate info line.
- `alpha.16` and `alpha.17` releases and tags were not touched.

## [2.0.0-alpha.17] - 2026-12-19

### Companion
- **Duplicate stadium config blocked:** the same canonical config.xml cannot fill both stadium slots. The second selection is refused with `duplicateStadiumConfig`, the slot is not Ready and the card action is locked with a warning in all 7 languages.
- **Snapshot isolation:** snapshot inventory and recovery reports are keyed by slot id, not by path.
- **Install from ZIP:** Home can install a skin ZIP. The archive is validated in a temporary folder first (Zip-Slip, symlinks, size limits), the `hollyman-27` root is found automatically, an existing skin is snapshotted, and the swap is atomic. An invalid archive never touches the live skins folder.

## [2.0.0-alpha.16] - 2026-12-19

### Companion
- **Post-restore channel protection:** after an uninstall restores a graphics config, Companion adds the `hmstadium` / `hmcity` records back next to the original `background` entries, using the files already on disk. Idempotent; missing channels are reported as unresolved.
- **Opt-out:** the uninstall dialog has a second choice, "Keep Hollyman stadium/city channels" (on by default). Turning it off restores a clean config with no `hm` records.
- **Mode repair:** `hm-tv-stadium-mode.uss` is verified after a restore; both wrappers are set back to `display: flex` when a pack is configured.
- **Slot cards simplified:** the external link note is neutral, the long path moved under Details with Copy path, and the trophy unmatched line is explained in all 7 languages.
- **Safer leftovers:** 0-byte EXE backups are rejected, and the newest valid backup is kept.

## [2.0.0-alpha.15] - 2026-12-19

### Companion
- **Mandatory pre-restore snapshot:** before restoring graphics on uninstall, Stadium/City configs, a file inventory, rename logs and `state.json` are written to `%LocalAppData%\HollymanSkin\snapshots\<timestamp>\`. A failed snapshot aborts the restore, and cleanup never deletes that folder.
- **Legacy rename reporting:** JSONL rename logs (legacy TSV still read); without a log the config is restored but names stay, reported as "legacy renames not reverted".
- **Recovery priority and archive safety:** backup → verified recovery config → hm*-only cleanup; `links\*\restored` is never a source and is kept by later cleanups.

## [2.0.0-alpha.14] - 2026-12-19

### Companion
- **Config-only slots:** Stadium Backgrounds, Stadium Insides and City Pictures accept only a `config.xml` now; folder and ZIP selection is gone from those cards. The trophy card keeps its folder flow. The card shows the config path, pack root, mapped / unresolved / conflicting packs and the fallback warning.
- **Legacy cleanup:** a new cleanup pass removes old EXE backups (newest kept), old link archives, stale `Hollyman * Links` folders and legacy state fields. It runs on launch, after an install and from the Extras button, and never touches user packs, the active skin or current bundle backups.
- **Uninstall graphics restore:** the uninstall dialog has "Also restore graphics settings" (on by default). Configs are restored from their backups, recorded renames are reverted and an orphaned fallback file is removed; user-edited configs are left alone.

## [2.0.0-alpha.13] - 2026-12-18

### Companion
- **ASF-compatible stadium/city/alternative-view channels:** `continent/<club>` stadium records, `nation/<club>` city records and the alternative stadium view (`person/<club>/portrait`) now map into Hollyman's `hmstadium` / `hmcity` slots. The person portrait channel is deliberately not written, so face packs never collide. Original config records are preserved and backed up first.
- **Safe Hollyman link cleanup:** `Hollyman * Links` folders under `graphics` are removed on install/restore/uninstall; junctions and symlinks are deleted without following them into the source packs, and the counts are logged.
- **Reserved graphics roots:** `graphics/logos`, `kits`, `faces`, `players` and `portraits` are excluded from stadium/city discovery and config rewriting.
- **Trophy-specific scan message:** a trophy folder that reaches the shared stadium scan reports a trophy problem, not a stadium one.

Thanks to **Lucky Luke (ASF FM27)** for the ASF Skin architecture and the lineup, stadium, city and font-token ideas studied in this clean-room work.

## [2.0.0-alpha.12] - 2026-12-18

### Companion
- **New-skin toast:** when the variant catalogue gains a club skin, Companion announces it once in the active UI language. The first run stores the current catalogue silently (`hollyman.announced.skins.v1`), so existing skins are never announced as new.
- **Home update popup:** a new Companion version opens one clean, dismissible popup on Home. Dismissal is stored for that exact version (`hollyman.dismissed.update.v1`), so it cannot loop in this or a later run, while the next version announces itself again. Choosing update still opens the release-notes confirmation before anything downloads.
- **Dialog and Home polish:** dialogs use a header/body/footer structure with a themed top accent, the Home status is a tone-coloured pill, and the version facts sit on a readable glass strip.
- **Braga/Vitória wallpaper experiment reverted:** after FM27 stopped responding on the opening screen (Windows Application Hang), the two club wallpapers and identities returned to their alpha.11 state (SC Braga, Vitória SC). The announcement standard is unaffected.

### Docs
- **Update & Usage Booklet:** `docs/UPDATE-BOOKLET.md` is now permanent. For 2.0.0-alpha.12 it lists the announcement standard, the Braga/Vitória revert, the step-by-step update order for existing users, and the backup/rollback rules. Every future release updates its sections and keeps them in sync with `README.md` and both changelogs.
- **Guide tab:** the same booklet is built into Companion in all 7 UI languages (`en`, `tr`, `de`, `es`, `fr`, `it`, `pt`), under **Guide** in the title bar. Each language file holds the identical `guide` structure, so a release updates the document and the 7 blocks together.

## [2.0.0-alpha.11] - 2026-12-16

### Companion & Skin Highlights
- **Font choice for Hollyman's widgets:** `hm-font.uss` is written by Companion, scoped to `hm-` selectors and applied through `--typography-family-thematic` / `--typography-family-primary` (never `-unity-font-definition`). Ships Barlow Condensed, Anton and Rajdhani (OFL) plus Fira Sans as an automatic Greek/Cyrillic fallback, with a manual Alphabet selector and one-click "game default".
- **Optional Faster Game Startup extra:** a self-made delta makes the splash videos skippable and removes the photosensitivity warning delay. The original `initscene` bundle is backed up with its SHA-256 and restored in one click; a game update makes it refuse to apply instead of corrupting the file.
- **Trophy cards:** one continuous theme-coloured dark band across every card (also when a club has zero wins), clamped year lists in the full-page gallery, compact grid hides runner-up/third-place years, and the undefined `--hollyman-bg-dark` variable was fixed.
- **Liga Portugal themes:** FC Porto, SL Benfica, Sporting CP, SC Braga and Vitória SC, with the league tab renamed World Leagues and crests taken from the local logo pack.
- **FM 27.2.1 support:** the UI delta still applies to the 27.2.1 bundles.

## [2.0.0-alpha.10] - 2026-12-15

### Companion Fixes
- **City Packs Found by Content:** a folder holding `hmcity_*`, `rrc_*` or `city_<id>` images is now treated as a city pack whatever it is called, so packs extracted as "sortitoutsi Team City Backgrounds ..." are configured instead of ignored.
- **One City Pack Owns the City Card:** every configured city pack writes a record for every club, so two packs always overwrite each other. Only the pack with the most photos is configured now; the `hmcity` records of the others are removed after their config.xml is backed up.
- **Stadium Packs:** already limited to one owner in alpha.9; the same clean-up now applies to cities.
- **FM 27.2.1 Supported:** the UI delta still applies to the 27.2.1 bundles (verified), and the game build list now includes 27.2.1, so a game update no longer leaves the skin without its stadium and city cards after Companion is run again.

## [2.0.0-alpha.9] - 2026-12-15

### Companion Fixes
- **One Stadium Pack Owns the Club Photos:** When several stadium packs sit side by side (`Stadium`, `Stadiums`, `backgrounds`, `sortitoutsi …`), only the pack covering the most clubs now supplies `kits/hmstadium`; the others are cleaned (with a backup). Before, every pack mapped the same clubs and FM27 showed the photo of whichever folder it read last, so the stadium did not match the club.
- **`stadium_<id>` Packs Fully Matched:** A number after `stadium_` is now also tried as a club id, so packs that use club ids under that prefix are no longer dropped silently.
- **Honest Log Labels and Errors:** Stadium graphics errors are no longer logged as "Trophies"; a failed `config.xml` setup during a ZIP install is reported instead of being swallowed; auto-setup no longer hides city/stadium failures; unmapped images are counted in the log.
- **Write-Failure Message Includes the Cause:** A refused `skins` folder now shows the operating system's reason and mentions Windows Security Controlled folder access, instead of a generic "read-only" hint.
- **Re-Runs Match New Images:** `hmstad_<id>` files, new images and config records pointing at deleted files no longer leave a folder stuck on "Ready".
- **Correct FM Year Folder:** A remembered `Football Manager 26` user folder is ignored and rediscovered instead of receiving FM27 packs.

## [2.0.0-alpha.8] - 2026-12-14

### Companion & Skin Highlights
- **Illuminated 4-Column Spotlight Trophy Gallery (Club History → Honours):** Clean-room native `WrappedObjectList` museum layout featuring studio spotlight alcoves, crisp 3D trophies, theme-adaptive gold championship pills on sleek dark shelf strips, bold competition titles, centered winning years, and bottom-pinned runner-up/third-place footnotes across all 47 themes.
- **3-Column Theme-Adaptive Club Overview & Facilities 3D Stadium:** Redesigned Club Overview with 3D-framed live Stadium + City showcase cards (showing Training & Youth Facility ratings), interactive Squad / League Table / Fixtures tabs in the center column, and 3-column Spotlight Trophies / Club Objectives / Finances tabs on the right — plus matching 3D-framed live Stadium showcase on the Club Facilities screen.
- **Streamlined All-in-One Graphics Manager & Cross-PC Auto-Detection:** Simplified Extras by removing duplicate Stadium and Trophy cards into one clean 5-category Graphics Hub (**Faces, 2D Kits, Stadiums, Cities, Trophies**) with per-category **Use Folder** / **Choose ZIP** / **Get Pack** buttons, accurate per-category progress labels, deep nested `config.xml` scanning, and automatic bare-numeric filename prefixing (`hmcity_<id>` / `hmstad_<id>`) to eliminate FM27 global stem clashes on every PC.

## [2.0.0-alpha.7] - 2026-12-14

### Companion Hotfix
- **Eliminated False "Repair Needed" Loop After Install:** `stadiums::sync_skin_tv_stadium_mode()` now records the updated SHA-256 hash of `styles/hm-tv-stadium-mode.uss` inside `state.json` via `update_recorded_hash`, so installing or updating Hollyman Skin with a stadium pack immediately shows **Up to Date** with zero spurious repair prompts.
- **Instant In-App Update Detection:** Prioritized `releases/latest/download/latest.json` ahead of `raw.githubusercontent.com/main/channels/app.json` in Tauri updater endpoints, eliminating the 5-minute CDN delay when checking for new Companion updates.

## [2.0.0-alpha.6] - 2026-12-14

### Companion & Skin Highlights
- **All-in-One Graphics Hub (Extras):** Added a fast, non-blocking 5-category graphics scanner (**Faces, 2D Kits, Stadiums, Cities, Trophies**) with 1-click **Auto-Scan & Configure All**, `sortitoutsi.net` pack links, and 1-click ZIP install/setup across all 7 languages.
- **Tactics Pitch Player Card Redesign:** Ships clean-room borderless cut-out faces, live match-adaptive real 2D kits (Home/Away/GK), color-coded Green/Yellow/Red foot-strength boots (below card for outfield, left of face for GK), and right-stacked IP/OOP role movement badges across all 4 tactics views.
- **Critical Backup, Upgrade & Restore Fixes:** Fixed `prune_backups()` so patched-bundle vanilla backups are always preserved; added self-healing `quick_advance` upgrades for users upgrading from `alpha.4`/`alpha.5` (restoring missing Portal TV automatically); made Uninstall/Restore complete gracefully even when a prior alpha pruned a backup; fixed `stadiums.rs` stale `hmstadium` overrides (e.g. Como → *Stadio Giuseppe Sinigaglia*), added clean dark floodlit stadium fallback (`hm-tv-fallback.jpg`) + `hm-tv-stadium-mode.uss` auto-toggle, locked `ScaleAndCrop` TV stadium centering, and tightened Companion Home screen spacing.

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
