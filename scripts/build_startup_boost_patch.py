"""Builds the optional Faster Game Startup delta for Hollyman Skin.

Reads ONLY the vanilla FM27 bundles from the backup folder and writes a small
delta (copy/insert ops) that:
  - makes the splash videos skippable,
  - drops the photosensitivity warning delay (5 s -> 0, 20 frames -> 0).
Video payloads are not removed.

Usage: python build_startup_boost_patch.py
"""
import base64
import hashlib
import json
from pathlib import Path

import UnityPy

VANILLA_DIR = Path(r"D:\FM27 YEDEK\YEDEK KLASÖRÜ\StandaloneWindows64")
BUNDLE = "initscene-assets_assets_all.bundle"
OUT = Path(__file__).resolve().parents[1] / "skin" / "hollyman-27" / "patches" / "hm-startup-boost.json"

TARGETS = {
    -5506519516204812774: "FM_SplashScreenVideoList",
    -1541093835597230229: "PhotosensitivityWarning_SplashScreen",
    1882857129304155583: "PhotosensitivityWarningTimer",
}


def diff(original: bytes, patched: bytes) -> list:
    """Copy/insert ops for a same-length change."""
    assert len(original) == len(patched), "the startup boost keeps every object the same size"
    ops = []
    i, n = 0, len(original)
    while i < n:
        if original[i] == patched[i]:
            j = i
            while j < n and original[j] == patched[j]:
                j += 1
            ops.append({"op": "copy", "offset": i, "len": j - i})
            i = j
        else:
            j = i
            while j < n and original[j] != patched[j]:
                j += 1
            ops.append({"op": "insert", "data": base64.b64encode(patched[i:j]).decode("ascii")})
            i = j
    return ops


def main() -> None:
    source = VANILLA_DIR / BUNDLE
    if not source.is_file():
        raise SystemExit(f"Vanilla bundle not found: {source}")
    env = UnityPy.load(str(source))
    originals = {}
    for obj in env.objects:
        if obj.path_id in TARGETS:
            originals[obj.path_id] = bytes(obj.get_raw_data())

    for obj in env.objects:
        if obj.path_id not in TARGETS:
            continue
        tree = obj.read_typetree()
        if TARGETS[obj.path_id] == "FM_SplashScreenVideoList":
            for entry in tree.get("SplashVideosListRef", []) or []:
                entry["Skippable"] = 1
            japanese = tree.get("JapaneseVideoClipRef")
            if isinstance(japanese, dict):
                japanese["Skippable"] = 1
        elif TARGETS[obj.path_id] == "PhotosensitivityWarning_SplashScreen":
            panel = tree.get("m_panelDescription")
            if isinstance(panel, dict):
                panel["ActivateOnFrameCount"] = 0
        else:
            tree["m_photosensitivityWarningDisplayTime"] = 0.0
        obj.save_typetree(tree)

    reloaded = UnityPy.load(env.file.save(packer="lz4"))
    patches = []
    for obj in reloaded.objects:
        if obj.path_id not in TARGETS:
            continue
        original = originals[obj.path_id]
        patched = bytes(obj.get_raw_data())
        if original == patched:
            print(f"[SKIP] {TARGETS[obj.path_id]}: unchanged")
            continue
        ops = diff(original, patched)
        patches.append({
            "assetName": TARGETS[obj.path_id],
            "pathId": obj.path_id,
            "originalSha256": hashlib.sha256(original).hexdigest(),
            "patchedSha256": hashlib.sha256(patched).hexdigest(),
            "originalSize": len(original),
            "patchedSize": len(patched),
            "ops": ops,
        })
        print(f"[OK] {TARGETS[obj.path_id]}: {len(original)} bytes, {len(ops)} ops")

    payload = {
        "schema": 3,
        "format": "hm-vta-delta-v3",
        "bundles": [{"bundle": BUNDLE, "patches": patches}],
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
    print(f"[OK] wrote {OUT} ({OUT.stat().st_size:,} bytes)")


if __name__ == "__main__":
    main()
