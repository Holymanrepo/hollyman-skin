//! Automatic stadium background configuration for Hollyman Skin FEA TV.
//!
//! FM27's UI toolkit does not ship a `graphics/pictures/stadium/` resource
//! loader; custom per-match stadium photos load reliably through
//! `graphics/pictures/team/<CLUB_UID>/kits/hmstadium`.
//!
//! Community packs come in two layouts:
//! 1. **Stadium-ID packs** (`stadium_<STADIUM_UID>.jpg`, or `config.xml`
//!    mapping `graphics/pictures/stadium/<STADIUM_UID>/...`). We translate each
//!    Stadium UID to the Club UID(s) that play there using the bundled FM27
//!    club-to-stadium ID table (`data/fm27-club-stadiums.tsv`, pure integer ID
//!    pairs).
//! 2. **Club-ID packs** (such as the Sortitoutsi Backgrounds Megapack, whose
//!    `config.xml` maps `graphics/pictures/team/<CLUB_UID>/background` or
//!    `graphics/pictures/club/<CLUB_UID>/background`). We preserve the original
//!    records and add matching `graphics/pictures/team/<CLUB_UID>/kits/hmstadium`
//!    entries.
//!
//! Image files are never renamed or moved; only `config.xml` is written, with
//! an automatic `config.xml.hollyman-backup` so changes can be undone in one
//! click.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::Serialize;

use crate::error::{Error, IoContext, Result};
use crate::report::{Context, Step};
use crate::state::State;
use crate::util;

const CONFIG: &str = "config.xml";
const CONFIG_BACKUP: &str = "config.xml.hollyman-backup";
const MARKER: &str = "Written by Hollyman Skin Companion (FEA TV Stadiums)";
const MAX_DEPTH: usize = 6;

const CLUB_STADIUM_TSV: &str = include_str!("../data/fm27-club-stadiums.tsv");
const FALLBACK_STADIUM_JPG: &[u8] = include_bytes!("../data/hm-tv-fallback.jpg");
const FALLBACK_FILE: &str = "hm-tv-fallback.jpg";
const FALLBACK_STEM: &str = "hm-tv-fallback";

struct StadiumDb {
    /// stadium_uid -> sorted list of club_uids playing at this stadium
    stad_to_clubs: HashMap<u32, Vec<u32>>,
    /// Every FM27 club UID in the table, used to bind a clean dark floodlight fallback
    /// for clubs missing from a user's pack so FM27 never draws a procedural 3D kit texture.
    all_clubs: Vec<u32>,
}

fn stadium_db() -> &'static StadiumDb {
    static DB: OnceLock<StadiumDb> = OnceLock::new();
    DB.get_or_init(|| {
        let mut stad_to_clubs: HashMap<u32, Vec<u32>> = HashMap::with_capacity(28_000);
        let mut all_clubs: Vec<u32> = Vec::with_capacity(28_000);
        for line in CLUB_STADIUM_TSV.lines() {
            let mut parts = line.split('\t');
            if let (Some(c_str), Some(s_str)) = (parts.next(), parts.next()) {
                if let (Ok(c_uid), Ok(s_uid)) = (c_str.trim().parse::<u32>(), s_str.trim().parse::<u32>()) {
                    stad_to_clubs.entry(s_uid).or_default().push(c_uid);
                    all_clubs.push(c_uid);
                }
            }
        }
        all_clubs.sort_unstable();
        all_clubs.dedup();
        StadiumDb {
            stad_to_clubs,
            all_clubs,
        }
    })
}

pub(crate) fn all_club_uids() -> &'static [u32] {
    &stadium_db().all_clubs
}

pub(crate) fn fallback_jpg_bytes() -> &'static [u8] {
    FALLBACK_STADIUM_JPG
}

