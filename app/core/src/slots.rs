//! Manual graphics slots.
//!
//! The Companion never scans `graphics` on its own. Each of the four slots
//! (stadium background, stadium inside, city, trophy) is opened only when the
//! user picks a folder or a `config.xml`.
//!
//! Stadium and city output is staged in an external link root under
//! `%LocalAppData%\HollymanSkin\<version>\links\...`, never inside the FM
//! `graphics` tree. FM27 only loads configs from its own graphics folder, so
//! such a slot is reported with `fallback = true` and never silently `Ready`.
//! An isolated config copy is also written to the skin's `_links` folder.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::report::Context;
use crate::state::State;
use crate::{graphics_packs, plan, process, stadiums, status as game_status, trophies, util};

/// Versioned owner of the external link roots.
pub const LINK_VERSION: &str = "2.0.0-alpha.18";

const SLOT_MARKER: &str = "Written by Hollyman Skin Companion (manual graphics slot)";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SlotKind {
    StadiumBg,
    StadiumIn,
    City,
    Trophy,
}

impl SlotKind {
    pub const ALL: [SlotKind; 4] = [SlotKind::StadiumBg, SlotKind::StadiumIn, SlotKind::City, SlotKind::Trophy];

    pub fn key(self) -> &'static str {
        match self {
            SlotKind::StadiumBg => "stadiumBg",
            SlotKind::StadiumIn => "stadiumIn",
            SlotKind::City => "city",
            SlotKind::Trophy => "trophy",
        }
    }

    fn link_dir(self) -> Option<&'static str> {
        match self {
            SlotKind::StadiumBg | SlotKind::StadiumIn => Some("stadium"),
            SlotKind::City => Some("city"),
            SlotKind::Trophy => None,
        }
    }

    fn image_prefix(self) -> &'static str {
        match self {
            SlotKind::StadiumBg => "hmstadbg_",
            SlotKind::StadiumIn => "hmstadin_",
            SlotKind::City => "hmcity_",
            SlotKind::Trophy => "hmtrophy_",
        }
    }

    fn targets(self) -> &'static [&'static str] {
        match self {
            SlotKind::StadiumBg => &[
                "graphics/pictures/team/{club}/kits/hmstadium",
                "graphics/pictures/club/{club}/background",
            ],
            SlotKind::StadiumIn => &[
                "graphics/pictures/team/{club}/kits/hmstadiumin",
                "graphics/pictures/stadium/{stadium}/background",
            ],
            SlotKind::City => &["graphics/pictures/team/{club}/kits/hmcity"],
            SlotKind::Trophy => &[],
        }
    }

    fn owns_target(self, to: &str) -> bool {
        let lower = to.to_ascii_lowercase();
        match self {
            SlotKind::StadiumBg => {
                (lower.contains("/kits/hmstadium") && !lower.contains("/kits/hmstadiumin"))
                    || (lower.contains("/pictures/club/") && lower.ends_with("/background"))
            }
            SlotKind::StadiumIn => {
                lower.contains("/kits/hmstadiumin")
                    || (lower.contains("/pictures/stadium/") && lower.ends_with("/background"))
            }
            SlotKind::City => lower.contains("/kits/hmcity"),
            SlotKind::Trophy => false,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GraphicsSlots {
    pub stadium_bg: Option<PathBuf>,
    pub stadium_in: Option<PathBuf>,
    pub city: Option<PathBuf>,
    pub trophy: Option<PathBuf>,
    /// Optional original config used only when no `config.xml.hollyman-backup`
    /// exists. Never read from `links\*\restored`.
    pub recovery: GraphicsRecovery,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GraphicsRecovery {
    pub stadium_bg: Option<PathBuf>,
    pub stadium_in: Option<PathBuf>,
    pub city: Option<PathBuf>,
    pub trophy: Option<PathBuf>,
}

impl GraphicsRecovery {
    pub fn get(&self, kind: SlotKind) -> Option<&PathBuf> {
        match kind {
            SlotKind::StadiumBg => self.stadium_bg.as_ref(),
            SlotKind::StadiumIn => self.stadium_in.as_ref(),
            SlotKind::City => self.city.as_ref(),
            SlotKind::Trophy => self.trophy.as_ref(),
        }
    }

    pub fn set(&mut self, kind: SlotKind, path: Option<PathBuf>) {
        match kind {
            SlotKind::StadiumBg => self.stadium_bg = path,
            SlotKind::StadiumIn => self.stadium_in = path,
            SlotKind::City => self.city = path,
            SlotKind::Trophy => self.trophy = path,
        }
    }
}

impl GraphicsSlots {
    pub fn get(&self, kind: SlotKind) -> Option<&PathBuf> {
        match kind {
            SlotKind::StadiumBg => self.stadium_bg.as_ref(),
            SlotKind::StadiumIn => self.stadium_in.as_ref(),
            SlotKind::City => self.city.as_ref(),
            SlotKind::Trophy => self.trophy.as_ref(),
        }
    }

    pub fn set(&mut self, kind: SlotKind, path: Option<PathBuf>) {
        match kind {
            SlotKind::StadiumBg => self.stadium_bg = path,
            SlotKind::StadiumIn => self.stadium_in = path,
            SlotKind::City => self.city = path,
            SlotKind::Trophy => self.trophy = path,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SlotState {
    Empty,
    Ready,
    Warning,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotStatus {
    pub kind: SlotKind,
    pub path: Option<PathBuf>,
    pub pack_root: Option<PathBuf>,
    pub config_path: Option<PathBuf>,
    pub recovery_config_path: Option<PathBuf>,
    pub link_root: Option<PathBuf>,
    pub skin_fallback_root: Option<PathBuf>,
    /// False when the output sits outside FM's graphics tree.
    pub engine_readable: bool,
    pub fallback: bool,
    pub images: usize,
    pub mapped: usize,
    pub unresolved: usize,
    pub conflicting: usize,
    /// Stadium ids that could not be resolved to a club while counting conflicts.
    pub conflict_unresolved: usize,
    /// Native `pictures/club|stadium/<id>/background` records kept as information.
    pub native_backgrounds: usize,
    pub duplicate_stadium_config: bool,
    pub state: SlotState,
    pub message: Option<String>,
    pub warnings: Vec<String>,
}

/// External link root, outside the FM user folder.
pub fn external_link_root(kind: SlotKind) -> Option<PathBuf> {
    kind.link_dir().map(|dir| {
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("HollymanSkin")
            .join(LINK_VERSION)
            .join("links")
            .join(dir)
    })
}

/// Isolated copy inside the skin folder.
pub fn skin_link_root(user_dir: &Path, kind: SlotKind) -> Option<PathBuf> {
    kind.link_dir()
        .map(|dir| plan::skin_dir(user_dir).join("_links").join(dir))
}

fn is_old_links_dir(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    low.starts_with("hollyman") && low.ends_with("links")
}

fn validate_selection(user_dir: &Path, folder: &Path) -> Result<()> {
    for part in folder.components() {
        let name = part.as_os_str().to_string_lossy();
        if is_old_links_dir(&name) {
            return Err(Error::other(format!(
                "{} is an old Hollyman link folder. Choose your original photo pack instead.",
                folder.display()
            )));
        }
    }
    let graphics = user_dir.join("graphics");
    if let Ok(rel) = folder.strip_prefix(&graphics) {
        if let Some(first) = rel.components().next() {
            let name = first.as_os_str().to_string_lossy();
            if stadiums::is_reserved_graphics_root(&name) {
                return Err(Error::other(format!(
                    "{} is a logo/kit/face folder. Stadium and city slots only accept their own photo packs.",
                    folder.display()
                )));
            }
        }
    }
    Ok(())
}

/// Canonical config path: real file, `\\?\` prefix removed, `/` separators.
fn canonical_config(path: &Path) -> Result<PathBuf> {
    let file = if path.is_dir() { path.join("config.xml") } else { path.to_path_buf() };
    let canon = fs::canonicalize(&file).map_err(|source| Error::Io {
        context: format!("Could not resolve {}", file.display()),
        source,
    })?;
    let text = canon.to_string_lossy().replace('\\', "/");
    let text = text.strip_prefix("//?/").unwrap_or(&text).to_string();
    Ok(PathBuf::from(text))
}

/// Windows paths compare case-insensitively.
fn same_config(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy())
}

fn other_stadium_kind(kind: SlotKind) -> Option<SlotKind> {
    match kind {
        SlotKind::StadiumBg => Some(SlotKind::StadiumIn),
        SlotKind::StadiumIn => Some(SlotKind::StadiumBg),
        _ => None,
    }
}

/// True when both stadium slots point at the same canonical config.xml.
fn duplicate_stadium_config(state: &State, kind: SlotKind) -> bool {
    let Some(other_kind) = other_stadium_kind(kind) else { return false };
    let (Some(a), Some(b)) = (state.graphics_slots.get(kind), state.graphics_slots.get(other_kind)) else {
        return false;
    };
    match (canonical_config(&a.join("config.xml")), canonical_config(&b.join("config.xml"))) {
        (Ok(a), Ok(b)) => same_config(&a, &b),
        _ => false,
    }
}

fn normalize_picked(picked: &Path) -> Result<PathBuf> {
    if picked.is_dir() {
        return Ok(picked.to_path_buf());
    }
    if picked.is_file() && picked.file_name().is_some_and(|n| n.eq_ignore_ascii_case("config.xml")) {
        return picked
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| Error::other(format!("{} has no parent folder.", picked.display())));
    }
    Err(Error::other(format!(
        "Choose a folder or a config.xml, not {}.",
        picked.display()
    )))
}

/// Config-only entry used by the stadium and city slot cards. The selected
/// file must exist and be named config.xml (case-insensitive); its parent is
/// the pack root.
fn normalize_config(config_path: &Path) -> Result<PathBuf> {
    if !config_path.is_file() {
        return Err(Error::other(format!(
            "{} does not exist or is not a file.",
            config_path.display()
        )));
    }
    if !config_path
        .file_name()
        .is_some_and(|name| name.to_string_lossy().eq_ignore_ascii_case("config.xml"))
    {
        return Err(Error::other(format!(
            "{} is not a config.xml.",
            config_path.display()
        )));
    }
    config_path
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| Error::other(format!("{} has no parent folder.", config_path.display())))
}

fn game_running(ctx: &Context<'_>, state: &State) -> bool {
    // Tests must be deterministic whatever the person is playing on the same
    // machine; the guard itself is exercised by the app at runtime.
    #[cfg(test)]
    {
        let _ = (ctx, state);
        return false;
    }
    #[cfg(not(test))]
    {
        let mut probe = state.clone();
        let (game, _, _) = game_status::resolve_folders(ctx, &mut probe);
        game.is_some_and(|game| process::game_running(&game.root))
    }
}

fn index_files(folder: &Path) -> BTreeMap<String, PathBuf> {
    let mut out = BTreeMap::new();
    let mut stack = vec![(folder.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        if depth > 8 {
            continue;
        }
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push((path, depth + 1));
            } else if let Ok(rel) = path.strip_prefix(folder) {
                let mut stem = rel.to_path_buf();
                stem.set_extension("");
                out.insert(
                    stem.to_string_lossy().replace('\\', "/").to_ascii_lowercase(),
                    path,
                );
            }
        }
    }
    out
}

fn inspect_slot(user_dir: &Path, state: &State, kind: SlotKind) -> SlotStatus {
    let path = state.graphics_slots.get(kind).cloned();
    let mut out = SlotStatus {
        kind,
        path: path.clone(),
        pack_root: path.clone(),
        config_path: path.as_ref().map(|p| p.join("config.xml")),
        recovery_config_path: state.graphics_slots.recovery.get(kind).cloned(),
        link_root: external_link_root(kind),
        skin_fallback_root: skin_link_root(user_dir, kind),
        engine_readable: kind == SlotKind::Trophy,
        fallback: kind != SlotKind::Trophy,
        images: 0,
        mapped: 0,
        unresolved: 0,
        conflicting: 0,
        conflict_unresolved: 0,
        native_backgrounds: 0,
        duplicate_stadium_config: false,
        state: SlotState::Empty,
        message: None,
        warnings: Vec::new(),
    };
    let Some(path) = path else {
        return out;
    };
    if !path.is_dir() {
        out.state = SlotState::Warning;
        out.message = Some("The selected folder no longer exists.".to_string());
        return out;
    }
    match kind {
        SlotKind::StadiumBg | SlotKind::StadiumIn => {
            let (images, mapped, unresolved) = stadiums::inspect_folder(&path);
            out.images = images;
            out.mapped = mapped;
            out.unresolved = unresolved;
        }
        SlotKind::City => {
            let (images, mapped) = graphics_packs::inspect_city_folder(&path);
            out.images = images;
            out.mapped = mapped;
            out.unresolved = images.saturating_sub(mapped);
        }
        SlotKind::Trophy => {
            let (mapped, unresolved) = trophies::inspect_counts(&path);
            out.mapped = mapped;
            out.unresolved = unresolved;
            out.images = mapped + unresolved;
        }
    }
    let (conflicting, conflict_unresolved) = conflicting_packs(user_dir, &path, kind);
    out.conflicting = conflicting;
    out.conflict_unresolved = conflict_unresolved;
    out.native_backgrounds = native_backgrounds(&path);
    out.duplicate_stadium_config = duplicate_stadium_config(state, kind);
    if kind == SlotKind::Trophy {
        out.state = if out.mapped == 0 { SlotState::Warning } else { SlotState::Ready };
        out.message = if out.mapped == 0 {
            Some("No trophy image was found in this folder.".to_string())
        } else if out.unresolved > 0 {
            Some(format!("{} image(s) could not be matched to a competition.", out.unresolved))
        } else {
            None
        };
        out.warnings = out.message.iter().cloned().collect();
        return out;
    }
    // The external link root alone is not a failure: it is a neutral note.
    // Only a real conflict or an empty selection keeps the warning state.
    out.state = if out.mapped == 0 || out.conflicting > 0 || out.duplicate_stadium_config {
        SlotState::Warning
    } else {
        SlotState::Ready
    };
    out.message = Some(if out.duplicate_stadium_config {
        "This config.xml is already selected in the other stadium slot.".to_string()
    } else if out.mapped == 0 {
        "No FM27 id could be matched in this folder.".to_string()
    } else if out.conflicting > 0 {
        format!("conflicting pack(s): {}. Choose a single source.", out.conflicting)
    } else {
        "Intermediate links are kept outside the game folder; keep the pack inside graphics for in-game photos.".to_string()
    });
    out.warnings = out.message.iter().cloned().collect();
    out
}

/// Keeps the skin's stadium/city photo wrappers in step with what FM can
/// actually read from `graphics`.
fn sync_modes(user_dir: &Path, state: &mut State) {
    let stadiums_ready = stadiums::has_configured_stadium_pack(user_dir);
    let cities_ready = graphics_packs::has_ready_city_pack(user_dir);
    stadiums::sync_skin_media_modes(&plan::skin_dir(user_dir), stadiums_ready, cities_ready, state);
}

/// Folder names never scanned for slot configs.
fn is_ignored_slot_dir(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    low.starts_with('.')
        || matches!(
            low.as_str(),
            "recovery" | "snapshot" | "snapshots" | "disabled" | "bak" | "backup" | "backups"
        )
        || stadiums::is_reserved_graphics_root(&low)
}

/// Every config.xml under `root`, up to a bounded depth, skipping backup,
/// recovery, snapshot and disabled folders.
fn collect_slot_configs(root: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 6 {
        return;
    }
    let Ok(entries) = fs::read_dir(root) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else { continue };
        if file_type.is_dir() {
            if is_ignored_slot_dir(&entry.file_name().to_string_lossy()) {
                continue;
            }
            collect_slot_configs(&path, depth + 1, out);
        } else if file_type.is_file()
            && entry.file_name().to_string_lossy().eq_ignore_ascii_case("config.xml")
        {
            out.push(path);
        }
    }
}

/// `to=` normalized for comparison: ASCII lowercase, forward slashes.
fn normalize_target(to: &str) -> String {
    to.to_ascii_lowercase().replace('\\', "/")
}

/// `(resolved club ids, unresolved targets)` for one Hollyman kit channel.
/// Keys are the channel's club ids, so several stadiums for one club count once.
fn conflict_ids(xml: &str, kind: SlotKind) -> (BTreeSet<u32>, usize) {
    let marker = match kind {
        SlotKind::StadiumBg => "hmstadium",
        SlotKind::StadiumIn => "hmstadiumin",
        SlotKind::City => "hmcity",
        SlotKind::Trophy => return (BTreeSet::new(), 0),
    };
    let channel = format!("/kits/{marker}");
    let mut ids = BTreeSet::new();
    let mut unresolved = 0usize;
    for (_, to) in stadiums::parse_config_records(xml) {
        let lower = normalize_target(&to);
        if !lower.contains(&channel) {
            continue;
        }
        if marker == "hmstadium" && lower.contains("/kits/hmstadiumin") {
            continue;
        }
        let parts: Vec<&str> = lower.split('/').collect();
        let mut found = false;
        for i in 0..parts.len().saturating_sub(1) {
            match parts[i] {
                "team" | "club" | "continent" | "person" | "nation" => {
                    if let Ok(id) = parts[i + 1].parse::<u32>() {
                        ids.insert(id);
                        found = true;
                        break;
                    }
                }
                "stadium" => {
                    if let Ok(id) = parts[i + 1].parse::<u32>() {
                        let clubs = stadiums::clubs_for_stadium(id);
                        if clubs.is_empty() {
                            unresolved += 1;
                        } else {
                            ids.extend(clubs);
                        }
                        found = true;
                        break;
                    }
                }
                _ => {}
            }
        }
        if !found {
            unresolved += 1;
        }
    }
    (ids, unresolved)
}

/// Native FM background records in the selected configs. Information only:
/// they never block Ready.
fn native_backgrounds(folder: &Path) -> usize {
    let mut configs = Vec::new();
    collect_slot_configs(folder, 0, &mut configs);
    configs
        .iter()
        .filter_map(|cfg| stadiums::read_config_text(cfg))
        .map(|text| {
            stadiums::parse_config_records(&text)
                .iter()
                .filter(|(_, to)| {
                    let lower = normalize_target(to);
                    (lower.contains("/pictures/club/") || lower.contains("/pictures/stadium/"))
                        && lower.ends_with("/background")
                })
                .count()
        })
        .sum()
}

/// Counts other configs that write the same `(channel, club)` keys into this
/// slot's hm channel. Returns `(conflicting packs, unresolved targets)`.
fn conflicting_packs(user_dir: &Path, selected: &Path, kind: SlotKind) -> (usize, usize) {
    let mut selected_configs = Vec::new();
    collect_slot_configs(selected, 0, &mut selected_configs);
    let mut selected_ids = BTreeSet::new();
    let mut unresolved = 0usize;
    for cfg in &selected_configs {
        if let Some(text) = stadiums::read_config_text(cfg) {
            let (ids, missing) = conflict_ids(&text, kind);
            selected_ids.extend(ids);
            unresolved += missing;
        }
    }
    let mut configs = Vec::new();
    collect_slot_configs(&user_dir.join("graphics"), 0, &mut configs);
    let mut count = 0;
    for cfg in configs {
        if cfg.starts_with(selected) {
            continue;
        }
        let Some(text) = stadiums::read_config_text(&cfg) else { continue };
        let (other, _) = conflict_ids(&text, kind);
        if other.is_empty() {
            continue;
        }
        if selected_ids.is_empty() || other.intersection(&selected_ids).next().is_some() {
            count += 1;
        }
    }
    (count, unresolved)
}

pub fn slots_status(user_dir: &Path, state: &State) -> Vec<SlotStatus> {
    SlotKind::ALL.iter().map(|kind| inspect_slot(user_dir, state, *kind)).collect()
}

/// Applies a user selection to one slot. Nothing is scanned until this runs.
pub fn select(ctx: &Context<'_>, state: &mut State, kind: SlotKind, picked: &Path) -> Result<Vec<SlotStatus>> {
    let user_dir = state.user_dir.clone().ok_or(Error::NoUserDir)?;
    let folder = normalize_picked(picked)?;
    validate_selection(&user_dir, &folder)?;
    if game_running(ctx, state) {
        return Err(Error::GameRunning);
    }

    // Old in-graphics link farms never survive a manual selection.
    let _ = stadiums::remove_link_farms(&user_dir);

    let previous = state.graphics_slots.get(kind).cloned();
    if previous.as_deref() != Some(folder.as_path()) {
        if let Some(old) = previous {
            restore_old(&old, kind);
        }
    }

    match kind {
        SlotKind::StadiumBg | SlotKind::StadiumIn => {
            configure_stadium(ctx, &user_dir, kind, &folder)?;
        }
        SlotKind::City => {
            configure_city(ctx, &user_dir, &folder)?;
        }
        SlotKind::Trophy => {
            trophies::setup(ctx, &folder)?;
        }
    }
    state.graphics_slots.set(kind, Some(folder));
    sync_modes(&user_dir, state);
    state.save(&ctx.dirs)?;
    ctx.log("Remember: in FM27 use Clear Cache -> Reload Skin after changing graphics.");
    Ok(slots_status(&user_dir, state))
}

/// Config-only selection for the stadium and city slot cards. The trophy
/// card keeps its own folder flow.
pub fn select_config(
    ctx: &Context<'_>,
    state: &mut State,
    kind: SlotKind,
    config_path: &Path,
) -> Result<SlotStatus> {
    if kind == SlotKind::Trophy {
        return Err(Error::other(
            "The trophy slot uses its own folder selection.",
        ));
    }
    let user_dir = state.user_dir.clone().ok_or(Error::NoUserDir)?;
    let folder = normalize_config(config_path)?;
    let config = canonical_config(&folder.join("config.xml"))?;
    if let Some(other_kind) = other_stadium_kind(kind) {
        if let Some(other) = state.graphics_slots.get(other_kind) {
            let other_config = canonical_config(&other.join("config.xml"))?;
            if same_config(&config, &other_config) {
                return Err(Error::DuplicateStadiumConfig(config.display().to_string()));
            }
        }
    }
    let folder = config
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| Error::other("Config has no parent folder."))?;
    validate_selection(&user_dir, &folder)?;
    if game_running(ctx, state) {
        return Err(Error::GameRunning);
    }

    let _ = stadiums::remove_link_farms(&user_dir);

    let previous = state.graphics_slots.get(kind).cloned();
    if previous.as_deref() != Some(folder.as_path()) {
        if let Some(old) = previous {
            restore_old(&old, kind);
        }
    }

    match kind {
        SlotKind::StadiumBg | SlotKind::StadiumIn => {
            configure_stadium(ctx, &user_dir, kind, &folder)?;
        }
        SlotKind::City => {
            configure_city(ctx, &user_dir, &folder)?;
        }
        SlotKind::Trophy => unreachable!(),
    }
    state.graphics_slots.set(kind, Some(folder));
    sync_modes(&user_dir, state);
    state.save(&ctx.dirs)?;
    ctx.log("Remember: in FM27 use Clear Cache -> Reload Skin after changing graphics.");
    Ok(inspect_slot(&user_dir, state, kind))
}

/// Stores the optional original config used only when no Hollyman backup
/// exists. It is never written into `graphics` until an uninstall.
pub fn set_recovery_config(
    ctx: &Context<'_>,
    state: &mut State,
    kind: SlotKind,
    picked: &Path,
) -> Result<SlotStatus> {
    let user_dir = state.user_dir.clone().ok_or(Error::NoUserDir)?;
    if !picked.is_file()
        || !picked
            .extension()
            .is_some_and(|ext| ext.to_string_lossy().eq_ignore_ascii_case("xml"))
    {
        return Err(Error::other(format!(
            "Choose an existing XML recovery config, not {}.",
            picked.display()
        )));
    }
    let text = fs::read_to_string(picked).unwrap_or_default();
    if !text.contains("<record") {
        return Err(Error::other(format!("{} has no <record> entries.", picked.display())));
    }
    state.graphics_slots.recovery.set(kind, Some(picked.to_path_buf()));
    state.save(&ctx.dirs)?;
    Ok(inspect_slot(&user_dir, state, kind))
}

/// Forgets a slot and removes its external output.
pub fn clear(ctx: &Context<'_>, state: &mut State, kind: SlotKind) -> Result<Vec<SlotStatus>> {
    let user_dir = state.user_dir.clone().ok_or(Error::NoUserDir)?;
    if game_running(ctx, state) {
        return Err(Error::GameRunning);
    }
    if let Some(old) = state.graphics_slots.get(kind).cloned() {
        match kind {
            SlotKind::Trophy => {
                let _ = trophies::undo(ctx, &old);
            }
            _ => restore_old(&old, kind),
        }
    }
    if let Some(root) = external_link_root(kind) {
        let _ = util::remove_dir_retry(&root);
    }
    if let Some(root) = skin_link_root(&user_dir, kind) {
        let _ = util::remove_dir_retry(&root);
    }
    state.graphics_slots.set(kind, None);
    sync_modes(&user_dir, state);
    state.save(&ctx.dirs)?;
    Ok(slots_status(&user_dir, state))
}

fn restore_old(folder: &Path, kind: SlotKind) {
    if kind == SlotKind::Trophy {
        return;
    }
    let cfg = folder.join("config.xml");
    let bak = folder.join("config.xml.hollyman-backup");
    if bak.is_file() {
        let _ = fs::copy(&bak, &cfg);
        let _ = fs::remove_file(&bak);
    }
}

fn configure_stadium(ctx: &Context<'_>, user_dir: &Path, kind: SlotKind, folder: &Path) -> Result<usize> {
    let items = stadiums::mapped_images(folder);
    if items.is_empty() {
        return Ok(0);
    }
    let index = index_files(folder);
    let mut records: Vec<(String, PathBuf, String)> = Vec::new();
    for (club, image) in &items {
        let Some(src) = index.get(&image.to_ascii_lowercase()) else { continue };
        let stadium = stadiums::stadium_for_club(*club);
        for target in kind.targets() {
            if target.contains("{stadium}") {
                if let Some(stadium) = stadium {
                    records.push((
                        src.file_stem().and_then(|s| s.to_str()).unwrap_or("image").to_string(),
                        src.clone(),
                        target.replace("{club}", &club.to_string()).replace("{stadium}", &stadium.to_string()),
                    ));
                }
            } else {
                records.push((
                    src.file_stem().and_then(|s| s.to_str()).unwrap_or("image").to_string(),
                    src.clone(),
                    target.replace("{club}", &club.to_string()),
                ));
            }
        }
    }
    write_external(ctx, user_dir, kind, &records)?;
    Ok(items.len())
}

fn configure_city(ctx: &Context<'_>, user_dir: &Path, folder: &Path) -> Result<usize> {
    let items = graphics_packs::city_records(folder);
    if items.is_empty() {
        return Ok(0);
    }
    let index = index_files(folder);
    let mut records: Vec<(String, PathBuf, String)> = Vec::new();
    for (club, image) in &items {
        let Some(src) = index.get(&image.to_ascii_lowercase()) else { continue };
        records.push((
            src.file_stem().and_then(|s| s.to_str()).unwrap_or("image").to_string(),
            src.clone(),
            format!("graphics/pictures/team/{club}/kits/hmcity"),
        ));
    }
    write_external(ctx, user_dir, SlotKind::City, &records)?;
    Ok(items.len())
}

/// Stages images in the external link root and writes its isolated config.
fn write_external(
    ctx: &Context<'_>,
    user_dir: &Path,
    kind: SlotKind,
    records: &[(String, PathBuf, String)],
) -> Result<()> {
    let Some(root) = external_link_root(kind) else { return Ok(()) };
    let _ = util::remove_dir_retry(&root);
    let team = root.join("team");
    fs::create_dir_all(&team).map_err(|e| Error::other(format!("Could not create {}: {e}", team.display())))?;

    let mut written: Vec<(String, String)> = Vec::new();
    for (stem, src, target) in records {
        let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("png");
        let club = target
            .split('/')
            .collect::<Vec<_>>()
            .windows(2)
            .find_map(|pair| {
                matches!(pair[0], "team" | "club" | "stadium").then(|| pair[1].to_string())
            })
            .unwrap_or_else(|| stem.clone());
        let name = format!("{}{}.{}", kind.image_prefix(), club, ext);
        let dst = team.join(&name);
        if !dst.exists() {
            if fs::hard_link(src, &dst).is_err() {
                fs::copy(src, &dst)
                    .map_err(|e| Error::other(format!("Could not copy {}: {e}", src.display())))?;
            }
        }
        let from = format!("team/{}", name.trim_end_matches(&format!(".{ext}")));
        written.push((from, target.clone()));
    }
    written.sort();
    written.dedup();

    let config = render_config(&written);
    util::write_atomic(&root.join("config.xml"), config.as_bytes())?;
    if let Some(skin_root) = skin_link_root(user_dir, kind) {
        fs::create_dir_all(&skin_root)
            .map_err(|e| Error::other(format!("Could not create {}: {e}", skin_root.display())))?;
        util::write_atomic(&skin_root.join("config.xml"), config.as_bytes())?;
    }
    ctx.log(format!(
        "Slot {}: {} record(s) staged in {} (external root; FM27 cannot read it directly)",
        kind.key(),
        written.len(),
        root.display()
    ));
    Ok(())
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphicsRestoreReport {
    pub configs_restored: usize,
    pub configs_cleaned: usize,
    pub configs_left_alone: usize,
    pub renames_reverted: usize,
    pub renames_left_alone: usize,
    pub legacy_renames_not_reverted: bool,
    pub hm_channels_added: usize,
    pub hm_channels_unresolved: usize,
    pub mode_repaired: bool,
    pub unresolved_after_restore: Vec<String>,
    pub fallback_files_removed: usize,
    pub errors: Vec<String>,
}

/// Puts every slot's graphics config back before an uninstall.
///
/// A config with a Hollyman marker and a backup is restored from the backup
/// (the backup is first copied to the external archive). Without a backup only
/// our hm* lines are removed. A config whose marker is gone is left alone,
/// because the user may have edited it. Recorded renames are reverted and an
/// orphaned `hm-tv-fallback.jpg` is removed.
pub fn restore_graphics_for_uninstall(
    ctx: &Context<'_>,
    state: &mut State,
) -> Result<GraphicsRestoreReport> {
    restore_graphics_with(ctx, state, None, true)
}

/// `preserve_hm_channels = false` is the explicit "leave no trace" mode: the
/// recovered config is restored without adding Hollyman's hm channels back.
pub fn restore_graphics_for_uninstall_opts(
    ctx: &Context<'_>,
    state: &mut State,
    preserve_hm_channels: bool,
) -> Result<GraphicsRestoreReport> {
    restore_graphics_with(ctx, state, None, preserve_hm_channels)
}

fn restore_graphics_inner(
    ctx: &Context<'_>,
    state: &mut State,
    archive_override: Option<&Path>,
) -> Result<GraphicsRestoreReport> {
    restore_graphics_with(ctx, state, archive_override, true)
}

fn restore_graphics_with(
    ctx: &Context<'_>,
    state: &mut State,
    archive_override: Option<&Path>,
    preserve_hm_channels: bool,
) -> Result<GraphicsRestoreReport> {
    let user_dir = state.user_dir.clone().ok_or(Error::NoUserDir)?;
    if game_running(ctx, state) {
        return Err(Error::GameRunning);
    }
    let has_slots = SlotKind::ALL.iter().any(|kind| state.graphics_slots.get(*kind).is_some());
    if has_slots {
        let root = snapshot_root(archive_override)
            .ok_or_else(|| Error::other("Could not locate a snapshot folder; restore was not started."))?;
        let dir = create_snapshot(ctx, &user_dir, state, &root)?;
        ctx.log(format!("Snapshot written to {}", dir.display()));
    }
    let mut report = GraphicsRestoreReport::default();
    let mut processed: Vec<PathBuf> = Vec::new();
    for kind in SlotKind::ALL {
        let Some(folder) = state.graphics_slots.get(kind).cloned() else {
            continue;
        };
        if !folder.is_dir() {
            state.graphics_slots.set(kind, None);
            continue;
        }
        if processed.iter().any(|path| path == &folder) {
            state.graphics_slots.set(kind, None);
            continue;
        }
        processed.push(folder.clone());
        if kind == SlotKind::Trophy {
            if trophies::has_undo(&folder) {
                match trophies::undo(ctx, &folder) {
                    Ok(_) => report.configs_restored += 1,
                    Err(error) => report.errors.push(format!("{}: {error}", folder.display())),
                }
            } else {
                report.configs_left_alone += 1;
                ctx.log(format!(
                    "Nothing to undo in {} (no Hollyman trophy record).",
                    folder.display()
                ));
            }
            state.graphics_slots.set(kind, None);
            continue;
        }
        let cfg = folder.join("config.xml");
        let bak = folder.join("config.xml.hollyman-backup");
        let text = fs::read_to_string(&cfg).unwrap_or_default();
        let had_rename_log = !rename_entries(&folder).is_empty();
        let has_marker = text.contains(SLOT_MARKER)
            || stadiums::parse_config_records(&text)
                .iter()
                .any(|(_, to)| kind.owns_target(to));
        if !has_marker {
            report.configs_left_alone += 1;
        } else if bak.is_file() {
            let backup = fs::read(&bak).unwrap_or_default();
            let backup_text = String::from_utf8_lossy(&backup).to_string();
            if !backup_text.contains("<record") {
                report.errors.push(format!(
                    "Backup {} is not a readable config; it was kept.",
                    bak.display()
                ));
                remove_orphan_fallback(&user_dir, &folder, &mut report);
                state.graphics_slots.set(kind, None);
                continue;
            }
            if let Err(error) = util::write_atomic(&cfg, &backup) {
                report.errors.push(format!("{}: {error}", cfg.display()));
                remove_orphan_fallback(&user_dir, &folder, &mut report);
                state.graphics_slots.set(kind, None);
                continue;
            }
            let reverted = revert_renames(&folder, Some(&backup_text), &mut report);
            let missing = missing_references(&folder, &backup_text);
            if !missing.is_empty() {
                // Never leave a half-restored folder: put the previous config
                // and the renamed files back, keep the backup for a later pass.
                let _ = util::write_atomic(&cfg, text.as_bytes());
                for (from, to) in &reverted {
                    let from_path = folder.join(from);
                    let to_path = folder.join(to);
                    if from_path.is_file() && !to_path.exists() {
                        let _ = fs::rename(&from_path, &to_path);
                    }
                }
                report.renames_left_alone += reverted.len();
                report.unresolved_after_restore.extend(missing);
                report.errors.push(format!(
                    "Restored config in {} has missing image references; the previous config and names were put back.",
                    folder.display()
                ));
                remove_orphan_fallback(&user_dir, &folder, &mut report);
                state.graphics_slots.set(kind, None);
                continue;
            }
            report.renames_reverted += reverted.len();
            let archive_root = archive_override
                .map(Path::to_path_buf)
                .or_else(|| external_link_root(kind));
            if let Some(root) = archive_root {
                let restored = root.join("restored");
                let _ = fs::create_dir_all(&restored);
                let _ = fs::write(restored.join("config.xml.hollyman-backup"), &backup);
            }
            let _ = fs::remove_file(&bak);
            report.configs_restored += 1;
            if preserve_hm_channels {
                keep_hm_channels(&folder, &mut report);
            }
        } else {
            let mut handled = false;
            if let Some(recovery) = state.graphics_slots.recovery.get(kind).cloned().filter(|p| p.is_file()) {
                let recovery_text = fs::read_to_string(&recovery).unwrap_or_default();
                if recovery_text.contains("<record") {
                    match util::write_atomic(&cfg, recovery_text.as_bytes()) {
                        Ok(()) => {
                            let missing = missing_references(&folder, &recovery_text);
                            if missing.is_empty() {
                                write_recovery_report(kind, &recovery, &recovery_text);
                                report.configs_restored += 1;
                                let reverted = revert_renames(&folder, Some(&recovery_text), &mut report);
                                report.renames_reverted += reverted.len();
                                if preserve_hm_channels {
                                    keep_hm_channels(&folder, &mut report);
                                }
                            } else {
                                let _ = util::write_atomic(&cfg, text.as_bytes());
                                report.unresolved_after_restore.extend(missing);
                                report.errors.push(format!(
                                    "Recovery config for {} has missing image references; the previous config was put back.",
                                    folder.display()
                                ));
                            }
                            handled = true;
                        }
                        Err(error) => report.errors.push(format!("{}: {error}", cfg.display())),
                    }
                }
            }
            if !handled {
                let kept: Vec<(String, String)> = stadiums::parse_config_records(&text)
                    .into_iter()
                    .filter(|(_, to)| !SlotKind::ALL.iter().any(|slot| slot.owns_target(to)))
                    .collect();
                let kept_text = render_plain_config(&kept);
                if kept.is_empty() {
                    match fs::remove_file(&cfg) {
                        Ok(()) => report.configs_cleaned += 1,
                        Err(error) => report.errors.push(format!("{}: {error}", cfg.display())),
                    }
                } else {
                    match util::write_atomic(&cfg, kept_text.as_bytes()) {
                        Ok(()) => report.configs_cleaned += 1,
                        Err(error) => report.errors.push(format!("{}: {error}", cfg.display())),
                    }
                }
                let reverted = revert_renames(&folder, Some(&kept_text), &mut report);
                report.renames_reverted += reverted.len();
                report.unresolved_after_restore.extend(missing_references(&folder, &kept_text));
            }
        }
        remove_orphan_fallback(&user_dir, &folder, &mut report);
        if !had_rename_log && has_hm_named_files(&folder) {
            report.legacy_renames_not_reverted = true;
            ctx.log(format!(
                "Config restored in {}, but legacy renames were not reverted (no rename log).",
                folder.display()
            ));
        }
        remove_orphan_fallback(&user_dir, &folder, &mut report);
        if let Some(root) = skin_link_root(&user_dir, kind) {
            let _ = util::remove_dir_retry(&root);
        }
        state.graphics_slots.set(kind, None);
    }
    let mode_path = plan::skin_dir(&user_dir).join("styles").join("hm-tv-stadium-mode.uss");
    let mode_before = fs::read(&mode_path).ok();
    sync_modes(&user_dir, state);
    report.mode_repaired = mode_before.is_some() && mode_before != fs::read(&mode_path).ok();
    state.save(&ctx.dirs)?;
    for error in &report.errors {
        ctx.log(format!("Graphics restore error: {error}"));
    }
    ctx.log(format!(
        "Graphics restore: {} restored, {} cleaned, {} left alone, {} rename(s) reverted, {} rename(s) left alone, {} fallback file(s) removed, {} error(s)",
        report.configs_restored,
        report.configs_cleaned,
        report.configs_left_alone,
        report.renames_reverted,
        report.renames_left_alone,
        report.fallback_files_removed,
        report.errors.len()
    ));
    Ok(report)
}

fn known_hollyman_prefix(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    ["hmstad_", "hmcity_", "hmstadbg_", "hmstadin_", "hmtrophy_"]
        .iter()
        .any(|prefix| low.starts_with(prefix))
}

fn rename_log_path(folder: &Path) -> PathBuf {
    folder.join(".hollyman-renames.jsonl")
}

/// Appends a rename to the slot log (JSON Lines). The same pair is never
/// written twice.
pub fn record_rename(folder: &Path, from: &str, to: &str, channel: &str) -> Result<()> {
    let path = rename_log_path(folder);
    let existing = fs::read_to_string(&path).unwrap_or_default();
    let line = serde_json::json!({"from": from, "to": to, "channel": channel}).to_string();
    if existing.lines().any(|entry| entry.trim() == line) {
        return Ok(());
    }
    let mut text = existing;
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&line);
    text.push('\n');
    util::write_atomic(&path, text.as_bytes())
}

/// Rename pairs from the JSONL log, plus the legacy TSV format.
fn rename_entries(folder: &Path) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    if let Ok(text) = fs::read_to_string(rename_log_path(folder)) {
        for line in text.lines() {
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(line) {
                if let (Some(from), Some(to)) = (
                    value.get("from").and_then(|v| v.as_str()),
                    value.get("to").and_then(|v| v.as_str()),
                ) {
                    if !out.iter().any(|(f, t)| f == from && t == to) {
                        out.push((from.to_string(), to.to_string()));
                    }
                }
            }
        }
    }
    if let Ok(text) = fs::read_to_string(folder.join(".hollyman-renames.tsv")) {
        for line in text.lines() {
            let Some((from, to)) = line.split_once('\t') else { continue };
            let (from, to) = (from.trim(), to.trim());
            if !from.is_empty() && !to.is_empty() && !out.iter().any(|(f, t)| f == from && t == to) {
                out.push((from.to_string(), to.to_string()));
            }
        }
    }
    out
}

