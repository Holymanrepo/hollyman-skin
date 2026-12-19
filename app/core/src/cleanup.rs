//! Removes leftovers from older Hollyman versions.
//!
//! Runs on Companion launch and after an install. It never touches the user's
//! graphics packs, the active skin, the current EXE, the newest EXE backup,
//! current bundle backups or `config.xml.hollyman-backup` files.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::Result;
use crate::report::Context;
use crate::slots::{SlotKind, LINK_VERSION};
use crate::state::State;
use crate::util;

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupReport {
    pub exe_backups_removed: usize,
    pub link_archives_removed: usize,
    pub link_farms_removed: usize,
    pub legacy_state_fields_cleared: usize,
    pub slot_entries_cleared: usize,
    pub bytes_freed: u64,
    pub failed: usize,
}

fn is_link_farm(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    low.starts_with("hollyman") && low.ends_with("links")
}

fn is_exe_backup(name: &str) -> bool {
    name.to_ascii_lowercase().starts_with("hollyman-companion.exe.bak-")
}

fn file_bytes(path: &Path) -> u64 {
    fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

/// Removes the old EXE backups except the newest one.
fn cleanup_exe_backups(ctx: &Context<'_>, report: &mut CleanupReport) {
    let root = ctx.dirs.root();
    let Ok(entries) = fs::read_dir(root) else { return };
    let mut backups: Vec<PathBuf> = entries
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .filter(|e| is_exe_backup(&e.file_name().to_string_lossy()))
        .map(|e| e.path())
        .collect();
    backups.sort_by(|a, b| {
        let ta = fs::metadata(a).and_then(|m| m.modified()).ok();
        let tb = fs::metadata(b).and_then(|m| m.modified()).ok();
        tb.cmp(&ta)
    });
    // A 0-byte or unreadable backup is not a rollback point: drop it and keep
    // the newest valid one only.
    let mut valid: Vec<PathBuf> = Vec::new();
    for path in backups {
        let bytes = file_bytes(&path);
        if bytes == 0 {
            match fs::remove_file(&path) {
                Ok(()) => {
                    report.exe_backups_removed += 1;
                    ctx.log(format!("Removed corrupt 0-byte Companion backup {}", path.display()));
                }
                Err(error) => {
                    report.failed += 1;
                    ctx.log(format!("Could not remove {}: {error}", path.display()));
                }
            }
        } else {
            valid.push(path);
        }
    }
    for path in valid.into_iter().skip(1) {
        let bytes = file_bytes(&path);
        match fs::remove_file(&path) {
            Ok(()) => {
                report.exe_backups_removed += 1;
                report.bytes_freed += bytes;
                ctx.log(format!("Removed old Companion backup {} ({bytes} bytes)", path.display()));
            }
            Err(error) => {
                report.failed += 1;
                ctx.log(format!("Could not remove {}: {error}", path.display()));
            }
        }
    }
}

/// Removes link archives owned by older Hollyman versions.
fn cleanup_link_archives(ctx: &Context<'_>, report: &mut CleanupReport) {
    // Sibling of AppDirs: %LOCALAPPDATA%\HollymanSkin in production, a temp
    // folder in tests. Never the real user folder during a test.
    let Some(base) = ctx.dirs.root().parent().map(|parent| parent.join("HollymanSkin")) else {
        return;
    };
    let Ok(entries) = fs::read_dir(&base) else { return };
    for entry in entries.flatten() {
        if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name == LINK_VERSION || !name.chars().any(|c| c.is_ascii_digit()) {
            continue;
        }
        let path = entry.path();
        // A restored config archive is a rollback source: never delete it.
        if contains_restored(&path) {
            ctx.log(format!("Kept {}: it holds a restored config archive", path.display()));
            continue;
        }
        let bytes = dir_bytes(&path);
        match util::remove_dir_retry(&path) {
            Ok(()) => {
                report.link_archives_removed += 1;
                report.bytes_freed += bytes;
                ctx.log(format!("Removed old link archive {} ({bytes} bytes)", path.display()));
            }
            Err(error) => {
                report.failed += 1;
                ctx.log(format!("Could not remove {}: {error}", path.display()));
            }
        }
    }
}

fn contains_restored(path: &Path) -> bool {
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            if entry.file_name().eq_ignore_ascii_case("restored") {
                return true;
            }
            stack.push(entry.path());
        }
    }
    false
}

