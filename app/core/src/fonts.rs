//! Font choice for Hollyman's own widgets.
//!
//! The chosen font is written into `styles/hm-font.uss` inside the installed
//! skin, scoped to `hm-` selectors only. The game's shared classes and its
//! `ui-fonts_assets_production.bundle` are never touched, and the family is
//! applied through `--typography-family-thematic`, not `-unity-font-definition`
//! (a direct override can hide bound numbers).

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::{Error, Result};
use crate::paths::AppDirs;
use crate::state::State;
use crate::util;

/// Stylesheet that carries the choice. It lives inside the skin folder.
pub const FONT_SHEET: &str = "styles/hm-font.uss";
/// Font used for Greek and Cyrillic text, shipped inside the skin.
pub const FALLBACK_FONT: &str = "FiraSans-Bold.ttf";
/// One-off backup of the sheet before the first change.
const SHEET_BACKUP: &str = "hm-font.uss.hollyman-backup";
/// One-off backup of the original skin.json before the first change.
const SKIN_BACKUP: &str = "skin.json.hollyman-backup";

/// Script family of the interface language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alphabet {
    Latin,
    Greek,
    Cyrillic,
    Other,
}

impl Alphabet {
    pub fn as_str(self) -> &'static str {
        match self {
            Alphabet::Latin => "latin",
            Alphabet::Greek => "greek",
            Alphabet::Cyrillic => "cyrillic",
            Alphabet::Other => "other",
        }
    }
}

/// Works out the alphabet from a BCP 47 language tag (`el-GR`, `ru`, `sr-Cyrl`,
/// `tr`). Script subtags win over the language subtag; an unknown tag is Latin,
/// because that is the only script the selected fonts all cover.
pub fn alphabet_of(language: &str) -> Alphabet {
    let parts: Vec<String> = language
        .split(['-', '_'])
        .map(|part| part.to_ascii_lowercase())
        .collect();
    if parts.iter().any(|part| part == "latn") {
        return Alphabet::Latin;
    }
    if parts.iter().any(|part| part == "grek") {
        return Alphabet::Greek;
    }
    if parts.iter().any(|part| part == "cyrl") {
        return Alphabet::Cyrillic;
    }
    match parts.first().map(String::as_str).unwrap_or("") {
        "el" | "gre" | "ell" => Alphabet::Greek,
        "ru" | "uk" | "bg" | "sr" | "mk" | "be" | "kk" | "ky" | "tg" | "mn" | "ba" | "ce"
        | "tt" => Alphabet::Cyrillic,
        "" => Alphabet::Other,
        _ => Alphabet::Latin,
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FontOption {
    /// File name inside `fonts/`, e.g. `BarlowCondensed-Bold.ttf`.
    pub file: String,
    /// Friendly name shown in the app, e.g. `Barlow Condensed Bold`.
    pub label: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FontStatus {
    /// The font currently written into the skin, if any.
    pub active: Option<String>,
    /// Every valid font found in the skin's `fonts/` folder.
    pub available: Vec<FontOption>,
}

fn fonts_dir(skin_dir: &Path) -> PathBuf {
    skin_dir.join("fonts")
}

/// True for a file that starts with a known TrueType/OpenType tag.
fn is_valid_font(path: &Path) -> bool {
    let Ok(bytes) = fs::read(path) else {
        return false;
    };
    if bytes.len() < 12 {
        return false;
    }
    let tag = &bytes[..4];
    if tag == &[0u8, 1, 0, 0][..] {
        return true;
    }
    matches!(std::str::from_utf8(tag).unwrap_or(""), "true" | "OTTO" | "ttcf")
}

fn label_of(file: &str) -> String {
    let stem = file.rsplit_once('.').map(|(s, _)| s).unwrap_or(file);
    stem.replace('-', " ").replace('_', " ")
}

fn available_fonts(skin_dir: &Path) -> Vec<FontOption> {
    let Ok(entries) = fs::read_dir(fonts_dir(skin_dir)) else {
        return Vec::new();
    };
    let mut fonts: Vec<FontOption> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|ext| matches!(ext.to_ascii_lowercase().as_str(), "ttf" | "otf"))
                && is_valid_font(path)
        })
        .filter_map(|path| {
            let file = path.file_name()?.to_str()?.to_string();
            Some(FontOption {
                label: label_of(&file),
                file,
            })
        })
        .collect();
    fonts.sort_by(|a, b| a.label.cmp(&b.label));
    fonts
}