/// True when a config still references `stem` (extension ignored).
fn config_references(xml: &str, stem: &str) -> bool {
    let wanted = stem.to_ascii_lowercase().replace('\\', "/");
    stadiums::parse_config_records(xml).iter().any(|(from, _)| {
        let mut value = from.to_ascii_lowercase().replace('\\', "/");
        if let Some(dot) = value.rfind('.') {
            value.truncate(dot);
        }
        value == wanted || value.ends_with(&format!("/{wanted}"))
    })
}

fn image_exists(folder: &Path, stem: &str) -> bool {
    let base = folder.join(stem.replace('/', std::path::MAIN_SEPARATOR_STR));
    ["png", "jpg", "jpeg", "webp", "tga", "bmp", "gif"]
        .iter()
        .any(|ext| base.with_extension(ext).is_file())
}

fn missing_references(folder: &Path, xml: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (from, _) in stadiums::parse_config_records(xml) {
        if !image_exists(folder, &from) && !out.contains(&from) {
            out.push(from);
        }
    }
    out
}

/// Re-adds Hollyman's hm channels next to the restored original records,
/// using the hm-named files already on disk. Idempotent.
fn keep_hm_channels(folder: &Path, report: &mut GraphicsRestoreReport) {
    let cfg = folder.join("config.xml");
    let Ok(text) = fs::read_to_string(&cfg) else { return };
    let mut records = stadiums::parse_config_records(&text);
    if records.is_empty() {
        return;
    }
    let index = index_files(folder);
    let mut added = 0usize;
    for stem in index.keys() {
        let file = stem.rsplit('/').next().unwrap_or(stem);
        let (channel, rest) = if let Some(rest) = file.strip_prefix("hmstad_") {
            ("hmstadium", rest)
        } else if let Some(rest) = file.strip_prefix("hmcity_") {
            ("hmcity", rest)
        } else {
            continue;
        };
        let Some(club) = rest
            .split('_')
            .next()
            .and_then(|s| s.parse::<u32>().ok())
            .or_else(|| stadiums::numeric_id(rest))
        else {
            continue;
        };
        let target = format!("graphics/pictures/team/{club}/kits/{channel}");
        if !records.iter().any(|(_, to)| to.eq_ignore_ascii_case(&target)) {
            records.push((stem.clone(), target));
            added += 1;
        }
    }
    if added > 0 && util::write_atomic(&cfg, render_plain_config(&records).as_bytes()).is_ok() {
        report.hm_channels_added += added;
    }

    let mut missing = 0usize;
    for (_, to) in stadiums::parse_config_records(&text) {
        let Some((kind, id)) = stadiums::parse_target_id(&to) else { continue };
        let clubs = if kind == "club" {
            vec![id]
        } else if kind == "stadium" {
            stadiums::clubs_for_stadium(id)
        } else {
            Vec::new()
        };
        if clubs.is_empty() {
            continue;
        }
        let has = clubs.iter().any(|club| {
            index.keys().any(|stem| {
                let file = stem.rsplit('/').next().unwrap_or(stem);
                file.starts_with(&format!("hmstad_{club}")) || file.starts_with(&format!("hmcity_{club}"))
            })
        });
        if !has {
            missing += 1;
        }
    }
    report.hm_channels_unresolved += missing;
}

