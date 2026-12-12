//! Object-level UnityFS AssetBundle patcher for Hollyman Skin's Club Overview
//! (Stadium photo, City photo, and 3-column Modern Trophy Showcase).
//!
//! Works identically on Windows (`StandaloneWindows64`) and macOS (`StandaloneOSX`)
//! without BepInEx, without `UnityPlayer.dll`, and without redistributing full
//! Football Manager 27 `.bundle` archives.
//!
//! Only the 5 target `VisualTreeAsset` / `TileLayout` objects across 2 bundles are
//! patched. Every other object in those bundles is copied byte-for-byte, preserving
//! unrelated mods. Clean backups are stored in `AppDirs::backup_dir` so existing
//! `restore` and `uninstall` flows revert everything atomically.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::discover::GameInstall;
use crate::error::{Error, IoContext, Result};
use crate::journal::NEW;
use crate::report::Context;
use crate::state::{PlacedBundle, State};
use crate::util;

const PATCH_MAGIC: &[u8; 8] = b"HMPATCH1";
const EMBEDDED_PATCH: &[u8] = include_bytes!("../data/club-overview.hmpatch");

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClubPatchReport {
    pub patched: Vec<String>,
    pub already_current: Vec<String>,
    pub skipped_incompatible: Vec<String>,
    pub skipped_readonly: bool,
}

#[derive(Clone, Debug)]
pub struct PatchSet {
    pub game_build: String,
    pub bundles: Vec<BundlePatch>,
}

#[derive(Clone, Debug)]
pub struct BundlePatch {
    pub name: String,
    pub objects: Vec<ObjectPatch>,
}

#[derive(Clone, Debug)]
pub struct ObjectPatch {
    pub path_id: i64,
    pub original_sha: [u8; 32],
    pub result_sha: [u8; 32],
    pub delta: Vec<u8>,
}

impl PatchSet {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let mut cur = Cursor::new(bytes);
        let magic = cur.take(8)?;
        if magic != PATCH_MAGIC {
            return Err(Error::other("Club Overview patch file has an unknown header."));
        }
        let game_build = cur.read_string_u32()?;
        let bundle_count = cur.read_u32_le()? as usize;
        if bundle_count > 32 {
            return Err(Error::other("Club Overview patch contains too many bundles."));
        }
        let mut bundles = Vec::with_capacity(bundle_count);
        for _ in 0..bundle_count {
            let name = cur.read_string_u32()?;
            if !crate::manifest::is_bundle_name(&name) {
                return Err(Error::other(format!("Invalid bundle name in patch: {name}")));
            }
            let obj_count = cur.read_u32_le()? as usize;
            if obj_count > 256 {
                return Err(Error::other("Club Overview patch contains too many objects."));
            }
            let mut objects = Vec::with_capacity(obj_count);
            for _ in 0..obj_count {
                let path_id = cur.read_i64_le()?;
                let original_sha: [u8; 32] = cur.take(32)?.try_into().expect("32 bytes");
                let result_sha: [u8; 32] = cur.take(32)?.try_into().expect("32 bytes");
                let delta_len = cur.read_u32_le()? as usize;
                let delta = cur.take(delta_len)?.to_vec();
                objects.push(ObjectPatch {
                    path_id,
                    original_sha,
                    result_sha,
                    delta,
                });
            }
            bundles.push(BundlePatch { name, objects });
        }
        Ok(Self { game_build, bundles })
    }
}

/// Loads `patches/club-overview.hmpatch` from the skin directory, falling back to
/// the compile-time embedded patch bytes.
pub fn load_patch(skin_dir: Option<&Path>) -> Result<PatchSet> {
    if let Some(dir) = skin_dir {
        let candidate = dir.join("patches").join("club-overview.hmpatch");
        if candidate.is_file() {
            let bytes = fs::read(&candidate)
                .ctx(|| format!("Could not read {}", candidate.display()))?;
            return PatchSet::parse(&bytes);
        }
    }
    PatchSet::parse(EMBEDDED_PATCH)
}

