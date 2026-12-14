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
    for (rel, path) in &images {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if let Some(sid_str) = stem.strip_prefix("stadium_") {
            if let Ok(stad_uid) = sid_str.parse::<u32>() {
                if let Some(clubs) = db.stad_to_clubs.get(&stad_uid) {
                    for &c_uid in clubs {
                        club_maps.entry(c_uid).or_insert_with(|| rel.clone());
                    }
                }
            }
        } else if let Ok(num_id) = stem.parse::<u32>() {
            // Decide whether a bare numeric filename is a Stadium UID or Club UID:
            // If parent path explicitly says "club" or "team", treat as Club UID;
            // otherwise if it exists as a stadium UID in FM27 DB, translate via stad_to_clubs,
            // else fall back to Club UID.
            let lower_rel = rel.to_ascii_lowercase();
            let is_club_dir = lower_rel.contains("club/")
                || lower_rel.contains("clubs/")
                || lower_rel.contains("team/")
                || lower_rel.contains("teams/");
            if is_club_dir {
                club_maps.entry(num_id).or_insert_with(|| rel.clone());
            } else if let Some(clubs) = db.stad_to_clubs.get(&num_id) {
                for &c_uid in clubs {
                    club_maps.entry(c_uid).or_insert_with(|| rel.clone());
                }
            } else {
                club_maps.entry(num_id).or_insert_with(|| rel.clone());
            }
        }
    }

    PlanResult {
        images: images.len(),
        club_maps,
        preserved_records,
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
        // Count how many hmstadium mappings are currently written; if close to planned, ready!
        let existing_count = cfg_text.matches("/kits/hmstadium").count();
        if existing_count >= plan.club_maps.len() {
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

/// Discovers stadium pack folders under the user's `graphics` folder.
pub fn status(ctx: &Context<'_>) -> StadiumStatus {
    let state = State::load(&ctx.dirs);
    let Some(user_dir) = state.user_dir else {
        return StadiumStatus {
            default_dir: None,
            folders: Vec::new(),
        };
    };
    let default = default_dir(&user_dir);
    let mut folders = Vec::new();
    let mut seen: Vec<PathBuf> = Vec::new();

    for (cand, is_default) in discover_candidate_dirs(&user_dir) {
        let already = seen.iter().any(|s| {
            s.eq_ignore_ascii_case(&cand) || cand.starts_with(s) || s.starts_with(&cand)
        });
        if already {
            continue;
        }
        let info = inspect(&cand, is_default);
        if is_default || info.mapped_clubs > 0 {
            seen.push(cand);
            folders.push(info);
        }
    }

    StadiumStatus {
        default_dir: Some(default),
        folders,
    }
}

trait PathEqIgnoreCase {
    fn eq_ignore_ascii_case(&self, other: &Path) -> bool;
}

impl PathEqIgnoreCase for PathBuf {
    fn eq_ignore_ascii_case(&self, other: &Path) -> bool {
        self.to_string_lossy().eq_ignore_ascii_case(&other.to_string_lossy())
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
            "No stadium images could be matched to FM27 clubs in {}.",
            folder.display()
        )));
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
    if let Some(user_dir) = state.user_dir.clone() {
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
    if let Some(user_dir) = state.user_dir.clone() {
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
    let mut any_ready = false;
    let mut seen: Vec<PathBuf> = Vec::new();
    for (cand, is_default) in discover_candidate_dirs(user_dir) {
        if !cand.is_dir() {
            continue;
        }
        let already = seen.iter().any(|s| {
            s.eq_ignore_ascii_case(&cand) || cand.starts_with(s) || s.starts_with(&cand)
        });
        if already {
            continue;
        }
        let info = inspect(&cand, is_default);
        if info.state == StadiumState::NeedsSetup
            || (info.state == StadiumState::Ready && !cand.join(FALLBACK_FILE).is_file())
        {
            if setup(ctx, &cand).is_ok() {
                any_ready = true;
                seen.push(cand);
            }
        } else if info.state == StadiumState::Ready {
            any_ready = true;
            seen.push(cand);
        }
    }
    sync_skin_tv_stadium_mode(skin_dir, any_ready, state);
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
}