fn revert_renames(
    folder: &Path,
    kept_config: Option<&str>,
    report: &mut GraphicsRestoreReport,
) -> Vec<(String, String)> {
    let entries = rename_entries(folder);
    if entries.is_empty() {
        return Vec::new();
    }
    let mut reverted: Vec<(String, String)> = Vec::new();
    for (from, to) in entries {
        if !known_hollyman_prefix(&to) {
            report.renames_left_alone += 1;
            continue;
        }
        // If the config that remains still uses the new name, undoing the
        // rename would break it: keep both names and report it.
        if kept_config.is_some_and(|xml| config_references(xml, &to)) {
            report.renames_left_alone += 1;
            continue;
        }
        let new_path = folder.join(&to);
        let old_path = folder.join(&from);
        if new_path.is_file() && !old_path.exists() {
            match fs::rename(&new_path, &old_path) {
                Ok(()) => reverted.push((from, to)),
                Err(_) => report.renames_left_alone += 1,
            }
        } else {
            report.renames_left_alone += 1;
        }
    }
    let _ = fs::remove_file(rename_log_path(folder));
    let _ = fs::remove_file(folder.join(".hollyman-renames.tsv"));
    reverted
}

fn remove_orphan_fallback(user_dir: &Path, folder: &Path, report: &mut GraphicsRestoreReport) {
    let fallback = folder.join("hm-tv-fallback.jpg");
    if !fallback.is_file() {
        return;
    }
    let mut configs = Vec::new();
    stadiums::collect_all_configs(&user_dir.join("graphics"), 0, &mut configs);
    let referenced = configs.iter().any(|cfg| {
        stadiums::read_config_text(cfg)
            .map(|text| text.to_ascii_lowercase().contains("hm-tv-fallback"))
            .unwrap_or(false)
    });
    if !referenced && fs::remove_file(&fallback).is_ok() {
        report.fallback_files_removed += 1;
    }
}

