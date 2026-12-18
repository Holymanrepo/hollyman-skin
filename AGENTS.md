# Repository rules

## Permanent release standard

Every new version update runs the following without waiting for a separate request:

1. **Verify:** `cargo test -p hollyman-core` and `npx tsc --noEmit` must pass.
2. **Package:** produce the portable Windows artifact and the macOS artifacts
   (the existing `.github/workflows/app-release.yml` builds the Windows
   NSIS/portable EXE and the macOS universal app/DMG; skin ZIPs come from
   `scripts/Package-Skin.ps1`). Then run
   `scripts/Package-Portables.ps1 -Version <version>`: it downloads that
   version's portable EXE, macOS `.app` and skin ZIP, puts a version-specific
   `README.md` (release notes, install, Auto-Scan & Configure All, FM27 cache
   clear, rollback) into both stages, and produces
   `Hollyman-Skin-Windows <display> Port.zip.rar` and
   `Hollyman-Skin-MacOs <display>.zip.rar` (`<display>` is `Alpha 12` for
   `2.0.0-alpha.12`). RAR creation needs WinRAR's `Rar.exe` (7-Zip cannot
   create RAR); every archive is integrity-tested with `rar t`.
3. **Sync all 7 languages:** `README`, `docs/UPDATE-BOOKLET.md` and the `guide`
   blocks in `app/src/i18n/{en,tr,de,es,fr,it,pt}.ts`.
4. **Publish:** push the commit to `Holymanrepo/hollyman-skin` and create or
   update the matching GitHub Release. A version bump in
   `app/src-tauri/tauri.conf.json`, `app/package.json` or `app/Cargo.toml`
   triggers `app-autotag.yml`, which tags `app-v<version>` and dispatches
   `app-release.yml`.
5. **Report:** finish with a short REA report (Root / Evidence / Action) that
   includes each changed file's full path, size and SHA-256, the test results,
   the push/release status and the user verification/rollback order.

## Protected structures

Never break or replace these while working:

- FEA TV layout and `.hm-*` / `#hm-*` selector isolation.
- `museum.uss`, `hm-font.uss` and the font system.
- The startup-boost patch and its backups.
- `dist/hm-quick-advance.before-match-face.json` and every
  `hollyman-companion.exe.bak-*` backup.
