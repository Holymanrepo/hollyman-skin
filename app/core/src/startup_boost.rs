//! Optional Faster Game Startup extra.
//!
//! Applies a small, self-made delta to the game's `initscene` bundle: splash
//! videos become skippable and the photosensitivity warning delay is dropped.
//! Video payloads are not removed. The original bundle is backed up once and
//! can be restored with one click.
//!
//! Only the exact bundle the delta was built from is patched: the delta carries
//! per-object SHA-256 values, so a game update makes it refuse to apply instead
//! of corrupting the file.

use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::discover::GameInstall;
use crate::error::{Error, Result};
use crate::paths::AppDirs;
use crate::state::State;
use crate::{quick_advance, util, Platform};

/// Bundle the extra patches.
pub const BUNDLE: &str = "initscene-assets_assets_all.bundle";
/// Delta shipped inside the installed skin.
pub const DELTA_REL: &str = "patches/hm-startup-boost.json";

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupBoostStatus {
    /// The game bundle was found.
    pub supported: bool,
    /// The bundle on disk is the boosted one.
    pub installed: bool,
    /// The original bundle is backed up and can be restored.
    pub can_restore: bool,
    /// Short explanation for the UI when something is off.
    pub detail: Option<String>,
}

fn bundle_path(game: &GameInstall) -> std::path::PathBuf {
    game.bundle_dir.join(BUNDLE)
}

fn disk_sha(path: &Path) -> Option<String> {
    fs::read(path).ok().map(|bytes| util::sha256_bytes(&bytes))
}

fn delta_text(skin_dir: &Path) -> Result<String> {
    let path = skin_dir.join(DELTA_REL);
    fs::read_to_string(&path).map_err(|_| {
        Error::other(format!(
            "The startup boost file is missing from the installed skin ({}). Reinstall the skin.",
            path.display()
        ))
    })
}

/// Reads the current state from disk and state.json.
pub fn status(dirs: &AppDirs, state: &State, game: Option<&GameInstall>) -> StartupBoostStatus {
    let Some(game) = game else {
        return StartupBoostStatus {
            supported: false,
            installed: false,
            can_restore: false,
            detail: Some("Football Manager 27 was not found.".into()),
        };
    };
    let path = bundle_path(game);
    let supported = path.is_file();
    let sha = disk_sha(&path);
    let installed = supported
        && sha.is_some()
        && sha.as_deref() == state.startup_boost_patched_sha.as_deref();
    let can_restore = supported
        && state
            .startup_boost_backup
            .as_deref()
            .is_some_and(|backup| dirs.backup_file(Platform::Win, backup).is_file());
    StartupBoostStatus {
        supported,
        installed,
        can_restore,
        detail: if supported {
            None
        } else {
            Some(format!("{} was not found in the game folder.", BUNDLE))
        },
    }
}

/// Makes sure the clean bundle is backed up (named by its SHA-256) and that
/// the recorded original matches the bundle on disk before anything is patched.
///
/// The backup file and its hash are written to `state.json` before the game
/// bundle is touched, so a crash can never leave a patched bundle without a
/// restorable original.
fn ensure_original_backup(
    dirs: &AppDirs,
    state: &mut State,
    platform: Platform,
    current: &[u8],
    current_sha: &str,
    game_version: Option<&str>,
) -> Result<()> {
    if let Some(recorded) = state.startup_boost_backup.clone() {
        let path = dirs.backup_file(platform, &recorded);
        if path.is_file() {
            if recorded != current_sha {
                return Err(Error::other(format!(
                    "The startup bundle on disk does not match the saved original (disk SHA-256 {current_sha}, saved original {recorded}{}). Nothing was changed. If the game was updated, verify the game files, then press Geri al and enable it again.",
                    game_version
                        .map(|v| format!(", game {v}"))
                        .unwrap_or_default()
                )));
            }
            if state.startup_boost_game_version.is_none() {
                state.startup_boost_game_version = game_version.map(str::to_string);
                state.save(dirs)?;
            }
            return Ok(());
        }
    }
    let backup = dirs.backup_file(platform, current_sha);
    util::write_atomic(&backup, current)?;
    state.startup_boost_backup = Some(current_sha.to_string());
    state.startup_boost_game_version = game_version.map(str::to_string);
    state.save(dirs)?;
    Ok(())
}