/// Default stadium folder inside the FM27 user directory (`graphics/Stadium`).
pub fn default_dir(user_dir: &Path) -> PathBuf {
    user_dir.join("graphics").join("Stadium")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StadiumState {
    Missing,
    Empty,
    NeedsSetup,
    Ready,
    /// Another installed pack already owns `graphics/pictures/team/<id>/kits/hmstadium`.
    /// Two packs writing that same target makes FM27 show whichever folder it
    /// reads last, so the photo belongs to a different club than the screen says.
    Superseded,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StadiumFolder {
    pub path: PathBuf,
    pub state: StadiumState,
    /// Number of image files found in the folder.
    pub images: usize,
    /// Number of club -> stadium FEA TV mappings generated or ready.
    pub mapped_clubs: usize,
    /// True when this app wrote/modified `config.xml` and can restore it.
    pub can_undo: bool,
    /// True for `graphics/Stadium`.
    pub is_default: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StadiumStatus {
    pub default_dir: Option<PathBuf>,
    pub folders: Vec<StadiumFolder>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StadiumReport {
    pub path: PathBuf,
    pub images: usize,
    pub mapped_clubs: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StadiumUndoReport {
    pub path: PathBuf,
    pub restored_backup: bool,
}

fn is_image_ext(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| matches!(ext.to_ascii_lowercase().as_str(), "jpg" | "jpeg" | "png" | "webp"))
}

fn collect_images(root: &Path, dir: &Path, depth: usize, out: &mut Vec<(String, PathBuf)>) {
    if depth > MAX_DEPTH {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_dir() {
            let name = entry.file_name();
            if name.to_string_lossy().starts_with('.') {
                continue;
            }
            collect_images(root, &path, depth + 1, out);
        } else if meta.is_file() && is_image_ext(&path) {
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
                let rel_key = rel_no_ext.to_string_lossy().replace('\\', "/");
                out.push((rel_key, path));
            }
        }
    }
}

/// Extract `(from, to)` pairs from an FM `config.xml` using lightweight attribute scanning.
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

fn extract_attr(s: &str, name: &str) -> Option<String> {
    let pat = format!("{name}=\"");
    let start = s.find(&pat)? + pat.len();
    let rest = &s[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Extract numeric ID from FM graphics target paths like
/// `graphics/pictures/team/1871/background`, `graphics/pictures/club/1871/background`,
/// `graphics/pictures/stadium/70023831/background`.
fn parse_target_id(to: &str) -> Option<(&'static str, u32)> {
    let lower = to.to_ascii_lowercase();
    let parts: Vec<&str> = lower.split('/').collect();
    for i in 0..parts.len().saturating_sub(1) {
        let kind = match parts[i] {
            "team" | "club" => "club",
            "stadium" => "stadium",
            _ => continue,
        };
        if let Ok(id) = parts[i + 1].parse::<u32>() {
            return Some((kind, id));
        }
    }
    None
}

struct PlanResult {
    images: usize,
    /// club_uid -> relative image stem (no extension, forward slashes)
    club_maps: BTreeMap<u32, String>,
    /// Original non-hmstadium records from backup/original config.xml to preserve
    preserved_records: Vec<(String, String)>,
    /// Every image stem found on disk, lowercased. Used to spot a config.xml
    /// that still points at files the user has since deleted or renamed.
    image_rels: Vec<String>,
    /// Images whose filename carries no id FM27 recognises, so they were left
    /// out of `club_maps`. Surfaced instead of being dropped silently.
    unmapped: usize,
}

fn plan_folder(folder: &Path) -> PlanResult {
    let db = stadium_db();
    let mut images = Vec::new();
    collect_images(folder, folder, 0, &mut images);
    images.sort_by(|a, b| a.0.cmp(&b.0));

    // Build lookup of available relative stems (lowercased -> exact case)
    let mut by_lower_rel: HashMap<String, String> = HashMap::with_capacity(images.len());
    for (rel, _) in &images {
        by_lower_rel.insert(rel.to_ascii_lowercase(), rel.clone());
    }

    // Read original config.xml (prefer backup if we previously wrote config.xml)
    let bak_path = folder.join(CONFIG_BACKUP);
    let cfg_path = folder.join(CONFIG);
    let source_xml = if bak_path.is_file() {
        fs::read_to_string(&bak_path).ok()
    } else if cfg_path.is_file() {
        let content = fs::read_to_string(&cfg_path).ok();
        match content {
            Some(c) if !c.contains(MARKER) => Some(c),
            _ => None,
        }
    } else {
        None
    };

    let mut club_maps: BTreeMap<u32, String> = BTreeMap::new();
    let mut preserved_records: Vec<(String, String)> = Vec::new();

    // 1. Parse original config.xml records (handles Sortitoutsi Backgrounds Megapack & custom configs!)
    if let Some(xml) = &source_xml {
        for (from, to) in parse_config_records(xml) {
            let norm_from = from.replace('\\', "/");
            let to_lower = to.to_ascii_lowercase();
            if to_lower.ends_with("/kits/hmstadium") {
                continue;
            }
            preserved_records.push((from.clone(), to.clone()));
            if let Some(actual_rel) = by_lower_rel.get(&norm_from.to_ascii_lowercase()) {
                if let Some((kind, id)) = parse_target_id(&to) {
                    match kind {
                        "club" => {
                            club_maps.entry(id).or_insert_with(|| actual_rel.clone());
                        }
                        "stadium" => {
                            if let Some(clubs) = db.stad_to_clubs.get(&id) {
                                for &c_uid in clubs {
                                    club_maps.entry(c_uid).or_insert_with(|| actual_rel.clone());
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    // 1b. Also parse nested config.xml files in subfolders (e.g. `stadium/sortitoutsi Stadium Backgrounds/config.xml`)
    fn collect_nested_configs(root: &Path, dir: &Path, depth: usize, out: &mut Vec<(String, PathBuf)>) {
        if depth > MAX_DEPTH {
            return;
        }
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if !ft.is_dir() {
                continue;
            }
            let name = entry.file_name();
            if name.to_string_lossy().starts_with('.') {
                continue;
            }
            let sub = entry.path();
            let sub_cfg = sub.join(CONFIG);
            if sub_cfg.is_file() {
                if let Ok(rel) = sub.strip_prefix(root) {
                    let prefix = rel.to_string_lossy().replace('\\', "/");
                    out.push((prefix, sub_cfg));
                }
            }
            collect_nested_configs(root, &sub, depth + 1, out);
        }
    }
    let mut nested_cfgs = Vec::new();
    collect_nested_configs(folder, folder, 1, &mut nested_cfgs);
    for (prefix, cfg_file) in nested_cfgs {
        if let Ok(xml) = fs::read_to_string(&cfg_file) {
            for (from, to) in parse_config_records(&xml) {
                if to.to_ascii_lowercase().ends_with("/kits/hmstadium") {
                    continue;
                }
                let joined = format!("{prefix}/{}", from.replace('\\', "/"));
                if let Some(actual_rel) = by_lower_rel.get(&joined.to_ascii_lowercase()) {
                    if let Some((kind, id)) = parse_target_id(&to) {
                        match kind {
                            "club" => {
                                club_maps.entry(id).or_insert_with(|| actual_rel.clone());
                            }
                            "stadium" => {
                                if let Some(clubs) = db.stad_to_clubs.get(&id) {
                                    for &c_uid in clubs {
                                        club_maps.entry(c_uid).or_insert_with(|| actual_rel.clone());
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    // 2. Scan filenames directly (`stadium_<STADIUM_UID>.*` or numeric `<ID>.*`)
    //    `hmstad_<ID>` is what this same routine renamed a bare numeric file to on
    //    an earlier run; without it every re-run lost those clubs.
    fn map_numeric_image(
        db: &StadiumDb,
        club_maps: &mut BTreeMap<u32, String>,
        rel: &str,
        num_id: u32,
    ) {
        let lower_rel = rel.to_ascii_lowercase();
        let is_club_dir = lower_rel.contains("club/")
            || lower_rel.contains("clubs/")
            || lower_rel.contains("team/")
            || lower_rel.contains("teams/");
        if is_club_dir {
            club_maps.entry(num_id).or_insert_with(|| rel.to_string());
        } else if let Some(clubs) = db.stad_to_clubs.get(&num_id) {
            for &c_uid in clubs {
                club_maps.entry(c_uid).or_insert_with(|| rel.to_string());
            }
        } else {
            club_maps.entry(num_id).or_insert_with(|| rel.to_string());
        }
    }

    for (rel, path) in &images {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if let Some(sid_str) = stem.strip_prefix("stadium_") {
            if let Ok(num_id) = sid_str.parse::<u32>() {
                if let Some(clubs) = db.stad_to_clubs.get(&num_id) {
                    for &c_uid in clubs {
                        club_maps.entry(c_uid).or_insert_with(|| rel.clone());
                    }
                } else if db.all_clubs.binary_search(&num_id).is_ok() {
                    // Packs are not consistent about the number after
                    // `stadium_`: some ship the stadium id, some the id of the
                    // club that plays there. Without this branch the second
                    // kind was dropped without a word, which is how a
                    // 4825-image pack ended up matching only 80 clubs.
                    club_maps.entry(num_id).or_insert_with(|| rel.clone());
                }
            }
        } else if let Some(num_str) = stem.strip_prefix("hmstad_").filter(|s| !s.is_empty()) {
            if let Ok(num_id) = num_str.parse::<u32>() {
                map_numeric_image(db, &mut club_maps, rel, num_id);
            }
        } else if let Ok(num_id) = stem.parse::<u32>() {
            // Decide whether a bare numeric filename is a Stadium UID or Club UID:
            // If parent path explicitly says "club" or "team", treat as Club UID;
            // otherwise if it exists as a stadium UID in FM27 DB, translate via stad_to_clubs,
            // else fall back to Club UID.
            map_numeric_image(db, &mut club_maps, rel, num_id);
        }
    }

    // How many files on disk produced no club at all. Reported so a pack whose
    // naming scheme we do not recognise shows up as a number instead of as a
    // config.xml that quietly covers a fraction of the folder.
    let used_rels: std::collections::HashSet<&String> = club_maps.values().collect();
    let unmapped = images.len().saturating_sub(used_rels.len());

    PlanResult {
        images: images.len(),
        club_maps,
        preserved_records,
        image_rels: {
            let mut rels: Vec<String> = by_lower_rel.keys().cloned().collect();
            rels.sort();
            rels
        },
        unmapped,
    }
}

pub fn inspect(folder: &Path, is_default: bool) -> StadiumFolder {
    if !folder.is_dir() {
        return StadiumFolder {
            path: folder.to_path_buf(),
            state: StadiumState::Missing,
            images: 0,
            mapped_clubs: 0,
            can_undo: false,
            is_default,
        };
    }

    let plan = plan_folder(folder);
    let cfg_path = folder.join(CONFIG);
    let bak_path = folder.join(CONFIG_BACKUP);
    let cfg_text = fs::read_to_string(&cfg_path).unwrap_or_default();
    let has_hmstadium = cfg_text.contains("/kits/hmstadium");
    let has_marker = cfg_text.contains(MARKER);
    let can_undo = bak_path.is_file() || has_marker;

    let state = if plan.images == 0 || plan.club_maps.is_empty() {
        StadiumState::Empty
    } else if has_hmstadium {
        // Count only the real mappings we wrote. The fallback records cover
        // every club in the database, so counting them too made the total
        // permanently larger than the plan and every folder looked Ready
        // forever — images added after the first run were never matched.
        // A configured `from` that no longer exists on disk (user replaced or
        // renamed the pack) also forces a re-run, otherwise those clubs keep
        // pointing at a file FM27 can no longer find.
        let mut existing_count = 0usize;
        let mut stale = false;
        for line in cfg_text.lines() {
            if !line.contains("/kits/hmstadium") || line.contains(FALLBACK_STEM) {
                continue;
            }
            existing_count += 1;
            let Some(from) = extract_attr(line, "from") else {
                continue;
            };
            let key = from.replace('\\', "/").to_ascii_lowercase();
            if plan
                .image_rels
                .binary_search_by(|probe| probe.as_str().cmp(key.as_str()))
                .is_err()
            {
                stale = true;
                break;
            }
        }
        if existing_count >= plan.club_maps.len() && !stale {
            StadiumState::Ready
        } else {
            StadiumState::NeedsSetup
        }
    } else {
        StadiumState::NeedsSetup
    };

    StadiumFolder {
        path: folder.to_path_buf(),
        state,
        images: plan.images,
        mapped_clubs: plan.club_maps.len(),
        can_undo,
        is_default,
    }
}

/// True when any discovered stadium pack folder under `<user_dir>/graphics` is
/// configured and ready. Read from disk rather than from the stylesheet the
/// app itself writes, so the toggle can always come back on.
pub fn any_ready(user_dir: &Path) -> bool {
    discover_candidate_dirs(user_dir)
        .into_iter()
        .filter(|(cand, _)| cand.is_dir())
        .any(|(cand, is_default)| inspect(&cand, is_default).state == StadiumState::Ready)
}

/// Collect candidate stadium pack folders inside `<user_dir>/graphics`.
fn discover_candidate_dirs(user_dir: &Path) -> Vec<(PathBuf, bool)> {
    let default = default_dir(user_dir);
    let graphics = user_dir.join("graphics");
    let mut out: Vec<(PathBuf, bool)> = Vec::new();
    if default.is_dir() {
        out.push((default, true));
    }
    for fixed in [
        graphics.join("stadiums"),
        graphics.join("backgrounds").join("stadiums"),
        graphics.join("backgrounds").join("clubs"),
        graphics.join("backgrounds"),
        graphics.join("pictures").join("stadiums"),
        graphics.join("pictures").join("backgrounds"),
    ] {
        if fixed.is_dir() {
            out.push((fixed, false));
        }
    }
    // Also discover any top-level folder under `graphics/` whose name suggests stadiums
    if let Ok(entries) = fs::read_dir(&graphics) {
        for entry in entries.flatten() {
            if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            let lower = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if lower.starts_with('.')
                || lower.contains("city")
                || lower.contains("cities")
                || lower.contains("sehir")
                || lower.contains("şehir")
            {
                continue;
            }
            if lower.contains("stad") || lower.contains("stadyum") {
                out.push((entry.path(), false));
            }
        }
    }
    out
}

/// True when two discovered paths are the same place, or one contains the
/// other. A pack and a folder inside it must never both claim the photo slot.
fn overlaps(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| -> Vec<String> {
        p.components()
            .map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase())
            .collect()
    };
    let (a, b) = (norm(a), norm(b));
    let (short, long) = if a.len() <= b.len() { (&a, &b) } else { (&b, &a) };
    long[..short.len()] == *short
}

/// Every `config.xml` under a folder, at any depth.
fn collect_all_configs(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > MAX_DEPTH {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_dir() {
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            collect_all_configs(&path, depth + 1, out);
        } else if meta.is_file() && entry.file_name().to_string_lossy().eq_ignore_ascii_case(CONFIG) {
            out.push(path);
        }
    }
}

/// Ordering key for "which pack should own the club photo slot": the pack
/// that covers the most clubs wins, then the one with more images, then a
/// configured one, then the conventional `graphics/Stadium`.
///
/// `Ready` used to come first, and that was wrong: a 4-image `backgrounds`
/// folder with an old config.xml counted as Ready and beat a 7.900-image
/// `Stadium` folder that merely needed a re-run, so the real pack was stripped.
fn rank(info: &StadiumFolder) -> (usize, usize, u8, u8) {
    (
        info.mapped_clubs,
        info.images,
        u8::from(info.state == StadiumState::Ready),
        u8::from(info.is_default),
    )
}

/// The one folder that may own `graphics/pictures/team/<id>/kits/hmstadium`.
fn pick_owner(candidates: &[(PathBuf, StadiumFolder)]) -> Option<usize> {
    candidates
        .iter()
        .enumerate()
        .filter(|(_, (_, info))| !matches!(info.state, StadiumState::Empty | StadiumState::Missing))
        .max_by_key(|(i, (_, info))| (rank(info), *i))
        .map(|(i, _)| i)
}

/// Removes every other `config.xml`'s `hmstadium` records so a second stadium
/// pack cannot overwrite the photos of the configured one.
///
/// Players routinely have four or five stadium packs side by side
/// (`Stadium`, `Stadiums`, `stadiums`, `sortitoutsi Stadium Backgrounds`, …).
/// Each of them used to map the same clubs to the same picture slot, FM27
/// picked whichever folder it read last, and the photo on screen belonged to a
/// different club — reported as "the images do not match".
pub fn enforce_single_owner(ctx: &Context<'_>, user_dir: &Path) -> usize {
    let candidates = collect_candidates(user_dir);
    let Some(owner_idx) = pick_owner(&candidates) else {
        return 0;
    };
    let (owner, info) = &candidates[owner_idx];
    if info.state != StadiumState::Ready {
        return 0;
    }
    let owner_cfg = owner.join(CONFIG);
    let Ok(owner_text) = fs::read_to_string(&owner_cfg) else {
        return 0;
    };
    let owner_count = count_real_hmstadium(&owner_text);
    if owner_count == 0 {
        return 0;
    }
    let mut cleaned_configs = 0usize;
    let mut configs = Vec::new();
    collect_all_configs(&user_dir.join("graphics"), 0, &mut configs);
    for cfg in configs {
        if overlaps(&cfg, &owner_cfg) {
            continue;
        }
        let Ok(text) = fs::read_to_string(&cfg) else {
            continue;
        };
        if !text.contains("/kits/hmstadium") {
            continue;
        }
        // Never strip a pack that covers more clubs than the owner. The owner
        // choice can be wrong (an old tiny pack that looked Ready), and the
        // images of the bigger pack must not disappear because of it.
        if count_real_hmstadium(&text) > owner_count {
            ctx.log(format!(
                "Left {} alone: it maps more clubs than {}",
                cfg.display(),
                owner.display()
            ));
            continue;
        }
        let backup = cfg.with_file_name(CONFIG_BACKUP);
        if !backup.is_file() && fs::copy(&cfg, &backup).is_err() {
            continue;
        }
        let kept: Vec<&str> = text
            .lines()
            .filter(|line| !line.contains("/kits/hmstadium"))
            .collect();
        let mut cleaned = kept.join("\n");
        if !cleaned.ends_with('\n') {
            cleaned.push('\n');
        }
        if let Err(error) = util::write_atomic(&cfg, cleaned.as_bytes()) {
            ctx.log(format!("Could not clean {}: {error}", cfg.display()));
            continue;
        }
        cleaned_configs += 1;
        ctx.log(format!(
            "Only one stadium pack can supply club photos: {} now takes them from {}",
            cfg.display(),
            owner.display()
        ));
    }
    cleaned_configs
}

/// Real `hmstadium` mappings in a config.xml, ignoring the per-club fallback
/// records that every configured pack writes.
fn count_real_hmstadium(text: &str) -> usize {
    text.lines()
        .filter(|line| line.contains("/kits/hmstadium") && !line.contains(FALLBACK_STEM))
        .count()
}

/// Candidate stadium packs, overlapping paths merged, each inspected once.
fn collect_candidates(user_dir: &Path) -> Vec<(PathBuf, StadiumFolder)> {
    let mut out: Vec<(PathBuf, StadiumFolder)> = Vec::new();
    let mut seen: Vec<PathBuf> = Vec::new();
    for (cand, is_default) in discover_candidate_dirs(user_dir) {
        if !cand.is_dir() || seen.iter().any(|s| overlaps(s, &cand)) {
            continue;
        }
        seen.push(cand.clone());
        let info = inspect(&cand, is_default);
        if is_default || info.mapped_clubs > 0 {
            out.push((cand, info));
        }
    }
    out
}

/// Discovers stadium pack folders under the user's `graphics` folder.
pub fn status(ctx: &Context<'_>) -> StadiumStatus {
    let mut state = State::load(&ctx.dirs);
    let Some(user_dir) = crate::status::ensure_user_dir(ctx, &mut state) else {
        return StadiumStatus {
            default_dir: None,
            folders: Vec::new(),
        };
    };
    let default = default_dir(&user_dir);
    let mut candidates = collect_candidates(&user_dir);

    // Report every pack except the configured owner as superseded, so the hub
    // stops asking to set up packs that would only overwrite each other.
    if let Some(owner_idx) = pick_owner(&candidates) {
        let owner_is_usable = matches!(
            candidates[owner_idx].1.state,
            StadiumState::Ready | StadiumState::NeedsSetup
        );
        if owner_is_usable {
            for (i, (_, info)) in candidates.iter_mut().enumerate() {
                if i != owner_idx {
                    info.state = StadiumState::Superseded;
                }
            }
        }
    }

    StadiumStatus {
        default_dir: Some(default),
        folders: candidates.into_iter().map(|(_, info)| info).collect(),
    }
}

/// Writes `config.xml` inside `folder` mapping all detected stadium images to
/// `graphics/pictures/team/<CLUB_UID>/kits/hmstadium`.
pub fn setup(ctx: &Context<'_>, folder: &Path) -> Result<StadiumReport> {
    if !folder.is_dir() {
        return Err(Error::other(format!(
            "Stadium folder does not exist: {}",
            folder.display()
        )));
    }
    ctx.progress(Step::Configuring, "Scanning stadium images", 20.0, false);
    let mut plan = plan_folder(folder);
    if plan.club_maps.is_empty() {
        return Err(Error::other(format!(
            "No stadium image in {} could be matched to an FM27 club ({} image(s) found). \
             Name them `stadium_<stadium id>.jpg` or `<id>.jpg`, or ship a config.xml that maps them.",
            folder.display(),
            plan.images
        )));
    }
    if plan.unmapped > 0 {
        ctx.log(format!(
            "{} of {} image(s) in {} carry no FM27 id this app recognises, so they were left \
             out of config.xml. Name them `stadium_<stadium id>.jpg` or `<club id>.jpg`.",
            plan.unmapped,
            plan.images,
            folder.display()
        ));
    }

    // Rename bare numeric stadium filenames (`1870.jpg` -> `hmstad_1870.jpg`) so FM27's
    // global graphics index never drops them due to clashing with Logos/Faces.
    let mut all_imgs = Vec::new();
    collect_images(folder, folder, 0, &mut all_imgs);
    let mut renamed_map: HashMap<String, String> = HashMap::new();
    for (rel, path) in &all_imgs {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        if !stem.is_empty() && stem.chars().all(|c| c.is_ascii_digit()) {
            if let (Some(parent), Some(ext)) = (path.parent(), path.extension().and_then(|e| e.to_str())) {
                let new_path = parent.join(format!("hmstad_{stem}.{ext}"));
                if new_path.is_file() || fs::rename(path, &new_path).is_ok() {
                    if let Ok(new_rel) = new_path.strip_prefix(folder) {
                        let mut p2 = new_rel.to_path_buf();
                        p2.set_extension("");
                        renamed_map.insert(
                            rel.to_ascii_lowercase(),
                            p2.to_string_lossy().replace('\\', "/"),
                        );
                    }
                }
            }
        }
    }
    if !renamed_map.is_empty() {
        for (from, _) in &mut plan.preserved_records {
            let norm = from.replace('\\', "/").to_ascii_lowercase();
            if let Some(new_rel) = renamed_map.get(&norm) {
                *from = new_rel.clone();
            }
        }
        for val in plan.club_maps.values_mut() {
            let norm = val.replace('\\', "/").to_ascii_lowercase();
            if let Some(new_rel) = renamed_map.get(&norm) {
                *val = new_rel.clone();
            }
        }
    }

    ctx.progress(Step::Configuring, "Writing config.xml", 70.0, false);
    let cfg_path = folder.join(CONFIG);
    let bak_path = folder.join(CONFIG_BACKUP);
    if cfg_path.is_file() && !bak_path.is_file() {
        let existing = fs::read_to_string(&cfg_path).unwrap_or_default();
        if !existing.contains(MARKER) {
            fs::copy(&cfg_path, &bak_path)
                .ctx(|| format!("Could not back up {}", cfg_path.display()))?;
        }
    }

    // Drop our clean dark floodlit stadium backdrop so clubs missing from the pack
    // never fall back to FM27's procedural 3D UV kit texture inside FEA TV.
    let fallback_path = folder.join(FALLBACK_FILE);
    let _ = util::write_atomic(&fallback_path, FALLBACK_STADIUM_JPG);

    let db = stadium_db();
    let mut xml = String::with_capacity(
        (plan.club_maps.len() + db.all_clubs.len()) * 84 + plan.preserved_records.len() * 88 + 512,
    );
    xml.push_str("<record>\n");
    xml.push_str("  <boolean id=\"preload\" value=\"false\"/>\n");
    xml.push_str("  <boolean id=\"amap\" value=\"false\"/>\n");
    xml.push_str(&format!("  <!-- {MARKER} -->\n"));
    xml.push_str("  <list id=\"maps\">\n");
    for (from, to) in &plan.preserved_records {
        xml.push_str(&format!(
            "    <record from=\"{}\" to=\"{}\"/>\n",
            xml_escape(from),
            xml_escape(to)
        ));
    }
    for (club_uid, rel) in &plan.club_maps {
        xml.push_str(&format!(
            "    <record from=\"{}\" to=\"graphics/pictures/team/{}/kits/hmstadium\"/>\n",
            xml_escape(rel),
            club_uid
        ));
    }
    for &club_uid in &db.all_clubs {
        if !plan.club_maps.contains_key(&club_uid) {
            xml.push_str(&format!(
                "    <record from=\"{FALLBACK_STEM}\" to=\"graphics/pictures/team/{club_uid}/kits/hmstadium\"/>\n"
            ));
        }
    }
    xml.push_str("  </list>\n");
    xml.push_str("</record>\n");

    util::write_atomic(&cfg_path, xml.as_bytes())?;

    // Enable FEA TV stadium backdrop in the installed skin if present
    let mut state = State::load(&ctx.dirs);
    if let Some(user_dir) = crate::status::ensure_user_dir(ctx, &mut state) {
        let cities_ready = crate::graphics_packs::has_ready_city_pack(&user_dir);
        sync_skin_media_modes(&crate::plan::skin_dir(&user_dir), true, cities_ready, &mut state);
        let _ = state.save(&ctx.dirs);
    }

    ctx.log(format!(
        "Configured FEA TV stadiums in {}: {} clubs mapped from {} image(s)",
        folder.display(),
        plan.club_maps.len(),
        plan.images
    ));
    ctx.progress(Step::Finishing, "", 100.0, false);

    Ok(StadiumReport {
        path: folder.to_path_buf(),
        images: plan.images,
        mapped_clubs: plan.club_maps.len(),
    })
}

/// Restores `config.xml.hollyman-backup` (or removes our generated `config.xml`).
pub fn undo(ctx: &Context<'_>, folder: &Path) -> Result<StadiumUndoReport> {
    let cfg_path = folder.join(CONFIG);
    let bak_path = folder.join(CONFIG_BACKUP);
    let mut restored_backup = false;

    if bak_path.is_file() {
        fs::copy(&bak_path, &cfg_path)
            .ctx(|| format!("Could not restore {}", cfg_path.display()))?;
        let _ = fs::remove_file(&bak_path);
        restored_backup = true;
    } else if cfg_path.is_file() {
        let content = fs::read_to_string(&cfg_path).unwrap_or_default();
        if content.contains(MARKER) {
            fs::remove_file(&cfg_path)
                .ctx(|| format!("Could not remove {}", cfg_path.display()))?;
        }
    }

    let _ = fs::remove_file(folder.join(FALLBACK_FILE));
    ctx.log(format!("Undid FEA TV stadium config in {}", folder.display()));
    let mut state = State::load(&ctx.dirs);
    if let Some(user_dir) = crate::status::ensure_user_dir(ctx, &mut state) {
        let any_ready = status(ctx)
            .folders
            .iter()
            .any(|f| f.state == StadiumState::Ready);
        sync_skin_tv_stadium_mode(&crate::plan::skin_dir(&user_dir), any_ready, &mut state);
        let _ = state.save(&ctx.dirs);
    }
    Ok(StadiumUndoReport {
        path: folder.to_path_buf(),
        restored_backup,
    })
}

/// Writes `styles/hm-tv-stadium-mode.uss` inside the installed skin so live
/// stadium and city photos render only when their respective packs are configured
/// (preventing FM27's procedural 3D kit fallback on PCs missing either pack),
/// and updates its recorded SHA-256 in `state` so Companion never flags the skin as Modified.
pub fn sync_skin_media_modes(
    skin_dir: &Path,
    stadiums_enabled: bool,
    cities_enabled: bool,
    state: &mut State,
) {
    let path = skin_dir.join("styles").join("hm-tv-stadium-mode.uss");
    if !path.is_file() {
        return;
    }
    let stad_display = if stadiums_enabled { "flex" } else { "none" };
    let city_display = if cities_enabled { "flex" } else { "none" };
    let body = format!(
        "/* Managed automatically by Hollyman Skin Companion */\n.hm-fea-tv-stadium-wrap {{\n  display: {stad_display};\n}}\n\n.hm-club-city-photo-wrap {{\n  display: {city_display};\n}}\n"
    );
    let bytes = body.as_bytes();
    // Rewriting an identical file on every status refresh is pointless; only
    // write when the toggle really changes.
    if fs::read(&path).ok().as_deref() == Some(bytes) {
        return;
    }
    if util::write_atomic(&path, bytes).is_ok() {
        crate::variants::update_recorded_hash(
            state,
            "styles/hm-tv-stadium-mode.uss",
            &util::sha256_bytes(bytes),
        );
    }
}

pub fn sync_skin_tv_stadium_mode(skin_dir: &Path, enabled: bool, state: &mut State) {
    let cities_enabled = state
        .user_dir
        .as_deref()
        .is_some_and(crate::graphics_packs::has_ready_city_pack);
    sync_skin_media_modes(skin_dir, enabled, cities_enabled, state);
}

/// Automatically configures all detected stadium pack folders under `<user_dir>/graphics`
/// during skin install/update and syncs `styles/hm-tv-stadium-mode.uss`.
pub fn auto_configure_and_sync_skin(
    ctx: &Context<'_>,
    user_dir: &Path,
    skin_dir: &Path,
    state: &mut State,
) {
    // Only the winning pack is configured. Setting every pack up — the old
    // behaviour — made them all write `graphics/pictures/team/<id>/kits/hmstadium`
    // for the same clubs, and FM27 then showed the photo of whichever folder it
    // happened to read last, so the stadium belonged to the wrong club.
    let candidates = collect_candidates(user_dir);
    let mut any_ready = false;
    if let Some(owner_idx) = pick_owner(&candidates) {
        let (cand, info) = &candidates[owner_idx];
        let needs_setup = info.state == StadiumState::NeedsSetup
            || (info.state == StadiumState::Ready && !cand.join(FALLBACK_FILE).is_file());
        if needs_setup {
            match setup(ctx, cand) {
                Ok(_) => any_ready = true,
                Err(error) => ctx.log(format!("Could not configure {}: {error}", cand.display())),
            }
        } else if info.state == StadiumState::Ready {
            any_ready = true;
        }
    }
    enforce_single_owner(ctx, user_dir);
    // The city flag must come from the folder this run was given, not from
    // `state.user_dir`, which can still be empty on a fresh install and would
    // silently switch the city card back off.
    let cities_enabled = crate::graphics_packs::has_ready_city_pack(user_dir);
    sync_skin_media_modes(skin_dir, any_ready, cities_enabled, state);
}

/// Automatically configures `<user_dir>/graphics/Stadium` during skin install
/// when the folder already exists and needs setup.
pub fn auto_configure_default(ctx: &Context<'_>, user_dir: &Path) {
    let mut state = State::load(&ctx.dirs);
    auto_configure_and_sync_skin(ctx, user_dir, &crate::plan::skin_dir(user_dir), &mut state);
    let _ = state.save(&ctx.dirs);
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
    fn maps_stadium_id_filenames_via_fm27_db() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("Stadium");
        fs::create_dir_all(&dir).unwrap();
        // RAMS Park (70023831 -> Galatasaray 1871), Sinigaglia (1188 -> Como 1123),
        // Cairo International (103037 -> both Al-Ahly 106756 & Zamalek 106755)
        fs::write(dir.join("stadium_70023831.jpg"), b"fake").unwrap();
        fs::write(dir.join("stadium_1188.jpg"), b"fake").unwrap();
        fs::write(dir.join("stadium_103037.jpg"), b"fake").unwrap();

        let ctx = test_ctx(tmp.path());
        let before = inspect(&dir, true);
        assert_eq!(before.state, StadiumState::NeedsSetup);
        assert!(before.mapped_clubs >= 4);

        let report = setup(&ctx, &dir).unwrap();
        assert_eq!(report.images, 3);
        assert!(report.mapped_clubs >= 4);

        let xml = fs::read_to_string(dir.join(CONFIG)).unwrap();
        assert!(xml.contains(r#"from="stadium_70023831" to="graphics/pictures/team/1871/kits/hmstadium""#));
        assert!(xml.contains(r#"from="stadium_1188" to="graphics/pictures/team/1123/kits/hmstadium""#));
        assert!(xml.contains(r#"from="stadium_103037" to="graphics/pictures/team/106756/kits/hmstadium""#));
        assert!(xml.contains(r#"from="stadium_103037" to="graphics/pictures/team/106755/kits/hmstadium""#));

        let after = inspect(&dir, true);
        assert_eq!(after.state, StadiumState::Ready);
        assert!(after.can_undo);

        let undone = undo(&ctx, &dir).unwrap();
        assert!(!undone.restored_backup);
        assert!(!dir.join(CONFIG).exists());
    }

    #[test]
    fn maps_sortitoutsi_club_background_pack_and_preserves_original_config() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("backgrounds");
        fs::create_dir_all(dir.join("clubs")).unwrap();
        fs::write(dir.join("clubs").join("1870.jpg"), b"fake").unwrap();
        let orig_xml = "<record>\n  <list id=\"maps\">\n    <record from=\"clubs/1870\" to=\"graphics/pictures/team/1870/background\"/>\n  </list>\n</record>\n";
        fs::write(dir.join(CONFIG), orig_xml).unwrap();

        let ctx = test_ctx(tmp.path());
        let report = setup(&ctx, &dir).unwrap();
        assert_eq!(report.mapped_clubs, 1);

        let xml = fs::read_to_string(dir.join(CONFIG)).unwrap();
        assert!(xml.contains(r#"to="graphics/pictures/team/1870/background""#));
        assert!(xml.contains(r#"from="clubs/hmstad_1870" to="graphics/pictures/team/1870/kits/hmstadium""#));
        assert!(dir.join("clubs").join("hmstad_1870.jpg").is_file());
        assert!(dir.join(CONFIG_BACKUP).is_file());

        let undone = undo(&ctx, &dir).unwrap();
        assert!(undone.restored_backup);
        assert_eq!(fs::read_to_string(dir.join(CONFIG)).unwrap(), orig_xml);
    }

    #[test]
    fn re_running_setup_keeps_the_images_it_renamed() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("Stadium");
        fs::create_dir_all(&dir).unwrap();
        // Bare numeric name: renamed to `hmstad_<id>` by the first run.
        fs::write(dir.join("70023831.jpg"), b"fake").unwrap();

        let ctx = test_ctx(tmp.path());
        let first = setup(&ctx, &dir).unwrap();
        assert!(first.mapped_clubs >= 1);
        assert!(dir.join("hmstad_70023831.jpg").is_file());

        // The second run used to drop the club: `hmstad_70023831` matched
        // neither the `stadium_` prefix nor a bare number.
        let second = setup(&ctx, &dir).unwrap();
        assert_eq!(second.mapped_clubs, first.mapped_clubs);

        let xml = fs::read_to_string(dir.join(CONFIG)).unwrap();
        assert!(xml.contains(r#"from="hmstad_70023831" to="graphics/pictures/team/1871/kits/hmstadium""#));
        assert_eq!(inspect(&dir, true).state, StadiumState::Ready);
    }

    #[test]
    fn images_added_after_a_run_are_matched_again() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("Stadium");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("stadium_70023831.jpg"), b"fake").unwrap();

        let ctx = test_ctx(tmp.path());
        setup(&ctx, &dir).unwrap();
        assert_eq!(inspect(&dir, true).state, StadiumState::Ready);

        // Counting the fallback records used to make this stay Ready forever.
        fs::write(dir.join("stadium_1188.jpg"), b"fake").unwrap();
        assert_eq!(inspect(&dir, true).state, StadiumState::NeedsSetup);

        let rep = setup(&ctx, &dir).unwrap();
        assert!(rep.mapped_clubs > 1);
        assert_eq!(inspect(&dir, true).state, StadiumState::Ready);
    }

    #[test]
    fn a_config_pointing_at_a_deleted_image_is_matched_again() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("Stadium");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("stadium_70023831.jpg"), b"fake").unwrap();
        fs::write(dir.join("stadium_1188.jpg"), b"fake").unwrap();

        let ctx = test_ctx(tmp.path());
        setup(&ctx, &dir).unwrap();
        assert_eq!(inspect(&dir, true).state, StadiumState::Ready);

        fs::remove_file(dir.join("stadium_1188.jpg")).unwrap();
        assert_eq!(inspect(&dir, true).state, StadiumState::NeedsSetup);

        setup(&ctx, &dir).unwrap();
        assert_eq!(inspect(&dir, true).state, StadiumState::Ready);
        let xml = fs::read_to_string(dir.join(CONFIG)).unwrap();
        assert!(!xml.contains(r#"from="stadium_1188""#));
    }

    #[test]
    fn a_second_stadium_pack_does_not_steal_the_club_photos() {
        let tmp = tempfile::tempdir().unwrap();
        let user = tmp.path().join("user");
        let big = user.join("graphics").join("Stadium");
        let other = user.join("graphics").join("Stadiums");
        fs::create_dir_all(&big).unwrap();
        fs::create_dir_all(&other).unwrap();
        fs::write(big.join("stadium_70023831.jpg"), b"fake").unwrap();
        fs::write(big.join("stadium_1188.jpg"), b"fake").unwrap();
        fs::write(other.join("stadium_1189.jpg"), b"fake").unwrap();

        let ctx = test_ctx(tmp.path());
        setup(&ctx, &big).unwrap();
        setup(&ctx, &other).unwrap();
        assert!(fs::read_to_string(other.join(CONFIG)).unwrap().contains("/kits/hmstadium"));

        enforce_single_owner(&ctx, &user);

        assert!(fs::read_to_string(big.join(CONFIG)).unwrap().contains("/kits/hmstadium"));
        assert!(!fs::read_to_string(other.join(CONFIG)).unwrap().contains("/kits/hmstadium"));
        assert!(other.join(CONFIG_BACKUP).is_file());
    }

    #[test]
    fn a_stadium_prefixed_club_id_is_still_matched() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("Stadium");
        fs::create_dir_all(&dir).unwrap();
        let db = stadium_db();
        let club = *db
            .all_clubs
            .iter()
            .find(|c| !db.stad_to_clubs.contains_key(c))
            .unwrap();
        fs::write(dir.join(format!("stadium_{club}.jpg")), b"fake").unwrap();

        let plan = plan_folder(&dir);
        assert!(plan.club_maps.contains_key(&club));
        assert_eq!(plan.unmapped, 0);
    }

    #[test]
    fn an_image_with_no_recognised_id_is_counted_as_unmapped() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("Stadium");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("some random name.jpg"), b"fake").unwrap();

        let plan = plan_folder(&dir);
        assert_eq!(plan.images, 1);
        assert_eq!(plan.unmapped, 1);
    }

    #[test]
    fn a_folder_inside_another_pack_counts_as_the_same_pack() {
        assert!(overlaps(
            Path::new("C:/graphics/Stadium"),
            Path::new("c:/graphics/stadium/sub pack")
        ));
        // `Stadium` and `Stadiums` are different packs, not a parent and child.
        assert!(!overlaps(
            Path::new("C:/graphics/Stadium"),
            Path::new("C:/graphics/Stadiums")
        ));
    }

    #[test]
    fn the_pack_covering_more_clubs_outranks_a_ready_tiny_one() {
        let make = |state, images, mapped, is_default| StadiumFolder {
            path: PathBuf::from("C:/graphics/x"),
            state,
            images,
            mapped_clubs: mapped,
            can_undo: false,
            is_default,
        };
        // A 4-image folder with an old config.xml is Ready; the real pack that
        // merely needs a re-run must still win.
        let tiny = make(StadiumState::Ready, 4, 4, false);
        let big = make(StadiumState::NeedsSetup, 7915, 11341, true);
        assert!(rank(&big) > rank(&tiny));
    }
}
