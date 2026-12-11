//! 25-League Fixture Art module for Hollyman Skin.
//!
//! Manages competition fixture art styling (`styles/fixture-art.uss`) and the
//! `assets/competitions/` folder inside the installed skin, allowing users to
//! toggle 25 major competitions (including Turkish Super Lig) or drop custom
//! competition banner images named `<comp_id>.jpg` / `<comp_id>.png`.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::{IoContext, Result};
use crate::plan;
use crate::report::Context;
use crate::state::State;
use crate::util;
use crate::variants::update_recorded_hash;

const IMPORT_LINE: &str = "@import url(\"styles/fixture-art.uss\");";
const DISABLED_LINE: &str = "/* disabled: @import url(\"styles/fixture-art.uss\"); */";

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompetitionArt {
    pub id: &'static str,
    pub name: &'static str,
    pub accent: &'static str,
    pub has_custom_image: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FixtureArtStatus {
    pub enabled: bool,
    pub skin_installed: bool,
    pub folder: Option<PathBuf>,
    pub custom_images: usize,
    pub competitions: Vec<CompetitionArt>,
}

const COMPETITIONS: &[(&str, &str, &str)] = &[
    ("130286", "Turkish Super Lig", "#e30a17"),
    ("11", "Premier League", "#3d195b"),
    ("67", "LaLiga", "#ff4b44"),
    ("68", "LaLiga 2", "#1e3a8a"),
    ("32", "Serie A", "#024494"),
    ("22", "Bundesliga", "#d20515"),
    ("16", "Ligue 1", "#091c3e"),
    ("29", "Eredivisie", "#0411b1"),
    ("60", "Liga Portugal", "#9f0e1f"),
    ("1", "Belgian Pro League", "#1f2937"),
    ("40", "MLS", "#1d4ed8"),
    ("102423", "Brasileirao Serie A", "#009c3b"),
    ("102421", "Liga Profesional Argentina", "#0284c7"),
    ("102415", "Copa Libertadores", "#b45309"),
    ("317567", "Copa Sudamericana", "#1e40af"),
    ("121092", "FIFA Club World Cup", "#ca8a04"),
    ("127286", "AFC Champions League Elite", "#6d28d9"),
    ("7920263", "Saudi Pro League", "#15803d"),
    ("1301426", "FA Cup", "#b91c1c"),
    ("1301428", "Community Shield", "#1e3a8a"),
    ("1301410", "DFB-Pokal", "#047857"),
    ("92030194", "DFL-Supercup", "#334155"),
    ("1301412", "Coppa Italia", "#991b1b"),
    ("1301422", "Copa del Rey", "#4338ca"),
    ("109201", "National League", "#9e0000"),
];

pub fn competitions_dir(user_dir: &Path) -> PathBuf {
    plan::skin_dir(user_dir).join("assets").join("competitions")
}

pub fn status(ctx: &Context<'_>) -> FixtureArtStatus {
    let state = State::load(&ctx.dirs);
    let enabled = state.fixture_art_enabled;
    let folder = state.user_dir.as_deref().map(competitions_dir);
    let skin_installed = state
        .user_dir
        .as_deref()
        .is_some_and(|u| plan::skin_dir(u).join("skin.json").is_file());

    let mut custom_images = 0usize;
    let competitions = COMPETITIONS
        .iter()
        .map(|(id, name, accent)| {
            let has_custom = folder.as_ref().is_some_and(|dir| {
                dir.join(format!("{id}.jpg")).is_file() || dir.join(format!("{id}.png")).is_file()
            });
            if has_custom {
                custom_images += 1;
            }
            CompetitionArt {
                id,
                name,
                accent,
                has_custom_image: has_custom,
            }
        })
        .collect();

    FixtureArtStatus {
        enabled,
        skin_installed,
        folder,
        custom_images,
        competitions,
    }
}

pub fn set_enabled(ctx: &Context<'_>, enabled: bool) -> Result<FixtureArtStatus> {
    let mut state = State::load(&ctx.dirs);
    state.fixture_art_enabled = enabled;

    if let Some(user_dir) = state.user_dir.clone() {
        let skin_dir = plan::skin_dir(&user_dir);
        if skin_dir.is_dir() && !plan::is_dev_copy(&skin_dir) {
            apply_toggle(&skin_dir, enabled, &mut state)?;
            ctx.log(format!(
                "Fixture art {} in {}",
                if enabled { "enabled" } else { "disabled" },
                skin_dir.display()
            ));
        }
    }

    state.save(&ctx.dirs)?;
    Ok(status(ctx))
}

pub fn apply_toggle(skin_dir: &Path, enabled: bool, state: &mut State) -> Result<()> {
    let comp_dir = skin_dir.join("assets").join("competitions");
    let _ = fs::create_dir_all(&comp_dir);

    // Toggle directly inside skin.json Sheets array (zero @import indirection)
    let skin_json = skin_dir.join("skin.json");
    if skin_json.is_file() {
        if let Ok(raw) = fs::read_to_string(&skin_json) {
            if let Ok(mut doc) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(sheets) = doc.get_mut("Sheets").and_then(|v| v.as_array_mut()) {
                    let uses_direct_sheets = !sheets.iter().any(|s| s.as_str() == Some("main.uss"));
                    if uses_direct_sheets {
                        let entry = serde_json::Value::String("styles/fixture-art.uss".to_string());
                        let has = sheets.iter().any(|s| s.as_str() == Some("styles/fixture-art.uss"));
                        if enabled && !has {
                            if let Some(pos) = sheets.iter().position(|s| s.as_str() == Some("styles/custom.uss")) {
                                sheets.insert(pos, entry);
                            } else {
                                sheets.push(entry);
                            }
                        } else if !enabled && has {
                            sheets.retain(|s| s.as_str() != Some("styles/fixture-art.uss"));
                        }
                        if let Ok(mut bytes) = serde_json::to_vec_pretty(&doc) {
                            bytes.push(b'\n');
                            util::write_atomic(&skin_json, &bytes)?;
                            update_recorded_hash(state, "skin.json", &util::sha256_bytes(&bytes));
                        }
                        return Ok(());
                    }
                }
            }
        }
    }

    // Fallback when skin.json routes through main.uss
    let main_uss = skin_dir.join("main.uss");
    if main_uss.is_file() {
        let content = fs::read_to_string(&main_uss).ctx(|| format!("Could not read {}", main_uss.display()))?;
        let updated = if enabled {
            if content.contains(DISABLED_LINE) {
                content.replace(DISABLED_LINE, IMPORT_LINE)
            } else {
                content
            }
        } else if content.contains(IMPORT_LINE) && !content.contains(DISABLED_LINE) {
            content.replace(IMPORT_LINE, DISABLED_LINE)
        } else {
            content
        };
        let bytes = updated.into_bytes();
        util::write_atomic(&main_uss, &bytes)?;
        update_recorded_hash(state, "main.uss", &util::sha256_bytes(&bytes));
    }
    Ok(())
}
