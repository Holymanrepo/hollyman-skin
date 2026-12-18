//! What the app remembers between launches.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::paths::AppDirs;
use crate::util;
use crate::Platform;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    #[serde(default)]
    pub schema: u32,
    /// Remembered folders. Both are checked again on every launch.
    #[serde(default)]
    pub game_dir: Option<PathBuf>,
    #[serde(default)]
    pub user_dir: Option<PathBuf>,
    #[serde(default)]
    pub installed: Option<Installed>,
    /// Trophy folders the user has set up, other than `graphics/trophy`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trophy_dirs: Vec<PathBuf>,
    /// Selected colour/club theme variant slug (e.g. `hollyman-crown-gold`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_variant: Option<String>,
    /// Selected default tactics pitch preset (`fm-default` or `pitch-1`..`pitch-7`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_pitch: Option<String>,
    /// Whether the 25-league fixture art stylesheet is enabled.
    #[serde(default = "default_true")]
    pub fixture_art_enabled: bool,
    /// Optional Quick Advance bar state (7D | 30D | Next Match on left of secondary nav).
    #[serde(default)]
    pub quick_advance_enabled: bool,
    #[serde(default = "default_true")]
    pub quick_advance_7d: bool,
    #[serde(default = "default_true")]
    pub quick_advance_30d: bool,
    #[serde(default = "default_true")]
    pub quick_advance_match: bool,
    /// SHA-256 of the clean vanilla bundle backed up before enabling Quick Advance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quick_advance_backup: Option<String>,
    /// SHA-256 of the patched bundle placed by Quick Advance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quick_advance_patched_sha: Option<String>,
    /// Additional clean-room delta bundle vanilla backups (`bundle_filename -> vanilla_sha256`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra_bundle_backups: BTreeMap<String, String>,
    /// Additional clean-room delta bundle patched SHAs (`bundle_filename -> patched_sha256`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra_bundle_patched_shas: BTreeMap<String, String>,
    /// Font file chosen for Hollyman's own widgets (`fonts/<file>`), if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skin_font: Option<String>,
    /// Optional Faster Game Startup extra: splash/loading tweaks.
    #[serde(default)]
    pub startup_boost_enabled: bool,
    /// SHA-256 of the clean initscene bundle backed up before the boost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub startup_boost_backup: Option<String>,
    /// Football Manager version the boost backup was taken from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub startup_boost_game_version: Option<String>,
    /// SHA-256 of the boosted initscene bundle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub startup_boost_patched_sha: Option<String>,
    /// Stadium pack folders the user picked outside `graphics`. They stay
    /// where they are: only their mapped photos are linked into the central
    /// link folder, so the same pack is never copied twice.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub external_stadium_dirs: Vec<PathBuf>,
    /// City pack folders the user picked outside `graphics`, handled like
    /// `external_stadium_dirs`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub external_city_dirs: Vec<PathBuf>,
    /// Manual graphics slots: stadium background, stadium inside, city and
    /// trophy. Empty until the user picks a folder in Companion.
    #[serde(default)]
    pub graphics_slots: crate::slots::GraphicsSlots,
}

fn default_true() -> bool {
    true
}

