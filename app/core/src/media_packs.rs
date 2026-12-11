//! Stadium and City pack managers for Hollyman Skin's Club Overview screen.
//!
//! Football Manager 27's native `SIImage` loader does not expose dedicated
//! `stadium/` or `city/` lookup paths without BepInEx. Hollyman Skin's Club
//! Overview patch maps:
//! - **Stadiums** → `graphics/pictures/comp/<club_id>/logo` (skipping every known
//!   competition ID and any existing `comp/<id>/logo` pack so league logos never clash).
//! - **Cities** → `graphics/pictures/nation/<club_id>/logo` (skipping every known
//!   nation/federation ID and any existing `nation/<id>/logo` pack so flags/FA logos
//!   never clash).
//!
//! Both kinds support:
//! 1. Installing a downloaded ZIP archive or extracted folder into
//!    `graphics/hollyman-stadiums` or `graphics/hollyman-cities`.
//! 2. One-click linking of packs already inside the user's `graphics/` folder
//!    via hard links (zero extra disk space, automatic copy fallback on cross-drive).
//! 3. Clean Undo that removes only Hollyman's generated folder without ever
//!    modifying the user's original downloaded packs.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, IoContext, Result};
use crate::report::{Context, Meter, Step};
use crate::state::State;
use crate::util;

const CONFIG: &str = "config.xml";
const MARKER: &str = "Written by Hollyman Skin Companion";
const STADIUM_DIR_NAME: &str = "hollyman-stadiums";
const CITY_DIR_NAME: &str = "hollyman-cities";
const MAX_IMAGE_BYTES: u64 = 24 * 1024 * 1024;
const MAX_SCAN_DEPTH: usize = 6;

const STADIUM_CLUBS_DATA: &str = include_str!("../data/stadium-clubs.txt");
const LEAGUE_IDS_DATA: &str = include_str!("../data/league-ids.txt");
const NATION_IDS_DATA: &str = include_str!("../data/nation-ids.txt");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MediaKind {
    Stadium,
    City,
}

