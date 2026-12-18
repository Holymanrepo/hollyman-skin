//! All-in-One FM27 Graphics Pack Scanner & Configurator for Hollyman Skin Companion.
//!
//! Fast, reliable scanner & auto-configurator for `<user_dir>/graphics` covering
//! all 5 major visual pack categories:
//!   - **Faces**    (`graphics/pictures/person/<id>/portrait`)
//!   - **Kits**     (`graphics/pictures/team/<id>/kits/home|away|third`)
//!   - **Stadiums** (`graphics/pictures/team/<id>/kits/hmstadium`, via `stadiums.rs`)
//!   - **Cities**   (`graphics/pictures/team/<id>/kits/hmcity`, Club Overview 3D City Card)
//!   - **Trophies** (`graphics/pictures/comp/trophy<id>/logo`, via `trophies.rs`)
//!
//! Works regardless of folder names, nested subfolders, or existing `config.xml` files
//! from other packs/skins (always backing up original `config.xml` before adding
//! Hollyman Skin mappings).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::{Error, IoContext, Result};
use crate::report::{Context, Step};
use crate::stadiums;
use crate::state::State;
use crate::trophies;
use crate::util;

pub const FACES_PACK_URL: &str = "https://sortitoutsi.net/graphics/style/1/cut-out-player-faces";
pub const KITS_PACK_URL: &str = "https://sortitoutsi.net/graphics/style/2/ss-kits";
pub const STADIUMS_PACK_URL: &str = "https://sortitoutsi.net/graphics/style/17/sortitoutsi-backgrounds-megapack";
pub const CITIES_PACK_URL: &str = "https://sortitoutsi.net/content/44650/city-pictures-mega-pack";
pub const TROPHIES_PACK_URL: &str = "https://sortitoutsi.net/graphics/style/32/trophies-megapack";