/// Reads the current choice: the font named in the sheet, else the saved state.
fn active_font(skin_dir: &Path, state: &State) -> Option<String> {
    let text = fs::read_to_string(skin_dir.join(FONT_SHEET)).ok()?;
    text.lines()
        .find_map(|line| line.find("url(\"fonts/").map(|at| (line, at)))
        .and_then(|(line, at)| {
            let rest = &line[at + "url(\"fonts/".len()..];
            rest.split('"').next().map(|name| name.to_string())
        })
        .or_else(|| state.skin_font.clone())
}

/// Lists the fonts in the skin and the active choice. Never fails: a missing
/// skin folder simply reports an empty list.
pub fn status(skin_dir: &Path, state: &State) -> FontStatus {
    FontStatus {
        active: active_font(skin_dir, state),
        available: available_fonts(skin_dir),
    }
}

fn sheet_body(font: &str) -> String {
    format!(
        "/* ============================================================================\n   Hollyman Skin 2.0 - hm-font.uss\n   Font choice for Hollyman's own widgets (written by Hollyman Skin Companion).\n   Active font: {font}\n   Only hm- selectors are used; the game's shared classes are never touched.\n   ============================================================================ */\n\n.hm-pitch-card-host,\n.hm-match-face,\n.hm-club-stadium-card,\n.hm-club-city-card,\n.hm-alcove-stage,\n.hm-club-right-col {{\n  --typography-family-thematic: url(\"fonts/{font}\");\n}}\n"
    )
}

/// Adds the sheet to skin.json without rewriting the file as JSON: the file has
/// both `name` and `Name` keys and a JSON round-trip would drop one of them.
fn register_sheet(skin_dir: &Path) -> Result<()> {
    let path = skin_dir.join("skin.json");
    let text = fs::read_to_string(&path)
        .map_err(|_| Error::other(format!("Could not read {}", path.display())))?;
    if text.contains("hm-font.uss") {
        return Ok(());
    }
    let sheets_at = text
        .find("\"Sheets\"")
        .ok_or_else(|| Error::other("skin.json has no Sheets list"))?;
    let open = text[sheets_at..]
        .find('[')
        .map(|i| sheets_at + i)
        .ok_or_else(|| Error::other("skin.json Sheets is not a list"))?;
    let close = text[open..]
        .find(']')
        .map(|i| open + i)
        .ok_or_else(|| Error::other("skin.json Sheets is not closed"))?;
    let inner = text[open + 1..close].trim();
    let entry = "\"styles/hm-font.uss\"";
    let new_list = if inner.is_empty() {
        format!("[\n    {entry}\n  ]")
    } else {
        format!("[{}, {}]", inner.trim_end_matches(',').trim(), entry)
    };
    let updated = format!("{}{}{}", &text[..open], new_list, &text[close + 1..]);
    util::write_atomic(&path, updated.as_bytes())
}

/// Removes the sheet from skin.json when no backup is available.
fn deregister_sheet(skin_dir: &Path) -> Result<()> {
    let path = skin_dir.join("skin.json");
    let Ok(text) = fs::read_to_string(&path) else {
        return Ok(());
    };
    if !text.contains("hm-font.uss") {
        return Ok(());
    }
    let mut cleaned = text.replace("\"styles/hm-font.uss\",", "");
    cleaned = cleaned.replace(",\n    \"styles/hm-font.uss\"", "");
    cleaned = cleaned.replace("\"styles/hm-font.uss\"", "");
    util::write_atomic(&path, cleaned.as_bytes())
}

