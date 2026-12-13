import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VARIANTS_RS = ROOT / "app" / "core" / "src" / "variants.rs"
SRC = ROOT / "skin" / "hollyman-27"
DST = Path.home() / "Documents" / "Sports Interactive" / "Football Manager 27" / "skins" / "hollyman-27"


def load_presets():
    src_txt = VARIANTS_RS.read_text(encoding="utf-8")
    blocks = re.findall(r"ThemeVariant\s*\{(.*?)\},", src_txt, flags=re.S)
    presets = {}
    for blk in blocks:
        def f(n):
            m = re.search(rf'{n}:\s*"([^"]*)"', blk)
            return m.group(1) if m else ""
        lm = re.search(r'league:\s*Some\("([^"]+)"\)', blk)
        slug = f("slug")
        presets[slug] = {
            "slug": slug,
            "name": f("name"),
            "league": lm.group(1) if lm else "signature/special",
            "bg_dark": f("bg_dark"),
            "bg": f("bg"),
            "surface_dark": f("surface_dark"),
            "surface": f("surface"),
            "surface_raised": f("surface_raised"),
            "surface_light": f("surface_light"),
            "surface_hover": f("surface_hover"),
            "primary": f("primary"),
            "secondary": f("secondary"),
            "on_primary": f("on_primary"),
            "key_attr": f("key_attr"),
            "pref_attr": f("pref_attr"),
            "menu_bg": f("menu_bg"),
            "menu_tint": f("menu_tint"),
        }
    return presets


def hex_rgb(h: str) -> str:
    c = h.lstrip("#")
    return f"{int(c[0:2], 16)}, {int(c[2:4], 16)}, {int(c[4:6], 16)}"


def main():
    presets = load_presets()
    mode = sys.argv[1] if len(sys.argv) > 1 else "hollyman-crown-gold"
    if mode == "--list":
        by_league = {}
        for p in presets.values():
            by_league.setdefault(p["league"], []).append(p)
        for lg, items in by_league.items():
            print(f"\n[{lg}] ({len(items)})")
            for it in items:
                print(f"  {it['slug']:26s} -> {it['name']} ({it['menu_bg']})")
        return

    if mode not in presets:
        print(f"Hata: '{mode}' bulunamadi. Tum slug listesi icin: .\\scripts\\Prova-Sec.ps1 -Liste")
        sys.exit(1)

    p = presets[mode]
    if not DST.exists():
        shutil.copytree(SRC, DST)
    else:
        for item in SRC.rglob("*"):
            if item.is_file():
                rel = item.relative_to(SRC)
                out = DST / rel
                out.parent.mkdir(parents=True, exist_ok=True)
                if not out.exists() or out.stat().st_size != item.stat().st_size or rel.suffix == ".uss" or rel.name == "skin.json":
                    shutil.copy2(item, out)

    menu_txt = (SRC / "main-menu.uss").read_text(encoding="utf-8")
    menu_txt = re.sub(r'background-image:\s*url\("[^"]+"\)', f'background-image: url("{p["menu_bg"]}")', menu_txt, count=1)
    menu_txt = re.sub(r'-unity-background-image-tint-color:\s*[^;]+;', f'-unity-background-image-tint-color: {p["menu_tint"]};', menu_txt, count=1)
    (DST / "main-menu.uss").write_text(menu_txt, encoding="utf-8")

    theme = (SRC / "styles" / "theme.uss").read_text(encoding="utf-8")
    br, pr, sr = hex_rgb(p["bg"]), hex_rgb(p["primary"]), hex_rgb(p["secondary"])
    theme = re.sub(r"Active Variant: .*", f"Active Variant: {p['name']} ({p['slug']})", theme)
    for tok, key in [
        ("--hollyman-primary", "primary"),
        ("--hollyman-secondary", "secondary"),
        ("--hollyman-on-primary", "on_primary"),
        ("--hollyman-surface-hover", "surface_hover"),
        ("--hollyman-surface-light", "surface_light"),
        ("--hollyman-surface-raised", "surface_raised"),
        ("--hollyman-surface", "surface"),
        ("--hollyman-surface-dark", "surface_dark"),
        ("--hollyman-background", "bg"),
        ("--hollyman-background-dark", "bg_dark"),
    ]:
        theme = re.sub(rf"{tok}:\s*#[0-9a-fA-F]+;", f"{tok}: {p[key]};", theme)
    for old_rgb in ["6, 14, 31", "13, 27, 53", "20, 37, 68", "4, 9, 20"]:
        theme = theme.replace(f"rgba({old_rgb},", f"rgba({br},")
    theme = theme.replace("rgba(255, 200, 0,", f"rgba({pr},")
    theme = theme.replace("rgba(56, 189, 248,", f"rgba({sr},")
    (DST / "styles" / "theme.uss").write_text(theme, encoding="utf-8")

    print(f"[OK] Yerel FM27 provasi hazir: {p['name']} ({p['slug']})")
    print(f"     Duvar kagidi: {p['menu_bg']} | Ana renk: {p['primary']}")
    print("     FM27'de 'Tercihler -> Temayi Yeniden Yukle' yaparak aninda gorebilirsin!")


if __name__ == "__main__":
    main()
