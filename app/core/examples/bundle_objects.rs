//! Lists the objects of a UnityFS bundle (name, size, type) and reports which
//! ones contain a given needle.
//!
//! The SerializedFile object table is located by its signature instead of by
//! parsing the Unity 6 type tree: object data is stored contiguously, so the
//! first entry starts at 0 and the last one ends exactly at the data size.
//!
//! `cargo run -p hollyman-core --example bundle_objects -- <bundle> [needle ...]`

use std::fs;

fn read_cstr(buf: &[u8], pos: &mut usize) -> String {
    let start = *pos;
    while *pos < buf.len() && buf[*pos] != 0 {
        *pos += 1;
    }
    let s = String::from_utf8_lossy(&buf[start..*pos]).to_string();
    *pos += 1;
    s
}

fn rd_u16(buf: &[u8], pos: &mut usize) -> u16 {
    let v = u16::from_be_bytes(buf[*pos..*pos + 2].try_into().unwrap());
    *pos += 2;
    v
}

fn rd_u32(buf: &[u8], pos: &mut usize) -> u32 {
    let v = u32::from_be_bytes(buf[*pos..*pos + 4].try_into().unwrap());
    *pos += 4;
    v
}

fn rd_u64(buf: &[u8], pos: &mut usize) -> u64 {
    let v = u64::from_be_bytes(buf[*pos..*pos + 8].try_into().unwrap());
    *pos += 8;
    v
}

fn le_i32(buf: &[u8], at: usize) -> i32 {
    i32::from_le_bytes(buf[at..at + 4].try_into().unwrap())
}

fn le_u32(buf: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(buf[at..at + 4].try_into().unwrap())
}

fn le_u64(buf: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(buf[at..at + 8].try_into().unwrap())
}

fn le_i64(buf: &[u8], at: usize) -> i64 {
    i64::from_le_bytes(buf[at..at + 8].try_into().unwrap())
}

struct Object {
    path_id: i64,
    start: usize,
    size: usize,
    type_id: i32,
}

