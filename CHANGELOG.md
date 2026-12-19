# Changelog

All notable changes to **Hollyman Skin** are documented in this file.

## [Unreleased]

### Added
- **Manual graphics slots (no automatic scanning).** Companion now exposes four independent slots - Stadium Backgrounds, Stadium Insides, City Pictures and Trophies - and scans nothing until the user picks a folder or `config.xml` for one of them. Faces and kits are no longer part of the Companion graphics flow. Selections inside `graphics/logos`, `faces`, `kits` or old `Hollyman * Links` folders are rejected, FM running blocks any write, and `mapped`, `unresolved` and `conflicting pack(s)` are reported before a card can look ready.
- **External link roots.** Stadium and city output is staged under `%LocalAppData%\HollymanSkin\2.0.0-alpha.13\links\...` (with an isolated config copy in the skin's `_links` folder), never inside FM's `graphics` tree. Because FM27 only loads configs from its own graphics folder, these slots report `engineReadable: false` and a visible fallback warning instead of pretending to be Ready. Trophy selections stay engine-readable.
- **Stadium and city packs from any folder or drive.** Picking a folder outside `graphics` keeps the pack where it is instead of copying it into the FM user folder: Companion writes/updates that pack's `config.xml` (the original is kept as `config.xml.hollyman-backup`) and links only the matched photos into `Hollyman Stadium Links` / `Hollyman City Links`. On the same drive these are hard links, so no second copy of the images is stored; on another drive Windows cannot hard-link and only the matched photos are copied.
- **`config.xml` is the source of truth for paths.** Both the root and nested `config.xml` files under `graphics` are read: `from=` matches case-insensitively, with or without a file extension, and with `\` or `/`; `to=` understands `pictures/team|club|stadium/<id>/...`. Packs installed under any folder name (Sortitoutsi megapacks, custom configs) therefore map by FM27 id without renaming images.

### Notes
- **How FM27 binds graphics:** FM27 resolves an image by the `to=` target written in `config.xml`. When several packs map the same target, the folder FM loads last wins, which is why Companion keeps a single owner (the central link folder) and lists the other packs as conflicts. External folders are only link sources; they never compete for the picture slot.
- The stadium and city visibility stylesheet stays in sync with the installed packs, so the general views, FEA TV, the calendar FEA TV and the Club Overview stadium/city cards show or hide together.

### Fixed
- Choosing a stadium or city folder from another location no longer duplicates the whole pack inside `graphics`, and stale external paths are ignored instead of breaking discovery.
- With exactly one stadium or city pack inside `graphics` (and no external folder), the pack's own `config.xml` now owns the picture slot and no link folder is created; the merged link folder comes back only for several packs or an external folder.
- Link-folder images are named `hmstad_<id>` / `hmcity_<id>` instead of a bare `<id>`, so they no longer share a filename stem with each other or with logo/face packs (FM27 indexes graphics by stem and drops the clashing ones, which left the stadium and city cards drawing the default kit).

## [2.0.0-alpha.18] - 2026-12-19

### Added
- **Hardened conflict detection.** The slot counter now compares normalised `(channel, club)` keys: case, separators, stadium-id→club resolution and multiple stadiums for one club are handled, unresolvable ids are counted separately, and native `background` records are information only.
- **Bounded config scan.** Slot configs are read from the root and bounded subfolders, skipping backup, recovery, snapshot and disabled folders.

## [2.0.0-alpha.17] - 2026-12-19

### Added
- **Duplicate stadium config blocked.** The same canonical `config.xml` cannot fill both stadium slots; the selection is refused with `duplicateStadiumConfig` and the slot never claims Ready.
- **Snapshot isolation.** Snapshot inventory and recovery reports use the slot id, not the path.
- **Install from ZIP.** A skin ZIP is validated in a temporary folder (Zip-Slip, symlinks, size), its root is found automatically, the previous skin is snapshotted and the swap is atomic. A broken archive leaves the live skins folder untouched.

## [2.0.0-alpha.16] - 2026-12-19

### Added
- **Post-restore channel protection.** After an uninstall restores a graphics config, Companion adds `hmstadium` / `hmcity` records next to the original `background` entries, using the files already on disk. It is idempotent, and channels that cannot be resolved are reported instead of invented.
- **Explicit opt-out.** The uninstall dialog has "Keep Hollyman stadium/city channels" (on by default). Turning it off restores a clean config with no `hm` records.
- **Mode repair.** `hm-tv-stadium-mode.uss` is verified after a restore; both wrappers are set back to `display: flex` when a pack is configured.
- **Safer leftovers.** 0-byte EXE backups are rejected and the newest valid backup is kept.

### Changed
- Slot cards use a neutral external-link note, keep the long path under Details with Copy path, and explain unmatched trophy images in all 7 languages.

## [2.0.0-alpha.15] - 2026-12-19

### Added
- **Mandatory pre-restore snapshot.** Before an uninstall restores graphics, Companion writes the Stadium/City configs, a file inventory, rename logs and `state.json` to `%LocalAppData%\HollymanSkin\snapshots\<timestamp>\`. If the snapshot cannot be written, the restore does not run. Cleanup never deletes this folder.
- **Legacy rename reporting.** Renames use `.hollyman-renames.jsonl` (legacy `.tsv` still read). Without a log the config is restored but names stay, and the report says "legacy renames not reverted" instead of pretending a full rollback.
- **Recovery priority and archive safety.** Restore order is `config.xml.hollyman-backup` → verified recovery config → hm*-only cleanup. `links\*\restored` is never a source, and a restored archive is kept by later cleanups.

### Notes
- External link roots now live under `%LocalAppData%\HollymanSkin\2.0.0-alpha.15\links\...`.

## [2.0.0-alpha.14] - 2026-12-19

### Added
- **Config-only graphics slots.** Stadium Backgrounds, Stadium Insides and City Pictures now accept only a `config.xml`; the folder and ZIP pickers are gone from those cards. The trophy card keeps its own folder flow. The selected config's folder is the pack root, its original records are preserved and backed up, and the report shows mapped, unresolved, conflicting packs and the fallback warning.
- **Legacy leftover cleanup.** `cleanup_legacy_versions` removes old Companion EXE backups (the newest one stays), old link archives, stale `Hollyman * Links` folders and legacy state fields. User packs, the active skin, the current bundles and their backups are never removed. It runs on launch, after an install and from the Extras button, and is idempotent.
- **Graphics restore on uninstall.** Uninstall now offers "Also restore graphics settings" (on by default): Hollyman-written configs come back from their backups, recorded file renames are reverted, and an orphaned `hm-tv-fallback.jpg` is removed. A config the user edited afterwards is left alone.

### Notes
- External link roots under `%LocalAppData%\HollymanSkin\...` are outside FM's graphics tree; the UI reports `engineReadable: false` and a fallback warning instead of Ready.

## [2.0.0-alpha.13] - 2026-12-18

### Added
- **ASF-compatible stadium, city and alternative-view channels.** Stadium configs mapping `continent/<club>/logo|icon`, city configs mapping `nation/<club>/logo|flag|icon` and the alternative stadium view mapping `person/<club>/portrait` are translated into Hollyman's own `hmstadium` / `hmcity` slots. The person portrait channel is never written, so face packs cannot collide. Original config records stay untouched and are backed up.
- **Safe Hollyman link cleanup.** Install/Restore/Uninstall now removes `Hollyman * Links` folders under `graphics`; junctions and symlinks are removed without following them into the source packs, and the removed counts are logged separately.
- **Shared graphics roots are excluded.** `graphics/logos`, `kits`, `faces`, `players` and `portraits` are never scanned or written as stadium/city packs.
- **Trophy-specific scan message.** A trophy folder routed through the shared stadium scan now reports a trophy error instead of "No stadium image…".

### Notes
- The ASF stadium/city configs use the `continent` / `nation` resource channels as club-keyed photo slots; Hollyman keeps its own club-keyed slots, so FEA TV, the Overview, the trophy museum and the Calendar keep working together.

### Thanks
- Thanks to **Lucky Luke (ASF FM27)** for the ASF Skin architecture and the lineup, stadium, city and font-token ideas that guided this clean-room work.

## [2.0.0-alpha.12] - 2026-12-18

### Added
- **Permanent announcement standard.** Companion shows a one-time, language-aware toast when new club skins appear, and one dismissible Home popup per new app version. Dismissals are version-keyed, so they never loop while the next release still announces itself.

### Fixed
- **FM startup hang after the Braga wallpaper test.** The Braga/Vitória wallpaper and identity edits were reverted to the previously shipped alpha.11 state (SC Braga, Vitória SC) after `fm.exe` stopped responding on the opening screen (Windows Application Hang ID 1002, 18.12.2026 01:31:57). No USS error appears in `Player.log`; the Companion announcement and update-popup standard is unchanged.

### Docs
- Added `docs/UPDATE-BOOKLET.md`, the permanent update & usage booklet: what changed in 2.0.0-alpha.12, how existing users update (close FM27 and Companion, place the new files, Extras → Auto-Scan & Configure All, FM27 Preferences → Reset → Clear Cache, Interface → Reload Skin), and how the backups/rollback work. It is part of every release from now on and is kept in sync with `README.md`, this changelog and `app/CHANGELOG.md`.
- The same booklet is inside the Companion as a **Guide** tab, translated into all 7 UI languages (`en`, `tr`, `de`, `es`, `fr`, `it`, `pt`); each language file carries the same sections so future releases update the doc and the 7 `guide` blocks together.
- `docs/DESIGN-REFERENCE.md` records the permanent new-skin notification and Home update popup as rules 10.6–10.7, and the README theme counts now match the 7 leagues / 52 variants (Liga Portugal included).

## [2.0.0-alpha.11] - 2026-12-16

### Added
- Font choice for Hollyman's own widgets: Barlow Condensed, Anton and Rajdhani (OFL) plus an automatic Fira Sans fallback for Greek/Cyrillic, with an Alphabet selector in Companion Settings.
- Optional Faster Game Startup extra, with a SHA-256-named backup of the original bundle that is recorded before anything is patched.
- Liga Portugal themes: FC Porto, SL Benfica, Sporting CP, SC Braga and Vitória SC, with crests matched from the local FM graphics logo pack.

### Changed
- Club Overview stadium and city cards follow the installed packs: the visibility stylesheet is reconciled whenever the Extras screen reports their state.
- City packs only count real `hmcity` mappings, so a fallback-only config no longer claims to be ready.

### Fixed
- Trophy cards: one consistent band-free name row with the championship pill centred above it, clamped year lists, and compact-grid runner-up years hidden.
- Companion update prompt shows the release notes in the active language before downloading.
- Tactics player cards: the 2D kit overlay was crowding the card and is now hidden (`hm-pitch-kit-2d`), keeping the face, role bar and shirt number.
- Club Overview stadium backdrop: removed a 1-pixel dark seam inside `assets/hollyman-stadium-bg.png` that looked like a black line across the image when scaled.

## [2.0.0-alpha.8] - 2026-12-14

### Major Clean-Room Additions & Companion Overhaul
- **4-Column Illuminated Spotlight Trophy Gallery (`Club → Club History → Trophies`):** Replaced the single-column vanilla list with a full-width 4-column museum spotlight gallery (`WrappedObjectList` + original studio spotlight bay `museum-alcove.png`), showcasing large 3D competition trophies, centered theme-accented championship count badges on a sleek dark shelf band, competition titles, winning years, and runner-up/3rd-place footnotes — adapting automatically to all 47 themes and all screen resolutions.
- **3-Column Redesigned Club Overview (`Club → Overview`):**
  - **Left Column:** **3D-Framed Live Club Stadium Card** (`stadium-frame-3d.png`) displaying the real club stadium, stadium name, and live **Training (1–20)** & **Youth (1–20)** facility ratings, paired directly above a matching **3D-Framed Live Club City Card** displaying the real city photo and city name.
  - **Middle Column (Interactive 3-Tab Panel):** Instant switching between **First Team Squad**, **League Table**, and **Fixtures** (`BindingVariables` + native `BindableSwitchElement`, zero BepInEx).
  - **Right Column (Interactive 3-Tab Panel):** Instant switching between a **3-Column Illuminated Spotlight Trophy Wall**, **Club Objectives**, and **Finances**.
- **Club Profile → Facilities 3D-Framed Stadium Showcase:** Added the matching 3D-framed live club stadium card (with stadium name and Training/Youth ratings) cleanly above the stadium facility rows.
- **Streamlined Companion Extras Hub & Cross-PC Graphics Engine:**
  - Removed duplicate FEA TV Stadiums and Trophies cards from **Extras**, consolidating everything into one clean **All-in-One Graphics Manager** (Faces, 2D Kits, Stadiums, Cities, Trophies) with per-category **Get Pack**, **Use Folder**, and **Choose ZIP** actions plus 1-click **Auto-Scan & Configure All**.
  - Fixed the progress overlay to always show the exact category being installed/configured instead of "Setting up trophies".
  - Added automatic deep subfolder & custom folder-name discovery (up to 6 levels), automatic bare-numeric filename prefixing (`hmcity_<id>` / `hmstad_<id>`) to eliminate FM27 global Logo/Face filename clashes on every PC, automatic city pack setup during skin install, and independent `.hm-fea-tv-stadium-wrap` / `.hm-club-city-photo-wrap` auto-toggles so missing stadium or city packs never show FM27's procedural 3D kit fallback.

## [2.0.0-alpha.6] - 2026-12-14

### Major Clean-Room Additions & Critical Fixes
- **Redesigned Tactics Pitch Player Card (All 4 Views: Combined, In-Possession, Out-of-Possession, Dual):**
  - Borderless cut-out player faces (`44x44px`) sitting flush on top of the role bar alongside tightly-tucked, **match-adaptive real 2D kits** (`Team.KitHome` / `Team.KitAway` switched live by match location + `Team.KitHomeGK` for goalkeepers) with crisp dark-outlined squad numbers.
  - **Color-Coded Foot Strength Boots:** Original custom-drawn football boots dynamically colored **Green** (strong foot, 15–20), **Yellow** (reasonable/weak, 9–14), and **Red** (very weak/unused, 1–8) — positioned neatly below the player card for outfield players (never covering player names) and to the left of the face for goalkeepers.
  - **Right-Stacked Role Movement Badges:** Both In-Possession (top) and Out-of-Possession (bottom) movement icons stack cleanly on the right edge of the 2D kit with zero overlap, while preserving full-size crisp vanilla 5-star ratings.
- **All-in-One Graphics Hub in Companion Extras:** Fast non-blocking scanner across all 5 graphics categories (**Faces, 2D Kits, Stadiums, Cities, Trophies**) with 1-click **Auto-Scan & Configure All**, direct `sortitoutsi.net` pack links, and 1-click ZIP installer & configurator (7 languages).
- **FEA TV Stadium Centering, Auto-Detection & Fallback Fixes:** Locked `ScaleAndCrop` (`ScaleMode = 1`) on both Portal and Calendar FEA TV stadium backgrounds so every stadium photo centers cleanly with zero stretching or half-crops; automatically hides the dynamic stadium layer (`hm-tv-stadium-mode.uss`) when no stadium pack is installed and binds a clean dark floodlit backdrop (`hm-tv-fallback.jpg`) for unmapped clubs so FM27 never draws a procedural 3D kit texture; fixed `stadiums.rs` ignoring stale `/kits/hmstadium` records so Club IDs (e.g. Como → *Stadio Giuseppe Sinigaglia*) always map to the real FM27 stadium; expanded auto-setup across `Stadium`, `Stadiums`, `Backgrounds`, and `pictures/stadiums`.
- **Critical Backup Preservation, Self-Healing Upgrade & Graceful Restore:** Fixed `prune_backups()` in `apply.rs` so vanilla backups for `gameworld`, `tileslayouts`, and `global` are never deleted; added self-healing patching in `quick_advance.rs` so users upgrading from `alpha.4`/`alpha.5` receive Portal TV & Tactics cards automatically without Steam/Xbox Verify; made Uninstall/Restore recover gracefully without aborting on any missing legacy backup; tightened Companion Home vertical spacing.

## [2.0.0-alpha.5] - 2026-12-14

### Major Clean-Room Additions (Portal & Calendar FEA TV + Real Stadiums)
- **Portal Overview Redesign with Boxy Retro CRT `FEA TV` & Synced League Fixtures:** Redesigned the Portal center stage cleanly with **Messages** on the left, **Boxy Retro CRT `FEA TV`** at the top center, **League Fixtures** (`CompetitionSiteFixturesTile_4x6`, synced live with the League Table competition selector!) on bottom-left, **League Table** on bottom-right, and the full **Right Column** intact.
- **22 Official Club TV Channel Corner Logos:** Automatically displays the authentic official TV channel logo at the top-left of `FEA TV` when managing any of the 22 clubs (*FB TV, GS TV, BJK TV, BS TV, Real Madrid TV, Barça TV, MUTV, LFCTV GO, Chelsea TV, Arsenal TV, Juventus TV, Milan TV, Inter TV, BTV, Porto Canal, Sporting TV, Celtic TV, RangersTV, OLTV, FC Bayern.tv live, Al Ahly TV, Zamalek TV*) and stays completely clean for all other clubs.
- **Live Match-Venue Real Stadium Backgrounds + Automatic Configurator:** Displays the real stadium photo of wherever each match is played directly inside `FEA TV` on both Portal and Calendar screens. Added **FEA TV Stadium Backgrounds** to Companion **Extras** (`sortitoutsi-backgrounds-megapack` & Stadium-ID pack support) with a bundled pure-ID FM27 club-to-stadium mapping table (47,781 clubs) that automatically configures `graphics/Stadium/config.xml` with 1-click Undo and zero file renaming.
- **Calendar → Fixtures Left/Right Swap & Compact Square `FEA TV`:** Swapped the Calendar Fixtures layout across Large, Standard, and Small breakpoints (Selected Match + Compact Square 4:3 Retro CRT `FEA TV` on the **left**, Fixtures list on the **right**), showing the live match-venue stadium and official club TV channel bug for whichever fixture is selected.
- **Multi-Bundle Schema-3 Rust Delta Patcher:** Upgraded `hollyman-core` to patch all 3 vanilla FM27 UI bundles atomically (`gameworld`, `tileslayouts`, `global`) with SHA-256 backups and 1-click restore on Windows & macOS — zero BepInEx and zero SI copyright assets redistributed.

## [2.0.0-alpha.4] - 2026-12-14

### Hotfixes
- **Pre-Match Team Sheet Contrast Fix (`styles/hm-club-calendar.uss`):** Restored vanilla transparent `--data-tables-background` and explicitly protected `.me-team-sheet-body-licensed` starter & substitute list rows so the white-paper Match Team Sheet renders crisp black-on-white player names with zero dark navy bars.
- **Companion Theme-Switch Preservation (`hollyman-core`):** Fixed `swap_intro_panel_bg` so switching club themes never overwrites the Main Menu `FEA SKIN` emblem (`#intro-panel #MarketingBanner`), and prevented variant switches from overwriting the live cyclic Tactics pitch switcher rules (`pitch.uss`).

## [2.0.0-alpha.3] - 2026-12-14

### Major Clean-Room Additions (Zero BepInEx, Windows & macOS)
- **6 Leagues & 47 Theme Variants (42 Clubs + 2 Signature + 3 Special):** Reorganized Club themes into **Leagues** (*Bundesliga, Premier League, Serie A, La Liga, Süper Lig, Brasileirão Série A*) with 42 custom stadium wallpapers, club-tailored palettes, and crisp league & club crests across the Companion app.
- **In-Game Cyclic Tactics Pitch Switcher (`FM → 1/5 → 2/5 → 3/5 → 4/5 → 5/5`):** Built purely with native FM27 `BindableSwitchElement` + `SIStyleSetter` and 5 original seamless procedural grass textures (`tactics-pitch-1..5.png`). Switch pitch styles live on the Tactics screen (synced across both pitches in Dual/Both view) and persist across the session without reloading the skin.
- **Left-Side Instant Quick Advance Bar (`7D | 30D | Next Fixture`):** Built purely with native FM27 `BindingRemapper` (`human.GoOnHoliday`), `BindingSetter` hover pre-selection, `SIEnabled` (`holiday.CanConfirm`), and `GoOnHolidayEvent`. One-click 7-day, 30-day, or automatic Next Matchday advance directly from the secondary navigation bar — localized automatically into every FM27 language.
- **Dynamic FEA SKIN Branding:** Theme-colored **FEA SKIN** emblem on the FM27 Main Menu and dynamically color-synced **FEA SKIN** signature on the Companion Home screen.
- **Custom Dark Transition & Loading Experience:** Eliminated bright default FM27 magenta/pink flash when loading saves or returning to the Main Menu while preserving the animated spinning FM ball, and fixed player shirt number clipping (`...`) on the Tactics pitch.
- **Clean-Room Rust Delta Engine & Zero Warnings:** Pure-Rust UnityFS v8 / SerializedFile v22 delta patcher (`hm-quick-advance.json`, 0 Sports Interactive assets redistributed) with automatic SHA-256 backup and 1-click restore on Windows & macOS; cleaned `fixture-art.uss` so FM27 decodes every stylesheet with zero USS errors.

## [2.0.0-alpha.2] - 2026-12-13

### Multi-Resolution & License
- **FM27 Multi-Resolution & DPI Responsive Engine (`styles/hm-responsive.uss`):** Added clean-room Unity UI Toolkit responsive rules built exclusively against vanilla FM27 native breakpoints (`.low-res`, `.resolution-low`, `.resolution-high`, `.adaptive-scaling-settings-narrow`, `.compact`, `.scale-*`). Optimizes tile radii, padding, scrollbars, ellipsis overflow safety, tactics dual-pitch spacing, and `scale-and-crop` aspect ratio framing across 720p, 768p, 900p, 1080p, 16:10 MacBook Retina, 1440p, 21:9 Ultrawide, 4K, and 80%–160% UI zoom.
- **Companion Responsive Layout:** Improved window responsiveness across all desktop sizes (`minWidth: 680`, `minHeight: 500`), adaptive 1–4 column Themes grid, wrap-safe TitleBar/Settings/Extras rows, and responsive Home hero scaling.
- **MIT License:** Published standard MIT `LICENSE` at repository root with proper open-source attribution.

## [2.0.0-alpha.1] - 2026-12-13

### Clean-Room Rebuild
- **Complete Clean-Room Reset:** Permanently removed all legacy and external skin assets, lookup tables, binary patches, and stylesheets.
- **100% Original Hollyman 2.0 "Tactical Broadcast Slate" Architecture:** Built a brand-new, clean-room modular USS system (`hm-surfaces.uss`, `hm-controls.uss`, `hm-screens.uss`, `pitch.uss`, `backdrop.uss`, `main-menu.uss`) authored exclusively against vanilla Football Manager 27 native tokens (`Unity 6000.3.18f1`).
- **Phase 1 Clean-Room Foundation:** Original full-screen club wallpapers, 17 theme colour variants, 7 original procedural tactics grass surfaces (`tactics-pitch-1..7.png`), persistent Companion default pitch selector, clean 1–20 attribute & rating palette, and Windows & macOS parity with zero BepInEx.
