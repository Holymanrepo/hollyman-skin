// No console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! The desktop shell for Hollyman Skin Companion.
//! Delegates all file, theme-variant, fixture-art and trophy work to `hollyman-core`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use hollyman_core::apply::{self, InstallOptions, InstallReport};
use hollyman_core::fixture_art::{self, FixtureArtStatus};
use hollyman_core::manifest::{self, Manifest};
use hollyman_core::paths::AppDirs;
use hollyman_core::quick_advance::{self, QuickAdvanceStatus};
use hollyman_core::report::{Context, Progress, Reporter};
use hollyman_core::restore::{self, RestoreReport};
use hollyman_core::slots::{self, SlotKind, SlotStatus};
use hollyman_core::stadiums::{self, StadiumFolder, StadiumReport, StadiumStatus, StadiumUndoReport};
use hollyman_core::state::State;
use hollyman_core::status::{self, ManifestSource, Snapshot};
use hollyman_core::trophies::{self, TrophyFolder, TrophyReport, TrophyStatus, TrophyUndoReport};
use hollyman_core::variants::{self, VariantStatus};
use hollyman_core::{plan, Error, Platform};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_opener::OpenerExt;

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Default)]
struct Loaded {
    manifest: Option<Manifest>,
    error: Option<String>,
    stale: bool,
    tried: bool,
}

#[derive(Default)]
struct Shared {
    loaded: Mutex<Loaded>,
    cancel: AtomicBool,
    busy: AtomicBool,
}

/// Poison-safe mutex accessor so an unexpected panic never bricks subsequent IPC calls.
fn lock_loaded(shared: &Shared) -> MutexGuard<'_, Loaded> {
    shared.loaded.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// An error in the shape the window expects.
#[derive(Debug, Serialize)]
struct UiError {
    code: String,
    message: String,
    names: Vec<String>,
}

impl From<Error> for UiError {
    fn from(error: Error) -> Self {
        Self {
            code: error.code().to_string(),
            names: error.names().to_vec(),
            message: error.to_string(),
        }
    }
}

impl UiError {
    fn other(message: impl Into<String>) -> Self {
        Error::other(message).into()
    }
}

type UiResult<T> = Result<T, UiError>;

/// Forwards engine progress and log lines to the window.
struct WindowReporter {
    app: AppHandle,
    shared: Arc<Shared>,
}

impl Reporter for WindowReporter {
    fn progress(&self, progress: &Progress) {
        let _ = self.app.emit("engine://progress", progress);
    }

    fn log(&self, line: &str) {
        let _ = self.app.emit("engine://log", line);
    }

    fn cancelled(&self) -> bool {
        self.shared.cancel.load(Ordering::SeqCst)
    }
}

struct QuietReporter;
impl Reporter for QuietReporter {}

fn platform() -> UiResult<Platform> {
    Platform::current().ok_or_else(|| UiError::other("Hollyman Skin Companion runs on Windows and macOS only."))
}

fn dirs() -> UiResult<AppDirs> {
    Ok(AppDirs::default_location()?)
}

async fn blocking<T, F>(work: F) -> UiResult<T>
where
    T: Send + 'static,
    F: FnOnce() -> UiResult<T> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| UiError::other(format!("The task stopped unexpectedly: {error}")))?
}

struct Busy(Arc<Shared>);

impl Busy {
    fn claim(shared: &Arc<Shared>) -> UiResult<Self> {
        if shared.busy.swap(true, Ordering::SeqCst) {
            return Err(UiError::other("Another task is still running. Wait for it to finish."));
        }
        shared.cancel.store(false, Ordering::SeqCst);
        Ok(Self(shared.clone()))
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        self.0.busy.store(false, Ordering::SeqCst);
    }
}

fn load_manifest(shared: &Shared, dirs: &AppDirs, refresh: bool) {
    let mut loaded = lock_loaded(shared);
    if loaded.tried && !refresh {
        return;
    }
    let keys = manifest::trusted_keys();
    loaded.tried = true;
    match manifest::fetch_and_cache(dirs, &hollyman_core::manifest_url(), &keys) {
        Ok(manifest) => {
            loaded.manifest = Some(manifest);
            loaded.error = None;
            loaded.stale = false;
        }
        Err(error) => {
            loaded.error = Some(error.to_string());
            if matches!(error, Error::Signature(_) | Error::Manifest(_)) {
                loaded.manifest = None;
                loaded.stale = false;
            } else {
                if loaded.manifest.is_none() {
                    loaded.manifest = manifest::load_cached(dirs, &keys).ok();
                }
                loaded.stale = loaded.manifest.is_some();
            }
        }
    }
}

