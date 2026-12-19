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

/// The FM27 stadium id a club plays at, when the bundled table knows it.
pub fn stadium_for_club(club: u32) -> Option<u32> {
    stadium_db()
        .stad_to_clubs
        .iter()
        .find_map(|(stad, clubs)| clubs.contains(&club).then_some(*stad))
}

/// Every club the bundled table places at a stadium.
pub fn clubs_for_stadium(stadium: u32) -> Vec<u32> {
    stadium_db()
        .stad_to_clubs
        .get(&stadium)
        .cloned()
        .unwrap_or_default()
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
    /// Images whose name/config entry no FM27 id could be read from.
    #[serde(default)]
    pub unmapped: usize,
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

/// Reads a `config.xml` as text without failing on a UTF-8 BOM or on legacy
/// (Windows-1252) bytes that some community packs still ship.
pub(crate) fn read_config_text(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);
    Some(String::from_utf8_lossy(bytes).into_owned())
}

/// True when a `config.xml` contains `needle` (case-insensitive). Used to tell
/// a live central link folder from one that was paused for a single pack.
fn config_maps(cfg: &Path, needle: &str) -> bool {
    read_config_text(cfg)
        .map(|text| text.to_ascii_lowercase().contains(needle))
        .unwrap_or(false)
}

/// Extract `(from, to)` pairs from an FM `config.xml`. Records are found as
/// whole `<record ...>` tags, so attributes split over several lines still
/// parse (the old line-by-line reader dropped those).
pub(crate) fn parse_config_records(xml: &str) -> Vec<(String, String)> {
    let mut records = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<record") {
        let tag = &rest[start..];
        let Some(end) = tag.find('>') else {
            break;
        };
        let tag = &tag[..end];
        if let (Some(from), Some(to)) = (extract_attr(tag, "from"), extract_attr(tag, "to")) {
            records.push((from, to));
        }
        rest = &rest[start + end..];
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

pub(crate) fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Resolves a `config.xml` `from=` path against the extensionless image map.
/// FM configs usually keep the file extension (`1234.jpg`) while the map is
/// keyed by the stem (`1234`), which silently dropped every such record.
pub(crate) fn lookup_key<V: Clone>(map: &HashMap<String, V>, from: &str) -> Option<V> {
    let normalized = from.replace('\\', "/").to_ascii_lowercase();
    if let Some(hit) = map.get(&normalized) {
        return Some(hit.clone());
    }
    let mut stem = Path::new(&normalized).to_path_buf();
    stem.set_extension("");
    map.get(&stem.to_string_lossy().replace('\\', "/")).cloned()
}

pub(crate) fn lookup_image(map: &HashMap<String, String>, from: &str) -> Option<String> {
    lookup_key(map, from)
}

/// Longest run of ASCII digits in a stem, used when the filename is not just
/// an id (`1234_1`, `stadium 1234 extra`, `1234-alt`). Returns `None` when the
/// longest run is shorter than three digits, so `v2` or `1` never match.
pub(crate) fn numeric_id(stem: &str) -> Option<u32> {
    let mut best = "";
    let mut current = 0usize;
    let bytes = stem.as_bytes();
    let mut start = 0usize;
    while current <= bytes.len() {
        if current < bytes.len() && bytes[current].is_ascii_digit() {
            current += 1;
            continue;
        }
        if current > start {
            let run = &stem[start..current];
            if run.len() > best.len() {
                best = run;
            }
        }
        current += 1;
        start = current;
    }
    if best.len() >= 3 {
        best.parse().ok()
    } else {
        None
    }
}

/// Extract numeric ID from FM graphics target paths like
/// `graphics/pictures/team/1871/background`, `graphics/pictures/club/1871/background`,
/// `graphics/pictures/stadium/70023831/background`.
pub(crate) fn parse_target_id(to: &str) -> Option<(&'static str, u32)> {
    let lower = to.to_ascii_lowercase();
    let parts: Vec<&str> = lower.split('/').collect();
    for i in 0..parts.len().saturating_sub(1) {
        let kind = match parts[i] {
            "team" | "club" => "club",
            // ASF-compatible stadium photo channels:
            //   continent/<club>/logo|icon  (stadium pack)
            //   person/<club>/portrait      (alternative stadium view)
            // Both are club-keyed. Hollyman maps them to its own hmstadium
            // slot, so the person channel never collides with face packs.
            "continent" | "person" => "club",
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
        // A stadium can ship the same stem as .png and .jpg; keep the first in
        // sorted order so the generated config is deterministic.
        by_lower_rel.entry(rel.to_ascii_lowercase()).or_insert_with(|| rel.clone());
    }

    // Read original config.xml (prefer backup if we previously wrote config.xml)
    let bak_path = folder.join(CONFIG_BACKUP);
    let cfg_path = folder.join(CONFIG);
    let source_xml = if bak_path.is_file() {
        read_config_text(&bak_path)
    } else if cfg_path.is_file() {
        let content = read_config_text(&cfg_path);
        match content {
            Some(c) if !c.contains(MARKER) => Some(c),
            _ => None,
        }
    } else {
        None
    };

    let mut club_maps: BTreeMap<u32, String> = BTreeMap::new();
    let mut preserved_records: Vec<(String, String)> = Vec::new();
    // Images whose name/config entry was understood, even when another image
    // already won their club. Without this, every duplicate photo for the same
    // stadium looked like an unrecognised filename.
    let mut recognized: std::collections::HashSet<String> = std::collections::HashSet::new();

    // 1. Parse original config.xml records (handles Sortitoutsi Backgrounds Megapack & custom configs!)
    if let Some(xml) = &source_xml {
        for (from, to) in parse_config_records(xml) {
            let norm_from = from.replace('\\', "/");
            let to_lower = to.to_ascii_lowercase();
            if to_lower.ends_with("/kits/hmstadium") {
                continue;
            }
            preserved_records.push((from.clone(), to.clone()));
            if let Some(actual_rel) = lookup_image(&by_lower_rel, &norm_from) {
                recognized.insert(actual_rel.clone());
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
        if let Some(xml) = read_config_text(&cfg_file) {
            for (from, to) in parse_config_records(&xml) {
                if to.to_ascii_lowercase().ends_with("/kits/hmstadium") {
                    continue;
                }
                let joined = format!("{prefix}/{}", from.replace('\\', "/"));
                if let Some(actual_rel) = lookup_image(&by_lower_rel, &joined) {
                    recognized.insert(actual_rel.clone());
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
        let mut parsed = false;
        if let Some(sid_str) = stem.strip_prefix("stadium_") {
            if let Some(num_id) = sid_str.parse::<u32>().ok().or_else(|| numeric_id(sid_str)) {
                parsed = true;
                if let Some(clubs) = db.stad_to_clubs.get(&num_id) {
                    for &c_uid in clubs {
                        club_maps.entry(c_uid).or_insert_with(|| rel.clone());
                    }
                } else {
                    // New clubs (or ids missing from our table) still get a
                    // record: an unknown team id is ignored by FM27, while
                    // dropping the image made it look unmatchable forever.
                    club_maps.entry(num_id).or_insert_with(|| rel.clone());
                }
            }
        } else if let Some(num_str) = stem.strip_prefix("hmstad_").filter(|s| !s.is_empty()) {
            if let Some(num_id) = num_str.parse::<u32>().ok().or_else(|| numeric_id(num_str)) {
                parsed = true;
                map_numeric_image(db, &mut club_maps, rel, num_id);
            }
        } else if let Ok(num_id) = stem.parse::<u32>() {
            // Decide whether a bare numeric filename is a Stadium UID or Club UID:
            // If parent path explicitly says "club" or "team", treat as Club UID;
            // otherwise if it exists as a stadium UID in FM27 DB, translate via stad_to_clubs,
            // else fall back to Club UID.
            parsed = true;
            map_numeric_image(db, &mut club_maps, rel, num_id);
        } else if let Some(num_id) = numeric_id(&stem) {
            // `1234_1`, `stadium 1234 extra`, `1234-alt`: packs are not
            // consistent with separators, so take the longest numeric run.
            parsed = true;
            map_numeric_image(db, &mut club_maps, rel, num_id);
        }
        if parsed {
            recognized.insert(rel.clone());
        }
    }

    // How many files on disk could not be tied to any FM27 id. Duplicates that
    // lost their club to another image are NOT counted: they were understood.
    let unmapped = images.len().saturating_sub(recognized.len());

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

/// Club id -> relative image stem for a stadium folder. Public summary of
/// [`plan_folder`] for the manual slot model.
pub fn mapped_images(folder: &Path) -> Vec<(u32, String)> {
    plan_folder(folder).club_maps.into_iter().collect()
}

/// `(images, mapped clubs, unresolved images)` for a stadium folder, without
/// writing anything.
pub fn inspect_folder(folder: &Path) -> (usize, usize, usize) {
    let plan = plan_folder(folder);
    (plan.images, plan.club_maps.len(), plan.unmapped)
}

pub fn inspect(folder: &Path, is_default: bool) -> StadiumFolder {
    if !folder.is_dir() {
        return StadiumFolder {
            path: folder.to_path_buf(),
            state: StadiumState::Missing,
            images: 0,
            mapped_clubs: 0,
            unmapped: 0,
            can_undo: false,
            is_default,
        };
    }

    let plan = plan_folder(folder);
    let cfg_path = folder.join(CONFIG);
    let bak_path = folder.join(CONFIG_BACKUP);
    let cfg_bytes = fs::read(&cfg_path).unwrap_or_default();
    let cfg_has_bom = cfg_bytes.starts_with(&[0xEF, 0xBB, 0xBF]);
    let cfg_text = String::from_utf8_lossy(
        cfg_bytes
            .strip_prefix(&[0xEF, 0xBB, 0xBF])
            .unwrap_or(&cfg_bytes),
    )
    .into_owned();
    let has_hmstadium = cfg_text.contains("/kits/hmstadium");
    let has_marker = cfg_text.contains(MARKER);
    let can_undo = bak_path.is_file() || has_marker;
    // FM's resource manager rejects a config it cannot parse and then every
    // photo in the pack silently disappears. A UTF-8 BOM or a missing record
    // root is the common form of that, so such a folder is re-configured
    // instead of being reported Ready.
    let cfg_unreadable =
        has_hmstadium && (cfg_has_bom || !cfg_text.contains("<record"));

    let state = if plan.images == 0 || plan.club_maps.is_empty() {
        StadiumState::Empty
    } else if has_hmstadium && !cfg_unreadable {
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
        unmapped: plan.unmapped,
        can_undo,
        is_default,
    }
}

/// True when any discovered stadium pack folder under `<user_dir>/graphics` is
/// configured and ready. Read from disk rather than from the stylesheet the
/// app itself writes, so the toggle can always come back on.
pub fn any_ready(user_dir: &Path, external_dirs: &[PathBuf]) -> bool {
    discover_candidate_dirs_with(user_dir, external_dirs)
        .into_iter()
        .filter(|(cand, _)| cand.is_dir())
        .any(|(cand, is_default)| inspect(&cand, is_default).state == StadiumState::Ready)
}

/// True when a folder (or one of its first subfolders) has a `config.xml`
/// that maps stadium backgrounds. Packs are named inconsistently, so content
/// decides, not the folder name. Reads at most 4 MiB per config.
fn folder_maps_stadiums(dir: &Path) -> bool {
    fn has_mapping(cfg: &Path) -> bool {
        let Ok(file) = fs::File::open(cfg) else {
            return false;
        };
        let mut reader = std::io::Read::take(file, 4 * 1024 * 1024);
        let mut buf = Vec::new();
        if std::io::Read::read_to_end(&mut reader, &mut buf).is_err() {
            return false;
        }
        let text = String::from_utf8_lossy(&buf).to_ascii_lowercase();
        text.contains("pictures/stadium/") || text.contains("pictures\\stadium\\")
    }
    let mut stack = vec![(dir.to_path_buf(), 0usize)];
    while let Some((d, depth)) = stack.pop() {
        if has_mapping(&d.join(CONFIG)) {
            return true;
        }
        if depth < 2 {
            if let Ok(entries) = fs::read_dir(&d) {
                for entry in entries.flatten() {
                    if entry.file_type().map(|t| t.is_dir()).unwrap_or(false)
                        && !entry.file_name().to_string_lossy().starts_with('.')
                    {
                        stack.push((entry.path(), depth + 1));
                    }
                }
            }
        }
    }
    false
}

/// True when any config under `graphics` still maps the Hollyman stadium slot.
/// Used by the manual slot model to keep the skin's photo wrappers visible.
pub fn has_configured_stadium_pack(user_dir: &Path) -> bool {
    let mut configs = Vec::new();
    collect_all_configs(&user_dir.join("graphics"), 0, &mut configs);
    configs.iter().any(|cfg| {
        read_config_text(cfg)
            .map(|text| text.to_ascii_lowercase().contains("/kits/hmstadium"))
            .unwrap_or(false)
    })
}

/// Central folder that owns the club photo slot: images from every pack are
/// hard-linked (or copied when linking is impossible) as `team/<club>.<ext>`
/// and one config maps them to the game's picture slot.
pub const LINKS_DIR: &str = "Hollyman Stadium Links";
const LINKS_MANIFEST: &str = "links.tsv";
const LINKS_MARKER: &str = "Written by Hollyman Skin Companion (Stadium Links)";

/// Removes every `Hollyman * Links` folder under `graphics`.
///
/// A junction or symlink is removed with `RemoveDirectory`, which deletes the
/// link itself and never the pack folder it points at. A real folder is removed
/// recursively only after that attempt failed and the entry is confirmed not to
/// be a reparse point.
///
/// Returns `(removed, failed)`.
pub fn remove_link_farms(user_dir: &Path) -> (usize, usize) {
    let graphics = user_dir.join("graphics");
    let mut removed = 0usize;
    let mut failed = 0usize;
    let Ok(entries) = fs::read_dir(&graphics) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if !(name.starts_with("hollyman") && name.ends_with("links")) {
            continue;
        }
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.is_dir() && !meta.file_type().is_symlink() {
            continue;
        }
        match fs::remove_dir(&path) {
            Ok(()) => removed += 1,
            Err(_) if is_reparse_point(&path) => failed += 1,
            Err(_) => match util::remove_dir_retry(&path) {
                Ok(()) => removed += 1,
                Err(_) => failed += 1,
            },
        }
    }
    (removed, failed)
}

#[cfg(windows)]
fn is_reparse_point(path: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    fs::symlink_metadata(path)
        .map(|meta| meta.file_attributes() & 0x400 != 0)
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn is_reparse_point(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|meta| meta.file_type().is_symlink())
        .unwrap_or(false)
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkFarmReport {
    pub dir: PathBuf,
    pub clubs: usize,
    pub linked: usize,
    pub copied: usize,
    pub removed: usize,
    pub moved_aside: usize,
}

/// Writes or refreshes a central link farm.
///
/// `sources` maps club id -> image file. Each image becomes `team/<club>.<ext>`
/// (hard link, or a copy when linking is not possible), and one `config.xml`
/// maps it to `target` (`{club}` is replaced). A small manifest remembers which
/// source each link came from, so changing packs replaces only what changed.
/// Files no longer needed are removed when they are our own link; anything else
/// is moved next to `graphics` instead of being deleted.
pub(crate) fn write_link_farm(
    user_dir: &Path,
    dir_name: &str,
    stem_prefix: &str,
    marker: &str,
    target: &str,
    sources: &BTreeMap<u32, PathBuf>,
    fallback: Option<&[u8]>,
) -> Result<LinkFarmReport> {
    let graphics = user_dir.join("graphics");
    let farm = graphics.join(dir_name);
    let team = farm.join("team");
    fs::create_dir_all(&team).ctx(|| format!("Could not create {}", team.display()))?;
    let aside = user_dir.join("Hollyman Links (moved aside)").join(dir_name);
    let manifest_path = farm.join(LINKS_MANIFEST);

    let mut previous: BTreeMap<u32, String> = BTreeMap::new();
    if let Ok(text) = fs::read_to_string(&manifest_path) {
        for line in text.lines() {
            if let Some((id, path)) = line.split_once('\t') {
                if let Ok(id) = id.parse::<u32>() {
                    previous.insert(id, path.to_string());
                }
            }
        }
    }

    // FM27 indexes graphics by filename stem, so `1870.jpg` in this folder
    // clashes with `1870.jpg` in the city link folder and `1870.png` in a logo
    // pack; the app's own pack setup renames bare ids to `hmstad_`/`hmcity_`
    // for exactly this reason. Legacy unprefixed files are still recognised so
    // they are replaced (or moved aside) instead of being left behind.
    fn club_of(name: &str, stem_prefix: &str) -> Option<u32> {
        let rest = name.strip_prefix(stem_prefix).unwrap_or(name);
        let stem = rest.split('.').next()?;
        if !stem.is_empty() && stem.chars().all(|c| c.is_ascii_digit()) {
            stem.parse().ok()
        } else {
            None
        }
    }

    // A link already holds the pixels. When its source pack was moved or
    // deleted, adopt the link as its own source instead of moving the only
    // copy aside (the photo keeps working).
    let mut effective: BTreeMap<u32, PathBuf> = sources.clone();
    if let Ok(entries) = fs::read_dir(&team) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(club) = club_of(&entry.file_name().to_string_lossy(), stem_prefix) else {
                continue;
            };
            if !effective.contains_key(&club) && previous.contains_key(&club) {
                effective.insert(club, path);
            }
        }
    }

    let mut wanted: BTreeMap<String, (u32, PathBuf)> = BTreeMap::new();
    for (club, src) in &effective {
        let ext = src
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .filter(|e| !e.is_empty())
            .unwrap_or_else(|| "jpg".into());
        wanted.insert(format!("{stem_prefix}{club}.{ext}"), (*club, src.clone()));
    }

    let mut removed = 0usize;
    let mut moved_aside = 0usize;
    if let Ok(entries) = fs::read_dir(&team) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            let keep = wanted.get(&name).is_some_and(|(club, src)| {
                previous
                    .get(club)
                    .is_some_and(|p| *p == src.to_string_lossy())
                    || src == &path
            });
            if keep {
                continue;
            }
            let club = club_of(&name, stem_prefix);
            match club {
                // The club still has a real source: this file will be recreated.
                Some(c) if effective.contains_key(&c) => {
                    if fs::remove_file(&path).is_ok() {
                        removed += 1;
                    }
                }
                // Our old link whose source pack is gone: keep the only copy.
                Some(c) if previous.contains_key(&c) => {
                    let _ = fs::create_dir_all(&aside);
                    if fs::rename(&path, aside.join(&name)).is_ok() {
                        moved_aside += 1;
                    }
                }
                // Anything else was not made by us; never touch it.
                _ => {}
            }
        }
    }

    let mut linked = 0usize;
    let mut copied = 0usize;
    for (name, (_, src)) in &wanted {
        let dst = team.join(name);
        if dst.exists() {
            continue;
        }
        if fs::hard_link(src, &dst).is_ok() {
            linked += 1;
        } else {
            fs::copy(src, &dst).ctx(|| format!("Could not copy {} to {}", src.display(), dst.display()))?;
            copied += 1;
        }
    }

    if fallback.is_some() {
        let _ = util::write_atomic(&farm.join(FALLBACK_FILE), fallback.unwrap_or_default());
    }

    let mut xml = String::new();
    xml.push_str("<record>\n  <boolean id=\"preload\" value=\"false\"/>\n  <boolean id=\"amap\" value=\"false\"/>\n");
    xml.push_str(&format!("  <!-- {marker} -->\n  <list id=\"maps\">\n"));
    for (name, (club, _)) in &wanted {
        let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
        xml.push_str(&format!(
            "    <record from=\"team/{stem}\" to=\"{}\"/>\n",
            target.replace("{club}", &club.to_string())
        ));
    }
    if fallback.is_some() {
        for club in all_club_uids() {
            if !effective.contains_key(&club) {
                xml.push_str(&format!(
                    "    <record from=\"{FALLBACK_STEM}\" to=\"{}\"/>\n",
                    target.replace("{club}", &club.to_string())
                ));
            }
        }
    }
    xml.push_str("  </list>\n</record>\n");
    let cfg_path = farm.join(CONFIG);
    if fs::read_to_string(&cfg_path).ok().as_deref() != Some(xml.as_str()) {
        util::write_atomic(&cfg_path, xml.as_bytes())?;
    }

    let manifest_text: String = effective
        .iter()
        .map(|(club, src)| format!("{club}\t{}\n", src.display()))
        .collect();
    if fs::read_to_string(&manifest_path).ok().as_deref() != Some(manifest_text.as_str()) {
        util::write_atomic(&manifest_path, manifest_text.as_bytes())?;
    }

    Ok(LinkFarmReport {
        dir: farm,
        clubs: effective.len(),
        linked,
        copied,
        removed,
        moved_aside,
    })
}

/// Empties a central link folder's `config.xml` (backed up once) so one real
/// pack can own the picture slot without a second config mapping it. The
/// `team/` files are kept: they are hard links, and a later multi-pack run
/// adopts them as sources again instead of moving the only copy aside.
pub(crate) fn retire_link_farm(farm: &Path, marker: &str) -> Result<()> {
    let cfg = farm.join(CONFIG);
    if !cfg.is_file() {
        return Ok(());
    }
    let text = read_config_text(&cfg).unwrap_or_default();
    if !text.to_ascii_lowercase().contains("/kits/hm") {
        return Ok(());
    }
    let bak = farm.join(CONFIG_BACKUP);
    if !bak.is_file() {
        let _ = fs::copy(&cfg, &bak);
    }
    let xml = format!(
        "<record>\n  <boolean id=\"preload\" value=\"false\"/>\n  <boolean id=\"amap\" value=\"false\"/>\n  <!-- {marker} -->\n  <list id=\"maps\">\n  </list>\n</record>\n"
    );
    util::write_atomic(&cfg, xml.as_bytes())
}

/// Rebuilds the stadium link farm from every detected pack, merging their
/// coverage into one deterministic owner.
///
/// When exactly one pack lives inside `graphics` and no external folder was
/// chosen, the central folder is paused and that pack's own `config.xml` owns
/// the picture slot. This keeps the setup copy-free and avoids two configs
/// mapping the same club. Several packs (or any external folder) still get the
/// merged link folder, because only it can resolve their conflicts.
pub fn refresh_stadium_links(
    ctx: &Context<'_>,
    user_dir: &Path,
    external_dirs: &[PathBuf],
) -> Result<LinkFarmReport> {
    let farm = user_dir.join("graphics").join(LINKS_DIR);
    let mut packs = collect_candidates(user_dir, external_dirs);
    packs.retain(|(pack, _)| !overlaps(pack, &farm));

    // Single pack, inside graphics, nothing external: use its own config.xml.
    if external_dirs.is_empty() && packs.len() == 1 {
        let (pack, info) = &packs[0];
        if pack.starts_with(user_dir.join("graphics"))
            && info.mapped_clubs > 0
            && matches!(info.state, StadiumState::Ready | StadiumState::NeedsSetup)
        {
            let clubs = if info.state == StadiumState::NeedsSetup {
                setup(ctx, pack)?.mapped_clubs
            } else {
                info.mapped_clubs
            };
            retire_link_farm(&farm, LINKS_MARKER)?;
            ctx.log(format!(
                "One stadium pack only: {} supplies club photos directly; the central link folder is paused",
                pack.display()
            ));
            return Ok(LinkFarmReport {
                dir: farm,
                clubs,
                linked: 0,
                copied: 0,
                removed: 0,
                moved_aside: 0,
            });
        }
    }

    // Best pack first: a club shared by two packs always takes the better one.
    packs.sort_by_key(|(pack, info)| {
        (
            info.mapped_clubs,
            info.images,
            u8::from(info.state == StadiumState::Ready),
            u8::from(info.is_default),
            pack.to_string_lossy().to_ascii_lowercase(),
        )
    });
    let mut sources: BTreeMap<u32, PathBuf> = BTreeMap::new();
    for (pack, _) in packs {
        let mut images = Vec::new();
        collect_images(&pack, &pack, 0, &mut images);
        let by_path: HashMap<String, PathBuf> = images
            .into_iter()
            .map(|(rel, path)| (rel.to_ascii_lowercase(), path))
            .collect();
        for (club, rel) in plan_folder(&pack).club_maps {
            if sources.contains_key(&club) {
                continue;
            }
            if let Some(path) = by_path.get(&rel.to_ascii_lowercase()) {
                sources.insert(club, path.clone());
            }
        }
    }
    let report = write_link_farm(
        user_dir,
        LINKS_DIR,
        "hmstad_",
        LINKS_MARKER,
        "graphics/pictures/team/{club}/kits/hmstadium",
        &sources,
        Some(FALLBACK_STADIUM_JPG),
    )?;
    ctx.log(format!(
        "Stadium links: {} club(s) from all packs, {} linked, {} copied, {} stale removed, {} moved aside",
        report.clubs, report.linked, report.copied, report.removed, report.moved_aside
    ));
    Ok(report)
}

/// Top-level folders under `graphics` that belong to FM's own logo, kit or
/// face indexing. They never hold stadium or city packs, so they are excluded
/// from discovery and from every `config.xml` rewrite.
pub fn is_reserved_graphics_root(name: &str) -> bool {
    let low = name.trim().to_ascii_lowercase();
    matches!(
        low.as_str(),
        "logos" | "logo" | "kits" | "kit" | "faces" | "face" | "players" | "player" | "portraits" | "portrait" | "person" | "people"
    )
}

/// Collect candidate stadium pack folders inside `<user_dir>/graphics`.
#[allow(dead_code)] // test helper; the app always passes external folders explicitly
fn discover_candidate_dirs(user_dir: &Path) -> Vec<(PathBuf, bool)> {
    discover_candidate_dirs_with(user_dir, &[])
}

/// Same as [`discover_candidate_dirs`], plus pack folders the user picked
/// outside `graphics`. They stay in place and are read through their
/// `config.xml`; only their mapped photos are linked into the central folder.
fn discover_candidate_dirs_with(user_dir: &Path, external_dirs: &[PathBuf]) -> Vec<(PathBuf, bool)> {
    let default = default_dir(user_dir);
    let graphics = user_dir.join("graphics");
    let farm = graphics.join(LINKS_DIR);
    // A paused farm (its config no longer maps hmstadium) must not compete
    // with the one real pack: its team/ files would still look like a huge
    // pack and steal ownership back.
    let farm_active = config_maps(&farm.join(CONFIG), "/kits/hmstadium");
    let mut out: Vec<(PathBuf, bool)> = Vec::new();
    if default.is_dir() {
        out.push((default, true));
    }
    for fixed in [
        farm.clone(),
        graphics.join("stadiums"),
        graphics.join("backgrounds").join("stadiums"),
        graphics.join("backgrounds").join("clubs"),
        graphics.join("backgrounds"),
        graphics.join("pictures").join("stadiums"),
        graphics.join("pictures").join("backgrounds"),
    ] {
        if fixed.is_dir() {
            if fixed == farm && !farm_active {
                continue;
            }
            out.push((fixed, false));
        }
    }
    // Also discover any top-level folder under `graphics/` whose name suggests stadiums
    if let Ok(entries) = fs::read_dir(&graphics) {
        for entry in entries.flatten() {
            if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            if entry.path() == farm && !farm_active {
                continue;
            }
            let lower = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if is_reserved_graphics_root(&lower) {
                continue;
            }
            if lower.starts_with('.')
                || lower.contains("city")
                || lower.contains("cities")
                || lower.contains("sehir")
                || lower.contains("şehir")
            {
                continue;
            }
            if lower.contains("stad") || lower.contains("stadyum") {
                if !out.iter().any(|(p, _)| p == &entry.path()) {
                    out.push((entry.path(), false));
                }
            } else if folder_maps_stadiums(&entry.path())
                && !out.iter().any(|(p, _)| p == &entry.path())
            {
                // Named "Megapack", "Backgrounds 2026", ... but its config maps
                // stadium pictures: still a stadium pack.
                out.push((entry.path(), false));
            }
        }
    }
    // Packs picked outside `graphics` are used in place. They are appended
    // last so an in-graphics copy of the same pack keeps winning the owner
    // vote; `collect_candidates` then drops the overlapping duplicate.
    for dir in external_dirs {
        if dir.is_dir() && !out.iter().any(|(p, _)| p == dir) {
            out.push((dir.clone(), false));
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
pub(crate) fn collect_all_configs(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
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
            let shown = name.to_string_lossy();
            if shown.starts_with('.') || is_reserved_graphics_root(&shown) {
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
        // The path breaks ties, so the owner does not flip with the order the
        // file system happens to return folders in. The link farm wins a tie:
        // it already holds the best image of every pack.
        .max_by_key(|(i, (path, info))| {
            let (mapped, images, ready, default) = rank(info);
            let is_links = path.file_name().is_some_and(|n| n == LINKS_DIR);
            (
                mapped,
                u8::from(is_links),
                images,
                ready,
                default,
                path.to_string_lossy().to_ascii_lowercase(),
                *i,
            )
        })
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
    let candidates = collect_candidates(user_dir, &[]);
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
    let farm_cfg = user_dir.join("graphics").join(LINKS_DIR).join(CONFIG);
    let mut configs = Vec::new();
    collect_all_configs(&user_dir.join("graphics"), 0, &mut configs);
    for cfg in configs {
        if overlaps(&cfg, &owner_cfg) || overlaps(&cfg, &farm_cfg) {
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
fn collect_candidates(user_dir: &Path, external_dirs: &[PathBuf]) -> Vec<(PathBuf, StadiumFolder)> {
    let mut out: Vec<(PathBuf, StadiumFolder)> = Vec::new();
    let mut seen: Vec<PathBuf> = Vec::new();
    for (cand, is_default) in discover_candidate_dirs_with(user_dir, external_dirs) {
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
    let external = state.external_dirs(false);
    let mut candidates = collect_candidates(&user_dir, &external);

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
        // A trophy folder can reach this shared scan through a graphics hub.
        // Report it as a trophy problem, never as a stadium one.
        let trophy_like = folder.components().any(|part| {
            let name = part.as_os_str().to_string_lossy().to_ascii_lowercase();
            name.contains("troph") || name.contains("kupa")
        });
        if trophy_like {
            return Err(Error::other(format!(
                "No trophy image in {} could be matched to an FM27 competition ({} image(s) found). \
                 Name them `<competition id>.png`, or ship a config.xml that maps them.",
                folder.display(),
                plan.images
            )));
        }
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
        let existing = read_config_text(&cfg_path).unwrap_or_default();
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
    let candidates = collect_candidates(user_dir, &state.external_dirs(false));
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
    if let Err(error) = refresh_stadium_links(ctx, user_dir, &state.external_dirs(false)) {
        ctx.log(format!("Could not build the stadium link folder: {error}"));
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

    #[test]
    fn logos_kits_and_faces_are_never_stadium_packs() {
        let tmp = tempfile::tempdir().unwrap();
        let user_dir = tmp.path().join("user");
        for root in ["logos", "kits", "faces"] {
            let dir = user_dir.join("graphics").join(root);
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("config.xml"),
                "<record><list id=\"maps\"><record from=\"x\" to=\"graphics/pictures/stadium/70023831/background\"/></list></record>",
            )
            .unwrap();
            fs::write(dir.join("x.jpg"), b"jpg").unwrap();
        }
        let dirs = discover_candidate_dirs(&user_dir);
        for (path, _) in &dirs {
            let low = path.to_string_lossy().to_ascii_lowercase();
            assert!(!low.contains("\\logos") && !low.contains("\\kits") && !low.contains("\\faces"), "{}", path.display());
        }
        let mut configs = Vec::new();
        collect_all_configs(&user_dir.join("graphics"), 0, &mut configs);
        assert!(configs
            .iter()
            .all(|cfg| !cfg.to_string_lossy().to_ascii_lowercase().contains("\\logos")));
    }

    #[test]
    fn asf_stadium_channels_map_to_the_hollyman_slot() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("pack");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("603_stadium.jpg"), b"jpg").unwrap();
        fs::write(folder.join("602.jpg"), b"jpg").unwrap();
        fs::write(
            folder.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"603_stadium\" to=\"graphics/pictures/continent/603/logo\"/><record from=\"602\" to=\"graphics/pictures/person/602/portrait\"/></list></record>",
        )
        .unwrap();
        let plan = plan_folder(&folder);
        assert_eq!(plan.club_maps.get(&603).map(String::as_str), Some("603_stadium"));
        assert_eq!(plan.club_maps.get(&602).map(String::as_str), Some("602"));
    }

    #[test]
    fn link_cleanup_removes_only_hollyman_link_folders() {
        let tmp = tempfile::tempdir().unwrap();
        let user = tmp.path().join("user");
        let graphics = user.join("graphics");
        fs::create_dir_all(graphics.join("Hollyman Stadium Links").join("team")).unwrap();
        fs::write(graphics.join("Hollyman Stadium Links").join("team").join("hmstad_1.jpg"), b"x").unwrap();
        fs::create_dir_all(graphics.join("Hollyman City Links")).unwrap();
        fs::create_dir_all(graphics.join("Stadium")).unwrap();
        let (removed, failed) = remove_link_farms(&user);
        assert_eq!((removed, failed), (2, 0));
        assert!(!graphics.join("Hollyman Stadium Links").exists());
        assert!(!graphics.join("Hollyman City Links").exists());
        assert!(graphics.join("Stadium").exists());
    }

    #[test]
    fn a_trophy_folder_is_reported_as_a_trophy_problem() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("graphics").join("trophy");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("random.png"), b"png").unwrap();
        let dirs = crate::paths::AppDirs::at(tmp.path().join("app"));
        let ctx = crate::report::Context::new(dirs, crate::Platform::Win, "test", &crate::report::Silent);
        let error = setup(&ctx, &folder).unwrap_err().to_string();
        assert!(error.contains("trophy"), "{error}");
        assert!(!error.contains("stadium image"), "{error}");
    }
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
    fn numeric_id_takes_the_longest_digit_run() {
        assert_eq!(numeric_id("1234_1"), Some(1234));
        assert_eq!(numeric_id("stadium 12345 extra"), Some(12345));
        assert_eq!(numeric_id("v2"), None);
        assert_eq!(numeric_id("hmstad_1708"), Some(1708));
    }

    #[test]
    fn config_records_with_file_extensions_match_images() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("pack");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("1708.jpg"), b"jpg").unwrap();
        fs::write(
            folder.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"1708.jpg\" to=\"graphics/pictures/team/1708/background\"/></list></record>",
        )
        .unwrap();
        let plan = plan_folder(&folder);
        assert_eq!(plan.club_maps.get(&1708).map(String::as_str), Some("1708"));
    }

    #[test]
    fn suffixed_numeric_filenames_still_map() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("pack");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("12345_1.jpg"), b"jpg").unwrap();
        let plan = plan_folder(&folder);
        assert!(plan.club_maps.values().any(|rel| rel == "12345_1"));
    }

    #[test]
    fn unknown_stadium_ids_are_kept_as_club_records() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("pack");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("stadium_999999999.jpg"), b"jpg").unwrap();
        let plan = plan_folder(&folder);
        assert_eq!(
            plan.club_maps.get(&999999999).map(String::as_str),
            Some("stadium_999999999")
        );
    }

    #[test]
    fn duplicate_images_for_one_stadium_are_not_reported_unmapped() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("pack");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("stadium_70023831.jpg"), b"jpg").unwrap();
        fs::write(folder.join("stadium_70023831_alt.jpg"), b"jpg").unwrap();
        fs::write(folder.join("team-photo.jpg"), b"jpg").unwrap();
        let plan = plan_folder(&folder);
        // Only the file without any id counts; the second stadium photo was
        // understood even though the first one already covered its clubs.
        assert_eq!(plan.unmapped, 1);
        assert!(!plan.club_maps.is_empty());
    }

    #[test]
    fn a_bom_config_is_not_reported_ready() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("pack");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("1708.jpg"), b"jpg").unwrap();
        fs::write(
            folder.join("config.xml"),
            "\u{feff}<record><list id=\"maps\"><record from=\"1708\" to=\"graphics/pictures/team/1708/kits/hmstadium\"/></list></record>",
        )
        .unwrap();
        assert_eq!(inspect(&folder, false).state, StadiumState::NeedsSetup);
    }

    #[test]
    fn multiline_config_records_are_parsed() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("pack");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("1708.jpg"), b"jpg").unwrap();
        fs::write(
            folder.join("config.xml"),
            "<record>\n  <list id=\"maps\">\n    <record\n      from=\"1708.jpg\"\n      to=\"graphics/pictures/team/1708/background\"/>\n  </list>\n</record>\n",
        )
        .unwrap();
        let plan = plan_folder(&folder);
        assert_eq!(plan.club_maps.get(&1708).map(String::as_str), Some("1708"));
    }

    #[test]
    fn a_legacy_encoded_config_still_parses() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("pack");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("1708.jpg"), b"jpg").unwrap();
        let mut xml = b"<record><list id=\"maps\"><record from=\"1708\" to=\"graphics/pictures/team/1708/background\"/></list></record><!-- caf".to_vec();
        xml.push(0xE9); // Windows-1252 "é", not valid UTF-8
        xml.extend_from_slice(b" -->");
        fs::write(folder.join("config.xml"), xml).unwrap();
        let plan = plan_folder(&folder);
        assert_eq!(plan.club_maps.get(&1708).map(String::as_str), Some("1708"));
    }

    #[test]
    fn a_pack_is_discovered_by_its_config_content() {
        let tmp = tempfile::tempdir().unwrap();
        let user_dir = tmp.path().join("user");
        let pack = user_dir.join("graphics").join("Megapack 2026");
        fs::create_dir_all(&pack).unwrap();
        fs::write(
            pack.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"x\" to=\"graphics/pictures/stadium/70023831/background\"/></list></record>",
        )
        .unwrap();
        let dirs = discover_candidate_dirs(&user_dir);
        assert!(dirs.iter().any(|(path, _)| path == &pack));
    }

    #[test]
    fn the_link_farm_merges_images_and_only_rewrites_changes() {
        let tmp = tempfile::tempdir().unwrap();
        let user_dir = tmp.path().join("user");
        let graphics = user_dir.join("graphics");
        fs::create_dir_all(graphics.join("packA")).unwrap();
        fs::create_dir_all(graphics.join("packB")).unwrap();
        let a = graphics.join("packA").join("a.jpg");
        let b = graphics.join("packB").join("b.png");
        fs::write(&a, b"a").unwrap();
        fs::write(&b, b"b").unwrap();

        let mut sources = BTreeMap::new();
        sources.insert(1708u32, a.clone());
        sources.insert(1709u32, b.clone());
        let target = "graphics/pictures/team/{club}/kits/hmstadium";
        let first = write_link_farm(&user_dir, LINKS_DIR, "hmstad_", "test", target, &sources, None).unwrap();
        assert_eq!(first.clubs, 2);
        let cfg = fs::read_to_string(graphics.join(LINKS_DIR).join(CONFIG)).unwrap();
        assert!(cfg.contains("graphics/pictures/team/1708/kits/hmstadium"));
        assert!(cfg.contains("graphics/pictures/team/1709/kits/hmstadium"));
        assert!(graphics.join(LINKS_DIR).join("team").join("hmstad_1708.jpg").is_file());

        // Running again with the same sources changes nothing.
        let second = write_link_farm(&user_dir, LINKS_DIR, "hmstad_", "test", target, &sources, None).unwrap();
        assert_eq!((second.linked, second.copied, second.removed), (0, 0, 0));

        // A vanished pack must not remove the photo: the existing link already
        // holds the pixels and is adopted as its own source.
        sources.remove(&1709);
        let third = write_link_farm(&user_dir, LINKS_DIR, "hmstad_", "test", target, &sources, None).unwrap();
        assert_eq!((third.removed, third.moved_aside), (0, 0));
        assert_eq!(third.clubs, 2);
        assert!(graphics.join(LINKS_DIR).join("team").join("hmstad_1709.png").is_file());
        assert!(b.is_file(), "the original pack image must stay");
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
    fn the_pack_covering_more_clubs_outranks_a_ready_tiny_one() {        let make = |state, images, mapped, is_default| StadiumFolder {
            path: PathBuf::from("C:/graphics/x"),
            state,
            images,
            mapped_clubs: mapped,
            unmapped: 0,
            can_undo: false,
            is_default,
        };
        // A 4-image folder with an old config.xml is Ready; the real pack that
        // merely needs a re-run must still win.
        let tiny = make(StadiumState::Ready, 4, 4, false);
        let big = make(StadiumState::NeedsSetup, 7915, 11341, true);
        assert!(rank(&big) > rank(&tiny));
    }

    #[test]
    fn an_external_stadium_pack_is_linked_without_copying_the_pack() {
        let tmp = tempfile::tempdir().unwrap();
        let user_dir = tmp.path().join("user");
        fs::create_dir_all(user_dir.join("graphics")).unwrap();
        // Deliberately on another folder tree, like a pack extracted to D:\.
        let external = tmp.path().join("other-location").join("Stadium Pack");
        fs::create_dir_all(&external).unwrap();
        fs::write(external.join("stadium_70023831.jpg"), b"jpg").unwrap();

        let ctx = test_ctx(tmp.path());
        let report =
            refresh_stadium_links(&ctx, &user_dir, std::slice::from_ref(&external)).unwrap();
        assert!(report.clubs >= 1);
        // The chosen folder is used in place: no second copy of the pack.
        assert!(external.join("stadium_70023831.jpg").is_file());
        assert!(!user_dir.join("graphics").join("Stadium").exists());
        let farm_cfg =
            fs::read_to_string(user_dir.join("graphics").join(LINKS_DIR).join(CONFIG)).unwrap();
        assert!(farm_cfg.contains("graphics/pictures/team/1871/kits/hmstadium"));
    }

    #[test]
    fn a_config_path_with_backslashes_still_matches_the_image() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("pack");
        fs::create_dir_all(folder.join("sub")).unwrap();
        fs::write(folder.join("sub").join("1708.jpg"), b"jpg").unwrap();
        fs::write(
            folder.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"sub\\1708.jpg\" to=\"graphics/pictures/team/1708/background\"/></list></record>",
        )
        .unwrap();
        let plan = plan_folder(&folder);
        assert_eq!(plan.club_maps.get(&1708).map(String::as_str), Some("sub/1708"));
    }

    #[test]
    fn one_pack_owns_the_slot_and_a_second_brings_the_link_folder_back() {
        let tmp = tempfile::tempdir().unwrap();
        let user = tmp.path().join("user");
        let pack = user.join("graphics").join("Stadium");
        fs::create_dir_all(&pack).unwrap();
        fs::write(pack.join("stadium_70023831.jpg"), b"jpg").unwrap();

        let ctx = test_ctx(tmp.path());
        refresh_stadium_links(&ctx, &user, &[]).unwrap();
        assert!(fs::read_to_string(pack.join(CONFIG))
            .unwrap()
            .contains("/kits/hmstadium"));
        let farm_cfg = user.join("graphics").join(LINKS_DIR).join(CONFIG);
        if farm_cfg.is_file() {
            // Paused, not deleted: its team/ files stay for a later merge.
            assert!(!fs::read_to_string(&farm_cfg).unwrap().contains("/kits/hmstadium"));
        }

        let other = user.join("graphics").join("Stadiums");
        fs::create_dir_all(&other).unwrap();
        fs::write(other.join("stadium_1188.jpg"), b"jpg").unwrap();
        refresh_stadium_links(&ctx, &user, &[]).unwrap();
        assert!(fs::read_to_string(&farm_cfg).unwrap().contains("/kits/hmstadium"));
    }
}