impl MediaKind {
    pub fn folder_name(self) -> &'static str {
        match self {
            Self::Stadium => STADIUM_DIR_NAME,
            Self::City => CITY_DIR_NAME,
        }
    }

    pub fn file_prefix(self) -> &'static str {
        match self {
            Self::Stadium => "hmstad_",
            Self::City => "hmcity_",
        }
    }

    pub fn target_key(self, club_id: &str) -> String {
        match self {
            Self::Stadium => format!("graphics/pictures/comp/{club_id}/logo"),
            Self::City => format!("graphics/pictures/nation/{club_id}/logo"),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Stadium => "Stadiums",
            Self::City => "Cities",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MediaPackState {
    Missing,
    Empty,
    Ready,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaPackStatus {
    pub kind: MediaKind,
    pub default_dir: Option<PathBuf>,
    pub state: MediaPackState,
    pub linked: usize,
    pub skipped_collisions: usize,
    pub detected_in_graphics: usize,
    pub can_undo: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaPackReport {
    pub kind: MediaKind,
    pub path: PathBuf,
    pub linked: usize,
    pub copied: usize,
    pub skipped_collisions: usize,
    pub skipped_cloud: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaPackUndoReport {
    pub kind: MediaKind,
    pub path: PathBuf,
    pub removed_files: usize,
}

pub fn default_dir(user_dir: &Path, kind: MediaKind) -> PathBuf {
    user_dir.join("graphics").join(kind.folder_name())
}

// ---------------------------------------------------------------------------
// Public API for Extras screen
// ---------------------------------------------------------------------------

pub fn status(ctx: &Context<'_>, kind: MediaKind) -> MediaPackStatus {
    let state = State::load(&ctx.dirs);
    let user_dir = state.user_dir.as_deref();
    let Some(user_dir) = user_dir else {
        return MediaPackStatus {
            kind,
            default_dir: None,
            state: MediaPackState::Missing,
            linked: 0,
            skipped_collisions: 0,
            detected_in_graphics: 0,
            can_undo: false,
        };
    };

    let target_dir = default_dir(user_dir, kind);
    let graphics_dir = user_dir.join("graphics");

    let (pack_state, linked, can_undo) = inspect_managed_dir(&target_dir);
    let skipped_collisions = count_skipped_file(&target_dir);
    let detected_in_graphics = if graphics_dir.is_dir() {
        count_external_candidates(&graphics_dir, kind)
    } else {
        0
    };

    MediaPackStatus {
        kind,
        default_dir: Some(target_dir),
        state: pack_state,
        linked,
        skipped_collisions,
        detected_in_graphics,
        can_undo,
    }
}

/// Scans the user's `graphics/` folder for existing stadium or city packs and
/// links them into `graphics/hollyman-stadiums` or `graphics/hollyman-cities`
/// using hard links (copy fallback on cross-drive). Never edits original packs.
pub fn scan_graphics(ctx: &Context<'_>, kind: MediaKind) -> Result<MediaPackReport> {
    let user_dir = State::load(&ctx.dirs).user_dir.ok_or(Error::NoUserDir)?;
    let graphics_dir = user_dir.join("graphics");
    if !graphics_dir.is_dir() {
        return Err(Error::other(format!(
            "No graphics folder was found at {}. Install a ZIP or folder pack instead.",
            graphics_dir.display()
        )));
    }

    ctx.progress(Step::Configuring, "Scanning graphics folder", 10.0, true);
    let mapped = collect_from_dir(&graphics_dir, kind, true);
    if mapped.is_empty() {
        return Err(Error::other(match kind {
            MediaKind::Stadium => "No stadium pack was found inside your graphics folder. Download a Stadiums pack and install its ZIP or folder below.",
            MediaKind::City => "No city pack was found inside your graphics folder. Download a Team City Backgrounds pack and install its ZIP or folder below.",
        }));
    }

    let protected = load_protected_ids(&graphics_dir, kind);
    let target_dir = default_dir(&user_dir, kind);
    let report = materialize_links(ctx, kind, &target_dir, &mapped, &protected, true)?;
    ctx.log(format!(
        "{}: linked {} club(s) from graphics ({} copied, {} skipped for collision protection, {} cloud-only skipped)",
        kind.label(),
        report.linked,
        report.copied,
        report.skipped_collisions,
        report.skipped_cloud
    ));
    Ok(report)
}

/// Installs a Stadium or City pack from a ZIP file or folder into
/// `graphics/hollyman-stadiums` or `graphics/hollyman-cities` and writes its `config.xml`.
pub fn install(ctx: &Context<'_>, kind: MediaKind, source: &Path) -> Result<MediaPackReport> {
    let user_dir = State::load(&ctx.dirs).user_dir.ok_or(Error::NoUserDir)?;
    let graphics_dir = user_dir.join("graphics");
    fs::create_dir_all(&graphics_dir)
        .ctx(|| format!("Could not create {}", graphics_dir.display()))?;

    let target_dir = default_dir(&user_dir, kind);
    let protected = load_protected_ids(&graphics_dir, kind);

    if source.is_file() {
        install_zip(ctx, kind, source, &target_dir, &protected)
    } else if source.is_dir() {
        ctx.progress(Step::Configuring, "Scanning selected folder", 10.0, true);
        let mapped = collect_from_dir(source, kind, false);
        if mapped.is_empty() {
            return Err(Error::other(format!(
                "No {} images were found in {}. Choose a pack with config.xml or numeric club/stadium image names.",
                kind.label().to_ascii_lowercase(),
                source.display()
            )));
        }
        let report = materialize_links(ctx, kind, &target_dir, &mapped, &protected, false)?;
        ctx.log(format!(
            "{}: installed {} club(s) from {} ({} skipped for collision protection)",
            kind.label(),
            report.linked,
            source.display(),
            report.skipped_collisions
        ));
        Ok(report)
    } else {
        Err(Error::other(format!("{} does not exist.", source.display())))
    }
}

/// Removes Hollyman's generated `graphics/hollyman-stadiums` or `graphics/hollyman-cities`
/// folder cleanly. Never removes or modifies the user's original pack folders.
pub fn undo(ctx: &Context<'_>, kind: MediaKind) -> Result<MediaPackUndoReport> {
    let user_dir = State::load(&ctx.dirs).user_dir.ok_or(Error::NoUserDir)?;
    let target_dir = default_dir(&user_dir, kind);
    if !target_dir.is_dir() {
        return Err(Error::other(format!(
            "Nothing to remove: {} does not exist.",
            target_dir.display()
        )));
    }
    let config = target_dir.join(CONFIG);
    let ours = fs::read(&config)
        .map(|b| String::from_utf8_lossy(&b).contains(MARKER))
        .unwrap_or(false);
    if !ours {
        return Err(Error::other(format!(
            "{} was not created by Hollyman Skin Companion, so it was left alone.",
            target_dir.display()
        )));
    }

    let (_, removed_files) = util::dir_usage(&target_dir);
    util::remove_dir_retry(&target_dir)?;
    ctx.log(format!(
        "{}: removed {} ({} file(s))",
        kind.label(),
        target_dir.display(),
        removed_files
    ));
    Ok(MediaPackUndoReport {
        kind,
        path: target_dir,
        removed_files: removed_files as usize,
    })
}

// ---------------------------------------------------------------------------
// Inspection & lookup tables
// ---------------------------------------------------------------------------

fn inspect_managed_dir(dir: &Path) -> (MediaPackState, usize, bool) {
    if !dir.is_dir() {
        return (MediaPackState::Missing, 0, false);
    }
    let Ok(bytes) = fs::read(dir.join(CONFIG)) else {
        return (MediaPackState::Empty, 0, false);
    };
    let text = String::from_utf8_lossy(&bytes);
    let ours = text.contains(MARKER);
    let records = parse_config_records(&text);
    let linked = records.len();
    if linked == 0 {
        (MediaPackState::Empty, 0, ours)
    } else {
        (MediaPackState::Ready, linked, ours)
    }
}

fn count_skipped_file(dir: &Path) -> usize {
    fs::read_to_string(dir.join("skipped-collisions.txt"))
        .map(|s| s.lines().filter(|l| !l.trim().is_empty()).count())
        .unwrap_or(0)
}

struct StadiumTable {
    stadium_to_clubs: HashMap<String, Vec<String>>,
    all_clubs: HashSet<String>,
    clubs_not_stadiums: HashSet<String>,
}

fn load_stadium_table() -> StadiumTable {
    let mut stadium_to_clubs: HashMap<String, Vec<String>> = HashMap::new();
    let mut all_clubs: HashSet<String> = HashSet::new();
    for line in STADIUM_CLUBS_DATA.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let (Some(stad), Some(clubs_csv)) = (parts.next(), parts.next()) else {
            continue;
        };
        let Some(stad_id) = normalise_id(stad) else {
            continue;
        };
        let clubs: Vec<String> = clubs_csv
            .split(',')
            .filter_map(normalise_id)
            .collect();
        if clubs.is_empty() {
            continue;
        }
        for club in &clubs {
            all_clubs.insert(club.clone());
        }
        stadium_to_clubs.insert(stad_id, clubs);
    }
    let clubs_not_stadiums: HashSet<String> = all_clubs
        .iter()
        .filter(|c| !stadium_to_clubs.contains_key(c.as_str()))
        .cloned()
        .collect();
    StadiumTable {
        stadium_to_clubs,
        all_clubs,
        clubs_not_stadiums,
    }
}

fn load_protected_ids(graphics_dir: &Path, kind: MediaKind) -> HashSet<String> {
    let mut protected = HashSet::new();
    let static_list = match kind {
        MediaKind::Stadium => LEAGUE_IDS_DATA,
        MediaKind::City => NATION_IDS_DATA,
    };
    for line in static_list.lines() {
        if let Some(id) = normalise_id(line.trim()) {
            protected.insert(id);
        }
    }
    if graphics_dir.is_dir() {
        for cfg in find_configs(graphics_dir, true) {
            let Ok(bytes) = fs::read(&cfg) else { continue };
            let text = String::from_utf8_lossy(&bytes);
            for (_, to) in parse_config_records(&text) {
                let lower = to.to_ascii_lowercase().replace('\\', "/");
                match kind {
                    MediaKind::Stadium => {
                        if let Some(id) = extract_slot_id(&lower, "pictures/comp/", "logo") {
                            protected.insert(id);
                        }
                    }
                    MediaKind::City => {
                        if let Some(id) = extract_slot_id(&lower, "pictures/nation/", "logo") {
                            protected.insert(id);
                        }
                    }
                }
            }
        }
    }
    protected
}

fn is_managed_or_fmu_dir(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower == STADIUM_DIR_NAME
        || lower == CITY_DIR_NAME
        || lower == "hollyman-trophy-placeholders"
        || lower.starts_with("fmu ")
        || lower.starts_with("fmve ")
}

/// Huge unrelated graphics packs (e.g. 300k+ facepacks) that never hold
/// stadium or city configs, skipped during full `graphics/` scans for speed.
fn is_unrelated_mega_dir(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "faces" | "iconfaces" | "kits" | "balls" | "sleeves"
    )
}

fn count_external_candidates(graphics_dir: &Path, kind: MediaKind) -> usize {
    let mut found = 0usize;
    for cfg in find_configs(graphics_dir, true) {
        let Ok(bytes) = fs::read(&cfg) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        for (_, to) in parse_config_records(&text) {
            let lower = to.to_ascii_lowercase().replace('\\', "/");
            let matches = match kind {
                MediaKind::Stadium => {
                    lower.contains("pictures/stadium/")
                        || (lower.contains("pictures/club/") && lower.ends_with("/stadium"))
                        || (lower.contains("pictures/team/") && lower.ends_with("/stadium"))
                }
                MediaKind::City => {
                    (lower.contains("pictures/club/")
                        && (lower.contains("/city") || lower.contains("/background")))
                        || (lower.contains("pictures/team/")
                            && (lower.contains("/city") || lower.contains("/rrcity")))
                }
            };
            if matches {
                found += 1;
            }
        }
    }
    found
}

// ---------------------------------------------------------------------------
// Collecting mappings from folders & ZIP archives
// ---------------------------------------------------------------------------

fn collect_from_dir(root: &Path, kind: MediaKind, skip_managed: bool) -> BTreeMap<String, PathBuf> {
    let mut mapped: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut weak: HashSet<String> = HashSet::new();
    let stad_table = if kind == MediaKind::Stadium {
        Some(load_stadium_table())
    } else {
        None
    };

    for cfg in find_configs(root, skip_managed) {
        let Some(cfg_dir) = cfg.parent() else { continue };
        let Ok(bytes) = fs::read(&cfg) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        for (from, to) in parse_config_records(&text) {
            let Some((clubs, is_weak)) = resolve_target(&to, kind, stad_table.as_ref()) else {
                continue;
            };
            let Some(file_path) = resolve_image_from(cfg_dir, &from) else {
                continue;
            };
            for club in clubs {
                if !mapped.contains_key(&club) || (weak.contains(&club) && !is_weak) {
                    mapped.insert(club.clone(), file_path.clone());
                    if is_weak {
                        weak.insert(club);
                    } else {
                        weak.remove(&club);
                    }
                }
            }
        }
    }

    // Also scan image files inside clearly named stadium/city folders (e.g. `Stadium/RR-Skin`
    // with `stadium_<id>.jpg` or `City Pics` with `rrc_<id>.jpg` / `<id>.jpg`) even if their
    // config.xml was missing or stripped.
    let should_scan_filenames = !skip_managed || has_named_media_subdir(root, kind);
    if should_scan_filenames {
        for path in walk_images(root, skip_managed) {
            if skip_managed && !path_matches_media_folder(&path, kind) {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let Some(id) = extract_media_filename_id(stem, kind) else {
                continue;
            };
            match kind {
                MediaKind::City => {
                    mapped.entry(id).or_insert(path);
                }
                MediaKind::Stadium => {
                    if let Some(table) = stad_table.as_ref() {
                        if let Some(clubs) = table.stadium_to_clubs.get(&id) {
                            let is_weak = clubs.len() == 1 && clubs[0] == id;
                            for club in clubs {
                                if !mapped.contains_key(club) || (weak.contains(club) && !is_weak) {
                                    mapped.insert(club.clone(), path.clone());
                                    if is_weak {
                                        weak.insert(club.clone());
                                    } else {
                                        weak.remove(club);
                                    }
                                }
                            }
                        } else if table.all_clubs.contains(&id) {
                            mapped.entry(id).or_insert(path);
                        }
                    }
                }
            }
        }
    }

    mapped
}

fn resolve_target(
    to: &str,
    kind: MediaKind,
    stad_table: Option<&StadiumTable>,
) -> Option<(Vec<String>, bool)> {
    let lower = to.to_ascii_lowercase().replace('\\', "/");
    match kind {
        MediaKind::Stadium => {
            let table = stad_table?;
            if let Some(rest) = lower.split("pictures/stadium/").nth(1) {
                let id = normalise_id(rest.split('/').next()?)?;
                let clubs = table.stadium_to_clubs.get(&id)?;
                let is_weak = clubs.len() == 1 && clubs[0] == id;
                return Some((clubs.clone(), is_weak));
            }
            for prefix in ["pictures/club/", "pictures/team/"] {
                if let Some(rest) = lower.split(prefix).nth(1) {
                    let mut parts = rest.split('/');
                    let id = normalise_id(parts.next()?)?;
                    if parts.next().unwrap_or("") == "stadium" {
                        return Some((vec![id], false));
                    }
                }
            }
            for prefix in ["pictures/comp/", "pictures/continent/"] {
                if let Some(rest) = lower.split(prefix).nth(1) {
                    let mut parts = rest.split('/');
                    let id = normalise_id(parts.next()?)?;
                    if table.clubs_not_stadiums.contains(&id) {
                        return Some((vec![id], false));
                    }
                }
            }
            None
        }
        MediaKind::City => {
            if let Some(rest) = lower.split("pictures/club/").nth(1) {
                let mut parts = rest.split('/');
                let id = normalise_id(parts.next()?)?;
                if id == "0" {
                    return None;
                }
                let joined = parts.collect::<Vec<_>>().join("/");
                if joined.starts_with("city")
                    || joined.starts_with("background")
                    || joined.starts_with("logo/background")
                {
                    return Some((vec![id], false));
                }
            }
            if let Some(rest) = lower.split("pictures/team/").nth(1) {
                let mut parts = rest.split('/');
                let id = normalise_id(parts.next()?)?;
                if id == "0" {
                    return None;
                }
                let joined = parts.collect::<Vec<_>>().join("/");
                if joined.starts_with("city") || joined.contains("rrcity") {
                    return Some((vec![id], false));
                }
            }
            None
        }
    }
}

fn materialize_links(
    ctx: &Context<'_>,
    kind: MediaKind,
    target_dir: &Path,
    mapped: &BTreeMap<String, PathBuf>,
    protected: &HashSet<String>,
    prefer_hardlink: bool,
) -> Result<MediaPackReport> {
    let staging = target_dir.with_file_name(format!(".{}-staging", kind.folder_name()));
    util::remove_dir_retry(&staging)?;
    fs::create_dir_all(&staging)
        .ctx(|| format!("Could not create {}", staging.display()))?;

    let mut meter = Meter::new(ctx, Step::Configuring, 15.0, 95.0, mapped.len() as u64, true);
    let mut linked = 0usize;
    let mut copied = 0usize;
    let mut skipped_collisions = 0usize;
    let mut skipped_cloud = 0usize;
    let mut skipped_lines = Vec::new();
    let mut config_entries: Vec<(String, String)> = Vec::new();
    let prefix = kind.file_prefix();

    for (club_id, src) in mapped {
        if ctx.cancelled() {
            let _ = util::remove_dir_retry(&staging);
            return Err(Error::Cancelled);
        }
        if protected.contains(club_id) {
            skipped_collisions += 1;
            skipped_lines.push(club_id.clone());
            meter.add(1, club_id);
            continue;
        }
        if is_cloud_only(src) {
            skipped_cloud += 1;
            meter.add(1, club_id);
            continue;
        }
        let ext = src
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_else(|| "png".to_string());
        let stem = format!("{prefix}{club_id}");
        let dest = staging.join(format!("{stem}.{ext}"));

        let did_link = if prefer_hardlink {
            fs::hard_link(src, &dest).is_ok()
        } else {
            false
        };
        if !did_link {
            fs::copy(src, &dest).ctx(|| format!("Could not copy {}", src.display()))?;
            copied += 1;
        }
        linked += 1;
        config_entries.push((stem, kind.target_key(club_id)));
        meter.add(1, club_id);
    }

    if linked == 0 {
        let _ = util::remove_dir_retry(&staging);
        return Err(Error::other(format!(
            "No usable {} images could be linked ({skipped_collisions} skipped for collision protection, {skipped_cloud} cloud-only).",
            kind.label().to_ascii_lowercase()
        )));
    }

    let xml = render_config(kind, &config_entries);
    util::write_atomic(&staging.join(CONFIG), xml.as_bytes())?;
    if !skipped_lines.is_empty() {
        util::write_atomic(
            &staging.join("skipped-collisions.txt"),
            skipped_lines.join("\n").as_bytes(),
        )?;
    }

    // Atomic swap over target_dir.
    if target_dir.exists() {
        util::remove_dir_retry(target_dir)?;
    }
    util::rename_retry(&staging, target_dir)?;
    ctx.progress(Step::Configuring, "", 100.0, false);

    Ok(MediaPackReport {
        kind,
        path: target_dir.to_path_buf(),
        linked,
        copied,
        skipped_collisions,
        skipped_cloud,
    })
}

fn install_zip(
    ctx: &Context<'_>,
    kind: MediaKind,
    zip_path: &Path,
    target_dir: &Path,
    protected: &HashSet<String>,
) -> Result<MediaPackReport> {
    let file = File::open(zip_path).ctx(|| format!("Could not open {}", zip_path.display()))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| {
        Error::other(format!(
            "{} could not be read as a ZIP file ({e}). Extract it first, then choose the folder.",
            zip_path.display()
        ))
    })?;

    let temp_extract = target_dir.with_file_name(format!(".{}-unzip", kind.folder_name()));
    util::remove_dir_retry(&temp_extract)?;
    fs::create_dir_all(&temp_extract)
        .ctx(|| format!("Could not create {}", temp_extract.display()))?;

    let result = (|| -> Result<MediaPackReport> {
        let count = archive.len();
        let mut meter = Meter::new(ctx, Step::Staging, 0.0, 60.0, count as u64, true);
        for index in 0..count {
            if ctx.cancelled() {
                return Err(Error::Cancelled);
            }
            let entry = archive
                .by_index(index)
                .map_err(|e| Error::other(format!("Invalid ZIP entry: {e}")))?;
            if entry.is_dir() {
                meter.add(1, "");
                continue;
            }
            if entry.unix_mode().is_some_and(|m| (m & 0o170000) == 0o120000) {
                meter.add(1, "");
                continue;
            }
            let Some(rel) = entry.enclosed_name() else {
                meter.add(1, "");
                continue;
            };
            if !is_wanted_zip_entry(&rel) {
                meter.add(1, "");
                continue;
            }
            let out_path = temp_extract.join(&rel);
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)
                    .ctx(|| format!("Could not create {}", parent.display()))?;
            }
            let mut limited = entry.take(MAX_IMAGE_BYTES + 1);
            let mut out =
                File::create(&out_path).ctx(|| format!("Could not create {}", out_path.display()))?;
            let written = io::copy(&mut limited, &mut out)
                .ctx(|| format!("Could not extract {}", rel.display()))?;
            if written > MAX_IMAGE_BYTES {
                let _ = fs::remove_file(&out_path);
            }
            meter.add(1, "");
        }

        let mapped = collect_from_dir(&temp_extract, kind, false);
        if mapped.is_empty() {
            return Err(Error::other(format!(
                "No {} images were found inside {}.",
                kind.label().to_ascii_lowercase(),
                zip_path.display()
            )));
        }
        materialize_links(ctx, kind, target_dir, &mapped, protected, false)
    })();

    let _ = util::remove_dir_retry(&temp_extract);
    result
}

// ---------------------------------------------------------------------------
// File, XML, and platform helpers
// ---------------------------------------------------------------------------

fn render_config(kind: MediaKind, entries: &[(String, String)]) -> String {
    let mut xml = String::from("<?xml version='1.0' encoding='utf-8'?>\n<record>\n");
    xml.push_str(&format!(
        "  <!-- {} for Hollyman Skin Club Overview. {MARKER} -->\n",
        kind.label()
    ));
    xml.push_str("  <boolean id=\"preload\" value=\"false\" />\n  <boolean id=\"amap\" value=\"false\" />\n  <list id=\"maps\">\n");
    for (from, to) in entries {
        xml.push_str(&format!("    <record from=\"{from}\" to=\"{to}\" />\n"));
    }
    xml.push_str("  </list>\n</record>\n");
    xml
}

fn is_image_ext(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".png") || lower.ends_with(".jpg") || lower.ends_with(".jpeg")
}

