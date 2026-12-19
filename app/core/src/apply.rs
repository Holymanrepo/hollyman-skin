//! Installing, updating and repairing. One code path serves all three: the
//! plan says which files differ, and only those are touched.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::discover::GameInstall;
use crate::error::{Error, IoContext, Result};
use crate::gamever::{self, Compatibility};
use crate::journal::{self, Journal, SkinJournal, NEW, OLD};
use crate::manifest::{Bundle, Manifest};
use crate::plan::{self, BundleStatus, Plan, SkinStatus};
use crate::report::{Context, Meter, Step};
use crate::state::{HashCache, Installed, PlacedBundle, PlacedFile, PlacedSkin, State};
use crate::{net, process, util, Platform, SKIN_FOLDER};

#[derive(Clone, Copy, Debug, Default)]
pub struct InstallOptions {
    /// Replace files that match no known hash. Only ever set after the user
    /// has read a clear warning.
    pub force: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallReport {
    pub version: String,
    pub replaced: Vec<String>,
    pub skipped: Vec<String>,
    pub skin_replaced: bool,
    /// The skin folder is a git working copy and was left alone.
    pub skin_dev_copy: bool,
    /// Non-fatal problems the player must know about, e.g. the game's UI
    /// bundles could not be patched so stadium and city photos will not show.
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// Fails when the manifest needs a newer app than the one running.
pub fn check_min_app(manifest: &Manifest, app_version: &str) -> Result<()> {
    let (Ok(required), Ok(running)) = (
        semver::Version::parse(&manifest.skin.min_app),
        semver::Version::parse(app_version),
    ) else {
        return Ok(());
    };
    if required > running {
        return Err(Error::AppTooOld {
            required: required.to_string(),
            running: running.to_string(),
        });
    }
    Ok(())
}

pub fn not_writable(path: &Path, game: Option<&GameInstall>, platform: Platform) -> Error {
    let hint = match (game, platform) {
        (Some(game), _) if game.protected => {
            "Game Pass keeps this folder locked, so Hollyman Skin Companion cannot change it. Use the manual steps in the README instead."
        }
        (Some(_), Platform::Win) => "Restart Hollyman Skin Companion as administrator and try again.",
        (Some(_), Platform::Mac) => {
            "Open System Settings > Privacy & Security > App Management, allow Hollyman Skin Companion, then try again."
        }
        (None, Platform::Win) => {
            "Check the folder exists and is not read-only, or choose another folder in Settings. If Windows Security shows a Controlled folder access block, allow Hollyman Skin Companion there too."
        }
        (None, _) => "Check the folder exists and is not read-only, or choose another folder in Settings.",
    };
    Error::NotWritable {
        path: path.to_path_buf(),
        hint: hint.to_string(),
    }
}

/// Same as [`not_writable`], but keeps the operating system's own reason so the
/// log says *why* the folder was refused (locked by OneDrive, a permission
/// error, a path that is a file, …) instead of only "cannot write".
fn not_writable_with(path: &Path, platform: Platform, cause: &std::io::Error) -> Error {
    let base = not_writable(path, None, platform);
    match base {
        Error::NotWritable { path, hint } => Error::NotWritable {
            path,
            hint: format!("{hint} ({cause})"),
        },
        other => other,
    }
}

struct Job<'m> {
    bundle: &'m Bundle,
    status: BundleStatus,
    on_disk: Option<String>,
    staged: PathBuf,
}

/// Refuses a game that is older than every build the release supports.
pub fn check_game_version(game: Option<&str>, supported: &[String]) -> Result<()> {
    match (game, gamever::compatibility(game, supported)) {
        (Some(game), Compatibility::Older) => Err(Error::GameTooOld {
            game: game.to_string(),
            required: supported.join(" or "),
        }),
        _ => Ok(()),
    }
}

pub fn install(
    ctx: &Context<'_>,
    manifest: &Manifest,
    game: &GameInstall,
    user_dir: &Path,
    options: InstallOptions,
) -> Result<InstallReport> {
    let dirs = &ctx.dirs;
    dirs.ensure()?;
    check_min_app(manifest, &ctx.app_version)?;
    ctx.log(format!(
        "Install of Hollyman Skin {} requested (app {}, {})",
        manifest.skin.version,
        ctx.app_version,
        ctx.platform.label()
    ));

    // 1. Never work under a running game.
    if process::game_running(&game.root) {
        return Err(Error::GameRunning);
    }
    journal::recover(dirs, &|line| ctx.log(line))?;

    let release = manifest
        .platform(ctx.platform)
        .ok_or_else(|| Error::PlatformNotReleased(ctx.platform.label().to_string()))?;
    // The skin does not work on a game older than the builds it was made
    // for, so this is refused outright. Install anyway does not override it.
    check_game_version(gamever::read(&game.bundle_dir).as_deref(), &release.game_builds)?;
    let mut state = State::load(dirs);
    let mut cache = HashCache::load(dirs);
    let plan: Plan = plan::build(ctx, manifest, game, user_dir, &state, &mut cache)?;
    for bundle in &plan.bundles {
        ctx.log(format!("  {}: {:?}", bundle.name, bundle.status));
    }
    ctx.log(format!("  skin folder: {:?}", plan.skin));

    let missing = plan.missing();
    if !missing.is_empty() {
        return Err(Error::MissingGameFiles { names: missing });
    }
    let blocked = plan.blocked();
    if !blocked.is_empty() && !options.force {
        return Err(Error::Blocked { names: blocked });
    }
    if !blocked.is_empty() {
        ctx.log(format!("Install anyway was chosen for: {}", blocked.join(", ")));
    }

    // 2. Probe target folders before anything is downloaded.
    // Pure-skin releases (bundles: []) never touch the game bundle directory,
    // so even Game Pass / read-only installs succeed seamlessly.
    let skins_dir = user_dir.join("skins");
    let replace_skin = plan.skin.needs_replacing();
    let needs_bundles = plan.bundles.iter().any(|b| b.needs_replacing());
    if needs_bundles && !util::probe_writable(&game.bundle_dir) {
        return Err(not_writable(&game.bundle_dir, Some(game), ctx.platform));
    }
    if replace_skin {
        fs::create_dir_all(&skins_dir)
            .map_err(|error| not_writable_with(&skins_dir, ctx.platform, &error))?;
        if !util::probe_writable(&skins_dir) {
            return Err(not_writable(&skins_dir, None, ctx.platform));
        }
    }

    let staging = dirs.staging();
    let mut jobs: Vec<Job<'_>> = Vec::new();
    for planned in &plan.bundles {
        if !planned.needs_replacing() {
            continue;
        }
        let bundle = release
            .bundles
            .iter()
            .find(|b| b.name == planned.name)
            .expect("plan is built from the manifest");
        jobs.push(Job {
            bundle,
            status: planned.status.clone(),
            on_disk: planned.on_disk.clone(),
            staged: staging.join(format!("{}.bundle", bundle.patched)),
        });
    }
    let skin_zip = staging.join(format!("{}.zip", manifest.skin.folder.sha256));

    // 3. Download to staging and verify every file before anything is touched.
    {
        let mut meter = Meter::new(ctx, Step::Downloading, 0.0, 70.0, plan.download_bytes, true);
        for job in &jobs {
            fetch_verified(
                ctx,
                &job.bundle.url,
                &job.staged,
                &job.bundle.patched,
                job.bundle.size,
                &job.bundle.name,
                &mut meter,
            )?;
        }
        if replace_skin {
            let folder = &manifest.skin.folder;
            fetch_verified(ctx, &folder.url, &skin_zip, &folder.sha256, folder.size, "skin folder", &mut meter)?;
        }
    }

    // 4. Back up each original, named by its hash, unless that backup exists.
    let backup_dir = dirs.backup_dir(ctx.platform);
    fs::create_dir_all(&backup_dir).ctx(|| format!("Could not create {}", backup_dir.display()))?;
    let mut backups: Vec<(String, Option<String>)> = Vec::new();
    {
        let to_back_up: u64 = jobs
            .iter()
            .filter(|job| matches!(job.status, BundleStatus::Original | BundleStatus::Unknown))
            .filter_map(|job| fs::metadata(game.bundle_dir.join(&job.bundle.name)).ok())
            .map(|meta| meta.len())
            .sum();
        let mut meter = Meter::new(ctx, Step::BackingUp, 70.0, 80.0, to_back_up, true);
        for job in &jobs {
            let name = &job.bundle.name;
            let backup = match (&job.status, &job.on_disk) {
                (BundleStatus::Original | BundleStatus::Unknown, Some(hash)) => {
                    let target = dirs.backup_file(ctx.platform, hash);
                    if backup_is_good(&target, hash) {
                        ctx.log(format!("Backup of {name} already exists"));
                    } else {
                        let part = util::with_suffix(&target, ".part");
                        util::copy_verified(
                            &game.bundle_dir.join(name),
                            &part,
                            hash,
                            |bytes| meter.add(bytes, name),
                            || ctx.cancelled(),
                        )?;
                        util::rename_retry(&part, &target)?;
                        ctx.log(format!("Backed up {name} as {hash}"));
                    }
                    Some(hash.clone())
                }
                // An earlier Hollyman release file: the backup was made when it was first replaced.
                _ => known_backup(ctx, &state, job.bundle),
            };
            backups.push((name.clone(), backup));
        }
    }

    // 5. Write each new file beside its target. Still safe to cancel.
    let mut journal = Journal {
        bundle_dir: game.bundle_dir.clone(),
        bundles: jobs.iter().map(|job| job.bundle.name.clone()).collect(),
        skin: None,
        committed: false,
    };
    let skin_new = skins_dir.join(format!("{SKIN_FOLDER}{NEW}"));
    let skin_old = skins_dir.join(format!("{SKIN_FOLDER}{OLD}"));
    let skin_target = skins_dir.join(SKIN_FOLDER);
    let mut skin_files: Vec<PlacedFile> = Vec::new();

    let staged = (|| -> Result<()> {
        let total: u64 = jobs.iter().map(|job| job.bundle.size).sum();
        let mut meter = Meter::new(ctx, Step::Staging, 80.0, 92.0, total, true);
        for job in &jobs {
            let name = &job.bundle.name;
            let beside = util::with_suffix(&game.bundle_dir.join(name), NEW);
            util::copy_verified(
                &job.staged,
                &beside,
                &job.bundle.patched,
                |bytes| meter.add(bytes, name),
                || ctx.cancelled(),
            )
            .map_err(|error| match error {
                Error::Io { .. } if !util::probe_writable(&game.bundle_dir) => {
                    not_writable(&game.bundle_dir, Some(game), ctx.platform)
                }
                other => other,
            })?;
        }
        if replace_skin {
            meter.note("skin folder");
            util::remove_dir_retry(&skin_new)?;
            util::remove_dir_retry(&skin_old)?;
            skin_files = extract_skin(&skin_zip, &skin_new)?;
        }
        if ctx.cancelled() {
            return Err(Error::Cancelled);
        }
        Ok(())
    })();
    if let Err(error) = staged {
        journal.clean_up();
        let _ = util::remove_dir_retry(&skin_new);
        return Err(error);
    }

    // 6. Swap by rename. From here on the install runs to the end or rolls back.
    if replace_skin {
        journal.skin = Some(SkinJournal {
            skins_dir: skins_dir.clone(),
            had_previous: skin_target.exists(),
        });
    }
    journal.save(dirs)?;
    ctx.progress(Step::Swapping, "", 92.0, false);
    if process::game_running(&game.root) {
        journal.clean_up();
        Journal::clear(dirs);
        return Err(Error::GameRunning);
    }

    let swapped = (|| -> Result<()> {
        for (index, job) in jobs.iter().enumerate() {
            let target = game.bundle_dir.join(&job.bundle.name);
            util::rename_retry(&target, &util::with_suffix(&target, OLD))?;
            util::rename_retry(&util::with_suffix(&target, NEW), &target)?;
            cache.forget(&target);
            let percent = 92.0 + 5.0 * ((index + 1) as f32 / jobs.len().max(1) as f32);
            ctx.progress(Step::Swapping, &job.bundle.name, percent, false);
        }
        if replace_skin {
            if skin_target.exists() {
                if plan::is_dev_copy(&skin_target) {
                    return Err(Error::other("The skin folder became a git working copy during the install."));
                }
                util::rename_retry(&skin_target, &skin_old)?;
            }
            util::rename_retry(&skin_new, &skin_target)?;
        }
        Ok(())
    })();
    if let Err(error) = swapped {
        ctx.log(format!("Swap failed: {error}. Rolling back."));
        let rolled_back = journal.roll_back(&|line| ctx.log(line));
        cache.save(dirs);
        if rolled_back.is_ok() {
            Journal::clear(dirs);
        }
        return Err(error);
    }

    // 7. Record what was placed, then commit.
    ctx.progress(Step::Finishing, "", 97.0, false);
    let previous = state.installed.take();
    let mut bundles: Vec<PlacedBundle> = Vec::new();
    for planned in &plan.bundles {
        let bundle = release.bundles.iter().find(|b| b.name == planned.name).expect("in manifest");
        let backup = match backups.iter().find(|(name, _)| name == &planned.name) {
            Some((_, backup)) => backup.clone(),
            None => previous
                .as_ref()
                .and_then(|p| p.bundles.iter().find(|b| b.name == planned.name))
                .and_then(|b| b.backup.clone())
                .or_else(|| existing_backup(ctx, bundle)),
        };
        bundles.push(PlacedBundle {
            name: planned.name.clone(),
            sha256: bundle.patched.clone(),
            backup,
        });
    }
    let skin = if replace_skin {
        Some(PlacedSkin {
            sha256: manifest.skin.folder.sha256.clone(),
            files: skin_files,
        })
    } else {
        previous.and_then(|p| p.skin).filter(|_| plan.skin == SkinStatus::Current)
    };
    state.installed = Some(Installed {
        version: manifest.skin.version.clone(),
        platform: ctx.platform,
        installed_at: util::now_unix(),
        bundles,
        skin,
    });
    // Preserve user's explicitly chosen theme variant or disabled fixture art after skin replacement.
    if replace_skin && skin_target.is_dir() && !plan::is_dev_copy(&skin_target) {
        if let Some(slug) = state.active_variant.clone() {
            if let Some(variant) = crate::variants::find(&slug) {
                let _ = crate::variants::write_variant_files(&skin_target, variant, &mut state);
            }
        }
        if !state.fixture_art_enabled {
            let _ = crate::fixture_art::apply_toggle(&skin_target, false, &mut state);
        }
    }
    let mut ui_warnings: Vec<String> = Vec::new();
    if skin_target.is_dir() {
        match crate::quick_advance::ensure_installed(ctx, game, &skin_target, &mut state) {
            Ok(outcome) => {
                if let Some(warning) = outcome.warning {
                    ui_warnings.push(warning);
                }
            }
            Err(error) => ui_warnings.push(error.to_string()),
        }
    }
    // Graphics are manual slots now: install never scans or links them.
    state.save(dirs)?;
    journal.committed = true;
    journal.save(dirs)?;
    journal.clean_up();
    // Post-install housekeeping: old versions, archives and link folders.
    let _ = crate::cleanup::cleanup_legacy_versions(ctx, &mut state);
    Journal::clear(dirs);
    cache.save(dirs);

    let _ = util::remove_dir_retry(&staging);
    prune_backups(ctx, manifest, &state);

    let replaced_names: Vec<String> = jobs.iter().map(|job| job.bundle.name.clone()).collect();
    let skipped_names: Vec<String> = plan
        .bundles
        .iter()
        .filter(|b| b.status == BundleStatus::Installed)
        .map(|b| b.name.clone())
        .collect();

    let report = InstallReport {
        version: manifest.skin.version.clone(),
        replaced: replaced_names,
        skipped: skipped_names,
        skin_replaced: replace_skin,
        skin_dev_copy: plan.skin == SkinStatus::DevCopy,
        warnings: ui_warnings,
    };
    ctx.log(format!(
        "Installed Hollyman Skin {}: {} bundle(s) replaced, {} already current, skin folder {}",
        report.version,
        report.replaced.len(),
        report.skipped.len(),
        if report.skin_replaced { "replaced" } else { "left as it was" }
    ));
    ctx.progress(Step::Finishing, "", 100.0, false);
    Ok(report)
}

fn fetch_verified(
    ctx: &Context<'_>,
    url: &str,
    dest: &Path,
    sha256: &str,
    size: u64,
    label: &str,
    meter: &mut Meter<'_, '_>,
) -> Result<()> {
    if ctx.cancelled() {
        return Err(Error::Cancelled);
    }
    // A verified file left by an earlier, cancelled run is reused.
    if dest.is_file() && util::sha256_file(dest, |_| {})? == sha256 {
        meter.add(size, label);
        ctx.log(format!("Reusing downloaded {label}"));
        return Ok(());
    }
    ctx.log(format!("Downloading {label} from {url}"));
    net::download(url, dest, sha256, size, |bytes| meter.add(bytes, label), || ctx.cancelled())
}

fn backup_is_good(path: &Path, sha256: &str) -> bool {
    path.is_file() && util::sha256_file(path, |_| {}).is_ok_and(|actual| actual == sha256)
}

/// The backup recorded for a bundle, or one found on disk for a supported
/// original.
fn known_backup(ctx: &Context<'_>, state: &State, bundle: &Bundle) -> Option<String> {
    state
        .placed(&bundle.name)
        .and_then(|placed| placed.backup.clone())
        .filter(|hash| ctx.dirs.backup_file(ctx.platform, hash).is_file())
        .or_else(|| existing_backup(ctx, bundle))
}

pub(crate) fn existing_backup(ctx: &Context<'_>, bundle: &Bundle) -> Option<String> {
    bundle
        .original
        .iter()
        .find(|hash| ctx.dirs.backup_file(ctx.platform, hash).is_file())
        .cloned()
}

/// Deletes backups that match no supported game build and that no installed
/// bundle still depends on.
pub fn prune_backups(ctx: &Context<'_>, manifest: &Manifest, state: &State) {
    let Some(release) = manifest.platform(ctx.platform) else {
        return;
    };
    let Ok(entries) = fs::read_dir(ctx.dirs.backup_dir(ctx.platform)) else {
        return;
    };
    let needed = |hash: &str| {
        release.bundles.iter().any(|b| b.original.iter().any(|o| o == hash))
            || state
                .installed
                .as_ref()
                .is_some_and(|i| i.bundles.iter().any(|b| b.backup.as_deref() == Some(hash)))
            || state.quick_advance_backup.as_deref() == Some(hash)
            || state.extra_bundle_backups.values().any(|b| b == hash)
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(hash) = path.file_stem().map(|s| s.to_string_lossy().into_owned()) else {
            continue;
        };
        if path.extension().is_some_and(|ext| ext == "bundle") && !needed(&hash) {
            if fs::remove_file(&path).is_ok() {
                ctx.log(format!("Removed an old backup that matches no supported game build: {hash}"));
            }
        } else if path.extension().is_some_and(|ext| ext == "part") {
            let _ = fs::remove_file(&path);
        }
    }
}

/// Unpacks the skin archive into `dest` and returns what was written. The
/// archive may hold the files at its root or inside a `hollyman-27` folder.
/// Enforces Zip Slip, symlink, and decompression-bomb size guards.
pub fn extract_skin(zip_path: &Path, dest: &Path) -> Result<Vec<PlacedFile>> {
    use std::io::Read;
    const MAX_ENTRY_BYTES: u64 = 64 * 1024 * 1024;
    const MAX_TOTAL_BYTES: u64 = 256 * 1024 * 1024;

    let bad = |message: String| Error::Manifest(format!("skin archive: {message}"));
    let file = File::open(zip_path).ctx(|| format!("Could not open {}", zip_path.display()))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| bad(e.to_string()))?;

