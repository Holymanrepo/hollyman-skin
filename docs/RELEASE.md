# Publishing Hollyman Skin & Hollyman Skin Companion

This guide covers the exact steps to publish **Hollyman Skin** and trigger automatic **Windows + macOS Universal** builds on `https://github.com/Holymanrepo/hollyman-skin`.

> **Permanent standard:** every version update must also follow the five steps in
> [`AGENTS.md`](../AGENTS.md): verify (`cargo test -p hollyman-core` +
> `npx tsc --noEmit`), package portable Windows + macOS artifacts, sync the 7
> languages (`README`, `docs/UPDATE-BOOKLET.md`, `app/src/i18n/*.ts` guide
> blocks), push and publish the GitHub Release, then report REA with full path,
> size and SHA-256 for every changed file.
>
> Portable packaging is `./scripts/Package-Portables.ps1 -Version <version>`.
> It stages the version's Windows portable EXE + `skin` folder and the macOS
> universal `.app`, adds a version-specific `README.md`, and writes
> `Hollyman-Skin-Windows <display> Port.zip.rar` and
> `Hollyman-Skin-MacOs <display>.zip.rar` (e.g. `Alpha 12` for
> `2.0.0-alpha.12`). WinRAR's `Rar.exe` is required for RAR; 7-Zip can only
> extract it. Both archives are verified with `rar t`.

## 1. One-Time Key Setup (Before First Release)

### A. Tauri App Updater Keys (Minisign)
Run once on any machine with Node.js:
```bash
cd app
npm install
npx tauri signer generate -w ~/.hollyman-skin/keys/updater.key
```
1. Copy the generated **public key** string into `app/src-tauri/tauri.conf.json` under `plugins.updater.pubkey`.
2. In GitHub (`https://github.com/Holymanrepo/hollyman-skin/settings/secrets/actions`), add:
   - `TAURI_SIGNING_PRIVATE_KEY`: full contents of `~/.hollyman-skin/keys/updater.key`
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`: your password (or leave empty if none)

### B. Skin Manifest Signing Keys (Ed25519)
When Rust is installed (or via a quick CI workflow/local cargo):
```bash
cd app
cargo run --package hollyman-cli -- keygen --out ~/.hollyman-skin/keys
```
1. Copy `~/.hollyman-skin/keys/manifest.pub` into `app/core/keys/manifest.pub`.
2. Keep `~/.hollyman-skin/keys/manifest.key` strictly offline (never commit `.key` files — `.github/workflows/guard.yml` blocks them).

---

## 2. Building Windows & macOS Companion Installers Automatically

You do **not** need a MacBook to build the macOS `.dmg`! GitHub Actions compiles BOTH platforms automatically:

1. Ensure versions match in `app/package.json`, `app/Cargo.toml`, `app/src-tauri/tauri.conf.json`, and `app/CHANGELOG.md` (e.g. `1.0.0`).
2. Push to `main` and push the release tag:
   ```bash
   git add .
   git commit -m "chore: release hollyman skin companion 1.0.0"
   git push origin main
   git tag app-v1.0.0
   git push origin app-v1.0.0
   ```
3. `.github/workflows/app-release.yml` automatically builds and publishes:
   - `Hollyman.Skin.Companion_1.0.0_x64-setup.exe` (Windows NSIS installer)
   - `Hollyman-Skin-Companion-1.0.0-portable.exe` (Windows Portable EXE)
   - `Hollyman.Skin.Companion_1.0.0_universal.dmg` (macOS Intel + Apple Silicon)
   - `SHA256SUMS.txt` and `channels/app.json` (auto-update feed)

---

## 3. Packaging & Publishing a Pure-Skin Update

```powershell
# 1. Package Windows & macOS manual ZIPs + skin ZIP
./scripts/Package-Skin.ps1 -Version 1.0.0

# 2. Dry-run manifest build & signature check
./scripts/Publish-Release.ps1 -Version 1.0.0 -GameBuild 27.2.0 -DryRun

# 3. Publish to GitHub Releases & commit signed channels/stable.json
./scripts/Publish-Release.ps1 -Version 1.0.0 -GameBuild 27.2.0
```