fn is_hidden(name: &str) -> bool {
    name.starts_with('.') || name == "__MACOSX"
}

fn is_wanted_zip_entry(path: &Path) -> bool {
    let mut parts = path.components().peekable();
    while let Some(part) = parts.next() {
        let Component::Normal(name) = part else {
            return false;
        };
        let name = name.to_string_lossy();
        if is_hidden(&name) {
            return false;
        }
        if parts.peek().is_none() {
            return is_image_ext(&name) || name.eq_ignore_ascii_case(CONFIG);
        }
    }
    false
}

fn find_configs(root: &Path, skip_managed: bool) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if is_hidden(&name) {
                continue;
            }
            let Ok(ft) = entry.file_type() else { continue };
            let path = entry.path();
            if ft.is_dir() {
                if skip_managed && (is_managed_or_fmu_dir(&name) || is_unrelated_mega_dir(&name)) {
                    continue;
                }
                if depth < MAX_SCAN_DEPTH {
                    stack.push((path, depth + 1));
                }
            } else if ft.is_file() && name.eq_ignore_ascii_case(CONFIG) {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

fn walk_images(root: &Path, skip_managed: bool) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if is_hidden(&name) {
                continue;
            }
            let Ok(ft) = entry.file_type() else { continue };
            let path = entry.path();
            if ft.is_dir() {
                if skip_managed && is_managed_or_fmu_dir(&name) {
                    continue;
                }
                if depth < MAX_SCAN_DEPTH {
                    stack.push((path, depth + 1));
                }
            } else if ft.is_file() && is_image_ext(&name) {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

fn resolve_image_from(cfg_dir: &Path, from: &str) -> Option<PathBuf> {
    let rel = from.replace('\\', "/");
    let mut path = cfg_dir.to_path_buf();
    for part in rel.split('/').filter(|p| !p.is_empty()) {
        if part == ".." || part == "." {
            return None;
        }
        path.push(part);
    }
    let parent = path.parent()?;
    let stem = path.file_name()?.to_string_lossy();
    for ext in ["png", "jpg", "jpeg", "PNG", "JPG", "JPEG"] {
        let candidate = parent.join(format!("{stem}.{ext}"));
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn has_named_media_subdir(root: &Path, kind: MediaKind) -> bool {
    let Ok(entries) = fs::read_dir(root) else {
        return false;
    };
    entries.flatten().any(|entry| {
        entry.file_type().is_ok_and(|t| t.is_dir())
            && !is_managed_or_fmu_dir(&entry.file_name().to_string_lossy())
            && dir_name_matches_kind(&entry.file_name().to_string_lossy(), kind)
    })
}

fn dir_name_matches_kind(name: &str, kind: MediaKind) -> bool {
    let lower = name.to_ascii_lowercase();
    match kind {
        MediaKind::Stadium => lower.contains("stadium") || lower.contains("stadyum"),
        MediaKind::City => lower.contains("city") || lower.contains("cities") || lower.contains("sehir"),
    }
}

fn path_matches_media_folder(path: &Path, kind: MediaKind) -> bool {
    path.components().any(|c| match c {
        Component::Normal(name) => dir_name_matches_kind(&name.to_string_lossy(), kind),
        _ => false,
    })
}

fn extract_media_filename_id(stem: &str, kind: MediaKind) -> Option<String> {
    let lower = stem.to_ascii_lowercase();
    let stripped = match kind {
        MediaKind::Stadium => lower
            .strip_prefix("stadium_")
            .or_else(|| lower.strip_prefix("rrs_"))
            .or_else(|| lower.strip_prefix("stad_"))
            .unwrap_or(&lower),
        MediaKind::City => lower
            .strip_prefix("rrc_")
            .or_else(|| lower.strip_prefix("city_"))
            .unwrap_or(&lower),
    };
    normalise_id(stripped)
}

fn normalise_id(raw: &str) -> Option<String> {
    if raw.is_empty() || raw.len() > 18 || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let trimmed = raw.trim_start_matches('0');
    Some(if trimmed.is_empty() { "0" } else { trimmed }.to_string())
}

fn extract_slot_id(lower_to: &str, prefix: &str, suffix: &str) -> Option<String> {
    let rest = lower_to.split(prefix).nth(1)?;
    let mut parts = rest.split('/');
    let id = normalise_id(parts.next()?)?;
    if parts.next().unwrap_or("") == suffix {
        Some(id)
    } else {
        None
    }
}

#[cfg(windows)]
fn is_cloud_only(path: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    fs::metadata(path)
        .map(|m| (m.file_attributes() & 0x0044_1000) != 0)
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn is_cloud_only(_path: &Path) -> bool {
    false
}

/// Minimal XML `<record from="..." to="..."/>` parser matching FM config files.
pub(crate) fn parse_config_records(text: &str) -> Vec<(String, String)> {
    let mut records = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        rest = &rest[open..];
        if rest.starts_with("<!--") {
            match rest.find("-->") {
                Some(end) => {
                    rest = &rest[end + 3..];
                    continue;
                }
                None => break,
            }
        }
        let end = tag_end(rest);
        let tag = &rest[1..end];
        rest = &rest[(end + 1).min(rest.len())..];
        let Some(body) = tag.strip_prefix("record") else {
            continue;
        };
        if !body.starts_with(|c: char| c.is_ascii_whitespace()) {
            continue;
        }
        let mut attrs = parse_attrs(body);
        if let (Some(from), Some(to)) = (attrs.remove("from"), attrs.remove("to")) {
            records.push((from, to));
        }
    }
    records
}

fn tag_end(text: &str) -> usize {
    let mut quote = None;
    for (idx, b) in text.bytes().enumerate().skip(1) {
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if b == b'>' => return idx,
            None => {}
        }
    }
    text.len()
}

fn parse_attrs(body: &str) -> HashMap<&str, String> {
    let bytes = body.as_bytes();
    let mut map = HashMap::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_whitespace() || bytes[i] == b'/' {
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'=' {
            i += 1;
        }
        let key = &body[start..i];
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || (bytes[i] != b'"' && bytes[i] != b'\'') {
            continue;
        }
        let q = bytes[i];
        i += 1;
        let val_start = i;
        while i < bytes.len() && bytes[i] != q {
            i += 1;
        }
        let val = body[val_start..i]
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&amp;", "&");
        map.insert(key, val);
        i += 1;
    }
    map
}

/// Ensures competitions without a custom trophy PNG get Hollyman's frosted silver
/// trophy silhouette instead of a blank white square in the Club Overview showcase.
pub fn sync_trophy_placeholders(user_dir: &Path) -> Result<usize> {
    const PLACEHOLDER_PNG: &[u8] = include_bytes!("../data/trophy-placeholder.png");
    let graphics_dir = user_dir.join("graphics");
    if !graphics_dir.is_dir() {
        return Ok(0);
    }

    // Collect competitions that already have a real trophy mapped to continent/<id>/logo.
    let mut has_trophy: HashSet<String> = HashSet::new();
    let mut all_comps: BTreeSet<String> = BTreeSet::new();
    for cfg in find_configs(&graphics_dir, true) {
        let Ok(bytes) = fs::read(&cfg) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        for (_, to) in parse_config_records(&text) {
            let lower = to.to_ascii_lowercase().replace('\\', "/");
            if let Some(id) = extract_slot_id(&lower, "pictures/continent/", "logo") {
                has_trophy.insert(id);
            }
            if let Some(id) = extract_slot_id(&lower, "pictures/comp/", "logo") {
                all_comps.insert(id);
            }
        }
    }
    // Also add static league IDs so placeholders work even without a logo megapack installed.
    for line in LEAGUE_IDS_DATA.lines() {
        if let Some(id) = normalise_id(line.trim()) {
            all_comps.insert(id);
        }
    }

    let out_dir = graphics_dir.join("hollyman-trophy-placeholders");
    fs::create_dir_all(&out_dir)
        .ctx(|| format!("Could not create {}", out_dir.display()))?;
    let base_png = out_dir.join("hm_trophy_placeholder.png");
    util::write_atomic(&base_png, PLACEHOLDER_PNG)?;

    let mut xml = String::from("<?xml version='1.0' encoding='utf-8'?>\n<record>\n");
    xml.push_str(&format!(
        "  <!-- Trophy silhouettes for competitions without a custom trophy PNG. {MARKER} -->\n"
    ));
    xml.push_str("  <boolean id=\"preload\" value=\"false\" />\n  <boolean id=\"amap\" value=\"false\" />\n  <list id=\"maps\">\n");
    let mut count = 0usize;
    for id in &all_comps {
        if has_trophy.contains(id) {
            continue;
        }
        if id.parse::<u64>().unwrap_or(0) <= 7 {
            continue;
        }
        xml.push_str(&format!(
            "    <record from=\"hm_trophy_placeholder\" to=\"graphics/pictures/continent/{id}/logo\" />\n"
        ));
        count += 1;
    }
    xml.push_str("  </list>\n</record>\n");
    util::write_atomic(&out_dir.join(CONFIG), xml.as_bytes())?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_embedded_tables() {
        let table = load_stadium_table();
        assert!(table.stadium_to_clubs.len() > 10_000);
        assert!(table.all_clubs.len() > 10_000);
    }

    #[test]
    fn resolves_sortitoutsi_city_and_stadium_records() {
        let table = load_stadium_table();
        let city = resolve_target("graphics/pictures/club/680/background", MediaKind::City, None);
        assert_eq!(city, Some((vec!["680".to_string()], false)));
        let stad = resolve_target("graphics/pictures/club/680/stadium", MediaKind::Stadium, Some(&table));
        assert_eq!(stad, Some((vec!["680".to_string()], false)));
    }
}