/// Applies the minimal Club Overview object patch (Stadium + City + Trophy Showcase)
/// to the user's FM27 bundle directory, preserving clean backups for restore/uninstall.
///
/// Fails softly on read-only installs (e.g. protected Game Pass) or mismatched FM27
/// game builds so the Pure Skin install still succeeds without breaking the game.
pub fn apply_club_overview(
    ctx: &Context<'_>,
    game: &GameInstall,
    skin_dir: Option<&Path>,
    state: &mut State,
) -> Result<ClubPatchReport> {
    let mut report = ClubPatchReport::default();
    if !util::probe_writable(&game.bundle_dir) {
        ctx.log(format!(
            "Club Overview layout patch skipped: {} is not writable (pure skin stays active).",
            game.bundle_dir.display()
        ));
        report.skipped_readonly = true;
        return Ok(report);
    }

    let patch_set = load_patch(skin_dir)?;
    let backup_dir = ctx.dirs.backup_dir(ctx.platform);
    fs::create_dir_all(&backup_dir)
        .ctx(|| format!("Could not create {}", backup_dir.display()))?;

    for bundle_patch in &patch_set.bundles {
        let target_path = game.bundle_dir.join(&bundle_patch.name);
        if !target_path.is_file() {
            ctx.log(format!("Club Overview patch: {} not found, skipping.", bundle_patch.name));
            report.skipped_incompatible.push(bundle_patch.name.clone());
            continue;
        }

        let raw = fs::read(&target_path)
            .ctx(|| format!("Could not read {}", target_path.display()))?;
        let orig_file_sha = util::sha256_bytes(&raw);

        let mut bundle = match FsBundle::parse(&raw) {
            Ok(b) => b,
            Err(err) => {
                ctx.log(format!("Club Overview patch: could not parse {}: {err}", bundle_patch.name));
                report.skipped_incompatible.push(bundle_patch.name.clone());
                continue;
            }
        };
        let cab_index = match bundle.primary_cab_index() {
            Some(idx) => idx,
            None => {
                report.skipped_incompatible.push(bundle_patch.name.clone());
                continue;
            }
        };
        let cab_size = bundle.nodes[cab_index].size as usize;
        if bundle.nodes[cab_index].offset != 0 || cab_size > bundle.data.len() {
            report.skipped_incompatible.push(bundle_patch.name.clone());
            continue;
        }
        let sf = match SerializedFile::parse(&bundle.data[..cab_size]) {
            Ok(sf) => sf,
            Err(err) => {
                ctx.log(format!(
                    "Club Overview patch: unsupported SerializedFile in {}: {err}",
                    bundle_patch.name
                ));
                report.skipped_incompatible.push(bundle_patch.name.clone());
                continue;
            }
        };

        // Look up any earlier clean vanilla backup so upgrading an already-patched object
        // (e.g. v1.2.4 -> v1.2.5 ClubSiteBlock layout swap) can re-derive cleanly from vanilla.
        let existing_backup = state
            .placed(&bundle_patch.name)
            .and_then(|placed| placed.backup.clone())
            .filter(|hash| ctx.dirs.backup_file(ctx.platform, hash).is_file());
        let mut backup_bundle: Option<(FsBundle, usize)> = None;

        let mut all_patched = true;
        let mut all_compatible = true;
        let mut replacements: HashMap<i64, Vec<u8>> = HashMap::new();

        for obj_patch in &bundle_patch.objects {
            let Some(obj_bytes) = sf.object_bytes(obj_patch.path_id) else {
                all_compatible = false;
                break;
            };
            let cur_sha = sha256_array(obj_bytes);
            if cur_sha == obj_patch.result_sha {
                continue;
            }
            all_patched = false;
            let patched_obj = if cur_sha == obj_patch.original_sha {
                apply_delta(obj_bytes, &obj_patch.delta)?
            } else if let Some(ref bk_hash) = existing_backup {
                if backup_bundle.is_none() {
                    let bk_raw = fs::read(ctx.dirs.backup_file(ctx.platform, bk_hash))
                        .ctx(|| format!("Could not read backup for {}", bundle_patch.name))?;
                    let bk_fs = FsBundle::parse(&bk_raw)?;
                    let bk_ci = bk_fs.cab_node_index()?;
                    let bk_sz = bk_fs.nodes[bk_ci].size as usize;
                    if bk_fs.nodes[bk_ci].offset != 0 || bk_sz > bk_fs.data.len() {
                        all_compatible = false;
                        break;
                    }
                    backup_bundle = Some((bk_fs, bk_sz));
                }
                let (ref bk_fs, bk_sz) = *backup_bundle.as_ref().unwrap();
                let bk_sf = SerializedFile::parse(&bk_fs.data[..bk_sz])?;
                let Some(bk_obj) = bk_sf.object_bytes(obj_patch.path_id) else {
                    all_compatible = false;
                    break;
                };
                if sha256_array(bk_obj) != obj_patch.original_sha {
                    all_compatible = false;
                    break;
                }
                apply_delta(bk_obj, &obj_patch.delta)?
            } else {
                all_compatible = false;
                break;
            };
            if sha256_array(&patched_obj) != obj_patch.result_sha {
                return Err(Error::other(format!(
                    "Club Overview patch verification failed for {} (PathID {}).",
                    bundle_patch.name, obj_patch.path_id
                )));
            }
            replacements.insert(obj_patch.path_id, patched_obj);
        }

        if !all_compatible {
            ctx.log(format!(
                "Club Overview patch: {} does not match expected FM27 build ({}) — left untouched.",
                bundle_patch.name, patch_set.game_build
            ));
            report.skipped_incompatible.push(bundle_patch.name.clone());
            continue;
        }
        if all_patched {
            report.already_current.push(bundle_patch.name.clone());
            continue;
        }

        let backup_hash = if let Some(prev) = existing_backup {
            prev
        } else {
            let backup_path = ctx.dirs.backup_file(ctx.platform, &orig_file_sha);
            if !backup_path.is_file() {
                let part = util::with_suffix(&backup_path, ".part");
                fs::write(&part, &raw)
                    .ctx(|| format!("Could not write backup {}", part.display()))?;
                util::rename_retry(&part, &backup_path)?;
                ctx.log(format!("Backed up {} as {}", bundle_patch.name, orig_file_sha));
            }
            orig_file_sha
        };

        // Rebuild SerializedFile with ONLY the target objects replaced.
        let rebuilt_cab = sf.rebuild(&replacements)?;
        let delta_len = rebuilt_cab.len() as i64 - cab_size as i64;
        let tail = &bundle.data[cab_size..];
        let mut new_data = Vec::with_capacity(rebuilt_cab.len() + tail.len());
        new_data.extend_from_slice(&rebuilt_cab);
        new_data.extend_from_slice(tail);

        bundle.nodes[cab_index].size = rebuilt_cab.len() as i64;
        for (idx, node) in bundle.nodes.iter_mut().enumerate() {
            if idx != cab_index {
                node.offset += delta_len;
            }
        }
        let out_bytes = bundle.encode_uncompressed(&new_data)?;

        // Verify the rebuilt bundle before touching the game file.
        verify_rebuilt(&out_bytes, bundle_patch)?;
        let patched_file_sha = util::sha256_bytes(&out_bytes);

        // Atomic write beside target, then rename into place.
        let beside = util::with_suffix(&target_path, NEW);
        fs::write(&beside, &out_bytes)
            .ctx(|| format!("Could not write {}", beside.display()))?;
        util::rename_retry(&beside, &target_path)?;

        // Record in `state.installed.bundles` so existing `restore` / `uninstall` works seamlessly.
        if let Some(installed) = &mut state.installed {
            installed.bundles.retain(|b| b.name != bundle_patch.name);
            installed.bundles.push(PlacedBundle {
                name: bundle_patch.name.clone(),
                sha256: patched_file_sha,
                backup: Some(backup_hash),
            });
        }

        ctx.log(format!(
            "Patched {} ({} Club Overview object(s))",
            bundle_patch.name,
            replacements.len()
        ));
        report.patched.push(bundle_patch.name.clone());
    }

    Ok(report)
}