/// Writes the used recovery config and its report under
/// `%LocalAppData%\HollymanSkin\recovery\<version>\`.
fn write_recovery_report(kind: SlotKind, source: &Path, xml: &str) {
    let Some(base) = dirs::data_local_dir() else { return };
    let dir = base.join("HollymanSkin").join("recovery").join(LINK_VERSION);
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let records = stadiums::parse_config_records(xml);
    let report = serde_json::json!({
        "slot": kind.key(),
        "source": source.to_string_lossy(),
        "recovered": records.len(),
        "missing": 0,
        "sizeMismatch": 0,
        "multiClub": 0,
        "unresolved": [],
    });
    if let Ok(text) = serde_json::to_string_pretty(&report) {
        let _ = fs::write(dir.join(format!("{}-recovery-report.json", kind.key())), text);
    }
    let _ = fs::copy(source, dir.join(format!("{}-used.recovery.xml", kind.key())));
}

fn render_config(records: &[(String, String)]) -> String {
    let mut out = format!("<!-- {SLOT_MARKER} -->\n<record>\n  <list id=\"maps\">\n");
    for (from, to) in records {
        out.push_str(&format!(
            "    <record from=\"{}\" to=\"{}\"/>\n",
            stadiums::xml_escape(from),
            stadiums::xml_escape(to)
        ));
    }
    out.push_str("  </list>\n</record>\n");
    out
}

