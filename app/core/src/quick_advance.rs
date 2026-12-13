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
struct VtaDeltaBundle {
    pub schema: u32,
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

/// Automatically applies the built-in Hollyman UI enhancements (Quick Advance bar +
/// cyclic Tactics Pitch Switcher) during `install` / `install_local_skin`.
/// Uses the existing vanilla backup when upgrading from an earlier Hollyman patch.
pub fn ensure_installed(
    ctx: &Context<'_>,
    game: &GameInstall,
    skin_dir: &Path,
    state: &mut State,
) -> Result<bool> {
    if process::game_running(&game.root) || !util::probe_writable(&game.bundle_dir) {
        return Ok(false);
    }
    let Some(delta_path) = find_delta_path(Some(skin_dir), None) else {
        return Ok(false);
    };
    let bundle_path = game.bundle_dir.join(BUNDLE_NAME);
    if !bundle_path.is_file() {
        return Ok(false);
    }

    let delta_text = fs::read_to_string(&delta_path)
        .ctx(|| format!("Could not read {}", delta_path.display()))?;
    let delta: VtaDeltaBundle = serde_json::from_str(&delta_text)
        .map_err(|e| Error::other(format!("Invalid Hollyman UI delta file: {e}")))?;
    if delta.schema != 2 || delta.bundle != BUNDLE_NAME || delta.patches.is_empty() {
        return Ok(false);
    }

    let on_disk_bytes = fs::read(&bundle_path)
        .ctx(|| format!("Could not read {}", bundle_path.display()))?;
    let on_disk_sha = sha256_hex(&on_disk_bytes);

    // Choose vanilla base: if on-disk is our previous patch, upgrade cleanly from saved vanilla backup
    let (vanilla_bytes, vanilla_sha) = if state.quick_advance_patched_sha.as_deref()
        == Some(on_disk_sha.as_str())
    {
        if let Some(backup_sha) = state.quick_advance_backup.clone() {
            let backup_path = ctx.dirs.backup_file(ctx.platform, &backup_sha);
            if backup_path.is_file() {
                let b = fs::read(&backup_path)
                    .ctx(|| format!("Could not read backup {}", backup_path.display()))?;
                (b, backup_sha)
            } else {
                return Ok(false);
            }
        } else {
            return Ok(false);
        }
    } else {
        (on_disk_bytes, on_disk_sha.clone())
    };

    let patched_bytes = match patch_unityfs_bundle(&vanilla_bytes, &delta) {
        Ok(bytes) => bytes,
        Err(err) => {
            ctx.log(format!("Skipped built-in UI enhancements: {err}"));
            return Ok(false);
        }
    };
    let patched_sha = sha256_hex(&patched_bytes);
    if patched_sha == on_disk_sha {
        state.quick_advance_enabled = true;
        return Ok(true);
    }

    // Back up clean vanilla bundle atomically before swapping
    let backup_path = ctx.dirs.backup_file(ctx.platform, &vanilla_sha);
    if !backup_path.is_file() {
        util::write_atomic(&backup_path, &vanilla_bytes)?;
    }

    util::write_atomic(&bundle_path, &patched_bytes)?;
    state.quick_advance_enabled = true;
    state.quick_advance_backup = Some(vanilla_sha);
    state.quick_advance_patched_sha = Some(patched_sha);
    ctx.log(format!(
        "Applied Hollyman UI enhancements (Quick Advance + Pitch Switcher) to {}",
        bundle_path.display()
    ));
    Ok(true)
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
        ensure_installed(ctx, &game, &skin_dir, &mut state)?;
        state.save(&ctx.dirs)?;
    } else {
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

/// Called by `restore::restore` and `restore::uninstall` so original game files are always put back.
pub fn restore_if_patched(ctx: &Context<'_>, game: &GameInstall, state: &mut State) -> Result<bool> {
    if state.quick_advance_patched_sha.is_none() && !state.quick_advance_enabled {
        return Ok(false);
    }
    let restored = restore_bundle_inner(ctx, game, state)?;
    state.quick_advance_enabled = false;
    Ok(restored)
}

fn restore_bundle_inner(ctx: &Context<'_>, game: &GameInstall, state: &mut State) -> Result<bool> {
    let bundle_path = game.bundle_dir.join(BUNDLE_NAME);
    let Some(backup_sha) = state.quick_advance_backup.clone() else {
        state.quick_advance_patched_sha = None;
        return Ok(false);
    };
    let backup_path = ctx.dirs.backup_file(ctx.platform, &backup_sha);
    if !backup_path.is_file() {
        return Err(Error::other(
            "The original game bundle backup is missing. Use Steam / Xbox Verify Game Files to restore it.",
        ));
    }
    if bundle_path.is_file() {
        let on_disk = fs::read(&bundle_path)
            .ctx(|| format!("Could not read {}", bundle_path.display()))?;
        let on_disk_sha = sha256_hex(&on_disk);
        if state.quick_advance_patched_sha.as_deref() == Some(on_disk_sha.as_str()) {
            let orig = fs::read(&backup_path)
                .ctx(|| format!("Could not read backup {}", backup_path.display()))?;
            util::write_atomic(&bundle_path, &orig)?;
            state.quick_advance_patched_sha = None;
            return Ok(true);
        }
    }
    state.quick_advance_patched_sha = None;
    Ok(false)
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
    for entry in &delta.patches {
        let pid_le = entry.path_id.to_le_bytes();
        let mut found_entry: Option<(usize, usize, usize)> = None;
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
                            if abs_end <= cab.len() && bsize > 500 && bsize < 10_000_000 {
                                if sha256_hex(&cab[abs_start..abs_end]) == entry.original_sha256 {
                                    found_entry = Some((entry_pos, abs_start, bsize));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delta_v2_parses_and_patches_all_3_vtas() {
        let delta_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("skin")
            .join("hollyman-27")
            .join("patches")
            .join("hm-quick-advance.json");
        if delta_path.is_file() {
            let text = fs::read_to_string(&delta_path).unwrap();
            let delta: VtaDeltaBundle = serde_json::from_str(&text).unwrap();
            assert_eq!(delta.schema, 2);
            assert_eq!(delta.bundle, BUNDLE_NAME);
            assert_eq!(delta.patches.len(), 3);

            let vanilla = Path::new(r"D:\FM27 YEDEK\YEDEK KLASÖRÜ\StandaloneWindows64")
                .join(BUNDLE_NAME);
            if vanilla.is_file() {
                let orig = fs::read(&vanilla).unwrap();
                let patched = patch_unityfs_bundle(&orig, &delta).unwrap();
                assert!(patched.len() > orig.len() / 2);
                if let Ok(out) = std::env::var("HM_QA_TEST_OUT") {
                    fs::write(out, &patched).unwrap();
                }
            }
        }
    }
}