    let mut names: Vec<(usize, PathBuf)> = Vec::new();
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(|e| bad(e.to_string()))?;
        if entry.is_dir() {
            continue;
        }
        // Reject POSIX symlinks inside archives.
        if entry.unix_mode().is_some_and(|m| (m & 0o170000) == 0o120000) {
            return Err(bad(format!("symlink '{}' is not allowed", entry.name())));
        }
        // `enclosed_name` rejects absolute paths and anything that climbs out.
        let path = entry
            .enclosed_name()
            .ok_or_else(|| bad(format!("unsafe path '{}'", entry.name())))?;
        names.push((index, path));
    }
    if names.is_empty() {
        return Err(bad("it is empty".into()));
    }
    let wrapped = names.iter().all(|(_, path)| path.starts_with(SKIN_FOLDER));

    fs::create_dir_all(dest).ctx(|| format!("Could not create {}", dest.display()))?;
    let mut placed = Vec::with_capacity(names.len());
    let mut total_written: u64 = 0;
    for (index, path) in names {
        let relative = if wrapped {
            path.strip_prefix(SKIN_FOLDER).expect("checked above").to_path_buf()
        } else {
            path
        };
        let target = dest.join(&relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).ctx(|| format!("Could not create {}", parent.display()))?;
        }
        let entry = archive.by_index(index).map_err(|e| bad(e.to_string()))?;
        let mut limited = entry.take(MAX_ENTRY_BYTES + 1);
        let mut out = File::create(&target).ctx(|| format!("Could not create {}", target.display()))?;
        let written = io::copy(&mut limited, &mut out).ctx(|| format!("Could not write {}", target.display()))?;
        if written > MAX_ENTRY_BYTES {
            return Err(bad(format!("'{}' exceeds maximum file size", relative.display())));
        }
        total_written = total_written.saturating_add(written);
        if total_written > MAX_TOTAL_BYTES {
            return Err(bad("archive exceeds maximum extracted size".into()));
        }
        out.sync_all().ctx(|| format!("Could not finish writing {}", target.display()))?;
        drop(out);
        placed.push(PlacedFile {
            path: relative.to_string_lossy().replace('\\', "/"),
            sha256: util::sha256_file(&target, |_| {})?,
        });
    }
    if !dest.join("skin.json").is_file() {
        return Err(bad("skin.json is missing".into()));
    }
    placed.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(placed)
}