/// Same records without the Hollyman marker, used when only our lines are
/// removed from a config the user still owns.
fn render_plain_config(records: &[(String, String)]) -> String {
    let mut out = String::from("<record>\n  <list id=\"maps\">\n");
    for (from, to) in records {
        out.push_str(&format!(
            "    <record from=\"{}\" to=\"{}\"/>\n",
            stadiums::xml_escape(from),
            stadiums::xml_escape(to)
        ));
    }
    out.push_str("  </list>\n</record>\n");
    out
}

/// Writes the pre-restore snapshot. Any failure returns an error and the
/// restore is not started.
fn create_snapshot(ctx: &Context<'_>, _user_dir: &Path, state: &State, root: &Path) -> Result<PathBuf> {
    let mut dir = root.join(utc_stamp());
    let mut n = 2;
    while dir.exists() {
        dir = root.join(format!("{}-{n}", utc_stamp()));
        n += 1;
    }
    fs::create_dir_all(&dir).map_err(|e| Error::other(format!("Could not create {}: {e}", dir.display())))?;

    let state_file = ctx.dirs.state_file();
    if state_file.is_file() {
        fs::copy(&state_file, dir.join("state.json"))
            .map_err(|e| Error::other(format!("Could not copy state.json: {e}")))?;
    }

    let mut inventory = String::new();
    let mut config_hashes = String::new();
    for kind in SlotKind::ALL {
        let Some(folder) = state.graphics_slots.get(kind) else { continue };
        if !folder.is_dir() {
            continue;
        }
        let cfg = folder.join("config.xml");
        if cfg.is_file() {
            let copy = dir.join(format!("{}-config.xml", kind.key()));
            fs::copy(&cfg, &copy).map_err(|e| Error::other(format!("Could not copy {}: {e}", cfg.display())))?;
            let hash = util::sha256_file(&cfg, |_| {}).map_err(|e| Error::other(format!("Could not hash {}: {e}", cfg.display())))?;
            config_hashes.push_str(&format!("{}\t{}\t{}\n", kind.key(), cfg.display(), hash));
        }
        for log in [folder.join(".hollyman-renames.jsonl"), folder.join(".hollyman-renames.tsv")] {
            if log.is_file() {
                let name = log.file_name().unwrap_or_default().to_string_lossy();
                fs::copy(&log, dir.join(format!("{}-{name}", kind.key())))
                    .map_err(|e| Error::other(format!("Could not copy {}: {e}", log.display())))?;
            }
        }
        let mut slot_inventory = String::new();
        walk_inventory(folder, folder, 0, &mut slot_inventory)
            .map_err(|e| Error::other(format!("Could not inventory {}: {e}", folder.display())))?;
        for line in slot_inventory.lines() {
            inventory.push_str(&format!("{}\t{}\n", kind.key(), line));
        }
    }
    util::write_atomic(&dir.join("inventory.tsv"), inventory.as_bytes())?;
    util::write_atomic(&dir.join("config-sha256.tsv"), config_hashes.as_bytes())?;
    Ok(dir)
}

