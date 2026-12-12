# Local preview helper for Hollyman Skin Club Overview (Stadium + City + Modern Trophy Showcase)
# Uses the exact HMPATCH1 binary patch (5 objects across 2 bundles, zero Club Header changes).
param(
  [string]$GameDir = 'C:\XboxGames\Football Manager 27\Content',
  [switch]$Restore
)
$ErrorActionPreference = 'Stop'

if (Get-Process fm -ErrorAction SilentlyContinue) {
  throw 'Football Manager 27 su an acik! Once oyunu kapatip bu komutu tekrar calistirin.'
}

$aa = Join-Path $GameDir 'fm_Data\StreamingAssets\aa\StandaloneWindows64'
$backupDir = Join-Path $env:LOCALAPPDATA 'HollymanSkin\preview-backups'
$patchPath = Join-Path $PSScriptRoot '..\skin\hollyman-27\patches\club-overview.hmpatch'

if ($Restore) {
  foreach ($name in 'ui-tileslayouts_assets_all.bundle', 'ui-visualtreeassets_assets_gameworldvisualtreeassetpreload.bundle', 'ui-visualtreeassets_assets_globalvisualtreeassetpreload.bundle') {
    $bk = Join-Path $backupDir $name
    $dst = Join-Path $aa $name
    if (Test-Path $bk) {
      Copy-Item $bk $dst -Force
      Write-Host "Geri yuklendi: $name" -ForegroundColor Green
    }
  }
  exit 0
}

New-Item -ItemType Directory -Force $backupDir | Out-Null

$pyScript = @'
import sys, os, struct, hashlib, shutil

aa, backup_dir, patch_path = sys.argv[1], sys.argv[2], sys.argv[3]

def lz4_decompress(src, out_len):
    dst = bytearray(out_len)
    sp = dp = 0; n = len(src)
    while sp < n:
        tok = src[sp]; sp += 1
        lit = tok >> 4
        if lit == 15:
            while True:
                x = src[sp]; sp += 1; lit += x
                if x != 255: break
        dst[dp:dp+lit] = src[sp:sp+lit]; sp += lit; dp += lit
        if sp >= n: break
        off = src[sp] | (src[sp+1] << 8); sp += 2
        ml = tok & 15
        if ml == 15:
            while True:
                x = src[sp]; sp += 1; ml += x
                if x != 255: break
        ml += 4; frm = dp - off
        for i in range(ml): dst[dp+i] = dst[frm+i]
        dp += ml
    assert dp == out_len
    return bytes(dst)

def parse_fsbundle(raw):
    pos = 0
    def cstr():
        nonlocal pos
        e = raw.index(0, pos); s = raw[pos:e].decode(); pos = e + 1; return s
    assert cstr() == 'UnityFS'
    ver, = struct.unpack_from('>I', raw, pos); pos += 4
    uv = cstr(); rev = cstr()
    tot, cbi, ubi, flags = struct.unpack_from('>qIII', raw, pos); pos += 20
    if ver >= 7: pos = (pos + 15) & ~15
    bi_at_end = (flags & 0x80) != 0
    bi_off = (len(raw) - cbi) if bi_at_end else pos
    mode = flags & 0x3F
    bi_raw = raw[bi_off:bi_off+cbi]
    bi = bi_raw if mode == 0 else lz4_decompress(bi_raw, ubi)
    ds = pos if bi_at_end else pos + cbi
    if (flags & 0x200) != 0: ds = (ds + 15) & ~15
    q = 16; bc, = struct.unpack_from('>I', bi, q); q += 4
    out = bytearray(); sp = ds
    for _ in range(bc):
        us, cs, bf = struct.unpack_from('>IIH', bi, q); q += 10
        bm = bf & 0x3F; chunk = raw[sp:sp+cs]
        out.extend(chunk if bm == 0 else lz4_decompress(chunk, us))
        sp += cs
    nc, = struct.unpack_from('>I', bi, q); q += 4
    nodes = []
    for _ in range(nc):
        no, ns, nf = struct.unpack_from('>qqI', bi, q); q += 20
        e = bi.index(0, q); np = bi[q:e].decode(); q = e + 1
        nodes.append([no, ns, nf, np])
    return ver, uv, rev, bytes(out), nodes

def write_uncompressed(ver, uv, rev, nodes, new_data):
    bi = bytearray(16)
    bi.extend(struct.pack('>IIIH', 1, len(new_data), len(new_data), 0x40))
    bi.extend(struct.pack('>I', len(nodes)))
    for no, ns, nf, np in nodes:
        bi.extend(struct.pack('>qqI', no, ns, nf))
        bi.extend(np.encode() + b'\x00')
    out = bytearray(b'UnityFS\x00')
    out.extend(struct.pack('>I', ver))
    out.extend(uv.encode() + b'\x00')
    out.extend(rev.encode() + b'\x00')
    size_pos = len(out)
    out.extend(struct.pack('>qIII', 0, len(bi), len(bi), 0x240))
    if ver >= 7:
        while len(out) % 16 != 0: out.append(0)
    out.extend(bi)
    while len(out) % 16 != 0: out.append(0)
    out.extend(new_data)
    struct.pack_into('>q', out, size_pos, len(out))
    return bytes(out)