fn skin_version(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    value.get("version").and_then(|v| v.as_str()).map(str::to_string)
}

fn copy_tree(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst).ctx(|| format!("Could not create {}", dst.display()))?;
    for entry in fs::read_dir(src).ctx(|| format!("Could not read {}", src.display()))?.flatten() {
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            copy_tree(&path, &target)?;
        } else if entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
            fs::copy(&path, &target).ctx(|| format!("Could not copy {}", path.display()))?;
        }
    }
    Ok(())
}

/// Installs a skin from a ZIP the user picked. The archive is fully validated
/// in a temporary folder first; the live `skins` folder is only swapped after
/// that, and the previous skin is snapshotted in staging.
pub fn install_skin_zip(
    ctx: &Context<'_>,
    user_dir: &Path,
    zip_path: &Path,
    game: Option<&GameInstall>,
) -> Result<InstallReport> {
    if let Some(game) = game {
        if crate::process::game_running(&game.root) {
            return Err(Error::GameRunning);
        }
    }
    let staging = ctx.dirs.staging().join(format!("skin-zip-{}", std::process::id()));
    let _ = util::remove_dir_retry(&staging);
    let outcome = (|| {
        extract_skin(zip_path, &staging)?;
        let version = skin_version(&staging.join("skin.json")).unwrap_or_else(|| ctx.app_version.clone());
        let target = plan::skin_dir(user_dir);
        if target.is_dir() && !plan::is_dev_copy(&target) {
            let snapshot = ctx.dirs.staging().join(format!("skin-snapshot-{}", util::now_unix()));
            let _ = util::remove_dir_retry(&snapshot);
            copy_tree(&target, &snapshot)?;
            ctx.log(format!("Previous skin snapshotted at {}", snapshot.display()));
        }
        install_local_skin(ctx, &staging, user_dir, game, &version)
    })();
    let _ = util::remove_dir_retry(&staging);
    outcome
}