impl Default for State {
    fn default() -> Self {
        Self {
            schema: 0,
            game_dir: None,
            user_dir: None,
            installed: None,
            trophy_dirs: Vec::new(),
            active_variant: None,
            active_pitch: None,
            fixture_art_enabled: true,
            quick_advance_enabled: false,
            quick_advance_7d: true,
            quick_advance_30d: true,
            quick_advance_match: true,
            quick_advance_backup: None,
            quick_advance_patched_sha: None,
            extra_bundle_backups: BTreeMap::new(),
            extra_bundle_patched_shas: BTreeMap::new(),
            skin_font: None,
            startup_boost_enabled: false,
            startup_boost_backup: None,
            startup_boost_game_version: None,
            startup_boost_patched_sha: None,
            external_stadium_dirs: Vec::new(),
            external_city_dirs: Vec::new(),
            graphics_slots: Default::default(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Installed {
    pub version: String,
    pub platform: Platform,
    pub installed_at: u64,
    /// Every bundle the app placed, with the hash it placed.
    #[serde(default)]
    pub bundles: Vec<PlacedBundle>,
    #[serde(default)]
    pub skin: Option<PlacedSkin>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlacedBundle {
    pub name: String,
    pub sha256: String,
    /// SHA-256 of the file that was there before, which is also the name of
    /// its backup. `None` when the app never saw the original.
    #[serde(default)]
    pub backup: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlacedSkin {
    /// SHA-256 of the skin archive the files came from.
    pub sha256: String,
    pub files: Vec<PlacedFile>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlacedFile {
    /// Path inside the skin folder, with forward slashes.
    pub path: String,
    pub sha256: String,
}

impl State {
    pub fn load(dirs: &AppDirs) -> Self {
        fs::read(dirs.state_file())
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&mut self, dirs: &AppDirs) -> Result<()> {
        self.schema = 1;
        let bytes = serde_json::to_vec_pretty(self).expect("state serialises");
        util::write_atomic(&dirs.state_file(), &bytes)
    }

    pub fn placed(&self, name: &str) -> Option<&PlacedBundle> {
        self.installed.as_ref()?.bundles.iter().find(|b| b.name == name)
    }

    /// External source folders for one graphics category (`city` selects the
    /// city list). Folders that were moved or deleted are ignored, so a stale
    /// path can never make discovery fail.
    pub fn external_dirs(&self, city: bool) -> Vec<PathBuf> {
        let list = if city {
            &self.external_city_dirs
        } else {
            &self.external_stadium_dirs
        };
        list.iter().filter(|path| path.is_dir()).cloned().collect()
    }

    /// Remembers a folder picked outside `graphics`; duplicates (including
    /// differently-cased spellings of the same path) are ignored.
    pub fn remember_external_dir(&mut self, city: bool, dir: &Path) {
        let list = if city {
            &mut self.external_city_dirs
        } else {
            &mut self.external_stadium_dirs
        };
        let key = dir.to_string_lossy().to_ascii_lowercase();
        if !list
            .iter()
            .any(|path| path.to_string_lossy().to_ascii_lowercase() == key)
        {
            list.push(dir.to_path_buf());
        }
    }
}

/// Remembers file hashes by size and modified time, so launch does not have
/// to read hundreds of megabytes when nothing has changed.
#[derive(Default, Serialize, Deserialize)]
pub struct HashCache {
    #[serde(default)]
    entries: BTreeMap<String, CacheEntry>,
    #[serde(skip)]
    dirty: bool,
}

#[derive(Serialize, Deserialize)]
struct CacheEntry {
    size: u64,
    modified: u128,
    sha256: String,
}

impl HashCache {
    pub fn load(dirs: &AppDirs) -> Self {
        fs::read(dirs.hash_cache_file())
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&mut self, dirs: &AppDirs) {
        if self.dirty {
            if let Ok(bytes) = serde_json::to_vec(self) {
                let _ = util::write_atomic(&dirs.hash_cache_file(), &bytes);
            }
            self.dirty = false;
        }
    }

    /// SHA-256 of a file, or `None` when it does not exist.
    pub fn sha256(&mut self, path: &Path, on_bytes: impl FnMut(u64)) -> Result<Option<String>> {
        let Ok(meta) = fs::metadata(path) else {
            return Ok(None);
        };
        if !meta.is_file() {
            return Ok(None);
        }
        let key = path.to_string_lossy().into_owned();
        let modified = meta
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        if let Some(entry) = self.entries.get(&key) {
            if entry.size == meta.len() && entry.modified == modified && modified != 0 {
                return Ok(Some(entry.sha256.clone()));
            }
        }
        let sha256 = util::sha256_file(path, on_bytes)?;
        self.entries.insert(
            key,
            CacheEntry {
                size: meta.len(),
                modified,
                sha256: sha256.clone(),
            },
        );
        self.dirty = true;
        Ok(Some(sha256))
    }

    pub fn forget(&mut self, path: &Path) {
        if self.entries.remove(path.to_string_lossy().as_ref()).is_some() {
            self.dirty = true;
        }
    }
}