def parse_sf(raw):
    data_off, = struct.unpack_from('>q', raw, 32)
    pos = raw.index(0, 48) + 1 + 4
    has_tt = raw[pos] != 0; pos += 1
    tc, = struct.unpack_from('<i', raw, pos); pos += 4
    for _ in range(tc):
        cid, = struct.unpack_from('<i', raw, pos); pos += 4
        pos += 1
        sti, = struct.unpack_from('<h', raw, pos); pos += 2
        if cid == 114 or sti >= 0: pos += 16
        pos += 16
        if has_tt:
            nc, sb = struct.unpack_from('<ii', raw, pos); pos += 8
            pos += nc * 32 + sb
            dc, = struct.unpack_from('<i', raw, pos); pos += 4
            pos += dc * 4
    oc, = struct.unpack_from('<i', raw, pos); pos += 4
    tpos = pos
    objs = []
    for _ in range(oc):
        pos = (pos + 3) & ~3
        pid, start, size, ti = struct.unpack_from('<qqIi', raw, pos); pos += 24
        objs.append((pid, start, size))
    return data_off, tpos, objs

def rebuild_sf(raw, data_off, tpos, objs, repl):
    out = bytearray(raw[:data_off])
    starts = []; sizes = []; cur = 0
    for pid, start, size in objs:
        while cur % 16 != 0: out.append(0); cur += 1
        b = repl[pid] if pid in repl else raw[data_off+start : data_off+start+size]
        starts.append(cur); sizes.append(len(b))
        out.extend(b); cur += len(b)
    struct.pack_into('>q', out, 24, len(out))
    p = tpos
    for i in range(len(objs)):
        p = (p + 3) & ~3
        struct.pack_into('<qI', out, p + 8, starts[i], sizes[i])
        p += 24
    return bytes(out)

def apply_delta(orig, delta):
    out = bytearray(); p = 0; n = len(delta)
    while p < n:
        op = delta[p]; p += 1
        if op == 0:
            ln, = struct.unpack_from('<I', delta, p); p += 4
            out.extend(delta[p:p+ln]); p += ln
        elif op == 1:
            off, ln = struct.unpack_from('<II', delta, p); p += 8
            out.extend(orig[off:off+ln])
    return bytes(out)

pb = open(patch_path, 'rb').read()
assert pb[:8] == b'HMPATCH1'
p = 8; vl, = struct.unpack_from('<I', pb, p); p += 4 + vl
bc, = struct.unpack_from('<I', pb, p); p += 4
for _ in range(bc):
    nl, = struct.unpack_from('<I', pb, p); p += 4
    bname = pb[p:p+nl].decode(); p += nl
    oc, = struct.unpack_from('<I', pb, p); p += 4
    bpath = os.path.join(aa, bname)
    raw = open(bpath, 'rb').read()
    ver, uv, rev, data, nodes = parse_fsbundle(raw)
    ci = next(i for i, n in enumerate(nodes) if not n[3].endswith('.resS') and not n[3].endswith('.resource'))
    cab_size = nodes[ci][1]
    data_off, tpos, objs = parse_sf(data[:cab_size])
    by_id = {pid: (start, size) for pid, start, size in objs}
    repl = {}
    already = True
    for _ in range(oc):
        pid, = struct.unpack_from('<q', pb, p); p += 8
        osha = pb[p:p+32]; p += 32
        rsha = pb[p:p+32]; p += 32
        dl, = struct.unpack_from('<I', pb, p); p += 4
        delta = pb[p:p+dl]; p += dl
        start, size = by_id[pid]
        cur = data[data_off+start : data_off+start+size]
        h = hashlib.sha256(cur).digest()
        if h == rsha: continue
        already = False
        assert h == osha, f'{bname} PathID {pid} hash mismatch'
        pat = apply_delta(cur, delta)
        assert hashlib.sha256(pat).digest() == rsha
        repl[pid] = pat
    if already:
        print(f'Zaten yamali: {bname}')
        continue
    bk = os.path.join(backup_dir, bname)
    if not os.path.exists(bk): shutil.copy2(bpath, bk)
    new_cab = rebuild_sf(data[:cab_size], data_off, tpos, objs, repl)
    delta_sz = len(new_cab) - cab_size
    new_data = new_cab + data[cab_size:]
    nodes[ci][1] = len(new_cab)
    for idx in range(len(nodes)):
        if idx != ci: nodes[idx][0] += delta_sz
    out_bytes = write_uncompressed(ver, uv, rev, nodes, new_data)
    tmp = bpath + '.hollyman-new'
    open(tmp, 'wb').write(out_bytes)
    os.replace(tmp, bpath)
    print(f'Yamalandi: {bname} ({len(repl)} Club Overview nesnesi)')
'@

$tmpPy = Join-Path $env:TEMP 'hollyman-preview-patch.py'
[IO.File]::WriteAllText($tmpPy, $pyScript, (New-Object Text.UTF8Encoding($false)))
try {
  & py -3 $tmpPy $aa $backupDir (Resolve-Path $patchPath).Path
  if ($LASTEXITCODE -ne 0) { throw "Patch script failed ($LASTEXITCODE)" }
} finally {
  Remove-Item $tmpPy -Force -ErrorAction SilentlyContinue
}