fn current_manifest(shared: &Shared) -> Option<Manifest> {
    lock_loaded(shared).manifest.clone()
}

fn require_manifest(shared: &Shared) -> UiResult<Manifest> {
    current_manifest(shared).ok_or_else(|| {
        let loaded = lock_loaded(shared);
        UiError::other(
            loaded
                .error
                .clone()
                .unwrap_or_else(|| "No release information is loaded yet. Check your connection and try again.".into()),
        )
    })
}

fn resolve_bundled_skin(app: &AppHandle) -> Option<PathBuf> {
    if let Ok(resource_dir) = app.path().resource_dir() {
        let candidate = resource_dir.join("skin");
        if candidate.join("skin.json").is_file() {
            return Some(candidate);
        }
    }
    // Dev mode fallback: repo-root/skin/hollyman-27
    if let Ok(cwd) = std::env::current_dir() {
        for ancestor in cwd.ancestors().take(4) {
            let candidate = ancestor.join("skin").join(hollyman_core::SKIN_FOLDER);
            if candidate.join("skin.json").is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

#[tauri::command]
async fn snapshot(shared: tauri::State<'_, Arc<Shared>>, refresh: bool) -> UiResult<Snapshot> {
    let shared = shared.inner().clone();
    blocking(move || {
        let dirs = dirs()?;
        dirs.ensure()?;
        load_manifest(&shared, &dirs, refresh);
        let (manifest, error, stale) = {
            let loaded = lock_loaded(&shared);
            (loaded.manifest.clone(), loaded.error.clone(), loaded.stale)
        };
        let ctx = Context::new(dirs, platform()?, APP_VERSION, &QuietReporter);
        Ok(status::snapshot(
            &ctx,
            ManifestSource {
                manifest: manifest.as_ref(),
                error,
                stale,
            },
        )?)
    })
    .await
}

#[tauri::command]
async fn install(app: AppHandle, shared: tauri::State<'_, Arc<Shared>>, force: bool) -> UiResult<InstallReport> {
    let shared = shared.inner().clone();
    blocking(move || {
        let _busy = Busy::claim(&shared)?;
        let dirs = dirs()?;
        let reporter = WindowReporter {
            app: app.clone(),
            shared: shared.clone(),
        };
        let ctx = Context::new(dirs.clone(), platform()?, APP_VERSION, &reporter);
        let mut state = State::load(&dirs);
        let (game, _, _) = status::resolve_folders(&ctx, &mut state);
        let user_dir = state.user_dir.ok_or(Error::NoUserDir)?;

        // Prefer signed online manifest when available; fall back to bundled skin offline.
        let result = if let Some(manifest) = current_manifest(&shared) {
            let game = game.ok_or(Error::NoGame)?;
            apply::install(&ctx, &manifest, &game, &user_dir, InstallOptions { force })
        } else if let Some(bundled) = resolve_bundled_skin(&app) {
            apply::install_local_skin(&ctx, &bundled, &user_dir, game.as_ref(), APP_VERSION)
        } else {
            return Err(require_manifest(&shared).unwrap_err());
        };
        if let Err(error) = &result {
            ctx.log(format!("Install stopped: {error}"));
        }
        Ok(result?)
    })
    .await
}

#[tauri::command]
async fn install_bundled(app: AppHandle, shared: tauri::State<'_, Arc<Shared>>) -> UiResult<InstallReport> {
    let shared = shared.inner().clone();
    blocking(move || {
        let _busy = Busy::claim(&shared)?;
        let dirs = dirs()?;
        let bundled = resolve_bundled_skin(&app)
            .ok_or_else(|| UiError::other("Bundled Hollyman Skin files were not found in this app build."))?;
        let reporter = WindowReporter {
            app,
            shared: shared.clone(),
        };
        let ctx = Context::new(dirs.clone(), platform()?, APP_VERSION, &reporter);
        let mut state = State::load(&dirs);
        let (game, _, _) = status::resolve_folders(&ctx, &mut state);
        let user_dir = state.user_dir.ok_or(Error::NoUserDir)?;
        Ok(apply::install_local_skin(&ctx, &bundled, &user_dir, game.as_ref(), APP_VERSION)?)
    })
    .await
}

#[tauri::command]
async fn install_skin_zip(
    app: AppHandle,
    shared: tauri::State<'_, Arc<Shared>>,
    zip_path: PathBuf,
) -> UiResult<InstallReport> {
    trophy_task(app, shared.inner().clone(), "Skin ZIP", move |ctx| {
        let mut state = State::load(&ctx.dirs);
        let user_dir = status::ensure_user_dir(ctx, &mut state).ok_or(Error::NoUserDir)?;
        let (game, _, _) = status::resolve_folders(ctx, &mut state);
        apply::install_skin_zip(ctx, &user_dir, &zip_path, game.as_ref())
    })
    .await
}

#[tauri::command]
fn cancel(shared: tauri::State<'_, Arc<Shared>>) {
    shared.cancel.store(true, Ordering::SeqCst);
}

#[tauri::command]
async fn restore_bundles(app: AppHandle, shared: tauri::State<'_, Arc<Shared>>) -> UiResult<RestoreReport> {
    remove(app, shared.inner().clone(), false, false, true).await
}

#[tauri::command]
async fn uninstall(
    app: AppHandle,
    shared: tauri::State<'_, Arc<Shared>>,
    restore_graphics: bool,
    preserve_hm_channels: bool,
) -> UiResult<RestoreReport> {
    remove(app, shared.inner().clone(), true, restore_graphics, preserve_hm_channels).await
}

async fn remove(
    app: AppHandle,
    shared: Arc<Shared>,
    everything: bool,
    restore_graphics: bool,
    preserve_hm_channels: bool,
) -> UiResult<RestoreReport> {
    blocking(move || {
        let _busy = Busy::claim(&shared)?;
        let dirs = dirs()?;
        let manifest = current_manifest(&shared);
        let reporter = WindowReporter {
            app,
            shared: shared.clone(),
        };
        let ctx = Context::new(dirs.clone(), platform()?, APP_VERSION, &reporter);
        let mut state = State::load(&dirs);
        let (game, _, _) = status::resolve_folders(&ctx, &mut state);
        let game = game.ok_or(Error::NoGame)?;
        if everything && restore_graphics {
            // Order: graphics configs first, then legacy leftovers, then bundles
            // and skin files (the existing uninstall below).
            if let Err(error) =
                hollyman_core::slots::restore_graphics_for_uninstall_opts(&ctx, &mut state, preserve_hm_channels)
            {
                ctx.log(format!("Graphics restore stopped: {error}"));
            }
            if let Err(error) = hollyman_core::cleanup::cleanup_legacy_versions(&ctx, &mut state) {
                ctx.log(format!("Legacy cleanup stopped: {error}"));
            }
        }
        let result = if everything {
            restore::uninstall(&ctx, &game, state.user_dir.as_deref(), manifest.as_ref())
        } else {
            restore::restore(&ctx, &game, manifest.as_ref())
        };
        if !everything && result.is_ok() {
            if let Some(user_dir) = state.user_dir.as_deref() {
                let (removed, failed) = hollyman_core::stadiums::remove_link_farms(user_dir);
                if removed > 0 || failed > 0 {
                    ctx.log(format!(
                        "Removed {removed} Hollyman link folder(s); {failed} could not be removed"
                    ));
                }
            }
        }
        if let Err(error) = &result {
            ctx.log(format!("Stopped: {error}"));
        }
        Ok(result?)
    })
    .await
}

#[tauri::command]
async fn set_game_dir(path: PathBuf) -> UiResult<()> {
    blocking(move || {
        let ctx = Context::new(dirs()?, platform()?, APP_VERSION, &QuietReporter);
        status::set_game_dir(&ctx, &path)?;
        Ok(())
    })
    .await
}

#[tauri::command]
async fn set_user_dir(path: PathBuf) -> UiResult<()> {
    blocking(move || {
        let ctx = Context::new(dirs()?, platform()?, APP_VERSION, &QuietReporter);
        status::set_user_dir(&ctx, &path)?;
        Ok(())
    })
    .await
}

#[tauri::command]
async fn list_variants() -> UiResult<VariantStatus> {
    blocking(move || {
        let ctx = Context::new(dirs()?, platform()?, APP_VERSION, &QuietReporter);
        Ok(variants::status(&ctx))
    })
    .await
}

#[tauri::command]
async fn apply_variant(shared: tauri::State<'_, Arc<Shared>>, slug: String) -> UiResult<VariantStatus> {
    let shared = shared.inner().clone();
    blocking(move || {
        let _busy = Busy::claim(&shared)?;
        let ctx = Context::new(dirs()?, platform()?, APP_VERSION, &QuietReporter);
        Ok(variants::apply(&ctx, &slug)?)
    })
    .await
}

#[tauri::command]
async fn apply_pitch(shared: tauri::State<'_, Arc<Shared>>, pitch: String) -> UiResult<VariantStatus> {
    let shared = shared.inner().clone();
    blocking(move || {
        let _busy = Busy::claim(&shared)?;
        let ctx = Context::new(dirs()?, platform()?, APP_VERSION, &QuietReporter);
        Ok(variants::apply_pitch(&ctx, &pitch)?)
    })
    .await
}

#[tauri::command]
async fn fixture_art_status() -> UiResult<FixtureArtStatus> {
    blocking(move || {
        let ctx = Context::new(dirs()?, platform()?, APP_VERSION, &QuietReporter);
        Ok(fixture_art::status(&ctx))
    })
    .await
}

#[tauri::command]
async fn set_fixture_art(shared: tauri::State<'_, Arc<Shared>>, enabled: bool) -> UiResult<FixtureArtStatus> {
    let shared = shared.inner().clone();
    blocking(move || {
        let _busy = Busy::claim(&shared)?;
        let ctx = Context::new(dirs()?, platform()?, APP_VERSION, &QuietReporter);
        Ok(fixture_art::set_enabled(&ctx, enabled)?)
    })
    .await
}

#[tauri::command]
async fn quick_advance_status(app: AppHandle) -> UiResult<QuickAdvanceStatus> {
    blocking(move || {
        let ctx = Context::new(dirs()?, platform()?, APP_VERSION, &QuietReporter);
        let bundled = resolve_bundled_skin(&app);
        Ok(quick_advance::status(&ctx, bundled.as_deref()))
    })
    .await
}

#[tauri::command]
async fn set_quick_advance_enabled(
    app: AppHandle,
    shared: tauri::State<'_, Arc<Shared>>,
    enabled: bool,
) -> UiResult<QuickAdvanceStatus> {
    let shared = shared.inner().clone();
    blocking(move || {
        let _busy = Busy::claim(&shared)?;
        let ctx = Context::new(dirs()?, platform()?, APP_VERSION, &QuietReporter);
        let bundled = resolve_bundled_skin(&app);
        Ok(quick_advance::set_enabled(&ctx, enabled, bundled.as_deref())?)
    })
    .await
}

#[tauri::command]
async fn set_quick_advance_buttons(
    app: AppHandle,
    shared: tauri::State<'_, Arc<Shared>>,
    show_7d: bool,
    show_30d: bool,
    show_match: bool,
) -> UiResult<QuickAdvanceStatus> {
    let shared = shared.inner().clone();
    blocking(move || {
        let _busy = Busy::claim(&shared)?;
        let ctx = Context::new(dirs()?, platform()?, APP_VERSION, &QuietReporter);
        let bundled = resolve_bundled_skin(&app);
        Ok(quick_advance::set_buttons(
            &ctx,
            show_7d,
            show_30d,
            show_match,
            bundled.as_deref(),
        )?)
    })
    .await
}

#[tauri::command]
fn open_folder(app: AppHandle, which: String) -> UiResult<()> {
    let dirs = dirs()?;
    let state = State::load(&dirs);
    let path = match which.as_str() {
        "logs" => Some(dirs.logs()),
        "backups" => Some(dirs.backups()),
        "game" => state.game_dir,
        "user" => state.user_dir,
        "skin" => state.user_dir.map(|dir| plan::skin_dir(&dir)).filter(|dir| dir.exists()),
        "competitions" => state.user_dir.map(|dir| fixture_art::competitions_dir(&dir)),
        _ => None,
    };
    let path = path.ok_or_else(|| UiError::other("That folder does not exist yet."))?;
    let _ = std::fs::create_dir_all(&path);
    app.opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(|error| UiError::other(format!("Could not open {}: {error}", path.display())))
}

#[tauri::command]
async fn trophies() -> UiResult<TrophyStatus> {
    blocking(move || {
        let ctx = Context::new(dirs()?, platform()?, APP_VERSION, &QuietReporter);
        Ok(trophies::status(&ctx))
    })
    .await
}

#[tauri::command]
async fn inspect_trophies(path: PathBuf) -> UiResult<TrophyFolder> {
    blocking(move || {
        let ctx = Context::new(dirs()?, platform()?, APP_VERSION, &QuietReporter);
        Ok(trophies::inspect(&ctx, &path))
    })
    .await
}

async fn trophy_task<T, F>(app: AppHandle, shared: Arc<Shared>, label: &'static str, work: F) -> UiResult<T>
where
    T: Send + 'static,
    F: FnOnce(&Context<'_>) -> hollyman_core::Result<T> + Send + 'static,
{
    blocking(move || {
        let _busy = Busy::claim(&shared)?;
        let reporter = WindowReporter {
            app,
            shared: shared.clone(),
        };
        let ctx = Context::new(dirs()?, platform()?, APP_VERSION, &reporter);
        let result = work(&ctx);
        if let Err(error) = &result {
            // The label has to match the task: stadium errors used to be
            // written as "Trophies: ...", which sent people looking in the
            // wrong pack for a problem that was in their stadium folder.
            ctx.log(format!("{label}: {error}"));
        }
        Ok(result?)
    })
    .await
}

#[tauri::command]
async fn install_trophies(app: AppHandle, shared: tauri::State<'_, Arc<Shared>>, source: PathBuf) -> UiResult<TrophyReport> {
    trophy_task(app, shared.inner().clone(), "Trophies", move |ctx| trophies::install(ctx, &source)).await
}

#[tauri::command]
async fn setup_trophies(app: AppHandle, shared: tauri::State<'_, Arc<Shared>>, path: PathBuf) -> UiResult<TrophyReport> {
    trophy_task(app, shared.inner().clone(), "Trophies", move |ctx| trophies::setup(ctx, &path)).await
}

#[tauri::command]
async fn undo_trophies(app: AppHandle, shared: tauri::State<'_, Arc<Shared>>, path: PathBuf) -> UiResult<TrophyUndoReport> {
    trophy_task(app, shared.inner().clone(), "Trophies", move |ctx| trophies::undo(ctx, &path)).await
}

#[tauri::command]
fn open_trophy_folder(app: AppHandle, path: PathBuf) -> UiResult<()> {
    let ctx = Context::new(dirs()?, platform()?, APP_VERSION, &QuietReporter);
    let known = trophies::status(&ctx)
        .folders
        .into_iter()
        .any(|folder| folder.path == path && folder.path.is_dir());
    if !known {
        return Err(UiError::other("That folder does not exist yet."));
    }
    app.opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(|error| UiError::other(format!("Could not open {}: {error}", path.display())))
}

#[tauri::command]
async fn stadiums() -> UiResult<StadiumStatus> {
    blocking(move || {
        let ctx = Context::new(dirs()?, platform()?, APP_VERSION, &QuietReporter);
        Ok(stadiums::status(&ctx))
    })
    .await
}

#[tauri::command]
async fn inspect_stadiums(path: PathBuf) -> UiResult<StadiumFolder> {
    blocking(move || Ok(stadiums::inspect(&path, false))).await
}

#[tauri::command]
async fn setup_stadiums(
    app: AppHandle,
    shared: tauri::State<'_, Arc<Shared>>,
    path: PathBuf,
) -> UiResult<StadiumReport> {
    trophy_task(app, shared.inner().clone(), "Stadiums", move |ctx| stadiums::setup(ctx, &path)).await
}

#[tauri::command]
async fn undo_stadiums(
    app: AppHandle,
    shared: tauri::State<'_, Arc<Shared>>,
    path: PathBuf,
) -> UiResult<StadiumUndoReport> {
    trophy_task(app, shared.inner().clone(), "Stadiums", move |ctx| stadiums::undo(ctx, &path)).await
}

#[tauri::command]
fn open_stadium_folder(app: AppHandle, path: PathBuf) -> UiResult<()> {
    if !path.is_dir() {
        return Err(UiError::other("That folder does not exist yet."));
    }
    app.opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(|error| UiError::other(format!("Could not open {}: {error}", path.display())))
}

fn parse_slot_kind(kind: &str) -> UiResult<SlotKind> {
    match kind {
        "stadiumBg" | "stadium_bg" => Ok(SlotKind::StadiumBg),
        "stadiumIn" | "stadium_in" => Ok(SlotKind::StadiumIn),
        "city" => Ok(SlotKind::City),
        "trophy" => Ok(SlotKind::Trophy),
        _ => Err(UiError::other("Unknown graphics slot.")),
    }
}

/// Manual slot model: read-only status. Nothing is scanned on startup.
#[tauri::command]
async fn graphics_slots() -> UiResult<Vec<SlotStatus>> {
    blocking(move || {
        let dirs = dirs()?;
        let state = State::load(&dirs);
        let user_dir = state.user_dir.clone().ok_or(Error::NoUserDir)?;
        Ok(slots::slots_status(&user_dir, &state))
    })
    .await
}

/// Runs only when the user picked a folder or config.xml for one slot.
#[tauri::command]
async fn select_graphics_slot(
    app: AppHandle,
    shared: tauri::State<'_, Arc<Shared>>,
    kind: String,
    path: PathBuf,
) -> UiResult<Vec<SlotStatus>> {
    let kind = parse_slot_kind(&kind)?;
    trophy_task(app, shared.inner().clone(), "Graphics", move |ctx| {
        let mut state = State::load(&ctx.dirs);
        slots::select(ctx, &mut state, kind, &path)
    })
    .await
}

#[tauri::command]
async fn clear_graphics_slot(
    app: AppHandle,
    shared: tauri::State<'_, Arc<Shared>>,
    kind: String,
) -> UiResult<Vec<SlotStatus>> {
    let kind = parse_slot_kind(&kind)?;
    trophy_task(app, shared.inner().clone(), "Graphics", move |ctx| {
        let mut state = State::load(&ctx.dirs);
        slots::clear(ctx, &mut state, kind)
    })
    .await
}

/// Stadium and city slots now accept only a config.xml (the trophy card keeps
/// its own folder flow). Returns the refreshed status of the chosen slot.
#[tauri::command]
async fn select_graphics_slot_config(
    app: AppHandle,
    shared: tauri::State<'_, Arc<Shared>>,
    slot: String,
    config_path: PathBuf,
) -> UiResult<SlotStatus> {
    let kind = parse_slot_kind(&slot)?;
    trophy_task(app, shared.inner().clone(), "Graphics", move |ctx| {
        let mut state = State::load(&ctx.dirs);
        slots::select_config(ctx, &mut state, kind, &config_path)
    })
    .await
}

/// Stores the optional original config used when no Hollyman backup exists.
#[tauri::command]
async fn select_graphics_slot_recovery(
    app: AppHandle,
    shared: tauri::State<'_, Arc<Shared>>,
    slot: String,
    config_path: PathBuf,
) -> UiResult<SlotStatus> {
    let kind = parse_slot_kind(&slot)?;
    trophy_task(app, shared.inner().clone(), "Graphics", move |ctx| {
        let mut state = State::load(&ctx.dirs);
        slots::set_recovery_config(ctx, &mut state, kind, &config_path)
    })
    .await
}

#[tauri::command]
async fn cleanup_legacy_versions(
    app: AppHandle,
    shared: tauri::State<'_, Arc<Shared>>,
) -> UiResult<hollyman_core::cleanup::CleanupReport> {
    trophy_task(app, shared.inner().clone(), "Cleanup", move |ctx| {
        let mut state = State::load(&ctx.dirs);
        hollyman_core::cleanup::cleanup_legacy_versions(ctx, &mut state)
    })
    .await
}

/// Strict parsed-URL allowlist (prevents prefix/userinfo bypass attacks).
fn is_allowed_external_url(raw: &str) -> bool {
    let Ok(parsed) = url::Url::parse(raw) else {
        return false;
    };
    if parsed.scheme() != "https" || !parsed.username().is_empty() || parsed.password().is_some() {
        return false;
    }
    match parsed.host_str() {
        Some("github.com") => {
            let p = parsed.path();
            p == "/Holymanrepo"
                || p.starts_with("/Holymanrepo/")
        }
        Some("x.com") => parsed.path() == "/Holyymann3",
        Some("discord.gg") => parsed.path() == "/jFnycHRdt",
        Some("help.steampowered.com") | Some("sortitoutsi.net") => true,
        _ => false,
    }
}

#[tauri::command]
fn open_link(app: AppHandle, url: String) -> UiResult<()> {
    if !is_allowed_external_url(&url) {
        return Err(UiError::other("That link is not one Hollyman Skin Companion opens."));
    }
    if open_external_native(&url).is_ok() {
        return Ok(());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|error| UiError::other(format!("Could not open the link: {error}")))
}

#[cfg(windows)]
fn open_external_native(url: &str) -> std::result::Result<(), String> {
    use std::iter::once;
    use std::os::windows::ffi::OsStrExt;
    use std::ffi::OsStr;

    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: *mut core::ffi::c_void,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show_cmd: i32,
        ) -> isize;
    }

    let verb: Vec<u16> = OsStr::new("open").encode_wide().chain(once(0)).collect();
    let target: Vec<u16> = OsStr::new(url).encode_wide().chain(once(0)).collect();
    let res = unsafe {
        ShellExecuteW(
            core::ptr::null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            core::ptr::null(),
            core::ptr::null(),
            1, // SW_SHOWNORMAL
        )
    };
    if res > 32 {
        Ok(())
    } else {
        Err(format!("ShellExecuteW failed with code {res}"))
    }
}

#[cfg(target_os = "macos")]
fn open_external_native(url: &str) -> std::result::Result<(), String> {
    let status = std::process::Command::new("open")
        .arg(url)
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("open exited with {status}"))
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
fn open_external_native(_url: &str) -> std::result::Result<(), String> {
    Err("unsupported platform".into())
}

#[tauri::command]
fn verify_game_files(app: AppHandle) -> UiResult<()> {
    let dirs = dirs()?;
    let platform = platform()?;
    let game = State::load(&dirs)
        .game_dir
        .and_then(|dir| hollyman_core::discover::validate_game_dir(&dir, platform))
        .ok_or_else(|| UiError::other("Football Manager 27 was not found. Choose the game folder in Settings."))?;
    let id = game.steam_app_id.ok_or_else(|| {
        UiError::other("This copy of the game is not managed by Steam. Verify or repair it in the launcher you installed it with.")
    })?;
    if hollyman_core::process::game_running(&game.root) {
        return Err(UiError::other("Football Manager 27 is running. Close the game and try again."));
    }
    app.opener()
        .open_url(format!("steam://validate/{id}"), None::<&str>)
        .map_err(|error| UiError::other(format!("Could not reach Steam ({error}). Open Steam and verify the game files from the game's Properties.")))
}

/// Zero-dependency Win32 `ShellExecuteW` elevation (no PowerShell spawning / no injection risk).
#[cfg(windows)]
fn shell_execute_runas(exe: &std::path::Path) -> std::result::Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;

    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: *mut std::ffi::c_void,
            lp_operation: *const u16,
            lp_file: *const u16,
            lp_parameters: *const u16,
            lp_directory: *const u16,
            n_show_cmd: i32,
        ) -> isize;
    }

    let wide = |s: &OsStr| -> Vec<u16> { s.encode_wide().chain(std::iter::once(0)).collect() };
    let op = wide(OsStr::new("runas"));
    let file = wide(exe.as_os_str());
    let ret = unsafe { ShellExecuteW(ptr::null_mut(), op.as_ptr(), file.as_ptr(), ptr::null(), ptr::null(), 1) };
    if ret <= 32 {
        Err(format!("ShellExecuteW failed with code {ret}"))
    } else {
        Ok(())
    }
}