/// Installs Hollyman Skin directly from a local bundled directory, plus the
/// minimal Club Overview object patch when a writable FM27 install is available.
pub fn install_local_skin(
    ctx: &Context<'_>,
    source_skin_dir: &Path,
    user_dir: &Path,
    game: Option<&GameInstall>,
    version: &str,
) -> Result<InstallReport> {
    let dirs = &ctx.dirs;
    dirs.ensure()?;
    if !source_skin_dir.join("skin.json").is_file() {
        return Err(Error::other(format!(
            "Bundled skin source not found at {}",
            source_skin_dir.display()
        )));
    }
    let skins_dir = user_dir.join("skins");
    fs::create_dir_all(&skins_dir)
        .map_err(|error| not_writable_with(&skins_dir, ctx.platform, &error))?;
    if !util::probe_writable(&skins_dir) {
        return Err(not_writable(&skins_dir, None, ctx.platform));
    }

    let skin_target = skins_dir.join(SKIN_FOLDER);
    if plan::is_dev_copy(&skin_target) {
        return Ok(InstallReport {
            version: version.to_string(),
            replaced: Vec::new(),
            skipped: Vec::new(),
            skin_replaced: false,
            skin_dev_copy: true,
            warnings: Vec::new(),
        });
    }

    let skin_new = skins_dir.join(format!("{SKIN_FOLDER}{NEW}"));
    let skin_old = skins_dir.join(format!("{SKIN_FOLDER}{OLD}"));
    util::remove_dir_retry(&skin_new)?;
    util::remove_dir_retry(&skin_old)?;

    ctx.progress(Step::Staging, "skin folder", 35.0, false);
    let mut placed = Vec::new();
    copy_dir_recorded(source_skin_dir, source_skin_dir, &skin_new, &mut placed)?;
    placed.sort_by(|a, b| a.path.cmp(&b.path));

    ctx.progress(Step::Swapping, "skin folder", 80.0, false);
    if skin_target.exists() {
        util::rename_retry(&skin_target, &skin_old)?;
    }
    if let Err(err) = util::rename_retry(&skin_new, &skin_target) {
        if skin_old.exists() {
            let _ = util::rename_retry(&skin_old, &skin_target);
        }
        return Err(err);
    }
    let _ = util::remove_dir_retry(&skin_old);

    let mut state = State::load(dirs);
    state.installed = Some(Installed {
        version: version.to_string(),
        platform: ctx.platform,
        installed_at: util::now_unix(),
        bundles: Vec::new(),
        skin: Some(PlacedSkin {
            sha256: "bundled-local".to_string(),
            files: placed,
        }),
    });
    let slug = state
        .active_variant
        .clone()
        .unwrap_or_else(|| crate::variants::DEFAULT_VARIANT.to_string());
    if let Some(variant) = crate::variants::find(&slug) {
        let _ = crate::variants::write_variant_files(&skin_target, variant, &mut state);
    }
    let _ = crate::fixture_art::apply_toggle(&skin_target, state.fixture_art_enabled, &mut state);
    let mut ui_warnings: Vec<String> = Vec::new();
    if let Some(g) = game {
        match crate::quick_advance::ensure_installed(ctx, g, &skin_target, &mut state) {
            Ok(outcome) => {
                if let Some(warning) = outcome.warning {
                    ui_warnings.push(warning);
                }
            }
            Err(error) => ui_warnings.push(error.to_string()),
        }
    }
    // Graphics are manual slots now: install never scans or links them.
    state.save(dirs)?;
    ctx.log(format!("Installed bundled Hollyman Skin {version} into {}", skin_target.display()));
    let _ = crate::cleanup::cleanup_legacy_versions(ctx, &mut state);
    ctx.progress(Step::Finishing, "", 100.0, false);

    Ok(InstallReport {
        version: version.to_string(),
        replaced: Vec::new(),
        skipped: Vec::new(),
        skin_replaced: true,
        skin_dev_copy: false,
        warnings: ui_warnings,
    })
}