fn ensure_backups(skin_dir: &Path) -> Result<()> {
    let sheet = skin_dir.join(FONT_SHEET);
    let sheet_backup = skin_dir.join(SHEET_BACKUP);
    if sheet.is_file() && !sheet_backup.is_file() {
        fs::copy(&sheet, &sheet_backup)
            .map_err(|e| Error::other(format!("Could not back up {}: {e}", sheet.display())))?;
    }
    let skin = skin_dir.join("skin.json");
    let skin_backup = skin_dir.join(SKIN_BACKUP);
    if skin.is_file() && !skin_backup.is_file() {
        fs::copy(&skin, &skin_backup)
            .map_err(|e| Error::other(format!("Could not back up {}: {e}", skin.display())))?;
    }
    Ok(())
}

/// Writes the chosen font into the skin. The choice is also saved in state.
///
/// When the interface language uses Greek or Cyrillic, the shipped fallback
/// font is written instead, because the selectable Latin fonts have no such
/// glyphs and would show empty boxes.
pub fn apply(
    dirs: &AppDirs,
    state: &mut State,
    skin_dir: &Path,
    font: &str,
    language: Option<&str>,
) -> Result<FontStatus> {
    let known = available_fonts(skin_dir);
    if !known.iter().any(|option| option.file == font) {
        return Err(Error::other(format!(
            "{font} is not a valid font in {}",
            fonts_dir(skin_dir).display()
        )));
    }
    if !skin_dir.join("skin.json").is_file() {
        return Err(Error::other(
            "Hollyman Skin is not installed, so the font cannot be changed.",
        ));
    }
    let alphabet = alphabet_of(language.unwrap_or(""));
    let has_fallback = known.iter().any(|option| option.file == FALLBACK_FONT);
    let effective = if matches!(alphabet, Alphabet::Greek | Alphabet::Cyrillic) && has_fallback {
        FALLBACK_FONT
    } else {
        font
    };
    ensure_backups(skin_dir)?;
    util::write_atomic(&skin_dir.join(FONT_SHEET), sheet_body(effective).as_bytes())?;
    register_sheet(skin_dir)?;
    state.skin_font = Some(font.to_string());
    state.save(dirs)?;
    Ok(status(skin_dir, state))
}