/// Applies the boost. The original bundle is copied into the app's backup
/// folder first, so `restore` can put it back byte for byte.
pub fn apply(
    dirs: &AppDirs,
    state: &mut State,
    platform: Platform,
    game: &GameInstall,
    skin_dir: &Path,
) -> Result<StartupBoostStatus> {
    let path = bundle_path(game);
    if !path.is_file() {
        return Err(Error::other(format!(
            "{} was not found in the game folder.",
            BUNDLE
        )));
    }
    let current = fs::read(&path)
        .map_err(|e| Error::other(format!("Could not read {}: {e}", path.display())))?;
    let current_sha = util::sha256_bytes(&current);
    if state.startup_boost_patched_sha.as_deref() == Some(current_sha.as_str()) {
        return Ok(status(dirs, state, Some(game)));
    }
    let text = delta_text(skin_dir)?;
    let patched = quick_advance::apply_vta_delta(&current, &text).map_err(|error| {
        Error::other(format!(
            "The startup boost does not match this Football Manager version, so nothing was changed ({error})."
        ))
    })?;

    // The original is on disk and recorded in state.json before the patch is written.
    ensure_original_backup(
        dirs,
        state,
        platform,
        &current,
        &current_sha,
        game.version.as_deref(),
    )?;
    util::write_atomic(&path, &patched)?;
    state.startup_boost_patched_sha = Some(util::sha256_bytes(&patched));
    state.startup_boost_enabled = true;
    state.save(dirs)?;
    Ok(status(dirs, state, Some(game)))
}

