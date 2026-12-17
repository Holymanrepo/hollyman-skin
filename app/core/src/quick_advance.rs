//! Built-in Clean-Room UI Enhancements for Hollyman Skin 2.0:
//!   1. Left-side Quick Advance Bar (`7D` | `30D` | localized `Next Fixture`) in `SecondaryNavigationBar`
//!   2. In-game cyclic Tactics Pitch Switcher (`FM Default` + 5 Hollyman grass styles)
//!      in `TacticalPlannerCollapsablePitchesSingle` & `TacticalPlannerTeamShapePitchHeader`
//!
//! Applies a tiny zero-SI-copyright multi-VTA binary delta (`patches/hm-quick-advance.json`)
//! to the user's own installed `ui-visualtreeassets_assets_gameworldvisualtreeassetpreload.bundle`
//! on Windows or macOS, saving an atomic SHA-256 backup first and restoring the exact original
//! on Restore / Uninstall.

use std::fs;
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::discover::GameInstall;
use crate::error::{Error, IoContext, Result};
use crate::plan;
use crate::report::Context;
use crate::state::State;
use crate::{process, status, util};

pub const BUNDLE_NAME: &str = "ui-visualtreeassets_assets_gameworldvisualtreeassetpreload.bundle";
pub const TILES_BUNDLE_NAME: &str = "ui-tileslayouts_assets_all.bundle";
pub const DELTA_REL_PATH: &str = "patches/hm-quick-advance.json";
const LZ4_BLOCK_SIZE: usize = 128 * 1024;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickAdvanceStatus {
    pub enabled: bool,
    pub show_7d: bool,
    pub show_30d: bool,
    pub show_match: bool,
    pub game_detected: bool,
    pub skin_installed: bool,
    pub delta_available: bool,
    pub can_restore: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VtaDeltaFile {
    pub schema: u32,
    #[serde(default)]
    pub bundle: Option<String>,
    #[serde(default)]
    pub patches: Vec<VtaPatchEntry>,
    #[serde(default)]
    pub bundles: Vec<VtaDeltaBundle>,
}

impl VtaDeltaFile {
    fn into_bundles(self) -> Vec<VtaDeltaBundle> {
        if self.schema >= 3 && !self.bundles.is_empty() {
            self.bundles
        } else if self.schema == 2 {
            if let Some(bundle) = self.bundle {
                if !self.patches.is_empty() {
                    return vec![VtaDeltaBundle {
                        bundle,
                        patches: self.patches,
                    }];
                }
            }
            Vec::new()
        } else {
            Vec::new()
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VtaDeltaBundle {
    pub bundle: String,
    pub patches: Vec<VtaPatchEntry>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VtaPatchEntry {
    pub asset_name: String,
    pub path_id: i64,
    pub original_sha256: String,
    pub patched_sha256: String,
    pub ops: Vec<DeltaOp>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
enum DeltaOp {
    Copy { offset: usize, len: usize },
    Insert { data: String },
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex::encode(h.finalize())
}

fn find_delta_path(skin_dir: Option<&Path>, bundled_skin: Option<&Path>) -> Option<PathBuf> {
    if let Some(s) = skin_dir {
        let p = s.join("patches").join("hm-quick-advance.json");
        if p.is_file() {
            return Some(p);
        }
    }
    if let Some(b) = bundled_skin {
        let p = b.join("patches").join("hm-quick-advance.json");
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn get_bundle_backup(state: &State, bundle_name: &str) -> Option<String> {
    if bundle_name == BUNDLE_NAME {
        state.quick_advance_backup.clone()
    } else {
        state.extra_bundle_backups.get(bundle_name).cloned()
    }
}

fn get_bundle_patched_sha(state: &State, bundle_name: &str) -> Option<String> {
    if bundle_name == BUNDLE_NAME {
        state.quick_advance_patched_sha.clone()
    } else {
        state.extra_bundle_patched_shas.get(bundle_name).cloned()
    }
}

fn set_bundle_state(state: &mut State, bundle_name: &str, backup_sha: String, patched_sha: String) {
    if bundle_name == BUNDLE_NAME {
        state.quick_advance_backup = Some(backup_sha);
        state.quick_advance_patched_sha = Some(patched_sha);
    } else {
        state.extra_bundle_backups.insert(bundle_name.to_string(), backup_sha);
        state.extra_bundle_patched_shas.insert(bundle_name.to_string(), patched_sha);
    }
}

/// Outcome of writing the built-in Hollyman UI widgets (Quick Advance bar,
/// cyclic Tactics Pitch Switcher, Retro FEA TV portal, and the 3D-framed
/// Stadium/City cards) into the game bundles.
///
/// `warning` is set whenever the widgets could **not** be written. Without
/// those widgets the game has no `hm-stadium-frame-photo` or
/// `hm-club-city-photo-wrap` element at all, so even a perfectly configured
/// `graphics` folder renders FM27's procedural 3D kit instead of the stadium
/// and city photos — which players report as "the images do not match".
#[derive(Clone, Debug, Default)]
pub struct UiPatchOutcome {
    pub applied: bool,
    pub warning: Option<String>,
}

impl UiPatchOutcome {
    fn skipped(reason: String) -> Self {
        UiPatchOutcome {
            applied: false,
            warning: Some(reason),
        }
    }
}

/// Automatically applies the built-in Hollyman UI enhancements (Quick Advance bar,
/// cyclic Tactics Pitch Switcher, and Retro FEA TV Portal layout) during `install` / `install_local_skin`.
/// Uses existing vanilla backups when upgrading from an earlier Hollyman patch.
pub fn ensure_installed(
    ctx: &Context<'_>,
    game: &GameInstall,
    skin_dir: &Path,
    state: &mut State,
) -> Result<UiPatchOutcome> {
    // Every early return here used to be a bare `Ok(false)` that the callers
    // discarded, so a machine where this silently failed never got the stadium
    // and city photo cards and nothing ever said why.
    if process::game_running(&game.root) {
        return Ok(UiPatchOutcome::skipped(
            "Football Manager 27 is running, so the game's UI files were left untouched. \
             Close the game and install again — until that step runs, the stadium and city \
             photo cards cannot appear."
                .to_string(),
        ));
    }
    if !util::probe_writable(&game.bundle_dir) {
        return Ok(UiPatchOutcome::skipped(format!(
            "The stadium and city photo cards were not added to the game. {}",
            crate::apply::not_writable(&game.bundle_dir, Some(game), ctx.platform),
        )));
    }
    let Some(delta_path) = find_delta_path(Some(skin_dir), None) else {
        return Ok(UiPatchOutcome::skipped(
            "patches/hm-quick-advance.json is missing from the installed skin, so the \
             stadium and city photo cards were not added. Reinstall the skin."
                .to_string(),
        ));
    };

    let delta_text = fs::read_to_string(&delta_path)
        .ctx(|| format!("Could not read {}", delta_path.display()))?;
    let delta_file: VtaDeltaFile = serde_json::from_str(&delta_text)
        .map_err(|e| Error::other(format!("Invalid Hollyman UI delta file: {e}")))?;
    let target_bundles = delta_file.into_bundles();
    if target_bundles.is_empty() {
        return Ok(UiPatchOutcome::skipped(
            "The Hollyman UI patch file contains no game bundles, so the stadium and city \
             photo cards were not added. Reinstall the skin."
                .to_string(),
        ));
    }

    let mut applied_any = false;
    let mut problems: Vec<String> = Vec::new();
    for delta in &target_bundles {
        if delta.patches.is_empty() {
            continue;
        }
        let bundle_path = game.bundle_dir.join(&delta.bundle);
        if !bundle_path.is_file() {
            problems.push(format!("{} is missing from the game folder", delta.bundle));
            continue;
        }

        let on_disk_bytes = fs::read(&bundle_path)
            .ctx(|| format!("Could not read {}", bundle_path.display()))?;
        let on_disk_sha = sha256_hex(&on_disk_bytes);

        // Choose base bundle: if on-disk is our previous patch and we still have the
        // clean vanilla backup, upgrade cleanly from that backup. If an earlier alpha
        // build pruned the backup, fall through to on-disk bytes so self-healing can
        // keep already-current assets and patch any newly added vanilla assets!
        let existing_backup_sha = get_bundle_backup(state, &delta.bundle);
        let (base_bytes, recorded_vanilla_sha, should_save_backup) =
            if get_bundle_patched_sha(state, &delta.bundle).as_deref() == Some(on_disk_sha.as_str())
            {
                if let Some(ref backup_sha) = existing_backup_sha {
                    let backup_path = ctx.dirs.backup_file(ctx.platform, backup_sha);
                    if backup_path.is_file() {
                        let b = fs::read(&backup_path)
                            .ctx(|| format!("Could not read backup {}", backup_path.display()))?;
                        (b, backup_sha.clone(), true)
                    } else {
                        (on_disk_bytes, backup_sha.clone(), false)
                    }
                } else {
                    (on_disk_bytes, on_disk_sha.clone(), false)
                }
            } else {
                (on_disk_bytes, on_disk_sha.clone(), true)
            };

        let patched_bytes = match patch_unityfs_bundle(&base_bytes, delta) {
            Ok(bytes) => bytes,
            Err(err) => {
                ctx.log(format!(
                    "Skipped built-in UI enhancements for {}: {err}",
                    delta.bundle
                ));
                problems.push(format!("{} ({err})", delta.bundle));
                continue;
            }
        };
        let patched_sha = sha256_hex(&patched_bytes);
        if patched_sha == on_disk_sha {
            applied_any = true;
            continue;
        }

        // Back up clean vanilla bundle atomically before swapping (only when base is vanilla)
        if should_save_backup {
            let backup_path = ctx.dirs.backup_file(ctx.platform, &recorded_vanilla_sha);
            if !backup_path.is_file() {
                util::write_atomic(&backup_path, &base_bytes)?;
            }
        }

        if let Err(err) = util::write_atomic(&bundle_path, &patched_bytes) {
            ctx.log(format!("Could not update {}: {err}", bundle_path.display()));
            problems.push(format!("{} could not be updated ({err})", delta.bundle));
            continue;
        }
        set_bundle_state(state, &delta.bundle, recorded_vanilla_sha, patched_sha);
        applied_any = true;
        ctx.log(format!(
            "Applied Hollyman UI enhancements to {}",
            bundle_path.display()
        ));
    }

    if applied_any {
        state.quick_advance_enabled = true;
    }
    let warning = if problems.is_empty() {
        if applied_any {
            None
        } else {
            Some(
                "No game UI file could be updated, so the stadium and city photo cards are \
                 missing. Reinstall the skin, and make sure Football Manager 27 is closed."
                    .to_string(),
            )
        }
    } else if applied_any {
        Some(format!(
            "Only part of the stadium and city photo cards were added to the game: {}.",
            problems.join("; ")
        ))
    } else {
        Some(format!(
            "The stadium and city photo cards were not added to the game: {}.",
            problems.join("; ")
        ))
    };
    if let Some(ref warning) = warning {
        ctx.log(warning.clone());
    }
    Ok(UiPatchOutcome {
        applied: applied_any,
        warning,
    })
}

pub fn status(ctx: &Context<'_>, bundled_skin: Option<&Path>) -> QuickAdvanceStatus {
    let mut state = State::load(&ctx.dirs);
    let (game, _, _) = status::resolve_folders(ctx, &mut state);
    let skin_dir = state.user_dir.as_deref().map(plan::skin_dir);
    let skin_installed = skin_dir.as_deref().is_some_and(|s| s.join("skin.json").is_file());
    let delta_available = find_delta_path(skin_dir.as_deref(), bundled_skin).is_some();
    let can_restore = state
        .quick_advance_backup
        .as_deref()
        .is_some_and(|h| ctx.dirs.backup_file(ctx.platform, h).is_file());

    let enabled = if let Some(ref g) = game {
        let bpath = g.bundle_dir.join(BUNDLE_NAME);
        if let (Some(patched_sha), Ok(bytes)) = (state.quick_advance_patched_sha.as_deref(), fs::read(&bpath)) {
            sha256_hex(&bytes) == patched_sha
        } else {
            false
        }
    } else {
        state.quick_advance_enabled
    };

    QuickAdvanceStatus {
        enabled,
        show_7d: true,
        show_30d: true,
        show_match: true,
        game_detected: game.is_some(),
        skin_installed,
        delta_available,
        can_restore,
    }
}

pub fn set_enabled(
    ctx: &Context<'_>,
    enabled: bool,
    bundled_skin: Option<&Path>,
) -> Result<QuickAdvanceStatus> {
    ctx.dirs.ensure()?;
    let mut state = State::load(&ctx.dirs);
    let (game, _, _) = status::resolve_folders(ctx, &mut state);
    let game = game.ok_or(Error::NoGame)?;
    if process::game_running(&game.root) {
        return Err(Error::GameRunning);
    }

    if enabled {
        let skin_dir = state
            .user_dir
            .as_deref()
            .map(plan::skin_dir)
            .filter(|s| s.join("patches").join("hm-quick-advance.json").is_file())
            .or_else(|| bundled_skin.map(Path::to_path_buf))
            .ok_or_else(|| Error::other("Hollyman UI delta file is missing. Reinstall the skin first."))?;
        let outcome = ensure_installed(ctx, &game, &skin_dir, &mut state)?;
        if let Some(warning) = outcome.warning {
            return Err(Error::other(warning));
        }
        state.save(&ctx.dirs)?;    } else {
        restore_bundle_inner(ctx, &game, &mut state)?;
        state.quick_advance_enabled = false;
        state.save(&ctx.dirs)?;
    }
    Ok(status(ctx, bundled_skin))
}

pub fn set_buttons(
    ctx: &Context<'_>,
    _show_7d: bool,
    _show_30d: bool,
    _show_match: bool,
    bundled_skin: Option<&Path>,
) -> Result<QuickAdvanceStatus> {
    Ok(status(ctx, bundled_skin))
}

#[derive(Clone, Debug, Default)]
pub struct QuickRestoreOutcome {
    pub restored: Vec<String>,
    pub missing_backup: Vec<String>,
}

/// Called by `restore::restore` and `restore::uninstall` so original game files are always put back.
/// Never aborts uninstall/restore if an earlier alpha pruned a backup — reports any missing backup gracefully instead.
pub fn restore_if_patched(
    ctx: &Context<'_>,
    game: &GameInstall,
    state: &mut State,
) -> Result<QuickRestoreOutcome> {
    if state.quick_advance_patched_sha.is_none()
        && state.extra_bundle_patched_shas.is_empty()
        && !state.quick_advance_enabled
    {
        return Ok(QuickRestoreOutcome::default());
    }
    let outcome = restore_bundles_graceful(ctx, game, state)?;
    state.quick_advance_enabled = false;
    Ok(outcome)
}

enum OneRestore {
    Restored,
    MissingBackup,
    NotNeeded,
}

fn restore_one_bundle(
    ctx: &Context<'_>,
    game: &GameInstall,
    bundle_name: &str,
    backup_sha: Option<&str>,
    patched_sha: Option<&str>,
) -> Result<OneRestore> {
    let bundle_path = game.bundle_dir.join(bundle_name);
    if !bundle_path.is_file() {
        return Ok(OneRestore::NotNeeded);
    }
    let on_disk = fs::read(&bundle_path)
        .ctx(|| format!("Could not read {}", bundle_path.display()))?;
    let on_disk_sha = sha256_hex(&on_disk);
    if patched_sha != Some(on_disk_sha.as_str()) {
        // Already vanilla or replaced by the game — no backup needed.
        return Ok(OneRestore::NotNeeded);
    }
    let Some(backup_sha) = backup_sha else {
        return Ok(OneRestore::MissingBackup);
    };
    let backup_path = ctx.dirs.backup_file(ctx.platform, backup_sha);
    if !backup_path.is_file() {
        return Ok(OneRestore::MissingBackup);
    }
    let orig = fs::read(&backup_path)
        .ctx(|| format!("Could not read backup {}", backup_path.display()))?;
    util::write_atomic(&bundle_path, &orig)?;
    Ok(OneRestore::Restored)
}

fn restore_bundles_graceful(
    ctx: &Context<'_>,
    game: &GameInstall,
    state: &mut State,
) -> Result<QuickRestoreOutcome> {
    let mut outcome = QuickRestoreOutcome::default();

    match restore_one_bundle(
        ctx,
        game,
        BUNDLE_NAME,
        state.quick_advance_backup.as_deref(),
        state.quick_advance_patched_sha.as_deref(),
    )? {
        OneRestore::Restored => {
            outcome.restored.push(BUNDLE_NAME.to_string());
            state.quick_advance_patched_sha = None;
        }
        OneRestore::MissingBackup => {
            outcome.missing_backup.push(BUNDLE_NAME.to_string());
        }
        OneRestore::NotNeeded => {
            state.quick_advance_patched_sha = None;
        }
    }

    let extra_keys: Vec<String> = state.extra_bundle_patched_shas.keys().cloned().collect();
    for bname in extra_keys {
        let backup_sha = state.extra_bundle_backups.get(&bname).cloned();
        let patched_sha = state.extra_bundle_patched_shas.get(&bname).cloned();
        match restore_one_bundle(
            ctx,
            game,
            &bname,
            backup_sha.as_deref(),
            patched_sha.as_deref(),
        )? {
            OneRestore::Restored => {
                outcome.restored.push(bname.clone());
                state.extra_bundle_patched_shas.remove(&bname);
            }
            OneRestore::MissingBackup => {
                outcome.missing_backup.push(bname);
            }
            OneRestore::NotNeeded => {
                state.extra_bundle_patched_shas.remove(&bname);
            }
        }
    }

    Ok(outcome)
}

fn restore_bundle_inner(ctx: &Context<'_>, game: &GameInstall, state: &mut State) -> Result<bool> {
    let outcome = restore_bundles_graceful(ctx, game, state)?;
    if let Some(missing) = outcome.missing_backup.first() {
        return Err(Error::other(format!(
            "The original game bundle backup for {missing} is missing. Use Steam / Xbox Verify Game Files to restore it."
        )));
    }
    Ok(!outcome.restored.is_empty())
}

// ============================================================================
// Pure-Rust UnityFS v8 + SerializedFile v22 Multi-VTA Surgical Delta Patcher
// ============================================================================

fn read_cstr(buf: &[u8], pos: &mut usize) -> Result<String> {
    let end = buf[*pos..]
        .iter()
        .position(|&b| b == 0)
        .ok_or_else(|| Error::other("Unexpected EOF reading UnityFS string"))?;
    let s = std::str::from_utf8(&buf[*pos..*pos + end])
        .map_err(|_| Error::other("Invalid UTF-8 in UnityFS header"))?
        .to_string();
    *pos += end + 1;
    Ok(s)
}

fn read_u16_be(buf: &[u8], pos: &mut usize) -> Result<u16> {
    let b: [u8; 2] = buf
        .get(*pos..*pos + 2)
        .ok_or_else(|| Error::other("Unexpected EOF reading u16"))?
        .try_into()
        .unwrap();
    *pos += 2;
    Ok(u16::from_be_bytes(b))
}

fn read_u32_be(buf: &[u8], pos: &mut usize) -> Result<u32> {
    let b: [u8; 4] = buf
        .get(*pos..*pos + 4)
        .ok_or_else(|| Error::other("Unexpected EOF reading u32"))?
        .try_into()
        .unwrap();
    *pos += 4;
    Ok(u32::from_be_bytes(b))
}

fn read_u64_be(buf: &[u8], pos: &mut usize) -> Result<u64> {
    let b: [u8; 8] = buf
        .get(*pos..*pos + 8)
        .ok_or_else(|| Error::other("Unexpected EOF reading u64"))?
        .try_into()
        .unwrap();
    *pos += 8;
    Ok(u64::from_be_bytes(b))
}

fn apply_delta_ops(orig: &[u8], ops: &[DeltaOp]) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(orig.len() + 8192);
    for op in ops {
        match op {
            DeltaOp::Copy { offset, len } => {
                let end = offset
                    .checked_add(*len)
                    .ok_or_else(|| Error::other("Delta copy overflow"))?;
                let slice = orig
                    .get(*offset..end)
                    .ok_or_else(|| Error::other("Delta copy out of bounds"))?;
                out.extend_from_slice(slice);
            }
            DeltaOp::Insert { data } => {
                let bytes = BASE64
                    .decode(data)
                    .map_err(|e| Error::other(format!("Invalid base64 in delta: {e}")))?;
                out.extend_from_slice(&bytes);
            }
        }
    }
    Ok(out)
}

fn patch_unityfs_bundle(raw: &[u8], delta: &VtaDeltaBundle) -> Result<Vec<u8>> {
    let mut pos = 0usize;
    let sig = read_cstr(raw, &mut pos)?;
    if sig != "UnityFS" {
        return Err(Error::other(format!("Unexpected bundle signature: {sig}")));
    }
    let version = read_u32_be(raw, &mut pos)?;
    let version_player = read_cstr(raw, &mut pos)?;
    let version_engine = read_cstr(raw, &mut pos)?;
    let _size = read_u64_be(raw, &mut pos)?;
    let csize = read_u32_be(raw, &mut pos)? as usize;
    let usize_info = read_u32_be(raw, &mut pos)? as usize;
    let flags = read_u32_be(raw, &mut pos)?;

    if version >= 7 || (flags & 0x200) != 0 {
        pos = (pos + 15) & !15;
    }

    let info_at_end = (flags & 0x80) != 0;
    let info_comp = flags & 0x3F;
    let info_slice = if info_at_end {
        raw.get(raw.len().saturating_sub(csize)..)
    } else {
        raw.get(pos..pos + csize)
    }
    .ok_or_else(|| Error::other("UnityFS blocks info out of bounds"))?;

    let blocks_info = match info_comp {
        0 => info_slice.to_vec(),
        2 | 3 => lz4_flex::block::decompress(info_slice, usize_info)
            .map_err(|e| Error::other(format!("UnityFS LZ4 blocks info decompress failed: {e}")))?,
        other => {
            return Err(Error::other(format!(
                "Unsupported UnityFS blocks info compression: {other}"
            )))
        }
    };

    let mut bp = 0usize;
    if blocks_info.len() < 20 {
        return Err(Error::other("Truncated UnityFS blocks info"));
    }
    let hash_bytes: [u8; 16] = blocks_info[0..16].try_into().unwrap();
    bp += 16;
    let block_count = read_u32_be(&blocks_info, &mut bp)? as usize;
    let mut blocks = Vec::with_capacity(block_count);
    let mut total_uncompressed = 0usize;
    for _ in 0..block_count {
        let u = read_u32_be(&blocks_info, &mut bp)? as usize;
        let c = read_u32_be(&blocks_info, &mut bp)? as usize;
        let fl = read_u16_be(&blocks_info, &mut bp)?;
        total_uncompressed += u;
        blocks.push((u, c, fl));
    }
    let node_count = read_u32_be(&blocks_info, &mut bp)? as usize;
    if node_count != 1 {
        return Err(Error::other(format!(
            "Expected single CAB node in bundle, found {node_count}"
        )));
    }
    let node_off = read_u64_be(&blocks_info, &mut bp)?;
    let _node_sz = read_u64_be(&blocks_info, &mut bp)?;
    let node_flags = read_u32_be(&blocks_info, &mut bp)?;
    let node_path = read_cstr(&blocks_info, &mut bp)?;
    if node_off != 0 {
        return Err(Error::other("Unexpected non-zero CAB offset in UnityFS"));
    }

    let mut data_pos = if info_at_end { pos } else { pos + csize };
    if (flags & 0x200) != 0 {
        data_pos = (data_pos + 15) & !15;
    }

    // Decompress CAB payload
    let mut cab = Vec::with_capacity(total_uncompressed + 262_144);
    for (u, c, fl) in blocks {
        let chunk = raw
            .get(data_pos..data_pos + c)
            .ok_or_else(|| Error::other("UnityFS block data truncated"))?;
        data_pos += c;
        match fl & 0x3F {
            0 => cab.extend_from_slice(chunk),
            2 | 3 => {
                let dec = lz4_flex::block::decompress(chunk, u)
                    .map_err(|e| Error::other(format!("UnityFS block decompress failed: {e}")))?;
                cab.extend_from_slice(&dec);
            }
            other => {
                return Err(Error::other(format!(
                    "Unsupported UnityFS data block compression: {other}"
                )))
            }
        }
    }

    // Parse SerializedFile v22 header (little-endian)
    if cab.len() < 48 {
        return Err(Error::other("SerializedFile too small"));
    }
    let sf_ver = u32::from_be_bytes(cab[8..12].try_into().unwrap());
    let sf_endian = cab[16];
    if sf_ver < 22 || sf_endian != 0 {
        return Err(Error::other(format!(
            "Unsupported SerializedFile header (version={sf_ver}, endian={sf_endian})"
        )));
    }
    let file_size = u64::from_be_bytes(cab[24..32].try_into().unwrap()) as usize;
    let data_offset = u64::from_be_bytes(cab[32..40].try_into().unwrap()) as usize;
    if file_size > cab.len() || data_offset >= file_size {
        return Err(Error::other("Corrupt SerializedFile v22 offsets"));
    }

    // Apply every VTA patch entry via 8-byte-aligned append (zero disruption to other 10,285 objects)
    let mut patched_count = 0usize;
    for entry in &delta.patches {
        let pid_le = entry.path_id.to_le_bytes();
        let mut found_entry: Option<(usize, usize, usize)> = None;
        let mut already_patched = false;
        let mut search_from = 48usize;
        while search_from + 20 <= data_offset {
            if let Some(rel) = cab[search_from..data_offset]
                .windows(8)
                .position(|w| w == pid_le)
            {
                let entry_pos = search_from + rel;
                if entry_pos + 20 <= data_offset {
                    let bstart =
                        u64::from_le_bytes(cab[entry_pos + 8..entry_pos + 16].try_into().unwrap())
                            as usize;
                    let bsize =
                        u32::from_le_bytes(cab[entry_pos + 16..entry_pos + 20].try_into().unwrap())
                            as usize;
                    if let Some(abs_start) = data_offset.checked_add(bstart) {
                        if let Some(abs_end) = abs_start.checked_add(bsize) {
                            if abs_end <= cab.len() && bsize >= 16 && bsize < 10_000_000 {
                                let obj_sha = sha256_hex(&cab[abs_start..abs_end]);
                                if obj_sha == entry.original_sha256 {
                                    found_entry = Some((entry_pos, abs_start, bsize));
                                    break;
                                } else if obj_sha == entry.patched_sha256 {
                                    already_patched = true;
                                    break;
                                }
                            }
                        }
                    }
                }
                search_from = entry_pos + 1;
            } else {
                break;
            }
        }

        if already_patched {
            continue;
        }

        let (entry_pos, orig_abs, orig_len) = found_entry.ok_or_else(|| {
            Error::other(format!(
                "FM27's {} does not match the supported vanilla version.",
                entry.asset_name
            ))
        })?;

        let patched_obj = apply_delta_ops(&cab[orig_abs..orig_abs + orig_len], &entry.ops)?;
        if sha256_hex(&patched_obj) != entry.patched_sha256 {
            return Err(Error::other(format!(
                "Patched {} checksum verification failed.",
                entry.asset_name
            )));
        }

        while cab.len() % 8 != 0 {
            cab.push(0);
        }
        let new_byte_start = (cab.len() - data_offset) as u64;
        let new_byte_size = patched_obj.len() as u32;
        cab.extend_from_slice(&patched_obj);

        cab[entry_pos + 8..entry_pos + 16].copy_from_slice(&new_byte_start.to_le_bytes());
        cab[entry_pos + 16..entry_pos + 20].copy_from_slice(&new_byte_size.to_le_bytes());
        patched_count += 1;
    }

    if patched_count == 0 {
        return Ok(raw.to_vec());
    }

    let new_file_size = cab.len() as u64;
    cab[24..32].copy_from_slice(&new_file_size.to_be_bytes());

    // Re-pack into standard UnityFS v8 with 128 KB LZ4 blocks
    let mut new_blocks_meta: Vec<(u32, u32, u16)> = Vec::new();
    let mut compressed_data = Vec::with_capacity(raw.len() + 131_072);
    for chunk in cab.chunks(LZ4_BLOCK_SIZE) {
        let comp = lz4_flex::block::compress(chunk);
        if comp.len() < chunk.len() {
            new_blocks_meta.push((chunk.len() as u32, comp.len() as u32, 0x0002));
            compressed_data.extend_from_slice(&comp);
        } else {
            new_blocks_meta.push((chunk.len() as u32, chunk.len() as u32, 0x0000));
            compressed_data.extend_from_slice(chunk);
        }
    }

    let mut new_bi = Vec::with_capacity(32 + new_blocks_meta.len() * 10 + 32 + node_path.len());
    new_bi.extend_from_slice(&hash_bytes);
    new_bi.extend_from_slice(&(new_blocks_meta.len() as u32).to_be_bytes());
    for (u, c, fl) in &new_blocks_meta {
        new_bi.extend_from_slice(&u.to_be_bytes());
        new_bi.extend_from_slice(&c.to_be_bytes());
        new_bi.extend_from_slice(&fl.to_be_bytes());
    }
    new_bi.extend_from_slice(&1u32.to_be_bytes());
    new_bi.extend_from_slice(&0u64.to_be_bytes());
    new_bi.extend_from_slice(&new_file_size.to_be_bytes());
    new_bi.extend_from_slice(&node_flags.to_be_bytes());
    new_bi.extend_from_slice(node_path.as_bytes());
    new_bi.push(0);

    let comp_bi = lz4_flex::block::compress(&new_bi);
    let out_flags: u32 = 0x242;

    let mut out = Vec::with_capacity(128 + comp_bi.len() + compressed_data.len());
    out.extend_from_slice(b"UnityFS\0");
    out.extend_from_slice(&version.to_be_bytes());
    out.extend_from_slice(version_player.as_bytes());
    out.push(0);
    out.extend_from_slice(version_engine.as_bytes());
    out.push(0);
    let size_pos = out.len();
    out.extend_from_slice(&0u64.to_be_bytes());
    out.extend_from_slice(&(comp_bi.len() as u32).to_be_bytes());
    out.extend_from_slice(&(new_bi.len() as u32).to_be_bytes());
    out.extend_from_slice(&out_flags.to_be_bytes());
    while out.len() % 16 != 0 {
        out.push(0);
    }
    out.extend_from_slice(&comp_bi);
    while out.len() % 16 != 0 {
        out.push(0);
    }
    out.extend_from_slice(&compressed_data);
    let total_size = out.len() as u64;
    out[size_pos..size_pos + 8].copy_from_slice(&total_size.to_be_bytes());

    Ok(out)
}

/// Applies the first bundle of a Schema-3 VTA delta to raw bundle bytes.
///
/// Shared with the optional startup-boost extra so both use the same verified
/// patcher instead of a second implementation.
pub(crate) fn apply_vta_delta(raw: &[u8], delta_text: &str) -> Result<Vec<u8>> {
    let file: VtaDeltaFile = serde_json::from_str(delta_text)
        .map_err(|e| Error::other(format!("Invalid Hollyman UI delta file: {e}")))?;
    let bundles = file.into_bundles();
    let bundle = bundles
        .first()
        .ok_or_else(|| Error::other("The Hollyman UI delta file contains no bundles."))?;
    patch_unityfs_bundle(raw, bundle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delta_v3_parses_and_patches_all_bundles() {
        let delta_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("skin")
            .join("hollyman-27")
            .join("patches")
            .join("hm-quick-advance.json");
        if delta_path.is_file() {
            let text = fs::read_to_string(&delta_path).unwrap();
            let file: VtaDeltaFile = serde_json::from_str(&text).unwrap();
            assert_eq!(file.schema, 3);
            let bundles = file.into_bundles();
            assert_eq!(bundles.len(), 3);
            assert_eq!(bundles[0].bundle, BUNDLE_NAME);
            assert_eq!(bundles[0].patches.len(), 10);
            assert_eq!(bundles[1].bundle, TILES_BUNDLE_NAME);
            assert_eq!(bundles[1].patches.len(), 5);
            assert_eq!(
                bundles[2].bundle,
                "ui-visualtreeassets_assets_globalvisualtreeassetpreload.bundle"
            );
            // The global bundle carries the two calendar cards and, when the
            // match-face experiment is enabled, the in-match position cell.
            assert!(bundles[2].patches.len() >= 2);
            assert!(bundles[2]
                .patches
                .iter()
                .any(|p| p.asset_name == "CalendarFixtureCard_MaxRes"));

            let vanilla_dir = Path::new(r"D:\FM27 YEDEK\YEDEK KLASÖRÜ\StandaloneWindows64");
            for b in &bundles {
                let vanilla = vanilla_dir.join(&b.bundle);
                if vanilla.is_file() {
                    let orig = fs::read(&vanilla).unwrap();
                    let patched = patch_unityfs_bundle(&orig, b).unwrap();
                    assert!(patched.len() > orig.len() / 2);
                    // Self-healing idempotency: re-applying full delta to an already-patched bundle succeeds
                    let repatched = patch_unityfs_bundle(&patched, b).unwrap();
                    assert_eq!(repatched.len(), patched.len());
                    // Self-healing upgrade from alpha.4 (first 3 patches only) -> full 7 patches
                    if b.patches.len() > 3 {
                        let partial = VtaDeltaBundle {
                            bundle: b.bundle.clone(),
                            patches: b.patches[..3].to_vec(),
                        };
                        let alpha4_bundle = patch_unityfs_bundle(&orig, &partial).unwrap();
                        let healed = patch_unityfs_bundle(&alpha4_bundle, b).unwrap();
                        assert!(healed.len() > alpha4_bundle.len());
                    }
                    if let Ok(out_dir) = std::env::var("HM_QA_TEST_DIR") {
                        fs::write(Path::new(&out_dir).join(&b.bundle), &patched).unwrap();
                    }
                }
            }
        }
    }
}