fn walk_inventory(root: &Path, base: &Path, depth: usize, out: &mut String) -> std::io::Result<()> {
    if depth > 6 {
        return Ok(());
    }
    for entry in fs::read_dir(base)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            walk_inventory(root, &path, depth + 1, out)?;
        } else if file_type.is_file() {
            let rel = path.strip_prefix(root).unwrap_or(&path);
            out.push_str(&format!("{}\t{}\n", rel.display(), entry.metadata()?.len()));
        }
    }
    Ok(())
}

fn snapshot_root(archive_override: Option<&Path>) -> Option<PathBuf> {
    if let Some(archive) = archive_override {
        return Some(archive.parent().unwrap_or(archive).join("snapshots"));
    }
    dirs::data_local_dir()
        .map(|base| base.join("HollymanSkin").join("snapshots"))
}

/// UTC `yyyyMMdd-HHmmss` without a date crate.
fn utc_stamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}{month:02}{day:02}-{:02}{:02}{:02}",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Howard Hinnant's civil-from-days algorithm.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (y + i64::from(m <= 2), m, d)
}

fn has_hm_named_files(folder: &Path) -> bool {
    let mut stack = vec![(folder.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        if depth > 2 {
            continue;
        }
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push((path, depth + 1));
            } else if path
                .file_stem()
                .and_then(|s| s.to_str())
                .is_some_and(known_hollyman_prefix)
            {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserved_roots_and_old_links_are_rejected() {
        let tmp = tempfile::tempdir().unwrap();
        let user = tmp.path().join("user");
        fs::create_dir_all(user.join("graphics").join("logos")).unwrap();
        fs::create_dir_all(user.join("graphics").join("Hollyman Stadium Links")).unwrap();
        fs::create_dir_all(user.join("graphics").join("Stadium pack")).unwrap();
        assert!(validate_selection(&user, &user.join("graphics").join("logos")).is_err());
        assert!(validate_selection(&user, &user.join("graphics").join("Hollyman Stadium Links")).is_err());
        assert!(validate_selection(&user, &user.join("graphics").join("Stadium pack")).is_ok());
    }

    #[test]
    fn external_link_root_is_outside_graphics() {
        let root = external_link_root(SlotKind::StadiumBg).expect("stadium root");
        let shown = root.to_string_lossy().replace('\\', "/");
        assert!(shown.contains("HollymanSkin"), "{shown}");
        assert!(shown.ends_with(&format!("{LINK_VERSION}/links/stadium")), "{shown}");
        assert!(!shown.contains("Sports Interactive"), "{shown}");
        assert!(external_link_root(SlotKind::Trophy).is_none());
    }

    #[test]
    fn slots_start_empty_and_are_never_ready_outside_graphics() {
        let tmp = tempfile::tempdir().unwrap();
        let user = tmp.path().join("user");
        let state = State::default();
        let list = slots_status(&user, &state);
        assert_eq!(list.len(), 4);
        assert!(list.iter().all(|slot| slot.state == SlotState::Empty));
        assert!(list
            .iter()
            .filter(|slot| slot.kind != SlotKind::Trophy)
            .all(|slot| !slot.engine_readable && slot.fallback));
    }

    fn test_ctx(tmp: &Path) -> Context<'static> {
        static REPORTER: crate::report::Silent = crate::report::Silent;
        Context::new(
            crate::paths::AppDirs::at(tmp.join("app")),
            crate::Platform::Win,
            "test",
            &REPORTER,
        )
    }

    #[test]
    fn uninstall_restores_config_and_reverts_rename() {
        let tmp = tempfile::tempdir().unwrap();
        let user = tmp.path().join("user");
        let pack = user.join("graphics").join("Stadium");
        fs::create_dir_all(&pack).unwrap();
        fs::write(
            pack.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"hmstad_1\" to=\"graphics/pictures/team/1/kits/hmstadium\"/></list></record>",
        )
        .unwrap();
        fs::write(
            pack.join("config.xml.hollyman-backup"),
            "<record><list id=\"maps\"><record from=\"1\" to=\"graphics/pictures/team/1/background\"/></list></record>",
        )
        .unwrap();
        fs::write(pack.join("hmstad_1.jpg"), b"x").unwrap();
        fs::write(pack.join(".hollyman-renames.tsv"), "1.jpg\thmstad_1.jpg\n").unwrap();

        let mut state = State::default();
        state.user_dir = Some(user.clone());
        state.graphics_slots.set(SlotKind::StadiumBg, Some(pack.clone()));
        let ctx = test_ctx(tmp.path());
        let archive = tmp.path().join("archive");
        let report = restore_graphics_inner(&ctx, &mut state, Some(&archive)).unwrap();

        assert_eq!(report.configs_restored, 1);
        assert_eq!(report.renames_reverted, 1);
        assert!(pack.join("1.jpg").is_file());
        assert!(!pack.join("hmstad_1.jpg").exists());
        assert!(fs::read_to_string(pack.join("config.xml"))
            .unwrap()
            .contains("pictures/team/1/background"));
        assert!(archive.join("restored").join("config.xml.hollyman-backup").is_file());
        assert!(state.graphics_slots.get(SlotKind::StadiumBg).is_none());
        // Idempotent: nothing is left to restore.
        let again = restore_graphics_inner(&ctx, &mut state, Some(&archive)).unwrap();
        assert_eq!(
            (again.configs_restored, again.configs_cleaned, again.renames_reverted),
            (0, 0, 0)
        );
    }

    #[test]
    fn uninstall_leaves_a_user_edited_config_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let user = tmp.path().join("user");
        let pack = user.join("graphics").join("Stadium");
        fs::create_dir_all(&pack).unwrap();
        let text = "<record><list id=\"maps\"><record from=\"1\" to=\"graphics/pictures/team/1/background\"/></list></record>";
        fs::write(pack.join("config.xml"), text).unwrap();
        let mut state = State::default();
        state.user_dir = Some(user);
        state.graphics_slots.set(SlotKind::StadiumBg, Some(pack.clone()));
        let ctx = test_ctx(tmp.path());
        let report = restore_graphics_inner(&ctx, &mut state, Some(&tmp.path().join("archive"))).unwrap();
        assert_eq!(report.configs_left_alone, 1);
        assert_eq!(fs::read_to_string(pack.join("config.xml")).unwrap(), text);
    }

    #[test]
    fn uninstall_without_backup_strips_only_hm_records() {
        let tmp = tempfile::tempdir().unwrap();
        let user = tmp.path().join("user");
        let pack = user.join("graphics").join("Stadium");
        fs::create_dir_all(&pack).unwrap();
        fs::write(
            pack.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"hmstad_1\" to=\"graphics/pictures/team/1/kits/hmstadium\"/><record from=\"2\" to=\"graphics/pictures/team/2/background\"/></list></record>",
        )
        .unwrap();
        fs::write(pack.join("hm-tv-fallback.jpg"), b"jpg").unwrap();
        let mut state = State::default();
        state.user_dir = Some(user);
        state.graphics_slots.set(SlotKind::StadiumBg, Some(pack.clone()));
        let ctx = test_ctx(tmp.path());
        let report = restore_graphics_inner(&ctx, &mut state, Some(&tmp.path().join("archive"))).unwrap();
        assert_eq!(report.configs_cleaned, 1);
        assert_eq!(report.fallback_files_removed, 1);
        let text = fs::read_to_string(pack.join("config.xml")).unwrap();
        assert!(!text.contains("kits/hmstadium"));
        assert!(text.contains("pictures/team/2/background"));
        assert!(!pack.join("hm-tv-fallback.jpg").exists());
    }

    #[test]
    fn jsonl_rename_log_is_reverted_once() {
        let tmp = tempfile::tempdir().unwrap();
        let user = tmp.path().join("user");
        let pack = user.join("graphics").join("City");
        fs::create_dir_all(&pack).unwrap();
        fs::write(
            pack.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"hmcity_57\" to=\"graphics/pictures/team/57/kits/hmcity\"/></list></record>",
        )
        .unwrap();
        fs::write(
            pack.join("config.xml.hollyman-backup"),
            "<record><list id=\"maps\"><record from=\"57\" to=\"graphics/pictures/team/57/background\"/></list></record>",
        )
        .unwrap();
        fs::write(pack.join("hmcity_57.jpg"), b"x").unwrap();
        fs::write(
            pack.join(".hollyman-renames.jsonl"),
            "{\"from\":\"57.jpg\",\"to\":\"hmcity_57.jpg\",\"channel\":\"hmcity\"}\n",
        )
        .unwrap();
        let mut state = State::default();
        state.user_dir = Some(user);
        state.graphics_slots.set(SlotKind::City, Some(pack.clone()));
        let ctx = test_ctx(tmp.path());
        let report = restore_graphics_inner(&ctx, &mut state, Some(&tmp.path().join("archive"))).unwrap();
        assert_eq!(report.configs_restored, 1);
        assert_eq!(report.renames_reverted, 1);
        assert!(pack.join("57.jpg").is_file());
        assert!(!pack.join("hmcity_57.jpg").exists());
        let again = restore_graphics_inner(&ctx, &mut state, Some(&tmp.path().join("archive"))).unwrap();
        assert_eq!((again.configs_restored, again.renames_reverted), (0, 0));
    }

    #[test]
    fn recovery_keeps_the_hm_channels() {
        let tmp = tempfile::tempdir().unwrap();
        let user = tmp.path().join("user");
        let pack = user.join("graphics").join("City");
        fs::create_dir_all(&pack).unwrap();
        fs::write(pack.join("hmcity_57.jpg"), b"city").unwrap();
        fs::write(
            pack.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"hmcity_57\" to=\"graphics/pictures/team/57/kits/hmcity\"/></list></record>",
        )
        .unwrap();
        let recovery = tmp.path().join("recovery.xml");
        fs::write(
            &recovery,
            "<record><list id=\"maps\"><record from=\"hmcity_57\" to=\"graphics/pictures/club/57/background\"/></list></record>",
        )
        .unwrap();
        let mut state = State::default();
        state.user_dir = Some(user);
        state.graphics_slots.set(SlotKind::City, Some(pack.clone()));
        state.graphics_slots.recovery.set(SlotKind::City, Some(recovery));
        let ctx = test_ctx(tmp.path());
        let report = restore_graphics_with(&ctx, &mut state, Some(&tmp.path().join("archive")), true).unwrap();
        assert_eq!(report.configs_restored, 1);
        assert_eq!(report.hm_channels_added, 1);
        let text = fs::read_to_string(pack.join("config.xml")).unwrap();
        assert!(text.contains("pictures/club/57/background"));
        assert!(text.contains("kits/hmcity"));
        let snapshot = fs::read_dir(tmp.path().join("snapshots"))
            .unwrap()
            .flatten()
            .next()
            .expect("snapshot folder")
            .path();
        assert!(snapshot.join("city-config.xml").is_file());
        assert!(snapshot.join("inventory.tsv").is_file());
        let again = restore_graphics_with(&ctx, &mut state, Some(&tmp.path().join("archive")), true).unwrap();
        assert_eq!(again.hm_channels_added, 0);
    }

    #[test]
    fn recovery_opt_out_leaves_no_hm_channel() {
        let tmp = tempfile::tempdir().unwrap();
        let user = tmp.path().join("user");
        let pack = user.join("graphics").join("City");
        fs::create_dir_all(&pack).unwrap();
        fs::write(pack.join("hmcity_57.jpg"), b"city").unwrap();
        fs::write(
            pack.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"hmcity_57\" to=\"graphics/pictures/team/57/kits/hmcity\"/></list></record>",
        )
        .unwrap();
        let recovery = tmp.path().join("recovery.xml");
        fs::write(
            &recovery,
            "<record><list id=\"maps\"><record from=\"hmcity_57\" to=\"graphics/pictures/club/57/background\"/></list></record>",
        )
        .unwrap();
        let mut state = State::default();
        state.user_dir = Some(user);
        state.graphics_slots.set(SlotKind::City, Some(pack.clone()));
        state.graphics_slots.recovery.set(SlotKind::City, Some(recovery));
        let ctx = test_ctx(tmp.path());
        let report = restore_graphics_with(&ctx, &mut state, Some(&tmp.path().join("archive")), false).unwrap();
        assert_eq!(report.configs_restored, 1);
        assert_eq!(report.hm_channels_added, 0);
        let text = fs::read_to_string(pack.join("config.xml")).unwrap();
        assert!(text.contains("pictures/club/57/background"));
        assert!(!text.contains("kits/hmcity"));
    }

    #[test]
    fn a_backup_with_a_missing_reference_is_rolled_back_and_kept() {
        let tmp = tempfile::tempdir().unwrap();
        let user = tmp.path().join("user");
        let pack = user.join("graphics").join("Stadium");
        fs::create_dir_all(&pack).unwrap();
        fs::write(
            pack.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"hmstad_1\" to=\"graphics/pictures/team/1/kits/hmstadium\"/></list></record>",
        )
        .unwrap();
        fs::write(
            pack.join("config.xml.hollyman-backup"),
            "<record><list id=\"maps\"><record from=\"missing\" to=\"graphics/pictures/team/1/background\"/></list></record>",
        )
        .unwrap();
        fs::write(pack.join("hmstad_1.jpg"), b"x").unwrap();
        fs::write(
            pack.join(".hollyman-renames.jsonl"),
            "{\"from\":\"1.jpg\",\"to\":\"hmstad_1.jpg\",\"channel\":\"hmstad\"}\n",
        )
        .unwrap();
        let mut state = State::default();
        state.user_dir = Some(user);
        state.graphics_slots.set(SlotKind::StadiumBg, Some(pack.clone()));
        let ctx = test_ctx(tmp.path());
        let report = restore_graphics_inner(&ctx, &mut state, Some(&tmp.path().join("archive"))).unwrap();
        assert!(!report.unresolved_after_restore.is_empty());
        assert_eq!(report.renames_reverted, 0);
        assert!(pack.join("config.xml.hollyman-backup").is_file());
        assert!(fs::read_to_string(pack.join("config.xml")).unwrap().contains("kits/hmstadium"));
    }

    #[test]
    fn the_same_config_cannot_fill_both_stadium_slots() {
        let tmp = tempfile::tempdir().unwrap();
        let user = tmp.path().join("user");
        let pack = user.join("graphics").join("Stadium");
        fs::create_dir_all(&pack).unwrap();
        fs::write(
            pack.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"1\" to=\"graphics/pictures/team/1/background\"/></list></record>",
        )
        .unwrap();
        let mut state = State::default();
        state.user_dir = Some(user);
        state.graphics_slots.set(SlotKind::StadiumBg, Some(pack.clone()));
        let ctx = test_ctx(tmp.path());
        let error =
            select_config(&ctx, &mut state, SlotKind::StadiumIn, &pack.join("config.xml")).unwrap_err();
        assert_eq!(error.code(), "duplicateStadiumConfig");
    }

    #[test]
    fn config_paths_are_canonicalised_before_comparison() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("Pack");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("config.xml"), "<record/>").unwrap();
        let a = canonical_config(&dir.join("config.xml")).unwrap();
        let b = canonical_config(&dir.join("CONFIG.XML")).unwrap();
        assert!(same_config(&a, &b));
        assert!(!a.to_string_lossy().starts_with("//?/"));
    }

    #[test]
    fn conflicting_packs_only_counts_real_overlap() {
        let tmp = tempfile::tempdir().unwrap();
        let user = tmp.path().join("user");
        let a = user.join("graphics").join("Stadium");
        let b = user.join("graphics").join("Other Stadiums");
        fs::create_dir_all(&a).unwrap();
        fs::create_dir_all(&b).unwrap();
        fs::write(
            a.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"1\" to=\"graphics/pictures/team/57/kits/hmstadium\"/></list></record>",
        )
        .unwrap();
        fs::write(
            b.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"2\" to=\"graphics/pictures/team/58/kits/hmstadium\"/></list></record>",
        )
        .unwrap();
        assert_eq!(conflicting_packs(&user, &a, SlotKind::StadiumBg).0, 0);
        fs::write(
            b.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"2\" to=\"graphics/pictures/team/57/kits/hmstadium\"/></list></record>",
        )
        .unwrap();
        assert_eq!(conflicting_packs(&user, &a, SlotKind::StadiumBg).0, 1);
        // A city-style club background is not a competing stadium source.
        fs::write(
            b.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"3\" to=\"graphics/pictures/club/57/background\"/></list></record>",
        )
        .unwrap();
        assert_eq!(conflicting_packs(&user, &a, SlotKind::StadiumBg).0, 0);
    }

    #[test]
    fn conflict_ids_normalises_case_and_separators() {
        let (ids, unresolved) = conflict_ids(
            "<record><list id=\"maps\"><record from=\"x\" to=\"GRAPHICS\\PICTURES\\TEAM\\57\\KITS\\HMSTADIUM\"/></list></record>",
            SlotKind::StadiumBg,
        );
        assert!(ids.contains(&57));
        assert_eq!(unresolved, 0);
    }

    #[test]
    fn conflict_ids_resolve_stadium_ids_and_count_unknowns() {
        let (ids, unresolved) = conflict_ids(
            "<record><list id=\"maps\"><record from=\"x\" to=\"graphics/pictures/stadium/764/kits/hmstadium\"/></list></record>",
            SlotKind::StadiumBg,
        );
        assert!(!ids.is_empty());
        assert_eq!(unresolved, 0);
        let (ids, unresolved) = conflict_ids(
            "<record><list id=\"maps\"><record from=\"x\" to=\"graphics/pictures/stadium/999999999/kits/hmstadium\"/></list></record>",
            SlotKind::StadiumBg,
        );
        assert!(ids.is_empty());
        assert_eq!(unresolved, 1);
    }

    #[test]
    fn backup_folders_are_not_scanned() {
        let tmp = tempfile::tempdir().unwrap();
        let user = tmp.path().join("user");
        let a = user.join("graphics").join("Stadium");
        let b = user.join("graphics").join("Other Stadiums");
        fs::create_dir_all(a.join(".bak")).unwrap();
        fs::create_dir_all(&b).unwrap();
        let xml = "<record><list id=\"maps\"><record from=\"1\" to=\"graphics/pictures/team/57/kits/hmstadium\"/></list></record>";
        fs::write(a.join("config.xml"), xml).unwrap();
        fs::write(a.join(".bak").join("config.xml"), xml).unwrap();
        fs::write(b.join("config.xml"), xml).unwrap();
        assert_eq!(conflicting_packs(&user, &a, SlotKind::StadiumBg).0, 1);
    }

    #[test]
    fn native_backgrounds_are_information_only() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("Stadium");
        fs::create_dir_all(&folder).unwrap();
        fs::write(
            folder.join("config.xml"),
            "<record><list id=\"maps\"><record from=\"1\" to=\"graphics/pictures/club/57/background\"/></list></record>",
        )
        .unwrap();
        assert_eq!(native_backgrounds(&folder), 1);
        let (conflicting, _) = conflicting_packs(tmp.path(), &folder, SlotKind::StadiumBg);
        assert_eq!(conflicting, 0);
    }

    #[test]
    fn a_trophy_slot_without_a_record_is_left_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let user = tmp.path().join("user");
        let folder = user.join("graphics").join("Trophy");
        fs::create_dir_all(&folder).unwrap();
        let mut state = State::default();
        state.user_dir = Some(user);
        state.graphics_slots.set(SlotKind::Trophy, Some(folder));
        let ctx = test_ctx(tmp.path());
        let report = restore_graphics_with(&ctx, &mut state, Some(&tmp.path().join("archive")), true).unwrap();
        assert_eq!(report.configs_left_alone, 1);
        assert!(report.errors.is_empty());
    }
}