#[tauri::command]
fn relaunch_elevated(app: AppHandle) -> UiResult<()> {
    #[cfg(windows)]
    {
        let exe = std::env::current_exe()
            .map_err(|error| UiError::other(format!("Could not find the app's own path: {error}")))?;
        shell_execute_runas(&exe)
            .map_err(|error| UiError::other(format!("Could not restart as administrator: {error}")))?;
        app.exit(0);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        Err(UiError::other(
            "Open System Settings > Privacy & Security > App Management and allow Hollyman Skin Companion.",
        ))
    }
}

#[tauri::command]
async fn skin_font_status() -> UiResult<hollyman_core::fonts::FontStatus> {
    blocking(move || {
        let dirs = dirs()?;
        let ctx = Context::new(dirs.clone(), platform()?, APP_VERSION, &QuietReporter);
        let mut state = State::load(&dirs);
        let user_dir = status::ensure_user_dir(&ctx, &mut state).ok_or(Error::NoUserDir)?;
        Ok(hollyman_core::fonts::status(
            &plan::skin_dir(&user_dir),
            &state,
        ))
    })
    .await
}

#[tauri::command]
async fn set_skin_font(
    font: Option<String>,
    language: Option<String>,
) -> UiResult<hollyman_core::fonts::FontStatus> {
    blocking(move || {
        let dirs = dirs()?;
        let ctx = Context::new(dirs.clone(), platform()?, APP_VERSION, &QuietReporter);
        let mut state = State::load(&dirs);
        let user_dir = status::ensure_user_dir(&ctx, &mut state).ok_or(Error::NoUserDir)?;
        let skin_dir = plan::skin_dir(&user_dir);
        match font {
            Some(name) => Ok(hollyman_core::fonts::apply(
                &dirs,
                &mut state,
                &skin_dir,
                &name,
                language.as_deref(),
            )?),
            None => Ok(hollyman_core::fonts::clear(&dirs, &mut state, &skin_dir)?),
        }
    })
    .await
}

