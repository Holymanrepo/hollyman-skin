"""Dumps the UI Toolkit element tree of a VTA object inside a Unity bundle.

Usage:
  python inspect_vta.py <bundle> <needle> [max_depth]

Finds every MonoBehaviour whose raw data contains `needle`, walks its
references (m_Children), and prints the class, element name and CSS classes of
each element so a skin stylesheet can target them exactly.
"""
import sys

import UnityPy


def walk(refs_by_rid, rid, depth, max_depth, seen):
    if rid in seen or depth > max_depth:
        return
    seen.add(rid)
    ref = refs_by_rid.get(rid)
    if ref is None:
        return
    data = ref.get("data", {}) or {}
    cls = (ref.get("type", {}) or {}).get("class", "")
    name = data.get("name") or data.get("m_Name") or ""
    classes = data.get("m_Classes") or []
    if cls or name or classes:
        parent = (data.get("m_Parent") or {}).get("rid")
        kids = [c.get("rid") for c in (data.get("m_Children") or [])]
        print(
            f"{'  ' * depth}[{rid}] {cls}  name={name!r} classes={classes}"
            f" parent={parent} children={kids}"
        )
    for child in data.get("m_Children", []) or []:
        walk(refs_by_rid, child.get("rid"), depth + 1, max_depth, seen)


def main():
    bundle, needle = sys.argv[1], sys.argv[2]
    max_depth = int(sys.argv[3]) if len(sys.argv) > 3 else 12
    env = UnityPy.load(bundle)
    encoded = needle.encode()
    found = 0
    for obj in env.objects:
        if obj.type.name != "MonoBehaviour":
            continue
        if encoded not in obj.get_raw_data():
            continue
        try:
            tree = obj.read_typetree()
        except Exception as error:  # noqa: BLE001 - report and keep scanning
            print(f"could not read {obj.path_id}: {error}")
            continue
        refs = (tree.get("references", {}) or {}).get("RefIds", []) or []
        by_rid = {ref.get("rid"): ref for ref in refs}
        print(f"=== object {tree.get('m_Name')!r} path {obj.path_id} ({len(refs)} refs) ===")
        seen = set()
        for ref in refs:
            data = ref.get("data", {}) or {}
            if not data.get("m_Parent"):
                walk(by_rid, ref.get("rid"), 0, max_depth, seen)
        found += 1
    if not found:
        print(f"no object contains {needle!r}")


if __name__ == "__main__":
    main()