/// Goes back to the game's own fonts: removes the sheet and restores skin.json.
pub fn clear(dirs: &AppDirs, state: &mut State, skin_dir: &Path) -> Result<FontStatus> {
    let sheet = skin_dir.join(FONT_SHEET);
    if sheet.is_file() {
        fs::remove_file(&sheet)
            .map_err(|e| Error::other(format!("Could not remove {}: {e}", sheet.display())))?;
    }
    let backup = skin_dir.join(SKIN_BACKUP);
    if backup.is_file() {
        fs::copy(&backup, skin_dir.join("skin.json"))
            .map_err(|e| Error::other(format!("Could not restore skin.json: {e}")))?;
    } else {
        deregister_sheet(skin_dir)?;
    }
    state.skin_font = None;
    state.save(dirs)?;
    Ok(status(skin_dir, state))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(tmp: &Path) -> (AppDirs, State, PathBuf) {
        let dirs = AppDirs::at(tmp.join("app"));
        dirs.ensure().unwrap();
        let skin = tmp.join("skins").join("hollyman-27");
        fs::create_dir_all(skin.join("fonts")).unwrap();
        fs::create_dir_all(skin.join("styles")).unwrap();
        fs::write(
            skin.join("skin.json"),
            "{\n  \"name\": \"Hollyman Skin\",\n  \"Name\": \"Hollyman Skin\",\n  \"Sheets\": [\n    \"styles/theme.uss\"\n  ]\n}",
        )
        .unwrap();
        fs::write(skin.join("fonts").join("Test-Bold.ttf"), [0u8, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).unwrap();
        (dirs, State::default(), skin)
    }

    #[test]
    fn only_valid_fonts_are_listed() {
        let tmp = tempfile::tempdir().unwrap();
        let (dirs, state, skin) = setup(tmp.path());
        let _ = dirs;
        fs::write(skin.join("fonts").join("Broken.ttf"), b"not a font at all").unwrap();
        let found = status(&skin, &state);
        assert_eq!(found.available.len(), 1);
        assert_eq!(found.available[0].file, "Test-Bold.ttf");
    }

    #[test]
    fn applying_writes_the_sheet_and_keeps_both_skin_json_keys() {
        let tmp = tempfile::tempdir().unwrap();
        let (dirs, mut state, skin) = setup(tmp.path());
        let result = apply(&dirs, &mut state, &skin, "Test-Bold.ttf", None).unwrap();
        assert_eq!(result.active.as_deref(), Some("Test-Bold.ttf"));
        let sheet = fs::read_to_string(skin.join(FONT_SHEET)).unwrap();
        assert!(sheet.contains("--typography-family-thematic: url(\"fonts/Test-Bold.ttf\")"));
        assert!(!sheet.contains("-unity-font-definition"));
        let json = fs::read_to_string(skin.join("skin.json")).unwrap();
        assert!(json.contains("\"name\"") && json.contains("\"Name\""));
        assert!(json.contains("styles/hm-font.uss"));
        assert_eq!(State::load(&dirs).skin_font.as_deref(), Some("Test-Bold.ttf"));
    }

    #[test]
    fn clearing_restores_the_original_skin_json() {
        let tmp = tempfile::tempdir().unwrap();
        let (dirs, mut state, skin) = setup(tmp.path());
        let original = fs::read_to_string(skin.join("skin.json")).unwrap();
        apply(&dirs, &mut state, &skin, "Test-Bold.ttf", None).unwrap();
        let result = clear(&dirs, &mut state, &skin).unwrap();
        assert!(result.active.is_none());
        assert!(!skin.join(FONT_SHEET).exists());
        assert_eq!(fs::read_to_string(skin.join("skin.json")).unwrap(), original);
        assert!(State::load(&dirs).skin_font.is_none());
    }

    #[test]
    fn an_unknown_font_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let (dirs, mut state, skin) = setup(tmp.path());
        assert!(apply(&dirs, &mut state, &skin, "Missing.ttf", None).is_err());
    }

    #[test]
    fn the_alphabet_is_read_from_the_language_tag() {
        assert_eq!(alphabet_of("tr"), Alphabet::Latin);
        assert_eq!(alphabet_of("en-GB"), Alphabet::Latin);
        assert_eq!(alphabet_of("el-GR"), Alphabet::Greek);
        assert_eq!(alphabet_of("ru"), Alphabet::Cyrillic);
        assert_eq!(alphabet_of("uk-UA"), Alphabet::Cyrillic);
        // A script subtag wins over the language subtag.
        assert_eq!(alphabet_of("sr"), Alphabet::Cyrillic);
        assert_eq!(alphabet_of("sr-Latn"), Alphabet::Latin);
        assert_eq!(alphabet_of("sr-Cyrl"), Alphabet::Cyrillic);
        assert_eq!(alphabet_of("ja-JP"), Alphabet::Latin);
        assert_eq!(alphabet_of(""), Alphabet::Other);
    }

    #[test]
    fn greek_and_cyrillic_switch_to_the_fallback_font() {
        let tmp = tempfile::tempdir().unwrap();
        let (dirs, mut state, skin) = setup(tmp.path());
        fs::write(
            skin.join("fonts").join(FALLBACK_FONT),
            [0u8, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        )
        .unwrap();
        for language in ["el-GR", "ru-RU"] {
            let result =
                apply(&dirs, &mut state, &skin, "Test-Bold.ttf", Some(language)).unwrap();
            assert_eq!(result.active.as_deref(), Some(FALLBACK_FONT));
        }
        // Latin keeps the user's choice.
        let result = apply(&dirs, &mut state, &skin, "Test-Bold.ttf", Some("tr")).unwrap();
        assert_eq!(result.active.as_deref(), Some("Test-Bold.ttf"));
    }

    #[test]
    fn a_broken_state_file_falls_back_to_defaults() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = AppDirs::at(tmp.path().join("app"));
        dirs.ensure().unwrap();
        fs::write(dirs.state_file(), b"{ not json").unwrap();
        let state = State::load(&dirs);
        assert!(state.skin_font.is_none());
        assert!(state.user_dir.is_none());
    }
}