#[tauri::command]
async fn startup_boost_status() -> UiResult<hollyman_core::startup_boost::StartupBoostStatus> {
    blocking(move || {
        let dirs = dirs()?;
        let ctx = Context::new(dirs.clone(), platform()?, APP_VERSION, &QuietReporter);
        let mut state = State::load(&dirs);
        let (game, _, _) = status::resolve_folders(&ctx, &mut state);
        Ok(hollyman_core::startup_boost::status(
            &dirs,
            &state,
            game.as_ref(),
        ))
    })
    .await
}

#[tauri::command]
async fn set_startup_boost(
    enabled: bool,
) -> UiResult<hollyman_core::startup_boost::StartupBoostStatus> {
    blocking(move || {
        let dirs = dirs()?;
        let platform = platform()?;
        let ctx = Context::new(dirs.clone(), platform, APP_VERSION, &QuietReporter);
        let mut state = State::load(&dirs);
        let (game, _, _) = status::resolve_folders(&ctx, &mut state);
        let game = game.ok_or(Error::NoGame)?;
        if enabled {
            let user_dir = status::ensure_user_dir(&ctx, &mut state).ok_or(Error::NoUserDir)?;
            let skin_dir = plan::skin_dir(&user_dir);
            hollyman_core::startup_boost::apply(&dirs, &mut state, platform, &game, &skin_dir)
                .map_err(Into::into)
        } else {
            hollyman_core::startup_boost::restore(&dirs, &mut state, platform, &game)
                .map_err(Into::into)
        }
    })
    .await
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(Arc::new(Shared::default()))
        .invoke_handler(tauri::generate_handler![
            snapshot,
            install,
            install_bundled,
            install_skin_zip,
            cancel,
            restore_bundles,
            uninstall,
            set_game_dir,
            set_user_dir,
            list_variants,
            apply_variant,
            apply_pitch,
            fixture_art_status,
            set_fixture_art,
            quick_advance_status,
            set_quick_advance_enabled,
            set_quick_advance_buttons,
            open_folder,
            open_link,
            relaunch_elevated,
            verify_game_files,
            skin_font_status,
            set_skin_font,
            startup_boost_status,
            set_startup_boost,
            trophies,
            inspect_trophies,
            install_trophies,
            setup_trophies,
            undo_trophies,
            open_trophy_folder,
            stadiums,
            inspect_stadiums,
            setup_stadiums,
            undo_stadiums,
            open_stadium_folder,
            graphics_slots,
            select_graphics_slot,
            select_graphics_slot_config,
            select_graphics_slot_recovery,
            clear_graphics_slot,
            cleanup_legacy_versions,
        ])
        .run(tauri::generate_context!())
        .expect("Hollyman Skin Companion could not start");
}