fn copy_dir_recorded(root: &Path, current: &Path, dest: &Path, placed: &mut Vec<PlacedFile>) -> Result<()> {
    fs::create_dir_all(dest).ctx(|| format!("Could not create {}", dest.display()))?;
    for entry in fs::read_dir(current).ctx(|| format!("Could not read {}", current.display()))?.flatten() {
        let path = entry.path();
        let meta = entry.metadata().ctx(|| format!("Could not inspect {}", path.display()))?;
        let target = dest.join(entry.file_name());
        if meta.is_dir() {
            copy_dir_recorded(root, &path, &target, placed)?;
        } else if meta.is_file() {
            fs::copy(&path, &target).ctx(|| format!("Could not copy {}", path.display()))?;
            let rel = path.strip_prefix(root).unwrap_or(&path);
            placed.push(PlacedFile {
                path: rel.to_string_lossy().replace('\\', "/"),
                sha256: util::sha256_file(&target, |_| {})?,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::AppDirs;
    use crate::report::Silent;
    use crate::Platform;
    use std::io::Write;

    const SKIN_JSON: &[u8] = br#"{"name":"Test","version":"9.9.9","Sheets":[]}"#;

    fn make_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let file = File::create(path).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default();
        for (name, data) in entries {
            writer.start_file(*name, options).unwrap();
            writer.write_all(data).unwrap();
        }
        writer.finish().unwrap();
    }

    fn fixture(tmp: &Path) -> (Context<'static>, PathBuf) {
        static REPORTER: Silent = Silent;
        let dirs = AppDirs::at(tmp.join("app"));
        dirs.ensure().unwrap();
        let ctx = Context::new(dirs, Platform::Win, "2.0.0", &REPORTER);
        let user = tmp.join("user");
        let skin = user.join("skins").join(SKIN_FOLDER);
        fs::create_dir_all(&skin).unwrap();
        fs::write(skin.join("skin.json"), "{\"name\":\"Old\",\"version\":\"old\"}").unwrap();
        (ctx, user)
    }

    #[test]
    fn a_skin_zip_installs_from_its_root() {
        let tmp = tempfile::tempdir().unwrap();
        let (ctx, user) = fixture(tmp.path());
        let zip = tmp.path().join("skin.zip");
        make_zip(&zip, &[("skin.json", SKIN_JSON), ("styles/theme.uss", b":root {}")]);
        let report = install_skin_zip(&ctx, &user, &zip, None).unwrap();
        assert_eq!(report.version, "9.9.9");
        let target = user.join("skins").join(SKIN_FOLDER);
        assert!(fs::read_to_string(target.join("skin.json")).unwrap().contains("Test"));
        assert!(target.join("styles").join("theme.uss").is_file());
    }

    #[test]
    fn a_wrapped_skin_zip_does_not_nest_hollyman_27() {
        let tmp = tempfile::tempdir().unwrap();
        let (ctx, user) = fixture(tmp.path());
        let zip = tmp.path().join("skin.zip");
        make_zip(
            &zip,
            &[
                ("hollyman-27/skin.json", SKIN_JSON),
                ("hollyman-27/styles/theme.uss", b":root {}"),
            ],
        );
        install_skin_zip(&ctx, &user, &zip, None).unwrap();
        let target = user.join("skins").join(SKIN_FOLDER);
        assert!(target.join("skin.json").is_file());
        assert!(!target.join(SKIN_FOLDER).exists());
    }

    #[test]
    fn an_unsafe_or_broken_zip_leaves_the_skin_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let (ctx, user) = fixture(tmp.path());
        let target = user.join("skins").join(SKIN_FOLDER);
        let before = fs::read_to_string(target.join("skin.json")).unwrap();

        let slip = tmp.path().join("slip.zip");
        make_zip(&slip, &[("../evil.txt", b"x"), ("skin.json", SKIN_JSON)]);
        assert!(install_skin_zip(&ctx, &user, &slip, None).is_err());

        let broken = tmp.path().join("broken.zip");
        fs::write(&broken, b"not a zip").unwrap();
        assert!(install_skin_zip(&ctx, &user, &broken, None).is_err());

        assert_eq!(fs::read_to_string(target.join("skin.json")).unwrap(), before);
        assert!(!tmp.path().join("evil.txt").exists());
    }
}