const MAX_CONFIG_DEPTH: usize = 6;
const MAX_ZIP_ENTRY_BYTES: u64 = 64 * 1024 * 1024;
const MAX_ZIP_ENTRIES: usize = 600_000;
const CITY_CONFIG_BACKUP: &str = "config.xml.hollyman-backup";
const CITY_MARKER: &str = "Written by Hollyman Skin Companion (Club Cities)";
const FALLBACK_FILE: &str = "hm-tv-fallback.jpg";
const FALLBACK_STEM: &str = "hm-tv-fallback";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PackCategory {
    Faces,
    Kits,
    Stadiums,
    Cities,
    Trophies,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PackState {
    Missing,
    NeedsSetup,
    Ready,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackSource {
    pub path: PathBuf,
    /// Club / trophy mappings, when known.
    pub mappings: usize,
    /// Image files in the folder, when known.
    pub images: usize,
    /// Files that no FM27 id could be read from.
    pub unresolved: usize,
    /// Short engine state such as `ready`, `superseded` or `needsSetup`.
    pub state: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackSummary {
    pub category: PackCategory,
    pub state: PackState,
    pub folder_count: usize,
    pub item_count: usize,
    pub primary_path: Option<PathBuf>,
    pub download_url: &'static str,
    /// Every folder that contributes to this category.
    pub sources: Vec<PackSource>,
    /// Folders whose records were superseded by the single owner.
    pub conflicts: usize,
    /// The central link folder, when it owns the picture slot.
    pub central_owner: Option<PathBuf>,
    /// Images whose name/config entry no FM27 id could be read from.
    pub unresolved: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphicsOverview {
    pub graphics_dir: Option<PathBuf>,
    pub packs: Vec<PackSummary>,
    pub layout: LayoutReport,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoSetupReport {
    pub configured_categories: usize,
    pub stadiums_mapped: usize,
    pub trophies_configured: usize,
    pub faces_configured: usize,
    pub cities_configured: usize,
    /// Things the player must know even though the run succeeded, such as
    /// several stadium packs fighting over the same club photos.
    #[serde(default)]
    pub warnings: Vec<String>,
    pub overview: GraphicsOverview,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackInstallReport {
    pub category: PackCategory,
    pub destination: PathBuf,
    pub files_installed: usize,
    pub overview: GraphicsOverview,
}

fn is_image_ext(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|ext| {
        matches!(
            ext.to_ascii_lowercase().as_str(),
            "png" | "jpg" | "jpeg" | "webp" | "dds"
        )
    })
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn extract_attr(s: &str, name: &str) -> Option<String> {
    let pat = format!("{name}=\"");
    let start = s.find(&pat)? + pat.len();
    let rest = &s[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn parse_config_records(xml: &str) -> Vec<(String, String)> {
    let mut records = Vec::new();
    for line in xml.lines() {
        let trimmed = line.trim();
        if !trimmed.contains("<record") || !trimmed.contains("from=") || !trimmed.contains("to=") {
            continue;
        }
        if let (Some(from), Some(to)) = (extract_attr(trimmed, "from"), extract_attr(trimmed, "to")) {
            records.push((from, to));
        }
    }
    records
}

/// Counts occurrences of any needle inside `config.xml` via streaming I/O (safe on 50 MB face configs).
fn count_config_matches(path: &Path, needles: &[&str]) -> usize {
    let Ok(file) = File::open(path) else {
        return 0;
    };
    let reader = BufReader::with_capacity(64 * 1024, file);
    let mut total = 0usize;
    // Split on bytes and decode lossily: community configs are not always UTF-8.
    for line in reader.split(b'\n').map_while(|r| r.ok()) {
        let line = String::from_utf8_lossy(&line);
        if !line.contains("<record") {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        if needles.iter().any(|n| lower.contains(n)) {
            total += 1;
        }
    }
    total
}

/// Finds `config.xml` files up to `MAX_CONFIG_DEPTH` without skipping subfolders
/// and without enumerating 400k-file flat `faces/` directories unnecessarily.
fn collect_configs(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > MAX_CONFIG_DEPTH {
        return;
    }
    let cfg = dir.join("config.xml");
    let has_cfg = cfg.is_file();
    if has_cfg {
        out.push(cfg);
    }
    if depth == MAX_CONFIG_DEPTH {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut subdirs = Vec::new();
    let mut non_dirs = 0usize;
    // Never abort early at depth 0 (`graphics/`) or depth 1 (`graphics/<pack>/`)
    // so subfolders are ALWAYS discovered even if there are files alongside them.
    let cap_non_dirs = if depth <= 1 { usize::MAX } else if has_cfg { 256 } else { 2048 };
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_dir() {
            let name = entry.file_name();
            if name.to_string_lossy().starts_with('.') {
                continue;
            }
            subdirs.push(entry.path());
        } else {
            non_dirs += 1;
            if non_dirs > cap_non_dirs && subdirs.is_empty() {
                break;
            }
        }
    }
    for sub in subdirs {
        collect_configs(&sub, depth + 1, out);
    }
}

fn dir_has_images_recursive(dir: &Path, depth: usize) -> bool {
    if depth > 3 {
        return false;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    let mut subdirs = Vec::new();
    for entry in entries.flatten().take(96) {
        let path = entry.path();
        if path.is_file() && is_image_ext(&path) {
            if !entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case(FALLBACK_FILE)
            {
                return true;
            }
        } else if path.is_dir() && !entry.file_name().to_string_lossy().starts_with('.') {
            subdirs.push(path);
        }
    }
    subdirs
        .into_iter()
        .any(|sub| dir_has_images_recursive(&sub, depth + 1))
}

fn is_city_folder_name(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    low.contains("city")
        || low.contains("cities")
        || low.contains("sehir")
        || low.contains("şehir")
}

fn is_face_folder_name(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    low.contains("face") || low.contains("yuz") || low.contains("yüz") || low.contains("cut-out")
}

/// True when `path` sits under one of the logo/kit/face roots of `graphics`.
fn is_under_reserved_root(graphics_dir: &Path, path: &Path) -> bool {
    path.strip_prefix(graphics_dir)
        .ok()
        .and_then(|rel| rel.components().next())
        .map(|part| crate::stadiums::is_reserved_graphics_root(&part.as_os_str().to_string_lossy()))
        .unwrap_or(false)
}

/// Discovers city photo pack directories under `<user_dir>/graphics` regardless of naming.
fn discover_city_dirs(graphics_dir: &Path, configs: &[PathBuf]) -> Vec<PathBuf> {
    discover_city_dirs_with(graphics_dir, configs, &[])
}

/// Same as [`discover_city_dirs`], plus city folders the user picked outside
/// `graphics`. They are read in place through their `config.xml`; only their
/// mapped photos are linked into `Hollyman City Links`.
fn discover_city_dirs_with(
    graphics_dir: &Path,
    configs: &[PathBuf],
    external_dirs: &[PathBuf],
) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut push_unique = |p: PathBuf| {
        if !p.is_dir() {
            return;
        }
        let dup = found.iter().any(|existing| {
            existing.to_string_lossy().eq_ignore_ascii_case(&p.to_string_lossy())
                || p.starts_with(existing)
                || existing.starts_with(&p)
        });
        if !dup {
            found.push(p);
        }
    };

    // 1. Direct & nested folders with city-related names under `graphics/`
    for fixed in [
        graphics_dir.join("cities"),
        graphics_dir.join("Cities"),
        graphics_dir.join("City Pics"),
        graphics_dir.join("backgrounds").join("cities"),
        graphics_dir.join("pictures").join("cities"),
    ] {
        if fixed.is_dir() && dir_has_images_recursive(&fixed, 0) {
            push_unique(fixed);
        }
    }
    if let Ok(entries) = fs::read_dir(graphics_dir) {
        for entry in entries.flatten() {
            if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                let name = entry.file_name().to_string_lossy().to_string();
                if !name.starts_with('.')
                    && !crate::stadiums::is_reserved_graphics_root(&name)
                    && is_city_folder_name(&name)
                {
                    let p = entry.path();
                    if dir_has_images_recursive(&p, 0) {
                        push_unique(p);
                    }
                }
            }
        }
    }

    // 2. Any folder whose `config.xml` explicitly maps city targets
    for cfg in configs {
        if is_under_reserved_root(graphics_dir, cfg) {
            continue;
        }
        let n = count_config_matches(cfg, &["/kits/hmcity", "/kits/rrcity", "pictures/city/", "pictures/cities/"]);
        if n > 0 {
            if let Some(parent) = cfg.parent() {
                push_unique(parent.to_path_buf());
            }
        }
    }

    // 3. Content-based: a folder holding `hmcity_*`, `rrc_*` or `city_<id>`
    //    images is a city pack whatever it is called. Users routinely extract
    //    packs into folders named after the download, not after the content.
    if let Ok(entries) = fs::read_dir(graphics_dir) {
        for entry in entries.flatten() {
            if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || crate::stadiums::is_reserved_graphics_root(&name) {
                continue;
            }
            let p = entry.path();
            if dir_has_city_images(&p, 0) {
                push_unique(p);
            }
        }
    }

    // 4. City folders picked outside `graphics`: used in place, never copied.
    for dir in external_dirs {
        if dir.is_dir() {
            push_unique(dir.clone());
        }
    }

    found
}

/// True when the folder (or a subfolder) contains images named like a city pack.
fn dir_has_city_images(dir: &Path, depth: usize) -> bool {
    if depth > MAX_CONFIG_DEPTH {
        return false;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_dir() {
            if !entry.file_name().to_string_lossy().starts_with('.') && dir_has_city_images(&path, depth + 1) {
                return true;
            }
        } else if ft.is_file() && is_image_ext(&path) {
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            if stem.starts_with("hmcity_") || stem.starts_with("rrc_") || stem.starts_with("city_") {
                return true;
            }
        }
    }
    false
}

fn count_images_recursive(dir: &Path, depth: usize) -> usize {
    if depth > MAX_CONFIG_DEPTH {
        return 0;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut total = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_dir() {
            if !entry.file_name().to_string_lossy().starts_with('.') {
                total += count_images_recursive(&path, depth + 1);
            }
        } else if ft.is_file() && is_image_ext(&path) {
            total += 1;
        }
    }
    total
}

/// The city pack that should own `kits/hmcity`: the one with the most images.
/// Every configured city pack writes a record for every club (real image or the
/// fallback), so two configured packs always overwrite each other.
fn pick_city_owner(dirs: &[PathBuf]) -> Option<PathBuf> {
    dirs.iter()
        .map(|dir| (count_images_recursive(dir, 0), dir))
        .max_by_key(|(count, _)| *count)
        .map(|(_, dir)| dir.clone())
}

fn count_real_hmcity(text: &str) -> usize {
    text.lines()
        .filter(|line| line.contains("/kits/hmcity") && !line.contains(FALLBACK_STEM))
        .count()
}

/// Removes `hmcity` records from every other city config, so a second city pack
/// cannot overwrite the photos of the configured one. The replaced file is kept
/// as `config.xml.hollyman-backup`. Returns how many configs were cleaned.
fn enforce_single_city_owner(graphics_dir: &Path, owner: &Path) -> usize {
    let owner_cfg = owner.join("config.xml");
    let Ok(owner_text) = fs::read_to_string(&owner_cfg) else {
        return 0;
    };
    let owner_count = count_real_hmcity(&owner_text);
    if owner_count == 0 {
        return 0;
    }
    let mut configs = Vec::new();
    collect_configs(graphics_dir, 0, &mut configs);
    let farm_cfg = graphics_dir.join(CITY_LINKS_DIR).join("config.xml");
    let mut cleaned = 0usize;
    for cfg in configs {
        if cfg.starts_with(owner) || cfg == farm_cfg {
            continue;
        }
        let Ok(text) = fs::read_to_string(&cfg) else {
            continue;
        };
        if !text.contains("/kits/hmcity") {
            continue;
        }
        // Never strip a pack that covers more clubs than the owner.
        if count_real_hmcity(&text) > owner_count {
            continue;
        }
        let backup = cfg.with_file_name(CITY_CONFIG_BACKUP);
        if !backup.is_file() && fs::copy(&cfg, &backup).is_err() {
            continue;
        }
        let kept: Vec<&str> = text
            .lines()
            .filter(|line| !line.contains("/kits/hmcity"))
            .collect();
        let mut output = kept.join("\n");
        if !output.ends_with('\n') {
            output.push('\n');
        }
        if util::write_atomic(&cfg, output.as_bytes()).is_ok() {
            cleaned += 1;
        }
    }
    cleaned
}

fn collect_city_images(root: &Path, dir: &Path, depth: usize, out: &mut Vec<(String, PathBuf)>) {
    if depth > MAX_CONFIG_DEPTH {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_dir() {
            if !entry.file_name().to_string_lossy().starts_with('.') {
                collect_city_images(root, &path, depth + 1, out);
            }
        } else if ft.is_file() && is_image_ext(&path) {
            if entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case(FALLBACK_FILE)
            {
                continue;
            }
            if let Ok(rel) = path.strip_prefix(root) {
                let mut rel_no_ext = rel.to_path_buf();
                rel_no_ext.set_extension("");
                out.push((rel_no_ext.to_string_lossy().replace('\\', "/"), path));
            }
        }
    }
}

fn parse_club_id_from_target(to: &str) -> Option<u32> {
    let lower = to.to_ascii_lowercase();
    let parts: Vec<&str> = lower.split('/').collect();
    for i in 0..parts.len().saturating_sub(1) {
        // `nation` is the ASF-compatible city photo channel
        // (pictures/nation/<club>/logo|flag|icon). It is club-keyed there, so
        // Hollyman maps it to its own hmcity slot instead of touching the
        // nation resources.
        if matches!(parts[i], "team" | "club" | "nation") {
            if let Ok(id) = parts[i + 1].parse::<u32>() {
                return Some(id);
            }
        }
    }
    None
}

/// Configures a city photo pack folder so Hollyman Skin's 3D City Card loads every
/// club's real city photo via `graphics/pictures/team/<CLUB_UID>/kits/hmcity`, while
/// preserving all original `config.xml` records (and backing up the original first).
fn setup_cities_folder(folder: &Path) -> Result<usize> {
    if !folder.is_dir() {
        return Ok(0);
    }

    let mut images = Vec::new();
    collect_city_images(folder, folder, 0, &mut images);
    if images.is_empty() {
        return Ok(0);
    }
    images.sort_by(|a, b| a.0.cmp(&b.0));

    let mut by_lower_rel: HashMap<String, String> = HashMap::with_capacity(images.len());
    for (rel, _) in &images {
        by_lower_rel.insert(rel.to_ascii_lowercase(), rel.clone());
    }

    let cfg_path = folder.join("config.xml");
    let bak_path = folder.join(CITY_CONFIG_BACKUP);
    let source_xml = if bak_path.is_file() {
        crate::stadiums::read_config_text(&bak_path)
    } else if cfg_path.is_file() {
        let c = crate::stadiums::read_config_text(&cfg_path);
        match c {
            Some(ref s) if !s.contains(CITY_MARKER) => c,
            _ => None,
        }
    } else {
        None
    };

    let mut club_maps: BTreeMap<u32, String> = BTreeMap::new();
    let mut preserved: Vec<(String, String)> = Vec::new();

    // 1. Preserve & learn club mappings from existing root config.xml (skip bloated nophoto/rrcity placeholders)
    if let Some(xml) = &source_xml {
        for (from, to) in parse_config_records(xml) {
            let from_low = from.to_ascii_lowercase();
            let to_low = to.to_ascii_lowercase();
            if to_low.ends_with("/kits/hmcity")
                || from_low.contains("nophoto")
                || to_low.ends_with("/kits/rrcity")
            {
                continue;
            }
            preserved.push((from.clone(), to.clone()));
            let norm = from.replace('\\', "/");
            if let Some(actual_rel) = crate::stadiums::lookup_image(&by_lower_rel, &norm) {
                if let Some(cid) = parse_club_id_from_target(&to) {
                    club_maps.entry(cid).or_insert_with(|| actual_rel.clone());
                }
            }
        }
    }

    // 2. Also learn club mappings from any nested config.xml files in subfolders
    let mut nested_cfgs = Vec::new();
    collect_configs(folder, 0, &mut nested_cfgs);
    for ncfg in nested_cfgs {
        if ncfg == cfg_path {
            continue;
        }
        let Some(parent) = ncfg.parent() else {
            continue;
        };
        let Ok(rel_dir) = parent.strip_prefix(folder) else {
            continue;
        };
        let prefix = rel_dir.to_string_lossy().replace('\\', "/");
        if let Some(xml) = crate::stadiums::read_config_text(&ncfg) {
            for (from, to) in parse_config_records(&xml) {
                if to.to_ascii_lowercase().ends_with("/kits/hmcity") {
                    continue;
                }
                let joined = if prefix.is_empty() {
                    from.replace('\\', "/")
                } else {
                    format!("{prefix}/{}", from.replace('\\', "/"))
                };
                if let Some(actual_rel) = crate::stadiums::lookup_image(&by_lower_rel, &joined) {
                    if let Some(cid) = parse_club_id_from_target(&to) {
                        club_maps.entry(cid).or_insert_with(|| actual_rel.clone());
                    }
                }
            }
        }
    }

    // Track renames of bare numeric stems (`1708` -> `hmcity_1708`) so preserved records stay valid too
    let mut renamed_map: HashMap<String, String> = HashMap::new();

    // 3. Direct filename matching: `<club_id>.jpg`, `hmcity_<club_id>.jpg`, `city_<club_id>.jpg`, `rrc_<club_id>.png`
    //    FM27 indexes graphics globally by filename stem, so bare numeric `<club_id>.jpg`
    //    clashes with Logos/Faces and gets dropped! Rename bare numeric files to `hmcity_<club_id>.*`.
    for (rel, path) in &images {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let num_str = stem
            .strip_prefix("hmcity_")
            .or_else(|| stem.strip_prefix("rrc_"))
            .or_else(|| stem.strip_prefix("city_"))
            .unwrap_or(&stem);
        if let Some(cid) = num_str
            .parse::<u32>()
            .ok()
            .or_else(|| crate::stadiums::numeric_id(num_str))
        {
            if stem.chars().all(|c| c.is_ascii_digit()) {
                if let (Some(parent), Some(ext)) = (path.parent(), path.extension().and_then(|e| e.to_str())) {
                    let new_name = format!("hmcity_{cid}.{ext}");
                    let new_path = parent.join(&new_name);
                    let renamed_rel = if new_path.is_file() || fs::rename(path, &new_path).is_ok() {
                        new_path
                            .strip_prefix(folder)
                            .ok()
                            .map(|r| {
                                let mut p2 = r.to_path_buf();
                                p2.set_extension("");
                                p2.to_string_lossy().replace('\\', "/")
                            })
                            .unwrap_or_else(|| rel.clone())
                    } else {
                        rel.clone()
                    };
                    renamed_map.insert(rel.to_ascii_lowercase(), renamed_rel.clone());
                    club_maps.insert(cid, renamed_rel);
                } else {
                    club_maps.entry(cid).or_insert_with(|| rel.clone());
                }
            } else if stem.starts_with("hmcity_") || stem.starts_with("rrc_") {
                club_maps.insert(cid, rel.clone());
            } else {
                club_maps.entry(cid).or_insert_with(|| rel.clone());
            }
        }
    }
    if !renamed_map.is_empty() {
        for (from, _) in &mut preserved {
            let norm = from.replace('\\', "/").to_ascii_lowercase();
            if let Some(new_rel) = renamed_map.get(&norm) {
                *from = new_rel.clone();
            }
        }
        for val in club_maps.values_mut() {
            let norm = val.replace('\\', "/").to_ascii_lowercase();
            if let Some(new_rel) = renamed_map.get(&norm) {
                *val = new_rel.clone();
            }
        }
    }

    if club_maps.is_empty() {
        return Ok(0);
    }

    // Backup original config.xml once before writing
    if cfg_path.is_file() && !bak_path.is_file() {
        let existing = fs::read_to_string(&cfg_path).unwrap_or_default();
        if !existing.contains(CITY_MARKER) {
            fs::copy(&cfg_path, &bak_path)
                .ctx(|| format!("Could not back up {}", cfg_path.display()))?;
        }
    }

    // Drop dark fallback image so unmapped clubs never draw FM27's procedural 3D kit texture
    let fallback_path = folder.join(FALLBACK_FILE);
    if !fallback_path.is_file() {
        let _ = util::write_atomic(&fallback_path, stadiums::fallback_jpg_bytes());
    }

    let all_clubs = stadiums::all_club_uids();
    let mut xml = String::with_capacity((preserved.len() + all_clubs.len() + club_maps.len()) * 88 + 512);
    xml.push_str("<record>\n");
    xml.push_str("  <boolean id=\"preload\" value=\"false\"/>\n");
    xml.push_str("  <boolean id=\"amap\" value=\"false\"/>\n");
    xml.push_str(&format!("  <!-- {CITY_MARKER} -->\n"));
    xml.push_str("  <list id=\"maps\">\n");
    for (from, to) in &preserved {
        xml.push_str(&format!(
            "    <record from=\"{}\" to=\"{}\"/>\n",
            xml_escape(from),
            xml_escape(to)
        ));
    }
    for (cid, rel) in &club_maps {
        xml.push_str(&format!(
            "    <record from=\"{}\" to=\"graphics/pictures/team/{}/kits/hmcity\"/>\n",
            xml_escape(rel),
            cid
        ));
    }
    for &cid in all_clubs {
        if !club_maps.contains_key(&cid) {
            xml.push_str(&format!(
                "    <record from=\"{FALLBACK_STEM}\" to=\"graphics/pictures/team/{cid}/kits/hmcity\"/>\n"
            ));
        }
    }
    xml.push_str("  </list>\n</record>\n");

    util::write_atomic(&cfg_path, xml.as_bytes())?;
    Ok(club_maps.len())
}

/// Fast full overview of all 5 graphics pack categories in `<user_dir>/graphics`.
/// One folder-layout check shown in the Extras support card.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutIssue {
    /// Stable id; the UI translates it.
    pub id: String,
    pub path: String,
    pub ok: bool,
    /// The app can repair this itself.
    pub fixable: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutReport {
    pub graphics_dir: Option<PathBuf>,
    pub issues: Vec<LayoutIssue>,
}

/// A folder extracted inside itself (`X\X`), the classic double-unzip layout.
fn nested_folder(dir: &Path) -> Option<PathBuf> {
    let name = dir.file_name()?;
    let inner = dir.join(name);
    inner.is_dir().then_some(inner)
}

fn layout_issues(graphics: &Path, bundle_dir: Option<&Path>, patched: &[(String, String)]) -> Vec<LayoutIssue> {
    let mut issues: Vec<LayoutIssue> = Vec::new();
    let mut add = |id: &str, path: PathBuf, ok: bool, fixable: bool| {
        issues.push(LayoutIssue {
            id: id.to_string(),
            path: path.to_string_lossy().into_owned(),
            ok,
            fixable,
        });
    };
    add("graphicsFolder", graphics.to_path_buf(), graphics.is_dir(), false);
    if graphics.is_dir() {
        let nested = graphics.join("graphics");
        if nested.is_dir() {
            // Too risky to merge automatically: other packs may live in it.
            add("nestedGraphics", nested, false, false);
        }
    }
    for (id, farm) in [
        ("stadiumLinks", graphics.join(stadiums::LINKS_DIR)),
        ("cityLinks", graphics.join(CITY_LINKS_DIR)),
    ] {
        if !farm.is_dir() {
            continue;
        }
        let nested = nested_folder(&farm);
        add(id, farm.clone(), nested.is_none(), nested.is_some());
        let cfg = farm.join("config.xml");
        let bytes = fs::read(&cfg).unwrap_or_default();
        let readable = cfg.is_file()
            && !bytes.starts_with(&[0xEF, 0xBB, 0xBF])
            && String::from_utf8_lossy(&bytes).contains("<record");
        add(&format!("{id}Config"), cfg, readable, !readable);
    }
    // Is the UI delta recorded in state.json actually the one in the game
    // bundles? A skin reinstall or a game update can leave them apart, and then
    // the stadium/city cards do not exist in game at all.
    if let Some(bundle_dir) = bundle_dir {
        for (name, sha) in patched {
            let path = bundle_dir.join(name);
            let ok = fs::read(&path)
                .map(|bytes| crate::util::sha256_bytes(&bytes) == *sha)
                .unwrap_or(false);
            add("uiPatch", path, ok, !ok);
        }
    }
    issues
}

/// Folder-layout report for the Extras support card.
pub fn layout(ctx: &Context<'_>) -> LayoutReport {
    let mut state = State::load(&ctx.dirs);
    let (game, _, _) = crate::status::resolve_folders(ctx, &mut state);
    let graphics = state.user_dir.clone().map(|u| u.join("graphics"));
    let patched = patched_bundles(&state);
    LayoutReport {
        graphics_dir: graphics.clone(),
        issues: graphics
            .as_deref()
            .map(|g| layout_issues(g, game.as_ref().map(|game| game.bundle_dir.as_path()), &patched))
            .unwrap_or_default(),
    }
}

/// Bundle name -> SHA-256 the app recorded when it applied the UI delta.
fn patched_bundles(state: &State) -> Vec<(String, String)> {
    let mut expected = Vec::new();
    if let Some(sha) = &state.quick_advance_patched_sha {
        expected.push((
            "ui-visualtreeassets_assets_gameworldvisualtreeassetpreload.bundle".to_string(),
            sha.clone(),
        ));
    }
    for (name, sha) in &state.extra_bundle_patched_shas {
        expected.push((name.clone(), sha.clone()));
    }
    expected
}

/// Repairs what can be repaired safely (nested link folders, unreadable farm configs)
/// and then refreshes both link farms. Nothing is deleted: a colliding file is kept.
pub fn fix_layout(ctx: &Context<'_>) -> Result<LayoutReport> {
    let mut state = State::load(&ctx.dirs);
    let user_dir = crate::status::ensure_user_dir(ctx, &mut state).ok_or(Error::NoUserDir)?;
    let graphics = user_dir.join("graphics");
    for farm in [
        graphics.join(stadiums::LINKS_DIR),
        graphics.join(CITY_LINKS_DIR),
    ] {
        if let Some(inner) = nested_folder(&farm) {
            if let Ok(entries) = fs::read_dir(&inner) {
                for entry in entries.flatten() {
                    let dst = farm.join(entry.file_name());
                    if !dst.exists() && fs::rename(entry.path(), &dst).is_ok() {
                        ctx.log(format!("Moved {} up one level", dst.display()));
                    }
                }
            }
            let _ = fs::remove_dir(&inner);
        }
    }
    let _ = stadiums::refresh_stadium_links(ctx, &user_dir, &state.external_dirs(false));
    let _ = refresh_city_links(&user_dir, &state.external_dirs(true));
    Ok(layout(ctx))
}

/// Plain-text report for "copy diagnostics": paths, pack sources, conflicts and
/// the usual remedies (disk full, reload the skin, nested folders).
pub fn diagnostics_text(ctx: &Context<'_>) -> String {
    let report = layout(ctx);
    let overview = overview(ctx);
    let mut out = String::new();
    out.push_str(&format!(
        "Hollyman Skin Companion {}\nplatform: {:?}\n",
        ctx.app_version, ctx.platform
    ));
    match &report.graphics_dir {
        Some(dir) => out.push_str(&format!("graphics: {}\n", dir.display())),
        None => out.push_str("graphics: not found\n"),
    }
    for issue in &report.issues {
        out.push_str(&format!(
            "[{}] {}: {}\n",
            if issue.ok { "ok" } else { "issue" },
            issue.id,
            issue.path
        ));
    }
    for pack in &overview.packs {
        out.push_str(&format!(
            "\n{:?} {:?}: {} folder(s), {} item(s)\n",
            pack.category, pack.state, pack.folder_count, pack.item_count
        ));
        if let Some(owner) = &pack.central_owner {
            out.push_str(&format!("  central owner: {}\n", owner.display()));
        }
        if pack.conflicts > 0 {
            out.push_str(&format!("  conflicts: {}\n", pack.conflicts));
        }
        if pack.unresolved > 0 {
            out.push_str(&format!("  unresolved: {}\n", pack.unresolved));
        }
        for source in &pack.sources {
            out.push_str(&format!(
                "  - {} [{}] {} mapped, {} image(s), {} unresolved\n",
                source.path.display(),
                source.state,
                source.mappings,
                source.images,
                source.unresolved
            ));
        }
    }
    out.push_str("\nTroubleshooting:\n");
    out.push_str("- os error 112 / \"not enough space\": free space on the drive that holds the graphics folder, then run Auto-Scan again.\n");
    out.push_str("- Photos missing in game: close FM, run Auto-Scan & Configure, then FM Preferences > Interface > reload the skin.\n");
    out.push_str("- Several packs: only the owner supplies a slot; the others are listed as conflicts.\n");
    out.push_str("- Nested folders: press Fix to move the inner folder's files up one level (nothing is deleted).\n");
    out
}

pub fn overview(ctx: &Context<'_>) -> GraphicsOverview {
    let mut state = State::load(&ctx.dirs);
    let Some(user_dir) = crate::status::ensure_user_dir(ctx, &mut state) else {
        return GraphicsOverview {
            graphics_dir: None,
            packs: default_missing_packs(),
            layout: LayoutReport {
                graphics_dir: None,
                issues: Vec::new(),
            },
        };
    };
    let graphics_dir = user_dir.join("graphics");
    let bundle_dir = state
        .game_dir
        .as_deref()
        .map(|root| ctx.platform.bundle_dir(root))
        .filter(|dir| dir.is_dir());
    let patched = patched_bundles(&state);
    if !graphics_dir.is_dir() {
        return GraphicsOverview {
            graphics_dir: Some(graphics_dir.clone()),
            packs: default_missing_packs(),
            layout: LayoutReport {
                graphics_dir: Some(graphics_dir.clone()),
                issues: layout_issues(&graphics_dir, bundle_dir.as_deref(), &patched),
            },
        };
    }

    let mut configs = Vec::new();
    collect_configs(&graphics_dir, 0, &mut configs);

    // 1. Faces
    let mut face_folders = BTreeSet::new();
    let mut face_count = 0usize;
    let mut face_needs_setup = false;
    let mut face_primary: Option<PathBuf> = None;

    for cfg in &configs {
        let n = count_config_matches(cfg, &["pictures/person/"]);
        if n > 0 {
            if let Some(parent) = cfg.parent() {
                face_folders.insert(parent.to_path_buf());
                if face_primary.is_none() {
                    face_primary = Some(parent.to_path_buf());
                }
            }
            face_count += n;
        }
    }
    if face_count == 0 {
        if let Ok(entries) = fs::read_dir(&graphics_dir) {
            for entry in entries.flatten() {
                if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if !name.starts_with('.') && is_face_folder_name(&name) {
                        let p = entry.path();
                        if dir_has_images_recursive(&p, 0) {
                            face_folders.insert(p.clone());
                            face_primary = Some(p);
                            face_needs_setup = true;
                            break;
                        }
                    }
                }
            }
        }
    }

    // 2. Kits (2D Home/Away/Third)
    let mut kit_folders = BTreeSet::new();
    let mut kit_count = 0usize;
    let mut kit_primary: Option<PathBuf> = None;
    for cfg in &configs {
        let n = count_config_matches(cfg, &["/kits/home", "/kits/away", "/kits/third"]);
        if n > 0 {
            if let Some(parent) = cfg.parent() {
                kit_folders.insert(parent.to_path_buf());
                if kit_primary.is_none() {
                    kit_primary = Some(parent.to_path_buf());
                }
            }
            kit_count += n;
        }
    }
    for cand in [graphics_dir.join("kits"), graphics_dir.join("Kits")] {
        if kit_primary.is_none() && cand.is_dir() {
            kit_primary = Some(cand);
        }
    }

    // 3. Stadiums (delegates to stadiums.rs)
    let stad_status = stadiums::status(ctx);
    let stad_ready_count: usize = stad_status
        .folders
        .iter()
        .filter(|f| f.state == stadiums::StadiumState::Ready)
        .map(|f| f.mapped_clubs)
        .sum();
    let stad_total_mapped: usize = stad_status.folders.iter().map(|f| f.mapped_clubs).sum();
    let stad_needs_setup = stad_status
        .folders
        .iter()
        .any(|f| f.state == stadiums::StadiumState::NeedsSetup);
    let stad_state = if stad_ready_count > 0 && !stad_needs_setup {
        PackState::Ready
    } else if stad_needs_setup {
        PackState::NeedsSetup
    } else {
        PackState::Missing
    };

    // 4. Cities (requires real `/kits/hmcity` records so Club Overview 3D City
    //    Card shows real city photos!). Every configured pack also writes a
    //    fallback record for every club, so counting all matches marked a pack
    //    Ready (with a huge number) even when no real city photo was mapped.
    let city_dirs = discover_city_dirs_with(&graphics_dir, &configs, &state.external_dirs(true));
    let mut city_ready_count = 0usize;
    let mut city_needs_setup = false;
    for dir in &city_dirs {
        let cfg = dir.join("config.xml");
        let hm_count = if cfg.is_file() {
            fs::read_to_string(&cfg).map(|text| count_real_hmcity(&text)).unwrap_or(0)
        } else {
            0
        };
        if hm_count > 0 {
            city_ready_count += hm_count;
        } else {
            // Also check nested configs for real hmcity records
            let mut sub_cfgs = Vec::new();
            collect_configs(dir, 0, &mut sub_cfgs);
            let nested_hm: usize = sub_cfgs
                .iter()
                .map(|c| {
                    fs::read_to_string(c)
                        .map(|text| count_real_hmcity(&text))
                        .unwrap_or(0)
                })
                .sum();
            if nested_hm > 0 {
                city_ready_count += nested_hm;
            } else {
                city_needs_setup = true;
            }
        }
    }
    // A pack that no longer carries `hmcity` because the link farm owns the
    // slot must not flip the whole category back to NeedsSetup.
    let city_state = if city_ready_count > 0 {
        PackState::Ready
    } else if city_needs_setup {
        PackState::NeedsSetup
    } else {
        PackState::Missing
    };

    // The stylesheet that actually shows or hides the stadium and city cards
    // must follow the packs we just found. It used to be written only while
    // installing/configuring, so a "Pronto" pack could stay invisible after a
    // skin reinstall. sync_skin_media_modes is a no-op when nothing changed.
    let mut sync_state = State::load(&ctx.dirs);
    stadiums::sync_skin_media_modes(
        &crate::plan::skin_dir(&user_dir),
        stad_state == PackState::Ready,
        city_state == PackState::Ready,
        &mut sync_state,
    );
    let _ = sync_state.save(&ctx.dirs);

    // 5. Trophies (delegates to trophies.rs)
    let trophy_status = trophies::status(ctx);
    let trophy_ready: usize = trophy_status
        .folders
        .iter()
        .filter(|f| f.state == trophies::TrophyState::Ready)
        .map(|f| f.trophies)
        .sum();
    let trophy_total: usize = trophy_status.folders.iter().map(|f| f.trophies).sum();
    let trophy_needs_setup = trophy_status
        .folders
        .iter()
        .any(|f| f.state == trophies::TrophyState::NeedsSetup);
    let trophy_state = if trophy_ready > 0 && !trophy_needs_setup {
        PackState::Ready
    } else if trophy_needs_setup {
        PackState::NeedsSetup
    } else {
        PackState::Missing
    };

    let external_stadium = state.external_dirs(false);
    let stadium_details: Vec<PackSource> = stad_status
        .folders
        .iter()
        .filter(|f| !matches!(f.state, stadiums::StadiumState::Missing | stadiums::StadiumState::Empty))
        .map(|f| PackSource {
            path: f.path.clone(),
            mappings: f.mapped_clubs,
            images: f.images,
            unresolved: f.unmapped,
            state: if external_stadium.iter().any(|dir| dir == &f.path) {
                "external".to_string()
            } else {
                format!("{:?}", f.state).to_lowercase()
            },
        })
        .collect();
    let stadium_conflicts = stad_status
        .folders
        .iter()
        .filter(|f| f.state == stadiums::StadiumState::Superseded)
        .count();
    let stadium_unresolved: usize = stad_status.folders.iter().map(|f| f.unmapped).sum();
    let stadium_central = {
        let farm = graphics_dir.join(stadiums::LINKS_DIR);
        farm.join("config.xml").is_file().then_some(farm)
    };

    let external_city = state.external_dirs(true);
    let city_details: Vec<PackSource> = city_dirs
        .iter()
        .map(|dir| {
            let mut cfgs = Vec::new();
            collect_configs(dir, 0, &mut cfgs);
            let real: usize = cfgs
                .iter()
                .map(|c| {
                    crate::stadiums::read_config_text(c)
                        .map(|t| count_real_hmcity(&t))
                        .unwrap_or(0)
                })
                .sum();
            PackSource {
                path: dir.clone(),
                mappings: real,
                images: 0,
                unresolved: 0,
                state: if external_city.iter().any(|ext| ext == dir) {
                    "external".into()
                } else if real > 0 {
                    "ready".into()
                } else {
                    "needsSetup".into()
                },
            }
        })
        .collect();
    let city_conflicts = city_details.iter().filter(|s| s.mappings == 0).count();
    let city_central = {
        let farm = graphics_dir.join(CITY_LINKS_DIR);
        farm.join("config.xml").is_file().then_some(farm)
    };

    let packs = vec![
        PackSummary {
            category: PackCategory::Faces,
            state: if face_count > 0 {
                PackState::Ready
            } else if face_needs_setup {
                PackState::NeedsSetup
            } else {
                PackState::Missing
            },
            folder_count: face_folders.len(),
            item_count: face_count,
            primary_path: face_primary,
            download_url: FACES_PACK_URL,
            sources: face_folders
                .iter()
                .map(|p| PackSource {
                    path: p.clone(),
                    mappings: 0,
                    images: 0,
                    unresolved: 0,
                    state: String::new(),
                })
                .collect(),
            conflicts: 0,
            central_owner: None,
            unresolved: 0,
        },
        PackSummary {
            category: PackCategory::Kits,
            state: if kit_count > 0 {
                PackState::Ready
            } else {
                PackState::Missing
            },
            folder_count: kit_folders.len(),
            item_count: kit_count,
            primary_path: kit_primary,
            download_url: KITS_PACK_URL,
            sources: kit_folders
                .iter()
                .map(|p| PackSource {
                    path: p.clone(),
                    mappings: 0,
                    images: 0,
                    unresolved: 0,
                    state: String::new(),
                })
                .collect(),
            conflicts: 0,
            central_owner: None,
            unresolved: 0,
        },
        PackSummary {
            category: PackCategory::Stadiums,
            state: stad_state,
            folder_count: stad_status.folders.len(),
            item_count: stad_total_mapped,
            primary_path: stad_status.folders.first().map(|f| f.path.clone()),
            download_url: STADIUMS_PACK_URL,
            sources: stadium_details.clone(),
            conflicts: stadium_conflicts,
            central_owner: stadium_central.clone(),
            unresolved: stadium_unresolved,
        },
        PackSummary {
            category: PackCategory::Cities,
            state: city_state,
            folder_count: city_dirs.len(),
            item_count: city_ready_count,
            primary_path: city_dirs.first().cloned(),
            download_url: CITIES_PACK_URL,
            sources: city_details.clone(),
            conflicts: city_conflicts,
            central_owner: city_central.clone(),
            unresolved: 0,
        },
        PackSummary {
            category: PackCategory::Trophies,
            state: trophy_state,
            folder_count: trophy_status.folders.len(),
            item_count: trophy_total,
            primary_path: trophy_status.folders.first().map(|f| f.path.clone()),
            download_url: TROPHIES_PACK_URL,
            sources: trophy_status
                .folders
                .iter()
                .map(|f| PackSource {
                    path: f.path.clone(),
                    mappings: f.trophies,
                    images: 0,
                    unresolved: 0,
                    state: format!("{:?}", f.state).to_lowercase(),
                })
                .collect(),
            conflicts: 0,
            central_owner: None,
            unresolved: 0,
        },
    ];

    GraphicsOverview {
        graphics_dir: Some(graphics_dir.clone()),
        packs,
        layout: LayoutReport {
            graphics_dir: Some(graphics_dir.clone()),
            issues: layout_issues(&graphics_dir, bundle_dir.as_deref(), &patched),
        },
    }
}

fn default_missing_packs() -> Vec<PackSummary> {
    vec![
        PackSummary {
            category: PackCategory::Faces,
            state: PackState::Missing,
            folder_count: 0,
            item_count: 0,
            primary_path: None,
            download_url: FACES_PACK_URL,
            sources: Vec::new(),
            conflicts: 0,
            central_owner: None,
            unresolved: 0,
        },
        PackSummary {
            category: PackCategory::Kits,
            state: PackState::Missing,
            folder_count: 0,
            item_count: 0,
            primary_path: None,
            download_url: KITS_PACK_URL,
            sources: Vec::new(),
            conflicts: 0,
            central_owner: None,
            unresolved: 0,
        },
        PackSummary {
            category: PackCategory::Stadiums,
            state: PackState::Missing,
            folder_count: 0,
            item_count: 0,
            primary_path: None,
            download_url: STADIUMS_PACK_URL,
            sources: Vec::new(),
            conflicts: 0,
            central_owner: None,
            unresolved: 0,
        },
        PackSummary {
            category: PackCategory::Cities,
            state: PackState::Missing,
            folder_count: 0,
            item_count: 0,
            primary_path: None,
            download_url: CITIES_PACK_URL,
            sources: Vec::new(),
            conflicts: 0,
            central_owner: None,
            unresolved: 0,
        },
        PackSummary {
            category: PackCategory::Trophies,
            state: PackState::Missing,
            folder_count: 0,
            item_count: 0,
            primary_path: None,
            download_url: TROPHIES_PACK_URL,
            sources: Vec::new(),
            conflicts: 0,
            central_owner: None,
            unresolved: 0,
        },
    ]
}

/// Generates a clean `config.xml` for a faces folder whose images are named `<id>.png` or `face_<id>.png`
/// (including nested subfolders if no config.xml exists yet).
fn setup_faces_folder(folder: &Path) -> Result<usize> {
    let mut existing_cfgs = Vec::new();
    collect_configs(folder, 0, &mut existing_cfgs);
    let existing_count: usize = existing_cfgs
        .iter()
        .map(|c| count_config_matches(c, &["pictures/person/"]))
        .sum();
    if existing_count > 0 {
        return Ok(existing_count);
    }

    let mut records = Vec::new();
    fn walk_faces(root: &Path, dir: &Path, depth: usize, out: &mut Vec<(String, String)>) {
        if depth > 4 {
            return;
        }
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_dir() {
                if !entry.file_name().to_string_lossy().starts_with('.') {
                    walk_faces(root, &path, depth + 1, out);
                }
            } else if ft.is_file() && is_image_ext(&path) {
                let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                    continue;
                };
                let id_str = stem.strip_prefix("face_").unwrap_or(stem);
                if id_str.chars().all(|c| c.is_ascii_digit()) && !id_str.is_empty() {
                    if let Ok(rel) = path.strip_prefix(root) {
                        let mut rel_no_ext = rel.to_path_buf();
                        rel_no_ext.set_extension("");
                        out.push((rel_no_ext.to_string_lossy().replace('\\', "/"), id_str.to_string()));
                    }
                }
            }
        }
    }
    walk_faces(folder, folder, 0, &mut records);
    if records.is_empty() {
        return Ok(0);
    }
    records.sort();
    let mut xml = String::with_capacity(records.len() * 88 + 256);
    xml.push_str("<record>\n  <boolean id=\"preload\" value=\"false\"/>\n  <boolean id=\"amap\" value=\"false\"/>\n  <!-- Written by Hollyman Skin Companion (Faces) -->\n  <list id=\"maps\">\n");
    for (rel, id) in &records {
        xml.push_str(&format!(
            "    <record from=\"{}\" to=\"graphics/pictures/person/{id}/portrait\"/>\n",
            xml_escape(rel)
        ));
    }
    xml.push_str("  </list>\n</record>\n");
    util::write_atomic(&folder.join("config.xml"), xml.as_bytes())?;
    Ok(records.len())
}

fn copy_dir_recursive(ctx: &Context<'_>, src: &Path, dst: &Path, copied: &mut usize) -> Result<()> {
    fs::create_dir_all(dst).ctx(|| format!("Could not create {}", dst.display()))?;
    for entry in fs::read_dir(src)
        .ctx(|| format!("Could not read {}", src.display()))?
        .flatten()
    {
        if ctx.cancelled() {
            return Err(Error::Cancelled);
        }
        let from = entry.path();
        let to = dst.join(entry.file_name());
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_dir() {
            copy_dir_recursive(ctx, &from, &to, copied)?;
        } else if ft.is_file() {
            fs::copy(&from, &to).ctx(|| format!("Could not copy {}", from.display()))?;
            *copied += 1;
            if *copied % 250 == 0 {
                ctx.progress(Step::Copying, &format!("{} files", *copied), 45.0, true);
            }
        }
    }
    Ok(())
}

/// Returns true when at least one city pack folder under `<user_dir>/graphics`
/// already has Hollyman Skin `/kits/hmcity` mappings configured.
/// Central folder that owns the city photo slot.
pub const CITY_LINKS_DIR: &str = "Hollyman City Links";
const CITY_LINKS_MARKER: &str = "Written by Hollyman Skin Companion (City Links)";

/// Read-only matching half of `setup_cities_folder`: club id -> city image.
fn plan_city_folder(folder: &Path) -> BTreeMap<u32, PathBuf> {
    let mut images = Vec::new();
    collect_city_images(folder, folder, 0, &mut images);
    let mut by_lower: HashMap<String, PathBuf> = HashMap::new();
    for (rel, path) in &images {
        by_lower
            .entry(rel.to_ascii_lowercase())
            .or_insert_with(|| path.clone());
    }
    let mut maps: BTreeMap<u32, PathBuf> = BTreeMap::new();
    let mut cfgs = Vec::new();
    collect_configs(folder, 0, &mut cfgs);
    for cfg in cfgs {
        let Some(parent) = cfg.parent() else {
            continue;
        };
        let prefix = parent
            .strip_prefix(folder)
            .map(|r| r.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let Some(xml) = crate::stadiums::read_config_text(&cfg) else {
            continue;
        };
        for (from, to) in parse_config_records(&xml) {
            let Some(cid) = parse_club_id_from_target(&to) else {
                continue;
            };
            let joined = if prefix.is_empty() {
                from.replace('\\', "/")
            } else {
                format!("{prefix}/{}", from.replace('\\', "/"))
            };
            if let Some(path) = crate::stadiums::lookup_key(&by_lower, &joined) {
                maps.entry(cid).or_insert(path);
            }
        }
    }
    for (_, path) in &images {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let num = stem
            .strip_prefix("hmcity_")
            .or_else(|| stem.strip_prefix("rrc_"))
            .or_else(|| stem.strip_prefix("city_"))
            .unwrap_or(&stem);
        if let Some(cid) = num
            .parse::<u32>()
            .ok()
            .or_else(|| crate::stadiums::numeric_id(num))
        {
            maps.entry(cid).or_insert_with(|| path.clone());
        }
    }
    maps
}

/// Club id -> relative image stem for a city folder, using the same matching
/// as [`plan_city_folder`] but keeping the `from=` string for config records.
pub(crate) fn city_records(folder: &Path) -> Vec<(u32, String)> {
    let mut images = Vec::new();
    collect_city_images(folder, folder, 0, &mut images);
    let mut by_lower: HashMap<String, String> = HashMap::new();
    for (rel, _path) in &images {
        by_lower.entry(rel.to_ascii_lowercase()).or_insert_with(|| rel.clone());
    }
    let mut out: Vec<(u32, String)> = Vec::new();
    let mut cfgs = Vec::new();
    collect_configs(folder, 0, &mut cfgs);
    for cfg in cfgs {
        let Some(parent) = cfg.parent() else {
            continue;
        };
        let prefix = parent
            .strip_prefix(folder)
            .map(|r| r.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let Some(xml) = crate::stadiums::read_config_text(&cfg) else {
            continue;
        };
        for (from, to) in parse_config_records(&xml) {
            let Some(cid) = parse_club_id_from_target(&to) else {
                continue;
            };
            let joined = if prefix.is_empty() {
                from.replace('\\', "/")
            } else {
                format!("{prefix}/{}", from.replace('\\', "/"))
            };
            if let Some(actual) = crate::stadiums::lookup_key(&by_lower, &joined) {
                if !out.iter().any(|(id, rel)| *id == cid && rel == &actual) {
                    out.push((cid, actual));
                }
            }
        }
    }
    out
}

/// `(images, mapped clubs)` for a city folder, without writing anything.
pub fn inspect_city_folder(folder: &Path) -> (usize, usize) {
    let mut images = Vec::new();
    collect_city_images(folder, folder, 0, &mut images);
    (images.len(), plan_city_folder(folder).len())
}

/// Merges every detected city pack into one link farm and makes it the single
/// owner of `kits/hmcity`.
pub fn refresh_city_links(
    user_dir: &Path,
    external_dirs: &[PathBuf],
) -> Result<crate::stadiums::LinkFarmReport> {
    let graphics_dir = user_dir.join("graphics");
    let mut configs = Vec::new();
    collect_configs(&graphics_dir, 0, &mut configs);
    let mut dirs = discover_city_dirs_with(&graphics_dir, &configs, external_dirs);
    let farm = graphics_dir.join(CITY_LINKS_DIR);
    let others: Vec<&PathBuf> = dirs.iter().filter(|dir| **dir != farm).collect();
    // Single city pack inside graphics, nothing external: its own config.xml
    // owns `kits/hmcity`; the central folder is paused.
    if external_dirs.is_empty() && others.len() == 1 {
        let dir = others[0];
        if dir.starts_with(&graphics_dir) {
            let mut cfgs = Vec::new();
            collect_configs(dir, 0, &mut cfgs);
            let real: usize = cfgs
                .iter()
                .map(|cfg| {
                    crate::stadiums::read_config_text(cfg)
                        .map(|text| count_real_hmcity(&text))
                        .unwrap_or(0)
                })
                .sum();
            if real > 0 {
                crate::stadiums::retire_link_farm(&farm, CITY_LINKS_MARKER)?;
                return Ok(crate::stadiums::LinkFarmReport {
                    dir: farm,
                    clubs: real,
                    linked: 0,
                    copied: 0,
                    removed: 0,
                    moved_aside: 0,
                });
            }
        }
    }
    // The pack with the most photos wins a club shared by several packs.
    dirs.sort_by_key(|dir| {
        (
            std::cmp::Reverse(count_images_recursive(dir, 0)),
            dir.to_string_lossy().to_ascii_lowercase(),
        )
    });
    let mut sources: BTreeMap<u32, PathBuf> = BTreeMap::new();
    for dir in dirs {
        if dir
            .file_name()
            .is_some_and(|n| n == CITY_LINKS_DIR)
        {
            continue;
        }
        for (club, path) in plan_city_folder(&dir) {
            sources.entry(club).or_insert(path);
        }
    }
    let report = crate::stadiums::write_link_farm(
        user_dir,
        CITY_LINKS_DIR,
        "hmcity_",
        CITY_LINKS_MARKER,
        "graphics/pictures/team/{club}/kits/hmcity",
        &sources,
        Some(crate::stadiums::fallback_jpg_bytes()),
    )?;
    enforce_single_city_owner(&graphics_dir, &graphics_dir.join(CITY_LINKS_DIR));
    Ok(report)
}

pub fn has_ready_city_pack(user_dir: &Path) -> bool {
    let graphics_dir = user_dir.join("graphics");
    if !graphics_dir.is_dir() {
        return false;
    }
    let mut configs = Vec::new();
    collect_configs(&graphics_dir, 0, &mut configs);
    for dir in discover_city_dirs(&graphics_dir, &configs) {
        // A pack's hmcity records may live in a nested config.xml; the root
        // file alone made the city card look absent while Extras said Ready.
        let mut cfgs = Vec::new();
        collect_configs(&dir, 0, &mut cfgs);
        if cfgs.iter().any(|cfg| {
            crate::stadiums::read_config_text(cfg)
                .map(|text| count_real_hmcity(&text) > 0)
                .unwrap_or(false)
        }) {
            return true;
        }
    }
    false
}

/// Called during skin install/update so users who already have a city pack get
/// `hmcity_<id>` configured automatically and `.hm-club-city-photo-wrap` toggled accurately.
pub fn auto_configure_cities_and_sync(user_dir: &Path, skin_dir: &Path, state: &mut State) {
    let graphics_dir = user_dir.join("graphics");
    let external_city = state.external_dirs(true);
    let mut any_city_ready = false;
    if graphics_dir.is_dir() {
        let mut configs = Vec::new();
        collect_configs(&graphics_dir, 0, &mut configs);
        let city_dirs: Vec<PathBuf> = discover_city_dirs_with(&graphics_dir, &configs, &external_city)
            .into_iter()
            .filter(|dir| *dir != graphics_dir.join(CITY_LINKS_DIR))
            .collect();
        // Only one city pack can own `kits/hmcity`; configure the biggest one.
        if let Some(city_dir) = pick_city_owner(&city_dirs) {
            let cfg = city_dir.join("config.xml");
            let already = cfg.is_file() && count_config_matches(&cfg, &["/kits/hmcity"]) > 0;
            if already {
                any_city_ready = true;
            } else if setup_cities_folder(&city_dir).unwrap_or(0) > 0 {
                any_city_ready = true;
            }
            enforce_single_city_owner(&graphics_dir, &city_dir);
        }
    }
    // One central folder owns `kits/hmcity`; it merges every pack and keeps a
    // hard link (or copy) per club, so the choice does not depend on which
    // folder FM happens to read last.
    if let Ok(links) = refresh_city_links(user_dir, &external_city) {
        any_city_ready = any_city_ready || links.clubs > 0;
    }
    // Stadium readiness comes from the configured pack on disk. Deriving it
    // from the stylesheet we wrote ourselves made the toggle one-way: once the
    // file said `display: none` it could never turn back on, and both the
    // stadium backdrop and the city card stayed hidden.
    let stad_enabled = stadiums::any_ready(user_dir, &state.external_dirs(false));
    stadiums::sync_skin_media_modes(skin_dir, stad_enabled, any_city_ready, state);
}

/// Scans the user's `graphics` folder and automatically configures every installed pack
/// across all 5 categories (Stadiums -> `hmstadium`, Cities -> `hmcity`, Trophies, Faces, Kits).
pub fn auto_configure_all(ctx: &Context<'_>) -> Result<AutoSetupReport> {
    let mut state = State::load(&ctx.dirs);
    let user_dir = crate::status::ensure_user_dir(ctx, &mut state).ok_or(Error::NoUserDir)?;
    let graphics_dir = user_dir.join("graphics");
    fs::create_dir_all(&graphics_dir)
        .ctx(|| format!("Could not create {}", graphics_dir.display()))?;

    let mut configured_categories = 0usize;
    let mut stadiums_mapped = 0usize;
    let mut trophies_configured = 0usize;
    let mut faces_configured = 0usize;
    let mut cities_configured = 0usize;
    let mut warnings: Vec<String> = Vec::new();

    ctx.progress(Step::Configuring, "Scanning graphics folders", 15.0, false);

    // 1. Auto-configure all detected stadium folders (even if another config.xml already exists)
    let stad_status = stadiums::status(ctx);
    for folder in stad_status.folders {
        match folder.state {
            stadiums::StadiumState::NeedsSetup => {
                // A failed setup must not disappear: swallowing it here reported
                // "0 categories configured" while the images sat unmatched.
                let rep = stadiums::setup(ctx, &folder.path).map_err(|error| {
                    Error::other(format!("Could not configure {}: {error}", folder.path.display()))
                })?;
                stadiums_mapped += rep.mapped_clubs;
                configured_categories += 1;
            }
            stadiums::StadiumState::Superseded => {}
            _ => {}
        }
    }
    // A second pack mapping the same clubs is the classic "the photo does not
    // match the club": every pack writes the same picture slot.
    if let Err(error) = stadiums::refresh_stadium_links(ctx, &user_dir, &state.external_dirs(false)) {
        ctx.log(format!("Could not build the stadium link folder: {error}"));
    }
    let cleaned = stadiums::enforce_single_owner(ctx, &user_dir);
    if cleaned > 0 {
        warnings.push(
            "Several stadium packs were installed. Only the one covering the most clubs now \
             supplies the club photos; the others were cleaned (their config.xml is backed up)."
                .to_string(),
        );
    }

    // 2. Auto-configure all detected city folders -> writes `hmcity` into config.xml cleanly
    ctx.progress(Step::Configuring, "Configuring city pictures", 38.0, false);
    let mut configs = Vec::new();
    collect_configs(&graphics_dir, 0, &mut configs);
    // Every configured city pack writes a record for every club, so only the
    // biggest one may own `kits/hmcity`.
    let city_dirs: Vec<PathBuf> = discover_city_dirs_with(&graphics_dir, &configs, &state.external_dirs(true))
        .into_iter()
        .filter(|dir| *dir != graphics_dir.join(CITY_LINKS_DIR))
        .collect();
    if let Some(city_dir) = pick_city_owner(&city_dirs) {
        let cfg = city_dir.join("config.xml");
        let already_hmcity = cfg.is_file() && count_config_matches(&cfg, &["/kits/hmcity"]) > 0;
        if !already_hmcity {
            let n = setup_cities_folder(&city_dir).map_err(|error| {
                Error::other(format!("Could not configure {}: {error}", city_dir.display()))
            })?;
            if n > 0 {
                cities_configured += n;
                configured_categories += 1;
            }
        }
        let cleaned_cities = enforce_single_city_owner(&graphics_dir, &city_dir);
        if cleaned_cities > 0 {
            warnings.push(
                "Several city packs were installed. Only the one with the most photos now \
                 supplies the city card; the others were cleaned (their config.xml is backed up)."
                    .to_string(),
            );
        }
    }

    // 3. Auto-configure all detected trophy folders that need setup
    ctx.progress(Step::Configuring, "Checking trophies", 62.0, false);
    let trophy_status = trophies::status(ctx);
    for folder in trophy_status.folders {
        if folder.state == trophies::TrophyState::NeedsSetup {
            if let Ok(rep) = trophies::setup(ctx, &folder.path) {
                trophies_configured += rep.trophies;
                configured_categories += 1;
            }
        }
    }

    // 4. Auto-configure faces folders that have images without a config.xml
    ctx.progress(Step::Configuring, "Checking faces & kits", 82.0, false);
    if let Ok(entries) = fs::read_dir(&graphics_dir) {
        for entry in entries.flatten() {
            if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                let name = entry.file_name().to_string_lossy().to_string();
                if !name.starts_with('.') && is_face_folder_name(&name) {
                    let cand = entry.path();
                    if !cand.join("config.xml").is_file() && dir_has_images_recursive(&cand, 0) {
                        if let Ok(n) = setup_faces_folder(&cand) {
                            if n > 0 {
                                faces_configured += n;
                                configured_categories += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    // Keep FEA TV / Club Stadium & City modes in sync with installed packs
    let _ = refresh_city_links(&user_dir, &state.external_dirs(true));
    let mut fresh_state = State::load(&ctx.dirs);
    let any_stad_ready = stadiums::status(ctx)
        .folders
        .iter()
        .any(|f| f.state == stadiums::StadiumState::Ready);
    let any_city_ready = has_ready_city_pack(&user_dir);
    stadiums::sync_skin_media_modes(
        &crate::plan::skin_dir(&user_dir),
        any_stad_ready,
        any_city_ready,
        &mut fresh_state,
    );
    let _ = fresh_state.save(&ctx.dirs);

    ctx.progress(Step::Finishing, "", 100.0, false);
    let ov = overview(ctx);
    Ok(AutoSetupReport {
        configured_categories,
        stadiums_mapped,
        trophies_configured,
        faces_configured,
        cities_configured,
        warnings,
        overview: ov,
    })
}

/// Configures an existing folder chosen by the user for a specific category.
/// If the folder is already inside `<user_dir>/graphics`, configures `config.xml` in place;
/// otherwise copies it into `<user_dir>/graphics/<category>/` and configures it automatically.
pub fn setup_pack_folder(
    ctx: &Context<'_>,
    category: PackCategory,
    source_dir: &Path,
) -> Result<PackInstallReport> {
    if !source_dir.is_dir() {
        return Err(Error::other(format!(
            "Selected folder does not exist: {}",
            source_dir.display()
        )));
    }
    let mut state = State::load(&ctx.dirs);
    let user_dir = crate::status::ensure_user_dir(ctx, &mut state).ok_or(Error::NoUserDir)?;
    let graphics_dir = user_dir.join("graphics");
    fs::create_dir_all(&graphics_dir)
        .ctx(|| format!("Could not create {}", graphics_dir.display()))?;

    let in_graphics = source_dir
        .canonicalize()
        .ok()
        .zip(graphics_dir.canonicalize().ok())
        .is_some_and(|(s, g)| s.starts_with(&g));
    // Stadium and city packs picked from another disk or folder are used in
    // place. Copying them into `graphics` doubled every image on disk; their
    // `config.xml` is now the source of truth and only the mapped photos are
    // linked into the central folder.
    let in_place = in_graphics
        || matches!(category, PackCategory::Stadiums | PackCategory::Cities);

    if category == PackCategory::Trophies {
        let rep = if in_graphics {
            trophies::setup(ctx, source_dir)?
        } else {
            trophies::install(ctx, source_dir)?
        };
        return Ok(PackInstallReport {
            category,
            destination: rep.path,
            files_installed: rep.trophies,
            overview: overview(ctx),
        });
    }

    let target = if in_place {
        source_dir.to_path_buf()
    } else {
        let dest = match category {
            PackCategory::Faces => graphics_dir.join("faces"),
            PackCategory::Kits => graphics_dir.join("kits"),
            PackCategory::Stadiums => stadiums::default_dir(&user_dir),
            PackCategory::Cities => graphics_dir.join("cities"),
            PackCategory::Trophies => trophies::default_dir(&user_dir),
        };
        let mut copied = 0usize;
        ctx.progress(Step::Copying, "Copying graphics folder", 15.0, true);
        copy_dir_recursive(ctx, source_dir, &dest, &mut copied)?;
        dest
    };

    ctx.progress(Step::Configuring, "Configuring config.xml", 80.0, false);
    let count = match category {
        PackCategory::Stadiums => {
            let mapped = stadiums::setup(ctx, &target)?.mapped_clubs;
            if !in_graphics {
                state.remember_external_dir(false, &target);
                let _ = state.save(&ctx.dirs);
            }
            if let Err(error) = stadiums::refresh_stadium_links(ctx, &user_dir, &state.external_dirs(false)) {
                ctx.log(format!("Could not build the stadium link folder: {error}"));
            }
            stadiums::enforce_single_owner(ctx, &user_dir);
            mapped
        }
        PackCategory::Cities => {
            let n = setup_cities_folder(&target)?;
            if n == 0 {
                return Err(Error::other(format!(
                    "No city images could be matched to FM27 clubs in {}.",
                    target.display()
                )));
            }
            if !in_graphics {
                state.remember_external_dir(true, &target);
                let _ = state.save(&ctx.dirs);
            }
            let _ = refresh_city_links(&user_dir, &state.external_dirs(true));
            let mut st = State::load(&ctx.dirs);
            let any_stad = stadiums::status(ctx)
                .folders
                .iter()
                .any(|f| f.state == stadiums::StadiumState::Ready);
            stadiums::sync_skin_media_modes(&crate::plan::skin_dir(&user_dir), any_stad, true, &mut st);
            let _ = st.save(&ctx.dirs);
            n
        }
        PackCategory::Faces => setup_faces_folder(&target)?,
        PackCategory::Kits => {
            let mut cfgs = Vec::new();
            collect_configs(&target, 0, &mut cfgs);
            cfgs.iter()
                .map(|c| count_config_matches(c, &["/kits/home", "/kits/away", "/kits/third"]))
                .sum()
        }
        PackCategory::Trophies => 0,
    };

    ctx.progress(Step::Finishing, "", 100.0, false);
    Ok(PackInstallReport {
        category,
        destination: target,
        files_installed: count,
        overview: overview(ctx),
    })
}

/// Extracts a downloaded community ZIP pack into `<user_dir>/graphics/<category>/`
/// and runs category-appropriate configuration automatically.
pub fn install_pack_zip(
    ctx: &Context<'_>,
    category: PackCategory,
    zip_path: &Path,
) -> Result<PackInstallReport> {
    if category == PackCategory::Trophies {
        let rep = trophies::install(ctx, zip_path)?;
        return Ok(PackInstallReport {
            category,
            destination: rep.path,
            files_installed: rep.copied.max(rep.trophies),
            overview: overview(ctx),
        });
    }

    let mut state = State::load(&ctx.dirs);
    let user_dir = crate::status::ensure_user_dir(ctx, &mut state).ok_or(Error::NoUserDir)?;
    let graphics_dir = user_dir.join("graphics");
    let dest = match category {
        PackCategory::Faces => graphics_dir.join("faces"),
        PackCategory::Kits => graphics_dir.join("kits"),
        PackCategory::Stadiums => stadiums::default_dir(&user_dir),
        PackCategory::Cities => graphics_dir.join("cities"),
        PackCategory::Trophies => trophies::default_dir(&user_dir),
    };
    fs::create_dir_all(&dest).ctx(|| format!("Could not create {}", dest.display()))?;

    let file = File::open(zip_path).ctx(|| format!("Could not open {}", zip_path.display()))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| Error::other(format!("Invalid ZIP archive {}: {e}", zip_path.display())))?;

    let total = archive.len().min(MAX_ZIP_ENTRIES);
    let mut extracted = 0usize;
    ctx.progress(Step::Copying, "Extracting graphics pack", 10.0, true);

    for i in 0..total {
        if ctx.cancelled() {
            return Err(Error::Cancelled);
        }
        let mut entry = archive
            .by_index(i)
            .map_err(|e| Error::other(format!("Could not read archive entry: {e}")))?;
        if entry.is_dir() {
            continue;
        }
        if entry.unix_mode().is_some_and(|m| (m & 0o170000) == 0o120000) {
            continue;
        }
        let Some(rel) = entry.enclosed_name() else {
            continue;
        };
        let target = dest.join(rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).ctx(|| format!("Could not create {}", parent.display()))?;
        }
        let mut limited = entry.by_ref().take(MAX_ZIP_ENTRY_BYTES);
        let mut out = File::create(&target).ctx(|| format!("Could not create {}", target.display()))?;
        io::copy(&mut limited, &mut out).ctx(|| format!("Could not write {}", target.display()))?;
        extracted += 1;
        if extracted % 250 == 0 {
            let pct = 10.0 + 75.0 * (i as f32 / total.max(1) as f32);
            ctx.progress(Step::Copying, &format!("{extracted} files"), pct, true);
        }
    }

    ctx.progress(Step::Configuring, "Configuring config.xml", 90.0, false);
    match category {
        PackCategory::Stadiums => {
            // Must not be swallowed: reporting `files_installed: extracted`
            // while writing no config.xml is exactly "images installed but
            // never matched" on the user's machine.
            stadiums::setup(ctx, &dest)?;
            // If another stadium pack was already configured, the new one
            // would fight it for the same club photos.
            if let Err(error) = stadiums::refresh_stadium_links(ctx, &user_dir, &state.external_dirs(false)) {
                ctx.log(format!("Could not build the stadium link folder: {error}"));
            }
            stadiums::enforce_single_owner(ctx, &user_dir);
        }
        PackCategory::Cities => {
            let n = setup_cities_folder(&dest)?;
            if n == 0 {
                return Err(Error::other(format!(
                    "No city images could be matched to FM27 clubs in {}.",
                    dest.display()
                )));
            }
            let _ = refresh_city_links(&user_dir, &state.external_dirs(true));
            let mut st = State::load(&ctx.dirs);
            let any_stad = stadiums::status(ctx)
                .folders
                .iter()
                .any(|f| f.state == stadiums::StadiumState::Ready);
            stadiums::sync_skin_media_modes(&crate::plan::skin_dir(&user_dir), any_stad, true, &mut st);
            let _ = st.save(&ctx.dirs);
        }
        PackCategory::Faces => {
            if let Err(error) = setup_faces_folder(&dest) {
                ctx.log(format!("Face setup in {}: {error}", dest.display()));
            }
        }
        _ => {}
    }

    ctx.progress(Step::Finishing, "", 100.0, false);
    Ok(PackInstallReport {
        category,
        destination: dest,
        files_installed: extracted,
        overview: overview(ctx),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::AppDirs;
    use crate::report::Reporter;
    use crate::Platform;

    struct NullReporter;
    impl Reporter for NullReporter {}

    fn test_ctx(tmp: &Path) -> Context<'static> {
        static REPORTER: NullReporter = NullReporter;
        Context::new(AppDirs::at(tmp.join("app")), Platform::Win, "2.0.0", &REPORTER)
    }

    #[test]
    fn logos_are_not_city_packs_even_with_city_named_images() {
        let tmp = tempfile::tempdir().unwrap();
        let user_dir = tmp.path().join("user");
        let graphics = user_dir.join("graphics");
        let logos = graphics.join("logos");
        fs::create_dir_all(&logos).unwrap();
        fs::write(logos.join("city_123.png"), b"png").unwrap();
        fs::write(
            logos.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"city_123\" to=\"graphics/pictures/city/123\"/></list></record>",
        )
        .unwrap();
        let mut configs = Vec::new();
        collect_configs(&graphics, 0, &mut configs);
        assert!(configs.iter().any(|cfg| cfg.starts_with(&logos)));
        let dirs = discover_city_dirs(&graphics, &configs);
        assert!(!dirs.iter().any(|dir| dir.starts_with(&logos)));
    }

    #[test]
    fn asf_nation_channel_maps_to_the_city_slot() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("cities-pack");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("city_1708.jpg"), b"jpg").unwrap();
        fs::write(
            folder.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"city_1708\" to=\"graphics/pictures/nation/1708/logo\"/></list></record>",
        )
        .unwrap();
        let maps = plan_city_folder(&folder);
        assert_eq!(
            maps.get(&1708).and_then(|p| p.file_name()).and_then(|n| n.to_str()),
            Some("city_1708.jpg")
        );
    }

    #[test]
    fn scans_and_auto_configures_all_5_graphics_categories() {
        let tmp = tempfile::tempdir().unwrap();
        let user_dir = tmp.path().join("user");
        let gfx = user_dir.join("graphics");
        fs::create_dir_all(gfx.join("faces")).unwrap();
        fs::write(gfx.join("faces").join("face_12345.png"), b"png").unwrap();

        fs::create_dir_all(gfx.join("Turkey - Superlig")).unwrap();
        fs::write(
            gfx.join("Turkey - Superlig").join("config.xml"),
            "<record><list id=\"maps\"><record from=\"fb1\" to=\"graphics/pictures/team/1870/kits/home\"/></list></record>",
        )
        .unwrap();

        fs::create_dir_all(gfx.join("stadium").join("pack")).unwrap();
        fs::write(gfx.join("stadium").join("pack").join("stadium_70023831.jpg"), b"jpg").unwrap();

        fs::create_dir_all(gfx.join("cities")).unwrap();
        fs::write(gfx.join("cities").join("1708.jpg"), b"jpg").unwrap();
        fs::write(
            gfx.join("cities").join("config.xml"),
            "<record><list id=\"maps\"><record from=\"1708\" to=\"graphics/pictures/team/1708/background\"/></list></record>",
        )
        .unwrap();

        let ctx = test_ctx(tmp.path());
        ctx.dirs.ensure().unwrap();
        let mut st = State::load(&ctx.dirs);
        st.user_dir = Some(user_dir.clone());
        st.save(&ctx.dirs).unwrap();

        let before = overview(&ctx);
        assert_eq!(before.packs.len(), 5);
        assert_eq!(before.packs[0].state, PackState::NeedsSetup); // Faces
        assert_eq!(before.packs[1].state, PackState::Ready); // Kits
        assert_eq!(before.packs[2].state, PackState::NeedsSetup); // Stadiums (nested!)
        assert_eq!(before.packs[3].state, PackState::NeedsSetup); // Cities (existing config, needs hmcity!)

        let rep = auto_configure_all(&ctx).unwrap();
        assert!(rep.faces_configured >= 1);
        assert!(rep.stadiums_mapped >= 1);
        assert!(rep.cities_configured >= 1);
        assert_eq!(rep.overview.packs[0].state, PackState::Ready);
        assert_eq!(rep.overview.packs[2].state, PackState::Ready);
        assert_eq!(rep.overview.packs[3].state, PackState::Ready);
        // One city pack: its own config.xml keeps the original records and now
        // owns the hmcity slot; no central link folder is created.
        let city_xml = fs::read_to_string(gfx.join("cities").join("config.xml")).unwrap();
        assert!(city_xml.contains("graphics/pictures/team/1708/background"));
        assert!(city_xml.contains("graphics/pictures/team/1708/kits/hmcity"));
        assert!(!gfx.join(CITY_LINKS_DIR).exists());
    }

    #[test]
    fn a_city_config_with_only_fallback_records_is_not_ready() {
        let tmp = tempfile::tempdir().unwrap();
        let user_dir = tmp.path().join("user");
        let gfx = user_dir.join("graphics");
        fs::create_dir_all(gfx.join("cities")).unwrap();
        fs::write(gfx.join("cities").join("1708.jpg"), b"jpg").unwrap();
        fs::write(
            gfx.join("cities").join("config.xml"),
            "<record><list id=\"maps\"><record from=\"hm-tv-fallback\" to=\"graphics/pictures/team/1708/kits/hmcity\"/></list></record>",
        )
        .unwrap();

        let ctx = test_ctx(tmp.path());
        ctx.dirs.ensure().unwrap();
        let mut st = State::load(&ctx.dirs);
        st.user_dir = Some(user_dir);
        st.save(&ctx.dirs).unwrap();

        let ov = overview(&ctx);
        let city = ov
            .packs
            .iter()
            .find(|p| p.category == PackCategory::Cities)
            .unwrap();
        // Fallback records alone must not claim that real city photos are ready.
        assert_ne!(city.state, PackState::Ready);
    }

    #[test]
    fn city_config_records_with_extensions_are_matched() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("cities");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("1708.jpg"), b"jpg").unwrap();
        fs::write(
            folder.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"1708.jpg\" to=\"graphics/pictures/team/1708/background\"/></list></record>",
        )
        .unwrap();

        let n = setup_cities_folder(&folder).unwrap();
        assert!(n >= 1);
        let xml = fs::read_to_string(folder.join("config.xml")).unwrap();
        assert!(xml.contains("to=\"graphics/pictures/team/1708/kits/hmcity\""));
    }

    #[test]
    fn nested_hmcity_records_make_a_city_pack_ready() {
        let tmp = tempfile::tempdir().unwrap();
        let user_dir = tmp.path().join("user");
        let sub = user_dir.join("graphics").join("cities").join("pack");
        fs::create_dir_all(&sub).unwrap();
        fs::write(
            sub.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"1708\" to=\"graphics/pictures/team/1708/kits/hmcity\"/></list></record>",
        )
        .unwrap();
        assert!(has_ready_city_pack(&user_dir));
    }

    #[test]
    fn the_city_link_farm_merges_packs() {
        let tmp = tempfile::tempdir().unwrap();
        let user_dir = tmp.path().join("user");
        let graphics = user_dir.join("graphics");
        for (folder, club) in [("cities A", 1708u32), ("cities B", 1709u32)] {
            let dir = graphics.join(folder);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(format!("{club}.jpg")), b"jpg").unwrap();
            fs::write(
                dir.join("config.xml"),
                format!("<record><list id=\"maps\"><record from=\"{club}.jpg\" to=\"graphics/pictures/team/{club}/background\"/></list></record>"),
            )
            .unwrap();
        }
        let report = refresh_city_links(&user_dir, &[]).unwrap();
        assert_eq!(report.clubs, 2);
        let cfg = fs::read_to_string(graphics.join(CITY_LINKS_DIR).join("config.xml")).unwrap();
        assert!(cfg.contains("graphics/pictures/team/1708/kits/hmcity"));
        assert!(cfg.contains("graphics/pictures/team/1709/kits/hmcity"));
        assert!(has_ready_city_pack(&user_dir));
    }

    #[test]
    fn a_nested_link_folder_is_detected_and_repaired() {
        let tmp = tempfile::tempdir().unwrap();
        let user_dir = tmp.path().join("user");
        let farm = user_dir.join("graphics").join(stadiums::LINKS_DIR);
        let nested = farm.join(stadiums::LINKS_DIR);
        fs::create_dir_all(nested.join("team")).unwrap();
        fs::write(nested.join("team").join("1.jpg"), b"jpg").unwrap();

        let ctx = test_ctx(tmp.path());
        ctx.dirs.ensure().unwrap();
        let mut st = State::load(&ctx.dirs);
        st.user_dir = Some(user_dir.clone());
        st.save(&ctx.dirs).unwrap();

        let before = layout(&ctx);
        let issue = before
            .issues
            .iter()
            .find(|i| i.id == "stadiumLinks")
            .unwrap();
        assert!(!issue.ok && issue.fixable);

        let after = fix_layout(&ctx).unwrap();
        assert!(after
            .issues
            .iter()
            .find(|i| i.id == "stadiumLinks")
            .map(|i| i.ok)
            .unwrap_or(true));
        assert!(farm.join("team").join("1.jpg").is_file());
    }

    #[test]
    fn an_external_city_pack_is_linked_in_place() {        let tmp = tempfile::tempdir().unwrap();
        let user_dir = tmp.path().join("user");
        fs::create_dir_all(user_dir.join("graphics")).unwrap();
        let external = tmp.path().join("another disk").join("City Pics");
        fs::create_dir_all(&external).unwrap();
        fs::write(external.join("1708.jpg"), b"jpg").unwrap();
        fs::write(
            external.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"1708.jpg\" to=\"graphics/pictures/club/1708/background\"/></list></record>",
        )
        .unwrap();

        let report = refresh_city_links(&user_dir, std::slice::from_ref(&external)).unwrap();
        assert!(report.clubs >= 1);
        assert!(external.join("1708.jpg").is_file());
        assert!(!user_dir.join("graphics").join("cities").exists());
        let farm_cfg =
            fs::read_to_string(user_dir.join("graphics").join(CITY_LINKS_DIR).join("config.xml"))
                .unwrap();
        assert!(farm_cfg.contains("graphics/pictures/team/1708/kits/hmcity"));
    }

    #[test]
    fn choosing_an_external_stadium_folder_configures_it_in_place() {
        let tmp = tempfile::tempdir().unwrap();
        let user_dir = tmp.path().join("user");
        fs::create_dir_all(user_dir.join("graphics")).unwrap();
        let external = tmp.path().join("another-drive").join("My Stadiums");
        fs::create_dir_all(&external).unwrap();
        fs::write(external.join("stadium_70023831.jpg"), b"jpg").unwrap();

        let ctx = test_ctx(tmp.path());
        ctx.dirs.ensure().unwrap();
        let mut st = State::load(&ctx.dirs);
        st.user_dir = Some(user_dir.clone());
        st.save(&ctx.dirs).unwrap();

        let report = setup_pack_folder(&ctx, PackCategory::Stadiums, &external).unwrap();
        assert_eq!(report.destination, external);
        // The pack is configured where it is; nothing is copied into graphics.
        assert!(external.join("config.xml").is_file());
        assert!(!user_dir.join("graphics").join("Stadium").exists());
        let st = State::load(&ctx.dirs);
        assert!(st.external_dirs(false).iter().any(|path| path == &external));
    }
}