fn verify_rebuilt(bytes: &[u8], patch: &BundlePatch) -> Result<()> {
    let bundle = FsBundle::parse(bytes)?;
    let cab_idx = bundle
        .primary_cab_index()
        .ok_or_else(|| Error::other("Rebuilt bundle missing SerializedFile node."))?;
    let cab_size = bundle.nodes[cab_idx].size as usize;
    let sf = SerializedFile::parse(&bundle.data[..cab_size])?;
    for obj_patch in &patch.objects {
        let actual = sf
            .object_bytes(obj_patch.path_id)
            .ok_or_else(|| Error::other(format!("Rebuilt bundle missing PathID {}", obj_patch.path_id)))?;
        if sha256_array(actual) != obj_patch.result_sha {
            return Err(Error::other(format!(
                "Rebuilt bundle hash check failed for PathID {}",
                obj_patch.path_id
            )));
        }
    }
    Ok(())
}

fn sha256_array(data: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(data);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

/// Applies the `0x00` (literal) / `0x01` (copy-from-original) delta format.
pub fn apply_delta(orig: &[u8], delta: &[u8]) -> Result<Vec<u8>> {
    let mut cur = Cursor::new(delta);
    let mut out = Vec::with_capacity(orig.len().saturating_add(delta.len()));
    while !cur.is_eof() {
        let op = cur.read_u8()?;
        match op {
            0 => {
                let len = cur.read_u32_le()? as usize;
                let lit = cur.take(len)?;
                out.extend_from_slice(lit);
            }
            1 => {
                let offset = cur.read_u32_le()? as usize;
                let len = cur.read_u32_le()? as usize;
                let end = offset
                    .checked_add(len)
                    .filter(|&end| end <= orig.len())
                    .ok_or_else(|| Error::other("Delta copy range out of bounds."))?;
                out.extend_from_slice(&orig[offset..end]);
            }
            other => {
                return Err(Error::other(format!("Corrupt patch opcode: {other}")));
            }
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// UnityFS container parser & uncompressed encoder (cross-platform, zero deps)
// ---------------------------------------------------------------------------

struct FsNode {
    offset: i64,
    size: i64,
    flags: u32,
    path: String,
}

struct FsBundle {
    version: u32,
    unity_version: String,
    revision: String,
    nodes: Vec<FsNode>,
    data: Vec<u8>,
}

impl FsBundle {
    fn parse(raw: &[u8]) -> Result<Self> {
        let mut cur = Cursor::new(raw);
        let sig = cur.read_cstr()?;
        if sig != "UnityFS" {
            return Err(Error::other(format!("Not a UnityFS bundle (signature '{sig}')")));
        }
        let version = cur.read_u32_be()?;
        let unity_version = cur.read_cstr()?;
        let revision = cur.read_cstr()?;
        let _total_size = cur.read_i64_be()?;
        let cbi = cur.read_u32_be()? as usize;
        let ubi = cur.read_u32_be()? as usize;
        let flags = cur.read_u32_be()?;

        if version >= 7 {
            cur.align16();
        }
        let bi_at_end = (flags & 0x80) != 0;
        let bi_off = if bi_at_end {
            raw.len()
                .checked_sub(cbi)
                .ok_or_else(|| Error::other("Bundle blocks-info offset underflow."))?
        } else {
            cur.pos
        };
        let bi_slice = raw
            .get(bi_off..bi_off.saturating_add(cbi))
            .ok_or_else(|| Error::other("Bundle blocks-info truncated."))?;
        let bi = decode_block(bi_slice, ubi, flags & 0x3F)?;

        let mut data_start = if bi_at_end { cur.pos } else { cur.pos + cbi };
        if (flags & 0x200) != 0 {
            data_start = (data_start + 15) & !15;
        }

        let mut bi_cur = Cursor::new(&bi);
        let _hash = bi_cur.take(16)?;
        let block_count = bi_cur.read_u32_be()? as usize;

        let mut total_uncompressed: usize = 0;
        let mut blocks = Vec::with_capacity(block_count);
        for _ in 0..block_count {
            let usize_b = bi_cur.read_u32_be()? as usize;
            let csize_b = bi_cur.read_u32_be()? as usize;
            let bflags = bi_cur.read_u16_be()?;
            total_uncompressed = total_uncompressed.saturating_add(usize_b);
            blocks.push((usize_b, csize_b, bflags));
        }

        let mut data = Vec::with_capacity(total_uncompressed);
        let mut sp = data_start;
        for (usize_b, csize_b, bflags) in blocks {
            let chunk = raw
                .get(sp..sp.saturating_add(csize_b))
                .ok_or_else(|| Error::other("Bundle block data truncated."))?;
            let decoded = decode_block(chunk, usize_b, (bflags & 0x3F) as u32)?;
            data.extend_from_slice(&decoded);
            sp += csize_b;
        }

        let node_count = bi_cur.read_u32_be()? as usize;
        let mut nodes = Vec::with_capacity(node_count);
        for _ in 0..node_count {
            let offset = bi_cur.read_i64_be()?;
            let size = bi_cur.read_i64_be()?;
            let nflags = bi_cur.read_u32_be()?;
            let path = bi_cur.read_cstr()?;
            nodes.push(FsNode {
                offset,
                size,
                flags: nflags,
                path,
            });
        }

        Ok(Self {
            version,
            unity_version,
            revision,
            nodes,
            data,
        })
    }

    fn primary_cab_index(&self) -> Option<usize> {
        self.nodes
            .iter()
            .position(|n| !n.path.ends_with(".resS") && !n.path.ends_with(".resource"))
    }

    /// Writes a standard uncompressed UnityFS bundle (flags `0x240`, 16-byte aligned),
    /// matching Unity's native loader expectations on Windows and macOS.
    fn encode_uncompressed(&self, new_data: &[u8]) -> Result<Vec<u8>> {
        let mut max_end: i64 = 0;
        for node in &self.nodes {
            max_end = max_end.max(node.offset + node.size);
        }
        if max_end as usize != new_data.len() {
            return Err(Error::other("UnityFS node table does not match payload size."));
        }

        let mut bi = Vec::new();
        bi.extend_from_slice(&[0u8; 16]);
        push_u32_be(&mut bi, 1);
        push_u32_be(&mut bi, new_data.len() as u32);
        push_u32_be(&mut bi, new_data.len() as u32);
        push_u16_be(&mut bi, 0x40);
        push_u32_be(&mut bi, self.nodes.len() as u32);
        for node in &self.nodes {
            push_i64_be(&mut bi, node.offset);
            push_i64_be(&mut bi, node.size);
            push_u32_be(&mut bi, node.flags);
            bi.extend_from_slice(node.path.as_bytes());
            bi.push(0);
        }

        let mut out = Vec::with_capacity(new_data.len() + bi.len() + 128);
        out.extend_from_slice(b"UnityFS\0");
        push_u32_be(&mut out, self.version);
        out.extend_from_slice(self.unity_version.as_bytes());
        out.push(0);
        out.extend_from_slice(self.revision.as_bytes());
        out.push(0);
        let size_pos = out.len();
        push_i64_be(&mut out, 0);
        push_u32_be(&mut out, bi.len() as u32);
        push_u32_be(&mut out, bi.len() as u32);
        push_u32_be(&mut out, 0x240);
        if self.version >= 7 {
            pad16(&mut out);
        }
        out.extend_from_slice(&bi);
        pad16(&mut out);
        out.extend_from_slice(new_data);

        let total_size = out.len() as i64;
        out[size_pos..size_pos + 8].copy_from_slice(&total_size.to_be_bytes());
        Ok(out)
    }
}

fn decode_block(src: &[u8], out_len: usize, mode: u32) -> Result<Vec<u8>> {
    match mode {
        0 => {
            if src.len() != out_len {
                return Err(Error::other("Uncompressed UnityFS block size mismatch."));
            }
            Ok(src.to_vec())
        }
        2 | 3 => lz4_decompress(src, out_len),
        other => Err(Error::other(format!("Unsupported UnityFS compression mode: {other}"))),
    }
}

/// Pure-Rust LZ4 block decompressor (compatible with UnityFS LZ4 / LZ4HC blocks).
fn lz4_decompress(src: &[u8], out_len: usize) -> Result<Vec<u8>> {
    let mut dst = vec![0u8; out_len];
    let mut sp = 0usize;
    let mut dp = 0usize;

    while sp < src.len() {
        let token = src[sp] as usize;
        sp += 1;

        let mut lit = token >> 4;
        if lit == 15 {
            loop {
                if sp >= src.len() {
                    return Err(Error::other("Truncated LZ4 literal length."));
                }
                let extra = src[sp] as usize;
                sp += 1;
                lit += extra;
                if extra != 255 {
                    break;
                }
            }
        }
        if sp.saturating_add(lit) > src.len() || dp.saturating_add(lit) > out_len {
            return Err(Error::other("LZ4 literal copy out of bounds."));
        }
        dst[dp..dp + lit].copy_from_slice(&src[sp..sp + lit]);
        sp += lit;
        dp += lit;

        if sp >= src.len() {
            break;
        }
        if sp + 2 > src.len() {
            return Err(Error::other("Truncated LZ4 match offset."));
        }
        let offset = (src[sp] as usize) | ((src[sp + 1] as usize) << 8);
        sp += 2;
        if offset == 0 || offset > dp {
            return Err(Error::other("Invalid LZ4 match offset."));
        }

        let mut ml = token & 15;
        if ml == 15 {
            loop {
                if sp >= src.len() {
                    return Err(Error::other("Truncated LZ4 match length."));
                }
                let extra = src[sp] as usize;
                sp += 1;
                ml += extra;
                if extra != 255 {
                    break;
                }
            }
        }
        ml += 4;
        if dp.saturating_add(ml) > out_len {
            return Err(Error::other("LZ4 match copy out of bounds."));
        }
        let from = dp - offset;
        for i in 0..ml {
            dst[dp + i] = dst[from + i];
        }
        dp += ml;
    }

    if dp != out_len {
        return Err(Error::other(format!("LZ4 output size mismatch ({dp} != {out_len}).")));
    }
    Ok(dst)
}

// ---------------------------------------------------------------------------
// Unity SerializedFile (v22+) object table parser & rebuilder (no UnityPlayer.dll)
// ---------------------------------------------------------------------------

struct SfObject {
    path_id: i64,
    start: i64,
    size: u32,
}

struct SerializedFile<'a> {
    raw: &'a [u8],
    data_offset: usize,
    table_pos: usize,
    objects: Vec<SfObject>,
    by_id: HashMap<i64, usize>,
}

impl<'a> SerializedFile<'a> {
    fn parse(raw: &'a [u8]) -> Result<Self> {
        if raw.len() < 48 {
            return Err(Error::other("SerializedFile header too short."));
        }
        let version = u32::from_be_bytes(raw[8..12].try_into().unwrap());
        if version < 22 {
            return Err(Error::other(format!("SerializedFile v{version} is not supported.")));
        }
        if raw[16] != 0 {
            return Err(Error::other("Big-endian SerializedFile is not supported."));
        }
        let data_offset = i64::from_be_bytes(raw[32..40].try_into().unwrap()) as usize;
        if data_offset > raw.len() {
            return Err(Error::other("SerializedFile dataOffset exceeds file size."));
        }

        let mut cur = Cursor::new(raw);
        cur.pos = 48;
        let _unity_ver = cur.read_cstr()?;
        let _target_platform = cur.read_u32_le()?;
        let has_type_tree = cur.read_u8()? != 0;

        let type_count = cur.read_i32_le()? as usize;
        for _ in 0..type_count {
            let class_id = cur.read_i32_le()?;
            let _is_stripped = cur.read_u8()?;
            let script_type_index = cur.read_i16_le()?;
            if class_id == 114 || script_type_index >= 0 {
                cur.skip(16)?;
            }
            cur.skip(16)?; // old_type_hash
            if has_type_tree {
                let node_count = cur.read_i32_le()? as usize;
                let str_buf_size = cur.read_i32_le()? as usize;
                cur.skip(node_count.saturating_mul(32).saturating_add(str_buf_size))?;
                let dep_count = cur.read_i32_le()? as usize;
                cur.skip(dep_count.saturating_mul(4))?;
            }
        }

        let obj_count = cur.read_i32_le()? as usize;
        let table_pos = cur.pos;
        let mut objects = Vec::with_capacity(obj_count);
        let mut by_id = HashMap::with_capacity(obj_count);
        for idx in 0..obj_count {
            cur.align4();
            let path_id = cur.read_i64_le()?;
            let start = cur.read_i64_le()?;
            let size = cur.read_u32_le()?;
            let _type_index = cur.read_i32_le()?;
            objects.push(SfObject { path_id, start, size });
            by_id.insert(path_id, idx);
        }

        Ok(Self {
            raw,
            data_offset,
            table_pos,
            objects,
            by_id,
        })
    }

    fn object_bytes(&self, path_id: i64) -> Option<&'a [u8]> {
        let &idx = self.by_id.get(&path_id)?;
        let obj = &self.objects[idx];
        let start = self.data_offset.checked_add(obj.start as usize)?;
        let end = start.checked_add(obj.size as usize)?;
        self.raw.get(start..end)
    }

    fn rebuild(&self, replacements: &HashMap<i64, Vec<u8>>) -> Result<Vec<u8>> {
        let mut out = Vec::with_capacity(self.raw.len() + 131_072);
        out.extend_from_slice(&self.raw[..self.data_offset]);

        let mut starts = Vec::with_capacity(self.objects.len());
        let mut sizes = Vec::with_capacity(self.objects.len());
        let mut cur_offset: i64 = 0;

        for obj in &self.objects {
            while cur_offset % 16 != 0 {
                out.push(0);
                cur_offset += 1;
            }
            let bytes = if let Some(rep) = replacements.get(&obj.path_id) {
                rep.as_slice()
            } else {
                let start = self.data_offset + obj.start as usize;
                let end = start + obj.size as usize;
                self.raw
                    .get(start..end)
                    .ok_or_else(|| Error::other("Original object out of bounds during rebuild."))?
            };
            starts.push(cur_offset);
            sizes.push(bytes.len() as u32);
            out.extend_from_slice(bytes);
            cur_offset += bytes.len() as i64;
        }

        // Patch SerializedFile v22 total file size (BE64 @ offset 24).
        let total = out.len() as i64;
        out[24..32].copy_from_slice(&total.to_be_bytes());

        // Patch object table entries (byteStart & byteSize) in-place.
        let mut pos = self.table_pos;
        for i in 0..self.objects.len() {
            pos = (pos + 3) & !3;
            out[pos + 8..pos + 16].copy_from_slice(&starts[i].to_le_bytes());
            out[pos + 16..pos + 20].copy_from_slice(&sizes[i].to_le_bytes());
            pos += 24;
        }

        Ok(out)
    }
}

// ---------------------------------------------------------------------------
// Bounds-checked binary cursor & helpers
// ---------------------------------------------------------------------------

struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.buf.len()
    }

    fn skip(&mut self, n: usize) -> Result<()> {
        let end = self
            .pos
            .checked_add(n)
            .filter(|&e| e <= self.buf.len())
            .ok_or_else(|| Error::other("Unexpected end of binary stream."))?;
        self.pos = end;
        Ok(())
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let start = self.pos;
        self.skip(n)?;
        Ok(&self.buf[start..self.pos])
    }

    fn align4(&mut self) {
        self.pos = (self.pos + 3) & !3;
    }

    fn align16(&mut self) {
        self.pos = (self.pos + 15) & !15;
    }

    fn read_u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    fn read_i16_le(&mut self) -> Result<i16> {
        Ok(i16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }

    fn read_u16_be(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes(self.take(2)?.try_into().unwrap()))
    }

    fn read_i32_le(&mut self) -> Result<i32> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn read_u32_le(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn read_u32_be(&mut self) -> Result<u32> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn read_i64_le(&mut self) -> Result<i64> {
        Ok(i64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }

    fn read_i64_be(&mut self) -> Result<i64> {
        Ok(i64::from_be_bytes(self.take(8)?.try_into().unwrap()))
    }

    fn read_cstr(&mut self) -> Result<String> {
        let start = self.pos;
        while self.pos < self.buf.len() && self.buf[self.pos] != 0 {
            self.pos += 1;
        }
        if self.pos >= self.buf.len() {
            return Err(Error::other("Unterminated C-string in binary stream."));
        }
        let s = String::from_utf8_lossy(&self.buf[start..self.pos]).into_owned();
        self.pos += 1;
        Ok(s)
    }

    fn read_string_u32(&mut self) -> Result<String> {
        let len = self.read_u32_le()? as usize;
        let bytes = self.take(len)?;
        Ok(String::from_utf8_lossy(bytes).into_owned())
    }
}

fn push_u16_be(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_be_bytes());
}

fn push_u32_be(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_be_bytes());
}

fn push_i64_be(out: &mut Vec<u8>, v: i64) {
    out.extend_from_slice(&v.to_be_bytes());
}

fn pad16(out: &mut Vec<u8>) {
    while out.len() % 16 != 0 {
        out.push(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_embedded_club_overview_patch() {
        let set = PatchSet::parse(EMBEDDED_PATCH).expect("embedded patch parses");
        assert_eq!(set.bundles.len(), 3);
        let total: usize = set.bundles.iter().map(|b| b.objects.len()).sum();
        assert_eq!(total, 33);
    }
}