/// Puts the original bundle back.
pub fn restore(
    dirs: &AppDirs,
    state: &mut State,
    platform: Platform,
    game: &GameInstall,
) -> Result<StartupBoostStatus> {
    let path = bundle_path(game);
    let Some(backup_sha) = state.startup_boost_backup.clone() else {
        state.startup_boost_enabled = false;
        state.startup_boost_patched_sha = None;
        state.save(dirs)?;
        return Ok(status(dirs, state, Some(game)));
    };
    let backup = dirs.backup_file(platform, &backup_sha);
    if !backup.is_file() {
        return Err(Error::other(
            "The original game bundle backup is missing. Use Steam / Xbox Verify Game Files to restore it.",
        ));
    }
    let original = fs::read(&backup)
        .map_err(|e| Error::other(format!("Could not read {}: {e}", backup.display())))?;
    let original_sha = util::sha256_bytes(&original);
    if original_sha != backup_sha {
        return Err(Error::other(format!(
            "The saved original startup bundle is damaged (file {original_sha}, recorded {backup_sha}), so nothing was changed. Use Steam / Xbox Verify Game Files instead."
        )));
    }
    util::write_atomic(&path, &original)?;
    state.startup_boost_enabled = false;
    state.startup_boost_patched_sha = None;
    state.save(dirs)?;
    Ok(status(dirs, state, Some(game)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discover::Store;
    use std::path::PathBuf;

    fn game_at(root: &Path) -> GameInstall {
        GameInstall {
            root: root.to_path_buf(),
            bundle_dir: root.join("aa"),
            store: Store::Manual,
            protected: false,
            steam_app_id: None,
            version: Some("27.2.1".into()),
        }
    }

    #[test]
    fn status_is_unsupported_without_a_game() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = AppDirs::at(tmp.path().join("app"));
        let status = status(&dirs, &State::default(), None);
        assert!(!status.supported);
        assert!(!status.installed);
    }

    #[test]
    fn a_missing_bundle_is_reported() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = AppDirs::at(tmp.path().join("app"));
        let game = game_at(tmp.path());
        let status = status(&dirs, &State::default(), Some(&game));
        assert!(!status.supported);
        assert!(status.detail.is_some());
    }

    #[test]
    fn restore_without_a_backup_only_clears_the_flags() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = AppDirs::at(tmp.path().join("app"));
        dirs.ensure().unwrap();
        let game = game_at(tmp.path());
        fs::create_dir_all(&game.bundle_dir).unwrap();
        fs::write(game.bundle_dir.join(BUNDLE), b"bundle").unwrap();
        let mut state = State::default();
        state.startup_boost_enabled = true;
        let status = restore(&dirs, &mut state, Platform::Win, &game).unwrap();
        assert!(!status.installed);
        assert!(!State::load(&dirs).startup_boost_enabled);
    }

    #[test]
    fn restore_with_a_missing_backup_errors_instead_of_wiping() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = AppDirs::at(tmp.path().join("app"));
        dirs.ensure().unwrap();
        let game = game_at(tmp.path());
        fs::create_dir_all(&game.bundle_dir).unwrap();
        fs::write(game.bundle_dir.join(BUNDLE), b"bundle").unwrap();
        let mut state = State::default();
        state.startup_boost_backup = Some("missing".into());
        assert!(restore(&dirs, &mut state, Platform::Win, &game).is_err());
        assert_eq!(fs::read(game.bundle_dir.join(BUNDLE)).unwrap(), b"bundle");
    }

    #[test]
    fn a_missing_delta_is_an_error() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = AppDirs::at(tmp.path().join("app"));
        dirs.ensure().unwrap();
        let game = game_at(tmp.path());
        fs::create_dir_all(&game.bundle_dir).unwrap();
        fs::write(game.bundle_dir.join(BUNDLE), b"bundle").unwrap();
        let mut state = State::default();
        let skin = tmp.path().join("skin");
        fs::create_dir_all(&skin).unwrap();
        let error = apply(&dirs, &mut state, Platform::Win, &game, &skin).unwrap_err();
        assert!(error.to_string().contains("missing"));
        // Nothing was written.
        assert_eq!(fs::read(game.bundle_dir.join(BUNDLE)).unwrap(), b"bundle");
    }

    #[test]
    fn the_delta_is_refused_on_an_unknown_bundle() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = AppDirs::at(tmp.path().join("app"));
        dirs.ensure().unwrap();
        let game = game_at(tmp.path());
        fs::create_dir_all(&game.bundle_dir).unwrap();
        fs::write(game.bundle_dir.join(BUNDLE), b"not a unity bundle").unwrap();
        let skin = tmp.path().join("skin");
        fs::create_dir_all(skin.join("patches")).unwrap();
        fs::copy(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("..")
                .join("skin")
                .join("hollyman-27")
                .join("patches")
                .join("hm-startup-boost.json"),
            skin.join("patches").join("hm-startup-boost.json"),
        )
        .unwrap();
        let mut state = State::default();
        let error = apply(&dirs, &mut state, Platform::Win, &game, &skin).unwrap_err();
        assert!(error.to_string().contains("does not match"));
        assert_eq!(
            fs::read(game.bundle_dir.join(BUNDLE)).unwrap(),
            b"not a unity bundle"
        );
        // A refused patch never records a backup.
        assert!(state.startup_boost_backup.is_none());
    }

    #[test]
    fn a_changed_bundle_is_refused_and_the_saved_original_is_kept() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = AppDirs::at(tmp.path().join("app"));
        dirs.ensure().unwrap();
        let mut state = State::default();
        state.startup_boost_backup = Some("aaaa".into());
        let backup = dirs.backup_file(Platform::Win, "aaaa");
        fs::create_dir_all(backup.parent().unwrap()).unwrap();
        fs::write(&backup, b"old original").unwrap();

        let error =
            ensure_original_backup(&dirs, &mut state, Platform::Win, b"new bundle", "bbbb", Some("27.2.1"))
                .unwrap_err();
        assert!(error.to_string().contains("does not match"));
        assert_eq!(state.startup_boost_backup.as_deref(), Some("aaaa"));
        assert!(!dirs.backup_file(Platform::Win, "bbbb").exists());
    }

    #[test]
    fn a_missing_backup_is_recreated_with_the_game_version() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = AppDirs::at(tmp.path().join("app"));
        dirs.ensure().unwrap();
        let mut state = State::default();
        state.startup_boost_backup = Some("missing".into());

        ensure_original_backup(&dirs, &mut state, Platform::Win, b"clean bundle", "cccc", Some("27.2.1"))
            .unwrap();
        assert_eq!(
            fs::read(dirs.backup_file(Platform::Win, "cccc")).unwrap(),
            b"clean bundle"
        );
        assert_eq!(state.startup_boost_backup.as_deref(), Some("cccc"));
        assert_eq!(state.startup_boost_game_version.as_deref(), Some("27.2.1"));
    }

    #[test]
    fn restore_refuses_a_damaged_backup() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = AppDirs::at(tmp.path().join("app"));
        dirs.ensure().unwrap();
        let game = game_at(tmp.path());
        fs::create_dir_all(&game.bundle_dir).unwrap();
        fs::write(game.bundle_dir.join(BUNDLE), b"current bundle").unwrap();
        let mut state = State::default();
        state.startup_boost_backup = Some("expected".into());
        let backup = dirs.backup_file(Platform::Win, "expected");
        fs::create_dir_all(backup.parent().unwrap()).unwrap();
        fs::write(&backup, b"damaged").unwrap();

        assert!(restore(&dirs, &mut state, Platform::Win, &game).is_err());
        assert_eq!(fs::read(game.bundle_dir.join(BUNDLE)).unwrap(), b"current bundle");
    }
}
