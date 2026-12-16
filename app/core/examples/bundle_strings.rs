//! Dumps the printable strings inside a UnityFS bundle so two bundles can be
//! compared (which UI elements exist in the vanilla file and which in the
//! patched one).
//!
//! `cargo run -p hollyman-core --example bundle_strings -- <bundle> <out.txt>`

use std::fs;
use std::io::Write;

fn read_cstr(buf: &[u8], pos: &mut usize) -> String {
    let start = *pos;
    while *pos < buf.len() && buf[*pos] != 0 {
        *pos += 1;
    }
    let s = String::from_utf8_lossy(&buf[start..*pos]).to_string();
    *pos += 1;
    s
}

fn read_u16_be(buf: &[u8], pos: &mut usize) -> u16 {
    let v = u16::from_be_bytes(buf[*pos..*pos + 2].try_into().unwrap());
    *pos += 2;
    v
}

fn read_u32_be(buf: &[u8], pos: &mut usize) -> u32 {
    let v = u32::from_be_bytes(buf[*pos..*pos + 4].try_into().unwrap());
    *pos += 4;
    v
}

fn read_u64_be(buf: &[u8], pos: &mut usize) -> u64 {
    let v = u64::from_be_bytes(buf[*pos..*pos + 8].try_into().unwrap());
    *pos += 8;
    v
}

fn main() {
    let mut args = std::env::args().skip(1);
    let input = args.next().expect("pass a bundle path");
    let output = args.next();
    let raw = fs::read(&input).expect("read bundle");

    let mut pos = 0usize;
    let sig = read_cstr(&raw, &mut pos);
    assert_eq!(sig, "UnityFS", "not a UnityFS bundle");
    let version = read_u32_be(&raw, &mut pos);
    let _player = read_cstr(&raw, &mut pos);
    let _engine = read_cstr(&raw, &mut pos);
    let _size = read_u64_be(&raw, &mut pos);
    let csize = read_u32_be(&raw, &mut pos) as usize;
    let usize_info = read_u32_be(&raw, &mut pos) as usize;
    let flags = read_u32_be(&raw, &mut pos);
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
    let mut bp = 0usize;
    bp += 16;
    let block_count = read_u32_be(&blocks_info, &mut bp) as usize;
    let mut blocks = Vec::with_capacity(block_count);
    let mut total_uncompressed = 0usize;
    for _ in 0..block_count {
        let u = read_u32_be(&blocks_info, &mut bp) as usize;
        let c = read_u32_be(&blocks_info, &mut bp) as usize;
        let fl = read_u16_be(&blocks_info, &mut bp);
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

    // Printable ASCII runs, deduplicated and sorted.
    let mut strings: Vec<String> = Vec::new();
    let mut cur = String::new();
    for &b in &cab {
        if (0x20..0x7F).contains(&b) {
            cur.push(b as char);
        } else {
            if cur.len() >= 4 {
                strings.push(std::mem::take(&mut cur));
            } else {
                cur.clear();
            }
        }
    }
    if cur.len() >= 4 {
        strings.push(cur);
    }
    strings.sort();
    strings.dedup();

    match output {
        Some(path) => {
            let mut f = fs::File::create(&path).expect("create output");
            for s in &strings {
                writeln!(f, "{s}").expect("write");
            }
            println!("{} unique string(s) -> {}", strings.len(), path);
        }
        None => {
            for s in &strings {
                println!("{s}");
            }
        }
    }
}