fn dir_bytes(path: &Path) -> u64 {
    let mut total = 0;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            match entry.file_type() {
                Ok(t) if t.is_dir() => stack.push(p),
                Ok(t) if t.is_file() => total += file_bytes(&p),
                _ => {}
            }
        }
    }
    total
}

/// Moves old `Hollyman * Links` folders to the archive; if that is impossible
/// they are removed junction-safely. Source packs are never followed.
fn cleanup_link_farms(ctx: &Context<'_>, user_dir: &Path, report: &mut CleanupReport) {
    let graphics = user_dir.join("graphics");
    let archive = dirs::data_local_dir()
        .map(|d| d.join("HollymanSkin").join(LINK_VERSION).join("archive").join("graphics-links"))
        .unwrap_or_else(|| PathBuf::from("archive").join("graphics-links"));
    let Ok(entries) = fs::read_dir(&graphics) else { return };
    for entry in entries.flatten() {
        if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if !is_link_farm(&name) {
            continue;
        }
        let path = entry.path();
        let target = archive.join(&name);
        let moved = fs::create_dir_all(&archive).is_ok()
            && !target.exists()
            && fs::rename(&path, &target).is_ok();
        if moved {
            report.link_farms_removed += 1;
            ctx.log(format!("Moved old link folder {} to {}", path.display(), target.display()));
            continue;
        }
        let (removed, failed) = crate::stadiums::remove_link_farms(user_dir);
        if removed > 0 {
            report.link_farms_removed += removed;
            ctx.log(format!("Removed {removed} old Hollyman link folder(s) safely"));
        }
        report.failed += failed;
        if failed > 0 {
            ctx.log(format!("{failed} old link folder(s) could not be removed"));
        }
        return;
    }
}

/// Clears legacy state fields after moving their paths into the slot model.
fn cleanup_state(state: &mut State, report: &mut CleanupReport) {
    if !state.external_stadium_dirs.is_empty() {
        if state.graphics_slots.get(SlotKind::StadiumBg).is_none() {
            if let Some(dir) = state.external_stadium_dirs.iter().find(|d| d.is_dir()).cloned() {
                state.graphics_slots.set(SlotKind::StadiumBg, Some(dir));
                report.slot_entries_cleared += 1;
            }
        }
        state.external_stadium_dirs.clear();
        report.legacy_state_fields_cleared += 1;
    }
    if !state.external_city_dirs.is_empty() {
        if state.graphics_slots.get(SlotKind::City).is_none() {
            if let Some(dir) = state.external_city_dirs.iter().find(|d| d.is_dir()).cloned() {
                state.graphics_slots.set(SlotKind::City, Some(dir));
                report.slot_entries_cleared += 1;
            }
        }
        state.external_city_dirs.clear();
        report.legacy_state_fields_cleared += 1;
    }
    // Drop slot paths that no longer exist.
    for kind in SlotKind::ALL {
        if let Some(path) = state.graphics_slots.get(kind).cloned() {
            if !path.is_dir() {
                state.graphics_slots.set(kind, None);
                report.slot_entries_cleared += 1;
            }
        }
    }
}

/// Idempotent cleanup of old Hollyman versions.
pub fn cleanup_legacy_versions(ctx: &Context<'_>, state: &mut State) -> Result<CleanupReport> {
    let mut probe = state.clone();
    let (game, _, _) = crate::status::resolve_folders(ctx, &mut probe);
    if game.is_some_and(|game| crate::process::game_running(&game.root)) {
        return Err(crate::Error::GameRunning);
    }
    let mut report = CleanupReport::default();
    cleanup_exe_backups(ctx, &mut report);
    cleanup_link_archives(ctx, &mut report);
    if let Some(user_dir) = state.user_dir.clone() {
        cleanup_link_farms(ctx, &user_dir, &mut report);
    }
    cleanup_state(state, &mut report);
    state.save(&ctx.dirs)?;
    ctx.log(format!(
        "Legacy cleanup: {} exe backup(s), {} link archive(s), {} link folder(s), {} state field(s), {} slot entr(ies), {} bytes freed, {} failed",
        report.exe_backups_removed,
        report.link_archives_removed,
        report.link_farms_removed,
        report.legacy_state_fields_cleared,
        report.slot_entries_cleared,
        report.bytes_freed,
        report.failed
    ));
    Ok(report)
}
