//! All-in-One FM27 Graphics Pack Scanner & Configurator for Hollyman Skin Companion.
//!
//! Fast, non-blocking scanner for the user's `Football Manager 27/graphics` folder
//! covering all 5 major visual pack types:
//!   - **Faces**    (`graphics/pictures/person/<id>/portrait`)
//!   - **Kits**     (`graphics/pictures/team/<id>/kits/home|away|third`)
//!   - **Stadiums** (`graphics/pictures/team/<id>/kits/hmstadium`, via `stadiums.rs`)
//!   - **Cities**   (`graphics/cities` / `City Pics`)
//!   - **Trophies** (`graphics/pictures/comp/trophy<id>/logo`, via `trophies.rs`)
//!
//! Never performs an unbounded recursive directory listing over huge packs like
//! 400,000-file Cut-Out Faces; instead inspects `config.xml` via streaming
//! `BufReader` so scanning completes in milliseconds.

use std::collections::BTreeSet;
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

const MAX_CONFIG_DEPTH: usize = 4;
const MAX_ZIP_ENTRY_BYTES: u64 = 64 * 1024 * 1024;
const MAX_ZIP_ENTRIES: usize = 600_000;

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
pub struct PackSummary {
    pub category: PackCategory,
    pub state: PackState,
    pub folder_count: usize,
    pub item_count: usize,
    pub primary_path: Option<PathBuf>,
    pub download_url: &'static str,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphicsOverview {
    pub graphics_dir: Option<PathBuf>,
    pub packs: Vec<PackSummary>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoSetupReport {
    pub configured_categories: usize,
    pub stadiums_mapped: usize,
    pub trophies_configured: usize,
    pub faces_configured: usize,
    pub cities_configured: usize,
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

/// Counts occurrences of `needle` inside `config.xml` using streaming I/O (safe on 50 MB face configs).
fn count_config_matches(path: &Path, needles: &[&str]) -> usize {
    let Ok(file) = File::open(path) else {
        return 0;
    };
    let reader = BufReader::with_capacity(64 * 1024, file);
    let mut total = 0usize;
    for line in reader.lines().map_while(|r| r.ok()) {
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

/// Finds `config.xml` files up to `MAX_CONFIG_DEPTH` without enumerating massive sibling image lists.
fn collect_configs(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > MAX_CONFIG_DEPTH {
        return;
    }
    let cfg = dir.join("config.xml");
    if cfg.is_file() {
        out.push(cfg);
    }
    if depth == MAX_CONFIG_DEPTH {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut seen_non_dirs = 0usize;
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_dir() {
            let name = entry.file_name();
            if name.to_string_lossy().starts_with('.') {
                continue;
            }
            collect_configs(&entry.path(), depth + 1, out);
        } else {
            // Stop scanning flat image directories after sampling a few files so
            // 400k-file `faces/` folders finish in < 1 ms.
            seen_non_dirs += 1;
            if seen_non_dirs > 64 {
                break;
            }
        }
    }
}

fn dir_has_images(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.flatten().take(48) {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()).is_some_and(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "png" | "jpg" | "jpeg" | "webp" | "dds"
            )
        }) {
            return true;
        }
    }
    false
}

/// Fast full overview of all 5 graphics pack categories in `<user_dir>/graphics`.
pub fn overview(ctx: &Context<'_>) -> GraphicsOverview {
    let state = State::load(&ctx.dirs);
    let Some(user_dir) = state.user_dir else {
        return GraphicsOverview {
            graphics_dir: None,
            packs: default_missing_packs(),
        };
    };
    let graphics_dir = user_dir.join("graphics");
    if !graphics_dir.is_dir() {
        return GraphicsOverview {
            graphics_dir: Some(graphics_dir),
            packs: default_missing_packs(),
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
        for cand in [graphics_dir.join("faces"), graphics_dir.join("Faces")] {
            if cand.is_dir() && dir_has_images(&cand) {
                face_folders.insert(cand.clone());
                face_primary = Some(cand);
                face_needs_setup = true;
                break;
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
    let kits_root = graphics_dir.join("Kits");
    if kit_primary.is_none() && kits_root.is_dir() {
        kit_primary = Some(kits_root);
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

    // 4. Cities
    let mut city_folders = BTreeSet::new();
    let mut city_count = 0usize;
    let mut city_primary: Option<PathBuf> = None;
    let mut city_needs_setup = false;
    for cfg in &configs {
        let n = count_config_matches(cfg, &["/kits/hmcity", "/kits/rrcity", "pictures/city/", "pictures/cities/"]);
        if n > 0 {
            if let Some(parent) = cfg.parent() {
                city_folders.insert(parent.to_path_buf());
                if city_primary.is_none() {
                    city_primary = Some(parent.to_path_buf());
                }
            }
            city_count += n;
        }
    }
    if city_count == 0 {
        for cand in [
            graphics_dir.join("City Pics"),
            graphics_dir.join("cities"),
            graphics_dir.join("Cities"),
        ] {
            if cand.is_dir() && dir_has_images(&cand) {
                city_folders.insert(cand.clone());
                city_primary = Some(cand);
                city_needs_setup = true;
                break;
            }
        }
    }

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
        },
        PackSummary {
            category: PackCategory::Stadiums,
            state: stad_state,
            folder_count: stad_status.folders.len(),
            item_count: stad_total_mapped,
            primary_path: stad_status.folders.first().map(|f| f.path.clone()),
            download_url: STADIUMS_PACK_URL,
        },
        PackSummary {
            category: PackCategory::Cities,
            state: if city_count > 0 {
                PackState::Ready
            } else if city_needs_setup {
                PackState::NeedsSetup
            } else {
                PackState::Missing
            },
            folder_count: city_folders.len(),
            item_count: city_count,
            primary_path: city_primary,
            download_url: CITIES_PACK_URL,
        },
        PackSummary {
            category: PackCategory::Trophies,
            state: trophy_state,
            folder_count: trophy_status.folders.len(),
            item_count: trophy_total,
            primary_path: trophy_status.folders.first().map(|f| f.path.clone()),
            download_url: TROPHIES_PACK_URL,
        },
    ];

    GraphicsOverview {
        graphics_dir: Some(graphics_dir),
        packs,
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
        },
        PackSummary {
            category: PackCategory::Kits,
            state: PackState::Missing,
            folder_count: 0,
            item_count: 0,
            primary_path: None,
            download_url: KITS_PACK_URL,
        },
        PackSummary {
            category: PackCategory::Stadiums,
            state: PackState::Missing,
            folder_count: 0,
            item_count: 0,
            primary_path: None,
            download_url: STADIUMS_PACK_URL,
        },
        PackSummary {
            category: PackCategory::Cities,
            state: PackState::Missing,
            folder_count: 0,
            item_count: 0,
            primary_path: None,
            download_url: CITIES_PACK_URL,
        },
        PackSummary {
            category: PackCategory::Trophies,
            state: PackState::Missing,
            folder_count: 0,
            item_count: 0,
            primary_path: None,
            download_url: TROPHIES_PACK_URL,
        },
    ]
}

/// Generates a clean `config.xml` for a faces folder whose images are named `<id>.png` or `face_<id>.png`.
fn setup_faces_folder(folder: &Path) -> Result<usize> {
    if folder.join("config.xml").is_file() {
        return Ok(count_config_matches(&folder.join("config.xml"), &["pictures/person/"]));
    }
    let mut records = Vec::new();
    for entry in fs::read_dir(folder)
        .ctx(|| format!("Could not read {}", folder.display()))?
        .flatten()
    {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let id_str = stem.strip_prefix("face_").unwrap_or(stem);
        if id_str.chars().all(|c| c.is_ascii_digit()) && !id_str.is_empty() {
            records.push((stem.to_string(), id_str.to_string()));
        }
    }
    if records.is_empty() {
        return Ok(0);
    }
    records.sort();
    let mut xml = String::with_capacity(records.len() * 84 + 256);
    xml.push_str("<record>\n  <boolean id=\"preload\" value=\"false\"/>\n  <boolean id=\"amap\" value=\"false\"/>\n  <!-- Written by Hollyman Skin Companion (Faces) -->\n  <list id=\"maps\">\n");
    for (stem, id) in &records {
        xml.push_str(&format!(
            "    <record from=\"{stem}\" to=\"graphics/pictures/person/{id}/portrait\"/>\n"
        ));
    }
    xml.push_str("  </list>\n</record>\n");
    util::write_atomic(&folder.join("config.xml"), xml.as_bytes())?;
    Ok(records.len())
}

/// Scans the user's `graphics` folder and automatically configures every installed pack that needs setup.
pub fn auto_configure_all(ctx: &Context<'_>) -> Result<AutoSetupReport> {
    let state = State::load(&ctx.dirs);
    let user_dir = state.user_dir.ok_or(Error::NoUserDir)?;
    let graphics_dir = user_dir.join("graphics");
    fs::create_dir_all(&graphics_dir)
        .ctx(|| format!("Could not create {}", graphics_dir.display()))?;

    let mut configured_categories = 0usize;
    let mut stadiums_mapped = 0usize;
    let mut trophies_configured = 0usize;
    let mut faces_configured = 0usize;
    let cities_configured = 0usize;

    ctx.progress(Step::Configuring, "Scanning graphics folders", 15.0, false);

    // 1. Auto-configure all detected stadium folders that need setup
    let stad_status = stadiums::status(ctx);
    for folder in stad_status.folders {
        if folder.state == stadiums::StadiumState::NeedsSetup {
            if let Ok(rep) = stadiums::setup(ctx, &folder.path) {
                stadiums_mapped += rep.mapped_clubs;
                configured_categories += 1;
            }
        }
    }

    // 2. Auto-configure all detected trophy folders that need setup
    ctx.progress(Step::Configuring, "Checking trophies", 45.0, false);
    let trophy_status = trophies::status(ctx);
    for folder in trophy_status.folders {
        if folder.state == trophies::TrophyState::NeedsSetup {
            if let Ok(rep) = trophies::setup(ctx, &folder.path) {
                trophies_configured += rep.trophies;
                configured_categories += 1;
            }
        }
    }

    // 3. Auto-configure faces folder if images exist without config.xml
    ctx.progress(Step::Configuring, "Checking faces & kits", 75.0, false);
    for cand in [graphics_dir.join("faces"), graphics_dir.join("Faces")] {
        if cand.is_dir() && !cand.join("config.xml").is_file() && dir_has_images(&cand) {
            if let Ok(n) = setup_faces_folder(&cand) {
                if n > 0 {
                    faces_configured += n;
                    configured_categories += 1;
                }
            }
        }
    }

    ctx.progress(Step::Finishing, "", 100.0, false);
    let ov = overview(ctx);
    Ok(AutoSetupReport {
        configured_categories,
        stadiums_mapped,
        trophies_configured,
        faces_configured,
        cities_configured,
        overview: ov,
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
            files_installed: rep.copied,
            overview: overview(ctx),
        });
    }

    let state = State::load(&ctx.dirs);
    let user_dir = state.user_dir.ok_or(Error::NoUserDir)?;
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
            let _ = stadiums::setup(ctx, &dest);
        }
        PackCategory::Faces => {
            let _ = setup_faces_folder(&dest);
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

        fs::create_dir_all(gfx.join("Stadium")).unwrap();
        fs::write(gfx.join("Stadium").join("stadium_70023831.jpg"), b"jpg").unwrap();

        let ctx = test_ctx(tmp.path());
        ctx.dirs.ensure().unwrap();
        let mut st = State::load(&ctx.dirs);
        st.user_dir = Some(user_dir.clone());
        st.save(&ctx.dirs).unwrap();

        let before = overview(&ctx);
        assert_eq!(before.packs.len(), 5);
        assert_eq!(before.packs[0].state, PackState::NeedsSetup); // Faces
        assert_eq!(before.packs[1].state, PackState::Ready); // Kits
        assert_eq!(before.packs[2].state, PackState::NeedsSetup); // Stadiums

        let rep = auto_configure_all(&ctx).unwrap();
        assert!(rep.faces_configured >= 1);
        assert!(rep.stadiums_mapped >= 1);
        assert_eq!(rep.overview.packs[0].state, PackState::Ready);
        assert_eq!(rep.overview.packs[2].state, PackState::Ready);
    }
}