fn main() {
    let mut args = std::env::args().skip(1);
    let input = args.next().expect("pass a bundle path");
    let needles: Vec<String> = args.map(|s| s.to_ascii_lowercase()).collect();
    let raw = fs::read(&input).expect("read bundle");

    let mut pos = 0usize;
    assert_eq!(read_cstr(&raw, &mut pos), "UnityFS");
    let version = rd_u32(&raw, &mut pos);
    let _player = read_cstr(&raw, &mut pos);
    let _engine = read_cstr(&raw, &mut pos);
    let _size = rd_u64(&raw, &mut pos);
    let csize = rd_u32(&raw, &mut pos) as usize;
    let usize_info = rd_u32(&raw, &mut pos) as usize;
    let flags = rd_u32(&raw, &mut pos);
    if version >= 7 || (flags & 0x200) != 0 {
        pos = (pos + 15) & !15;
    }
    let info_at_end = (flags & 0x80) != 0;
    let info_comp = flags & 0x3F;
    let info_slice = if info_at_end {
        &raw[raw.len() - csize..]
    } else {
        &raw[pos..pos + csize]
    };
    let blocks_info = match info_comp {
        0 => info_slice.to_vec(),
        2 | 3 => lz4_flex::block::decompress(info_slice, usize_info).expect("blocks info"),
        other => panic!("unsupported info compression {other}"),
    };
    let mut bp = 16usize;
    let block_count = rd_u32(&blocks_info, &mut bp) as usize;
    let mut blocks = Vec::with_capacity(block_count);
    let mut total_uncompressed = 0usize;
    for _ in 0..block_count {
        let u = rd_u32(&blocks_info, &mut bp) as usize;
        let c = rd_u32(&blocks_info, &mut bp) as usize;
        let fl = rd_u16(&blocks_info, &mut bp);
        total_uncompressed += u;
        blocks.push((u, c, fl));
    }
    let mut data_pos = if info_at_end { pos } else { pos + csize };
    if (flags & 0x200) != 0 {
        data_pos = (data_pos + 15) & !15;
    }
    let mut cab = Vec::with_capacity(total_uncompressed);
    for (u, c, fl) in blocks {
        let chunk = &raw[data_pos..data_pos + c];
        data_pos += c;
        match fl & 0x3F {
            0 => cab.extend_from_slice(chunk),
            2 | 3 => cab.extend_from_slice(&lz4_flex::block::decompress(chunk, u).expect("block")),
            other => panic!("unsupported block compression {other}"),
        }
    }

    let file_size = u64::from_be_bytes(cab[24..32].try_into().unwrap()) as usize;
    let data_offset = u64::from_be_bytes(cab[32..40].try_into().unwrap()) as usize;
    let data_size = file_size - data_offset;
    let data = &cab[data_offset..file_size];

    // Locate the object table by signature.
    let mut objects: Option<Vec<Object>> = None;
    let mut meta_end = data_offset;
    'scan: for p in 48..data_offset.saturating_sub(8) {
        let count = le_i32(&cab, p);
        if !(1..=400_000).contains(&count) {
            continue;
        }
        let count = count as usize;
        let need = p + 4 + count * 24;
        if need + 4 > data_offset {
            continue;
        }
        // Entries may be ordered by path id, so check them as a set: every
        // object fits in the data region and together they fill it exactly.
        // Two entry layouts are common: path id i64 (v22) or i32 (older).
        let entry = if p + 4 + count * 24 <= data_offset { 24 } else { 20 };
        let (pid_at, start_at, size_at, type_at) = if entry == 24 {
            (0usize, 8usize, 16usize, 20usize)
        } else {
            (0usize, 4usize, 8usize, 12usize)
        };
        let start_of = |i: usize| -> usize {
            let at = p + 4 + i * entry;
            if entry == 24 {
                le_u64(&cab, at + start_at) as usize
            } else {
                le_u32(&cab, at + start_at) as usize
            }
        };
        let _ = pid_at;
        let sane = |i: usize| -> bool {
            let at = p + 4 + i * entry;
            let start = start_of(i);
            let size = le_u32(&cab, at + size_at) as usize;
            let type_id = le_i32(&cab, at + type_at);
            size > 0
                && type_id >= 0
                && type_id < 100_000
                && start.checked_add(size).map_or(false, |end| end <= data_size)
        };
        if !sane(0) || !sane(count - 1) || !sane(count / 2) {
            continue;
        }
        let mut total = 0u64;
        let mut ok = true;
        for i in 0..count {
            let at = p + 4 + i * entry;
            if !sane(i) {
                ok = false;
                break;
            }
            total += le_u32(&cab, at + size_at) as u64;
        }
        if ok && data_size as u64 >= total && data_size as u64 - total < 1_048_576 {
            let mut list = Vec::with_capacity(count);
            for i in 0..count {
                let at = p + 4 + i * entry;
                list.push(Object {
                    path_id: if entry == 24 { le_i64(&cab, at) } else { le_i32(&cab, at) as i64 },
                    start: start_of(i),
                    size: le_u32(&cab, at + size_at) as usize,
                    type_id: le_i32(&cab, at + type_at),
                });
            }
            objects = Some(list);
            meta_end = p;
            break 'scan;
        }
    }
    let Some(objects) = objects else {
        println!("Object table not found.");
        return;
    };
    println!(
        "{} object(s) found; table at {meta_end:#x}, data {} B",
        objects.len(),
        data_size
    );

    // First length-prefixed printable string in the first 160 bytes is m_Name.
    let name_of = |o: &[u8]| -> Option<String> {
        for start in 0..o.len().min(160) {
            if start + 4 > o.len() {
                break;
            }
            let len = i32::from_le_bytes(o[start..start + 4].try_into().unwrap());
            if !(1..=120).contains(&len) {
                continue;
            }
            let end = start + 4 + len as usize;
            if end > o.len() {
                continue;
            }
            let bytes = &o[start + 4..end];
            if bytes.iter().all(|b| (0x20..0x7F).contains(b)) {
                return Some(String::from_utf8_lossy(bytes).to_string());
            }
        }
        None
    };

    let mut named = 0usize;
    let mut hits: Vec<String> = Vec::new();
    let mut profile_names: Vec<String> = Vec::new();
    for o in &objects {
        let Some(obj) = data.get(o.start..o.start + o.size) else {
            continue;
        };
        let name = name_of(obj);
        if let Some(ref n) = name {
            named += 1;
            let low = n.to_ascii_lowercase();
            if low.contains("profile") || low.contains("radar") || low.contains("player") {
                profile_names.push(format!("{n}  (type {}, {} B)", o.type_id, o.size));
            }
        }
        if needles.is_empty() {
            continue;
        }
        let text = String::from_utf8_lossy(obj).to_ascii_lowercase();
        for n in &needles {
            if let Some(pid) = n.strip_prefix("pid=") {
                if o.path_id.to_string() == pid {
                    hits.push(format!(
                        "{} (type {}, {} B, path {}) has path id {pid}",
                        name.clone().unwrap_or_else(|| "<unnamed>".into()),
                        o.type_id,
                        o.size,
                        o.path_id
                    ));
                }
                continue;
            }
            // `a+b` requires both parts (case-insensitive AND filter).
            if n.split('+').all(|part| text.contains(part)) {
                hits.push(format!(
                    "{} (type {}, {} B, path {}) contains {n:?}",
                    name.clone().unwrap_or_else(|| "<unnamed>".into()),
                    o.type_id,
                    o.size,
                    o.path_id
                ));
            }
        }
    }
    println!("objects with a readable name: {named}");
    println!("--- profile/radar objects ---");
    for n in &profile_names {
        println!("{n}");
    }
    if !needles.is_empty() {
        println!("--- matches ---");
        for h in &hits {
            println!("{h}");
        }
        println!("{} match(es)", hits.len());
    }
}
