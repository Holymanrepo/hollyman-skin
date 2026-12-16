//! Multi-theme and club colour variant engine for Hollyman Skin.
//!
//! Generates FM27 AlwaysAppliedStyleSheet `:root` tokens (`styles/theme.uss`)
//! and attribute row highlights (`styles/attributes.uss`) for both Windows and
//! macOS without modifying any game `.bundle` files.

use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::error::{Error, IoContext, Result};
use crate::plan;
use crate::report::Context;
use crate::state::State;
use crate::util;

pub const DEFAULT_VARIANT: &str = "hollyman-crown-gold";
pub const DEFAULT_PITCH: &str = "pitch-1";

pub const PITCH_IDS: &[&str] = &[
    "fm-default",
    "pitch-1",
    "pitch-2",
    "pitch-3",
    "pitch-4",
    "pitch-5",
    "pitch-6",
    "pitch-7",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum VariantCategory {
    Signature,
    Club,
    Special,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeVariant {
    pub slug: &'static str,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub category: VariantCategory,
    /// Optional league folder identifier for Club variants:
    /// `"bundesliga"`, `"premier-league"`, `"serie-a"`, `"la-liga"`, `"super-lig"`, `"brasileirao"`.
    pub league: Option<&'static str>,
    /// Deepest backdrop (`--hollyman-bg-dark`)
    pub bg_dark: &'static str,
    /// Primary backdrop (`--hollyman-bg`)
    pub bg: &'static str,
    /// Surface dark (`--hollyman-surface-dark`)
    pub surface_dark: &'static str,
    /// Card surface (`--hollyman-surface`)
    pub surface: &'static str,
    /// Raised / modal surface (`--hollyman-surface-raised`)
    pub surface_raised: &'static str,
    /// Light / active surface (`--hollyman-surface-light`)
    pub surface_light: &'static str,
    /// Hover surface (`--hollyman-surface-hover`)
    pub surface_hover: &'static str,
    /// Primary brand accent (`--hollyman-primary`)
    pub primary: &'static str,
    /// Secondary highlight (`--hollyman-secondary`)
    pub secondary: &'static str,
    /// Readable foreground on top of `primary` (high WCAG contrast)
    pub on_primary: &'static str,
    /// Key attribute highlight hex
    pub key_attr: &'static str,
    /// Preferable attribute highlight hex
    pub pref_attr: &'static str,
    /// Main menu wallpaper path inside the skin folder (`assets/...`)
    pub menu_bg: &'static str,
    /// Tint applied to `#intro-panel` (`#ffffff` for full-color art, club tone for neutral stadium)
    pub menu_tint: &'static str,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VariantStatus {
    pub active: String,
    pub active_pitch: String,
    pub skin_installed: bool,
    pub variants: Vec<ThemeVariant>,
}

const PRESETS: &[ThemeVariant] = &[
    // ==================== SIGNATURE (2) ====================
    ThemeVariant {
        slug: "hollyman-crown-gold",
        name: "Hollyman Crown Gold",
        subtitle: "Deep Navy & Crown Gold — X: Holyymann3",
        category: VariantCategory::Signature,
        league: None,
        bg_dark: "#040914",
        bg: "#060e1f",
        surface_dark: "#0a152b",
        surface: "#0d1b35",
        surface_raised: "#142544",
        surface_light: "#1c3157",
        surface_hover: "#253e6b",
        primary: "#ffc800",
        secondary: "#ffffff",
        on_primary: "#060e1f",
        key_attr: "#ffc800",
        pref_attr: "#38bdf8",
        menu_bg: "assets/hollyman-menu-bg.png",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "frankenstein-fenerbahce",
        name: "Frankenstein — Fenerbahçe",
        subtitle: "Midnight Navy, White & Electric Yellow + Stadium",
        category: VariantCategory::Signature,
        league: None,
        bg_dark: "#04091a",
        bg: "#07102b",
        surface_dark: "#0c1840",
        surface: "#112359",
        surface_raised: "#183178",
        surface_light: "#21429e",
        surface_hover: "#2b54c4",
        primary: "#ffd400",
        secondary: "#ffffff",
        on_primary: "#050c21",
        key_attr: "#ffd400",
        pref_attr: "#ffffff",
        menu_bg: "assets/frankenstein-menu-bg.png",
        menu_tint: "#ffffff",
    },

    // ==================== SPECIAL (3) ====================
    ThemeVariant {
        slug: "gtavi-vice-sunset",
        name: "GTA VI Vice Sunset",
        subtitle: "Neon Magenta & Sunset Gold",
        category: VariantCategory::Special,
        league: None,
        bg_dark: "#07031a",
        bg: "#0c0626",
        surface_dark: "#130b36",
        surface: "#1b1147",
        surface_raised: "#271a61",
        surface_light: "#362580",
        surface_hover: "#4732a3",
        primary: "#ff4fa8",
        secondary: "#ffd13b",
        on_primary: "#07041a",
        key_attr: "#ffd13b",
        pref_attr: "#2ee6e6",
        menu_bg: "assets/hollyman-stadium-bg.png",
        menu_tint: "#7a28ad",
    },
    ThemeVariant {
        slug: "gtavi-vice-cyan",
        name: "GTA VI Midnight Cyan",
        subtitle: "Vice Turquoise & Deep Indigo",
        category: VariantCategory::Special,
        league: None,
        bg_dark: "#040814",
        bg: "#071024",
        surface_dark: "#0c1936",
        surface: "#12244a",
        surface_raised: "#1a3363",
        surface_light: "#234682",
        surface_hover: "#2e5ba3",
        primary: "#2ee6e6",
        secondary: "#ff4fa8",
        on_primary: "#060918",
        key_attr: "#2ee6e6",
        pref_attr: "#ffd13b",
        menu_bg: "assets/hollyman-stadium-bg.png",
        menu_tint: "#156380",
    },
    ThemeVariant {
        slug: "pitch-emerald",
        name: "Pitch Emerald",
        subtitle: "Tactical Floodlight Green & Gold",
        category: VariantCategory::Special,
        league: None,
        bg_dark: "#04100b",
        bg: "#071c14",
        surface_dark: "#0c2b1f",
        surface: "#123d2c",
        surface_raised: "#1a523c",
        surface_light: "#236b4e",
        surface_hover: "#2e8763",
        primary: "#22c55e",
        secondary: "#facc15",
        on_primary: "#040d0a",
        key_attr: "#22c55e",
        pref_attr: "#facc15",
        menu_bg: "assets/hollyman-stadium-bg.png",
        menu_tint: "#187a4e",
    },

    // ==================== SÜPER LİG (9) ====================
    ThemeVariant {
        slug: "fenerbahce-kadikoy",
        name: "Fenerbahçe 120. Yıl",
        subtitle: "1907–2027 • Chobani Stadyumu & Yellow Navy",
        category: VariantCategory::Club,
        league: Some("super-lig"),
        bg_dark: "#040814",
        bg: "#070f26",
        surface_dark: "#0b1638",
        surface: "#11214f",
        surface_raised: "#182e6b",
        surface_light: "#213e8c",
        surface_hover: "#2c50b0",
        primary: "#ffd100",
        secondary: "#3b82f6",
        on_primary: "#060c1f",
        key_attr: "#ffd100",
        pref_attr: "#38bdf8",
        menu_bg: "assets/fenerbahce-120-menu-bg.png",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "galatasaray-aslan",
        name: "Galatasaray",
        subtitle: "RAMS Park • Crimson Red & Imperial Gold",
        category: VariantCategory::Club,
        league: Some("super-lig"),
        bg_dark: "#140407",
        bg: "#1f080d",
        surface_dark: "#2b0d14",
        surface: "#38121b",
        surface_raised: "#4a1925",
        surface_light: "#612231",
        surface_hover: "#782b3d",
        primary: "#fdb912",
        secondary: "#dc2626",
        on_primary: "#17070a",
        key_attr: "#fdb912",
        pref_attr: "#fb7185",
        menu_bg: "assets/galatasaray-menu-bg.png",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "besiktas-kartal",
        name: "Beşiktaş Kara Kartal",
        subtitle: "Tüpraş Stadyumu • Black, White & Crimson",
        category: VariantCategory::Club,
        league: Some("super-lig"),
        bg_dark: "#060709",
        bg: "#0b0d12",
        surface_dark: "#12151c",
        surface: "#191e26",
        surface_raised: "#232934",
        surface_light: "#2f3745",
        surface_hover: "#3c4657",
        primary: "#f4f4f5",
        secondary: "#e11d48",
        on_primary: "#0a0c10",
        key_attr: "#f4f4f5",
        pref_attr: "#fb7185",
        menu_bg: "assets/besiktas-menu-bg.png",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "trabzonspor-firtina",
        name: "Trabzonspor",
        subtitle: "Papara Park • Claret Burgundy & Black Sea Blue",
        category: VariantCategory::Club,
        league: Some("super-lig"),
        bg_dark: "#12050f",
        bg: "#1c0918",
        surface_dark: "#280f23",
        surface: "#36152f",
        surface_raised: "#471d3e",
        surface_light: "#5c2750",
        surface_hover: "#733264",
        primary: "#38bdf8",
        secondary: "#e11d48",
        on_primary: "#0c1420",
        key_attr: "#38bdf8",
        pref_attr: "#f472b6",
        menu_bg: "assets/trabzonspor-menu-bg.png",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "kocaelispor",
        name: "Kocaelispor",
        subtitle: "Kocaeli Stadyumu • Körfez Green & Obsidian",
        category: VariantCategory::Club,
        league: Some("super-lig"),
        bg_dark: "#040d07",
        bg: "#07170d",
        surface_dark: "#0c2415",
        surface: "#12331f",
        surface_raised: "#19452a",
        surface_light: "#215c38",
        surface_hover: "#2b7548",
        primary: "#22c55e",
        secondary: "#f8fafc",
        on_primary: "#041208",
        key_attr: "#22c55e",
        pref_attr: "#86efac",
        menu_bg: "assets/clubs/kocaelispor.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "goztepe",
        name: "Göztepe",
        subtitle: "Gürsel Aksel Stadyumu • Legendary Yellow & Red",
        category: VariantCategory::Club,
        league: Some("super-lig"),
        bg_dark: "#140506",
        bg: "#21090b",
        surface_dark: "#2e0f12",
        surface: "#3d1519",
        surface_raised: "#521d22",
        surface_light: "#69262d",
        surface_hover: "#803038",
        primary: "#facc15",
        secondary: "#ef4444",
        on_primary: "#140506",
        key_attr: "#facc15",
        pref_attr: "#fca5a5",
        menu_bg: "assets/clubs/goztepe.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "konyaspor",
        name: "Konyaspor",
        subtitle: "Medaş Konya Stadyumu • Anatolian Green & White",
        category: VariantCategory::Club,
        league: Some("super-lig"),
        bg_dark: "#040e09",
        bg: "#071a11",
        surface_dark: "#0d291b",
        surface: "#143b28",
        surface_raised: "#1c4f36",
        surface_light: "#256647",
        surface_hover: "#308059",
        primary: "#34d399",
        secondary: "#f8fafc",
        on_primary: "#04140c",
        key_attr: "#34d399",
        pref_attr: "#f8fafc",
        menu_bg: "assets/clubs/konyaspor.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "samsunspor",
        name: "Samsunspor",
        subtitle: "19 Mayıs Stadyumu • Red Lightning & White",
        category: VariantCategory::Club,
        league: Some("super-lig"),
        bg_dark: "#140507",
        bg: "#1f090d",
        surface_dark: "#2d0e14",
        surface: "#3d141c",
        surface_raised: "#521c26",
        surface_light: "#692532",
        surface_hover: "#822f3f",
        primary: "#ef4444",
        secondary: "#f8fafc",
        on_primary: "#ffffff",
        key_attr: "#f87171",
        pref_attr: "#f8fafc",
        menu_bg: "assets/clubs/samsunspor.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "gaziantep-fk",
        name: "Gaziantep FK",
        subtitle: "Kalyon Stadyumu • Crimson Red & Obsidian",
        category: VariantCategory::Club,
        league: Some("super-lig"),
        bg_dark: "#110506",
        bg: "#1a090b",
        surface_dark: "#260e11",
        surface: "#341418",
        surface_raised: "#471c22",
        surface_light: "#5c252c",
        surface_hover: "#732f38",
        primary: "#dc2626",
        secondary: "#facc15",
        on_primary: "#ffffff",
        key_attr: "#facc15",
        pref_attr: "#fca5a5",
        menu_bg: "assets/clubs/gaziantep-fk.jpg",
        menu_tint: "#ffffff",
    },

    // ==================== PREMIER LEAGUE (13) ====================
    ThemeVariant {
        slug: "liverpool-anfield",
        name: "Liverpool",
        subtitle: "Anfield • Crimson Red & Liverbird Gold",
        category: VariantCategory::Club,
        league: Some("premier-league"),
        bg_dark: "#140508",
        bg: "#1f080e",
        surface_dark: "#2b0d16",
        surface: "#38121e",
        surface_raised: "#4a1929",
        surface_light: "#612237",
        surface_hover: "#782b45",
        primary: "#f43f5e",
        secondary: "#00c2b2",
        on_primary: "#ffffff",
        key_attr: "#00d4c2",
        pref_attr: "#fda4af",
        menu_bg: "assets/clubs/liverpool-anfield.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "arsenal-emirates",
        name: "Arsenal",
        subtitle: "Emirates Stadium • North London Red & Gold",
        category: VariantCategory::Club,
        league: Some("premier-league"),
        bg_dark: "#120608",
        bg: "#1c0a0e",
        surface_dark: "#291016",
        surface: "#36161e",
        surface_raised: "#471e28",
        surface_light: "#5e2835",
        surface_hover: "#753343",
        primary: "#ef4444",
        secondary: "#e5c158",
        on_primary: "#ffffff",
        key_attr: "#e5c158",
        pref_attr: "#fca5a5",
        menu_bg: "assets/clubs/arsenal-emirates.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "mancity-etihad",
        name: "Manchester City",
        subtitle: "Etihad Stadium • Sky Blue & Deep Navy",
        category: VariantCategory::Club,
        league: Some("premier-league"),
        bg_dark: "#040c17",
        bg: "#081629",
        surface_dark: "#0e223d",
        surface: "#153054",
        surface_raised: "#1e4270",
        surface_light: "#29568f",
        surface_hover: "#356cb0",
        primary: "#6cabdd",
        secondary: "#fbbf24",
        on_primary: "#07111f",
        key_attr: "#6cabdd",
        pref_attr: "#fde047",
        menu_bg: "assets/clubs/mancity-etihad.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "manutd-oldtrafford",
        name: "Manchester United",
        subtitle: "Old Trafford • Theatre Red & Devils Gold",
        category: VariantCategory::Club,
        league: Some("premier-league"),
        bg_dark: "#140606",
        bg: "#1f0a0a",
        surface_dark: "#2c1011",
        surface: "#3a1617",
        surface_raised: "#4d1e20",
        surface_light: "#63282a",
        surface_hover: "#7a3235",
        primary: "#e11d48",
        secondary: "#fbe122",
        on_primary: "#ffffff",
        key_attr: "#fbe122",
        pref_attr: "#fda4af",
        menu_bg: "assets/clubs/manutd-oldtrafford.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "chelsea-stamford",
        name: "Chelsea",
        subtitle: "Stamford Bridge • Royal Blue & Lion Gold",
        category: VariantCategory::Club,
        league: Some("premier-league"),
        bg_dark: "#040a1a",
        bg: "#07122e",
        surface_dark: "#0c1c45",
        surface: "#122961",
        surface_raised: "#1a3982",
        surface_light: "#244ca6",
        surface_hover: "#3061cc",
        primary: "#3b82f6",
        secondary: "#f5b800",
        on_primary: "#ffffff",
        key_attr: "#f5b800",
        pref_attr: "#93c5fd",
        menu_bg: "assets/clubs/chelsea-stamford.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "tottenham-lilywhite",
        name: "Tottenham Hotspur",
        subtitle: "Tottenham Hotspur Stadium • Lilywhite & Navy",
        category: VariantCategory::Club,
        league: Some("premier-league"),
        bg_dark: "#050912",
        bg: "#0a1224",
        surface_dark: "#111c36",
        surface: "#19284a",
        surface_raised: "#223663",
        surface_light: "#2e4880",
        surface_hover: "#3b5ba1",
        primary: "#e2e8f0",
        secondary: "#38bdf8",
        on_primary: "#090f1d",
        key_attr: "#38bdf8",
        pref_attr: "#cbd5e1",
        menu_bg: "assets/clubs/tottenham-lilywhite.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "newcastle-magpies",
        name: "Newcastle United",
        subtitle: "St James' Park • Monochrome & Tyne Blue",
        category: VariantCategory::Club,
        league: Some("premier-league"),
        bg_dark: "#06080c",
        bg: "#0c1017",
        surface_dark: "#141a24",
        surface: "#1d2533",
        surface_raised: "#273245",
        surface_light: "#344259",
        surface_hover: "#425370",
        primary: "#41b6e6",
        secondary: "#f8fafc",
        on_primary: "#06080c",
        key_attr: "#41b6e6",
        pref_attr: "#f8fafc",
        menu_bg: "assets/clubs/newcastle-magpies.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "astonvilla-claret",
        name: "Aston Villa",
        subtitle: "Villa Park • Claret & Sky Blue",
        category: VariantCategory::Club,
        league: Some("premier-league"),
        bg_dark: "#120610",
        bg: "#1c0a19",
        surface_dark: "#291025",
        surface: "#361631",
        surface_raised: "#471e40",
        surface_light: "#5c2853",
        surface_hover: "#733368",
        primary: "#95bfe5",
        secondary: "#facc15",
        on_primary: "#140912",
        key_attr: "#95bfe5",
        pref_attr: "#facc15",
        menu_bg: "assets/clubs/astonvilla-claret.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "west-ham-united",
        name: "West Ham United",
        subtitle: "London Stadium • Hammers Claret & Sky Blue",
        category: VariantCategory::Club,
        league: Some("premier-league"),
        bg_dark: "#12050a",
        bg: "#1f0912",
        surface_dark: "#2e0f1c",
        surface: "#3d1626",
        surface_raised: "#521e33",
        surface_light: "#692842",
        surface_hover: "#803352",
        primary: "#7dd3fc",
        secondary: "#f43f5e",
        on_primary: "#0e1726",
        key_attr: "#7dd3fc",
        pref_attr: "#fda4af",
        menu_bg: "assets/clubs/west-ham-united.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "everton-fc",
        name: "Everton",
        subtitle: "Hill Dickinson Stadium • Royal Blue & White",
        category: VariantCategory::Club,
        league: Some("premier-league"),
        bg_dark: "#040a18",
        bg: "#07132c",
        surface_dark: "#0c1e45",
        surface: "#132c61",
        surface_raised: "#1b3d82",
        surface_light: "#2550a8",
        surface_hover: "#3165cf",
        primary: "#3b82f6",
        secondary: "#f8fafc",
        on_primary: "#ffffff",
        key_attr: "#60a5fa",
        pref_attr: "#f8fafc",
        menu_bg: "assets/clubs/everton-fc.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "sunderland-afc",
        name: "Sunderland",
        subtitle: "Stadium of Light • Wearside Red & White",
        category: VariantCategory::Club,
        league: Some("premier-league"),
        bg_dark: "#140506",
        bg: "#21090c",
        surface_dark: "#2e0e13",
        surface: "#3e151b",
        surface_raised: "#521d25",
        surface_light: "#692630",
        surface_hover: "#82313d",
        primary: "#ef4444",
        secondary: "#f8fafc",
        on_primary: "#ffffff",
        key_attr: "#f87171",
        pref_attr: "#f8fafc",
        menu_bg: "assets/clubs/sunderland-afc.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "leeds-united",
        name: "Leeds United",
        subtitle: "Elland Road • White, Yorkshire Gold & Royal Blue",
        category: VariantCategory::Club,
        league: Some("premier-league"),
        bg_dark: "#050a16",
        bg: "#0a1329",
        surface_dark: "#101e40",
        surface: "#182b59",
        surface_raised: "#223c78",
        surface_light: "#2e4e99",
        surface_hover: "#3c63bd",
        primary: "#facc15",
        secondary: "#f8fafc",
        on_primary: "#071024",
        key_attr: "#facc15",
        pref_attr: "#60a5fa",
        menu_bg: "assets/clubs/leeds-united.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "brighton-albion",
        name: "Brighton & Hove Albion",
        subtitle: "Amex Stadium • Seagulls Azure & Gold",
        category: VariantCategory::Club,
        league: Some("premier-league"),
        bg_dark: "#040b17",
        bg: "#07152b",
        surface_dark: "#0d2242",
        surface: "#14315e",
        surface_raised: "#1d4380",
        surface_light: "#2758a6",
        surface_hover: "#336ecc",
        primary: "#38bdf8",
        secondary: "#facc15",
        on_primary: "#061224",
        key_attr: "#38bdf8",
        pref_attr: "#facc15",
        menu_bg: "assets/clubs/brighton-albion.jpg",
        menu_tint: "#ffffff",
    },

    // ==================== BUNDESLIGA (5) ====================
    ThemeVariant {
        slug: "bvb-dortmund",
        name: "Borussia Dortmund",
        subtitle: "Signal Iduna Park • Echte Liebe Yellow & Carbon",
        category: VariantCategory::Club,
        league: Some("bundesliga"),
        bg_dark: "#090907",
        bg: "#12120d",
        surface_dark: "#1b1b14",
        surface: "#26251b",
        surface_raised: "#343325",
        surface_light: "#454430",
        surface_hover: "#57553d",
        primary: "#fde047",
        secondary: "#f8fafc",
        on_primary: "#0d0d08",
        key_attr: "#fde047",
        pref_attr: "#fbbf24",
        menu_bg: "assets/clubs/bvb-dortmund.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "bayern-munich",
        name: "FC Bayern München",
        subtitle: "Allianz Arena • Mia San Mia Red & White",
        category: VariantCategory::Club,
        league: Some("bundesliga"),
        bg_dark: "#140407",
        bg: "#21070d",
        surface_dark: "#300c14",
        surface: "#40121c",
        surface_raised: "#541926",
        surface_light: "#6b2132",
        surface_hover: "#852b3f",
        primary: "#ef4444",
        secondary: "#f8fafc",
        on_primary: "#ffffff",
        key_attr: "#f87171",
        pref_attr: "#38bdf8",
        menu_bg: "assets/clubs/bayern-munich.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "vfb-stuttgart",
        name: "VfB Stuttgart",
        subtitle: "MHPArena • Cannstatt White & Brustring Red",
        category: VariantCategory::Club,
        league: Some("bundesliga"),
        bg_dark: "#100608",
        bg: "#1a0b0e",
        surface_dark: "#261116",
        surface: "#34181f",
        surface_raised: "#45212a",
        surface_light: "#592c37",
        surface_hover: "#703846",
        primary: "#f8fafc",
        secondary: "#ef4444",
        on_primary: "#120709",
        key_attr: "#f8fafc",
        pref_attr: "#f87171",
        menu_bg: "assets/clubs/vfb-stuttgart.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "eintracht-frankfurt",
        name: "Eintracht Frankfurt",
        subtitle: "Deutsche Bank Park • Adler Red, Black & White",
        category: VariantCategory::Club,
        league: Some("bundesliga"),
        bg_dark: "#0c0607",
        bg: "#140a0c",
        surface_dark: "#1f1013",
        surface: "#2b161b",
        surface_raised: "#3b1f25",
        surface_light: "#4f2931",
        surface_hover: "#63353e",
        primary: "#e11d48",
        secondary: "#f8fafc",
        on_primary: "#ffffff",
        key_attr: "#fb7185",
        pref_attr: "#f8fafc",
        menu_bg: "assets/clubs/eintracht-frankfurt.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "hamburger-sv",
        name: "Hamburger SV",
        subtitle: "Volksparkstadion • Rothosen Blue & White",
        category: VariantCategory::Club,
        league: Some("bundesliga"),
        bg_dark: "#040a16",
        bg: "#08142b",
        surface_dark: "#0e2042",
        surface: "#152e5c",
        surface_raised: "#1e407d",
        surface_light: "#2954a3",
        surface_hover: "#356ac7",
        primary: "#38bdf8",
        secondary: "#f8fafc",
        on_primary: "#061224",
        key_attr: "#38bdf8",
        pref_attr: "#f8fafc",
        menu_bg: "assets/clubs/hamburger-sv.jpg",
        menu_tint: "#ffffff",
    },

    // ==================== SERIE A (5) ====================
    ThemeVariant {
        slug: "ac-milan",
        name: "AC Milan",
        subtitle: "San Siro • Rossoneri Crimson & Obsidian",
        category: VariantCategory::Club,
        league: Some("serie-a"),
        bg_dark: "#0d0406",
        bg: "#17070a",
        surface_dark: "#240c10",
        surface: "#331218",
        surface_raised: "#451921",
        surface_light: "#5c222d",
        surface_hover: "#732c39",
        primary: "#ef4444",
        secondary: "#f8fafc",
        on_primary: "#ffffff",
        key_attr: "#f87171",
        pref_attr: "#facc15",
        menu_bg: "assets/clubs/ac-milan.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "inter-milan",
        name: "Inter Milan",
        subtitle: "San Siro • Nerazzurri Blue, Black & Gold",
        category: VariantCategory::Club,
        league: Some("serie-a"),
        bg_dark: "#040814",
        bg: "#071026",
        surface_dark: "#0c193b",
        surface: "#122554",
        surface_raised: "#1a3475",
        surface_light: "#244699",
        surface_hover: "#305abf",
        primary: "#3b82f6",
        secondary: "#eab308",
        on_primary: "#ffffff",
        key_attr: "#eab308",
        pref_attr: "#60a5fa",
        menu_bg: "assets/clubs/inter-milan.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "as-roma",
        name: "AS Roma",
        subtitle: "Stadio Olimpico • Giallorossi Imperial Red & Gold",
        category: VariantCategory::Club,
        league: Some("serie-a"),
        bg_dark: "#140507",
        bg: "#21080c",
        surface_dark: "#2f0e14",
        surface: "#40141c",
        surface_raised: "#541c26",
        surface_light: "#6b2532",
        surface_hover: "#822f3e",
        primary: "#f59e0b",
        secondary: "#ef4444",
        on_primary: "#170609",
        key_attr: "#f59e0b",
        pref_attr: "#fb7185",
        menu_bg: "assets/clubs/as-roma.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "ssc-napoli",
        name: "Napoli",
        subtitle: "Stadio Diego Armando Maradona • Azzurro Sky",
        category: VariantCategory::Club,
        league: Some("serie-a"),
        bg_dark: "#040c17",
        bg: "#08172b",
        surface_dark: "#0e2545",
        surface: "#153663",
        surface_raised: "#1e4a85",
        surface_light: "#2960ab",
        surface_hover: "#3578d1",
        primary: "#38bdf8",
        secondary: "#f8fafc",
        on_primary: "#061426",
        key_attr: "#38bdf8",
        pref_attr: "#f8fafc",
        menu_bg: "assets/clubs/ssc-napoli.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "juventus-fc",
        name: "Juventus",
        subtitle: "Allianz Stadium • Bianconeri Monochrome & Gold",
        category: VariantCategory::Club,
        league: Some("serie-a"),
        bg_dark: "#06070a",
        bg: "#0d0f14",
        surface_dark: "#151821",
        surface: "#1e222e",
        surface_raised: "#292f40",
        surface_light: "#363e54",
        surface_hover: "#454f6b",
        primary: "#f8fafc",
        secondary: "#eab308",
        on_primary: "#0a0c12",
        key_attr: "#eab308",
        pref_attr: "#f8fafc",
        menu_bg: "assets/clubs/juventus-fc.jpg",
        menu_tint: "#ffffff",
    },

    // ==================== LA LIGA (5) ====================
    ThemeVariant {
        slug: "real-madrid",
        name: "Real Madrid",
        subtitle: "Santiago Bernabéu • Royal White & Crown Gold",
        category: VariantCategory::Club,
        league: Some("la-liga"),
        bg_dark: "#060814",
        bg: "#0b1024",
        surface_dark: "#121a38",
        surface: "#1a254d",
        surface_raised: "#243366",
        surface_light: "#304385",
        surface_hover: "#3d55a6",
        primary: "#f8fafc",
        secondary: "#eab308",
        on_primary: "#0a0f24",
        key_attr: "#eab308",
        pref_attr: "#93c5fd",
        menu_bg: "assets/clubs/real-madrid.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "atletico-madrid",
        name: "Atlético Madrid",
        subtitle: "Riyadh Air Metropolitano • Rojiblanco & Navy",
        category: VariantCategory::Club,
        league: Some("la-liga"),
        bg_dark: "#10060c",
        bg: "#1a0b16",
        surface_dark: "#261122",
        surface: "#341830",
        surface_raised: "#452140",
        surface_light: "#592c54",
        surface_hover: "#703869",
        primary: "#ef4444",
        secondary: "#60a5fa",
        on_primary: "#ffffff",
        key_attr: "#f87171",
        pref_attr: "#60a5fa",
        menu_bg: "assets/clubs/atletico-madrid.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "real-betis",
        name: "Real Betis",
        subtitle: "Benito Villamarín • Verdiblanco Emerald & Gold",
        category: VariantCategory::Club,
        league: Some("la-liga"),
        bg_dark: "#041009",
        bg: "#071c10",
        surface_dark: "#0c2b19",
        surface: "#133e25",
        surface_raised: "#1b5433",
        surface_light: "#246e43",
        surface_hover: "#2f8a55",
        primary: "#22c55e",
        secondary: "#facc15",
        on_primary: "#04120a",
        key_attr: "#22c55e",
        pref_attr: "#facc15",
        menu_bg: "assets/clubs/real-betis.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "athletic-bilbao",
        name: "Athletic Club",
        subtitle: "San Mamés • Leones Red & White",
        category: VariantCategory::Club,
        league: Some("la-liga"),
        bg_dark: "#140507",
        bg: "#1f080c",
        surface_dark: "#2e0d14",
        surface: "#3d131d",
        surface_raised: "#521a27",
        surface_light: "#692333",
        surface_hover: "#802d40",
        primary: "#dc2626",
        secondary: "#f8fafc",
        on_primary: "#ffffff",
        key_attr: "#f87171",
        pref_attr: "#f8fafc",
        menu_bg: "assets/clubs/athletic-bilbao.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "fc-barcelona",
        name: "FC Barcelona",
        subtitle: "Spotify Camp Nou • Blaugrana Crimson & Gold",
        category: VariantCategory::Club,
        league: Some("la-liga"),
        bg_dark: "#0c0514",
        bg: "#160a24",
        surface_dark: "#211036",
        surface: "#2e164a",
        surface_raised: "#3e1f63",
        surface_light: "#522a80",
        surface_hover: "#67369e",
        primary: "#f59e0b",
        secondary: "#e11d48",
        on_primary: "#12061c",
        key_attr: "#f59e0b",
        pref_attr: "#fb7185",
        menu_bg: "assets/clubs/fc-barcelona.jpg",
        menu_tint: "#ffffff",
    },

    // ==================== BRASILEIRÃO SÉRIE A (5) ====================
    ThemeVariant {
        slug: "flamengo",
        name: "Flamengo",
        subtitle: "Maracanã • Rubro-Negro Crimson & Obsidian",
        category: VariantCategory::Club,
        league: Some("brasileirao"),
        bg_dark: "#120405",
        bg: "#1c0709",
        surface_dark: "#290c10",
        surface: "#381217",
        surface_raised: "#4c1920",
        surface_light: "#63222b",
        surface_hover: "#7a2c37",
        primary: "#ef4444",
        secondary: "#f8fafc",
        on_primary: "#ffffff",
        key_attr: "#f87171",
        pref_attr: "#f8fafc",
        menu_bg: "assets/clubs/flamengo.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "cruzeiro",
        name: "Cruzeiro",
        subtitle: "Mineirão • Celeste Royal Blue & White",
        category: VariantCategory::Club,
        league: Some("brasileirao"),
        bg_dark: "#040a18",
        bg: "#08142e",
        surface_dark: "#0e2047",
        surface: "#152f66",
        surface_raised: "#1e418a",
        surface_light: "#2855b3",
        surface_hover: "#356bd9",
        primary: "#3b82f6",
        secondary: "#f8fafc",
        on_primary: "#ffffff",
        key_attr: "#60a5fa",
        pref_attr: "#f8fafc",
        menu_bg: "assets/clubs/cruzeiro.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "corinthians",
        name: "Corinthians",
        subtitle: "Neo Química Arena • Timão Black, White & Gold",
        category: VariantCategory::Club,
        league: Some("brasileirao"),
        bg_dark: "#060709",
        bg: "#0c0e12",
        surface_dark: "#14171f",
        surface: "#1d212b",
        surface_raised: "#282e3b",
        surface_light: "#353d4f",
        surface_hover: "#444e66",
        primary: "#f8fafc",
        secondary: "#ef4444",
        on_primary: "#090b0f",
        key_attr: "#f8fafc",
        pref_attr: "#f87171",
        menu_bg: "assets/clubs/corinthians.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "ec-bahia",
        name: "Bahia",
        subtitle: "Arena Fonte Nova • Tricolor Blue, Red & White",
        category: VariantCategory::Club,
        league: Some("brasileirao"),
        bg_dark: "#050a16",
        bg: "#0a132b",
        surface_dark: "#111f42",
        surface: "#182d5e",
        surface_raised: "#223e80",
        surface_light: "#2d52a6",
        surface_hover: "#3a68cc",
        primary: "#38bdf8",
        secondary: "#ef4444",
        on_primary: "#071124",
        key_attr: "#38bdf8",
        pref_attr: "#f87171",
        menu_bg: "assets/clubs/ec-bahia.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "palmeiras",
        name: "Palmeiras",
        subtitle: "Allianz Parque • Verdão Emerald & White",
        category: VariantCategory::Club,
        league: Some("brasileirao"),
        bg_dark: "#041009",
        bg: "#071c10",
        surface_dark: "#0d2c1a",
        surface: "#144026",
        surface_raised: "#1c5735",
        surface_light: "#257045",
        surface_hover: "#308c57",
        primary: "#22c55e",
        secondary: "#f8fafc",
        on_primary: "#04120a",
        key_attr: "#22c55e",
        pref_attr: "#f8fafc",
        menu_bg: "assets/clubs/palmeiras.jpg",
        menu_tint: "#ffffff",
    },

    // ==================== LIGA PORTUGAL (5) ====================
    ThemeVariant {
        slug: "fc-porto",
        name: "FC Porto",
        subtitle: "Estádio do Dragão • Blue & White",
        category: VariantCategory::Club,
        league: Some("primeira-liga"),
        bg_dark: "#03081a",
        bg: "#061030",
        surface_dark: "#0a1a4a",
        surface: "#102660",
        surface_raised: "#16337a",
        surface_light: "#1d4296",
        surface_hover: "#2653b3",
        primary: "#3b82f6",
        secondary: "#ffffff",
        on_primary: "#ffffff",
        key_attr: "#60a5fa",
        pref_attr: "#facc15",
        menu_bg: "assets/clubs/fc-porto.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "sl-benfica",
        name: "SL Benfica",
        subtitle: "Estádio da Luz • Red & Gold",
        category: VariantCategory::Club,
        league: Some("primeira-liga"),
        bg_dark: "#140305",
        bg: "#1e0608",
        surface_dark: "#2a0a0d",
        surface: "#3a0f13",
        surface_raised: "#4d141a",
        surface_light: "#631a22",
        surface_hover: "#7c222b",
        primary: "#ef4444",
        secondary: "#ffd700",
        on_primary: "#ffffff",
        key_attr: "#f87171",
        pref_attr: "#facc15",
        menu_bg: "assets/clubs/sl-benfica.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "sporting-cp",
        name: "Sporting CP",
        subtitle: "Estádio José Alvalade • Green & White",
        category: VariantCategory::Club,
        league: Some("primeira-liga"),
        bg_dark: "#03130d",
        bg: "#061d14",
        surface_dark: "#0a2a1d",
        surface: "#0f3827",
        surface_raised: "#154832",
        surface_light: "#1b5a40",
        surface_hover: "#227050",
        primary: "#22c55e",
        secondary: "#ffffff",
        on_primary: "#052e16",
        key_attr: "#4ade80",
        pref_attr: "#facc15",
        menu_bg: "assets/clubs/sporting-cp.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "sc-braga",
        name: "SC Braga",
        subtitle: "Estádio Municipal de Braga • Arsenalist Red",
        category: VariantCategory::Club,
        league: Some("primeira-liga"),
        bg_dark: "#140205",
        bg: "#1d0408",
        surface_dark: "#2a060c",
        surface: "#3a0a12",
        surface_raised: "#4c0e18",
        surface_light: "#61141f",
        surface_hover: "#791b28",
        primary: "#dc2626",
        secondary: "#ffffff",
        on_primary: "#ffffff",
        key_attr: "#f87171",
        pref_attr: "#facc15",
        menu_bg: "assets/clubs/sc-braga.jpg",
        menu_tint: "#ffffff",
    },
    ThemeVariant {
        slug: "vitoria-sc",
        name: "Vitória SC",
        subtitle: "Estádio D. Afonso Henriques • Black & White",
        category: VariantCategory::Club,
        league: Some("primeira-liga"),
        bg_dark: "#0a0a0c",
        bg: "#121214",
        surface_dark: "#1c1c20",
        surface: "#26262c",
        surface_raised: "#32323a",
        surface_light: "#40404a",
        surface_hover: "#50505c",
        primary: "#e5e7eb",
        secondary: "#c8102e",
        on_primary: "#111114",
        key_attr: "#f4f4f5",
        pref_attr: "#f59e0b",
        menu_bg: "assets/clubs/vitoria-sc.jpg",
        menu_tint: "#ffffff",
    },
];

pub fn all() -> Vec<ThemeVariant> {
    PRESETS.to_vec()
}

pub fn find(slug: &str) -> Option<&'static ThemeVariant> {
    PRESETS.iter().find(|v| v.slug == slug)
}

pub fn status(ctx: &Context<'_>) -> VariantStatus {
    let state = State::load(&ctx.dirs);
    let skin_installed = state
        .user_dir
        .as_deref()
        .is_some_and(|u| plan::skin_dir(u).join("skin.json").is_file());
    let active = state
        .active_variant
        .filter(|s| find(s).is_some())
        .unwrap_or_else(|| DEFAULT_VARIANT.to_string());
    let active_pitch = state
        .active_pitch
        .filter(|p| PITCH_IDS.contains(&p.as_str()))
        .unwrap_or_else(|| DEFAULT_PITCH.to_string());
    VariantStatus {
        active,
        active_pitch,
        skin_installed,
        variants: all(),
    }
}

fn parse_hex(hex: &str) -> (u8, u8, u8) {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() >= 6 {
        let r = u8::from_str_radix(&clean[0..2], 16).unwrap_or(255);
        let g = u8::from_str_radix(&clean[2..4], 16).unwrap_or(200);
        let b = u8::from_str_radix(&clean[4..6], 16).unwrap_or(0);
        return (r, g, b);
    }
    (255, 200, 0)
}

/// Renders `styles/theme.uss` for the given variant.
pub fn render_theme_uss(v: &ThemeVariant) -> String {
    let (pr, pg, pb) = parse_hex(v.primary);
    let (sr, sg, sb) = parse_hex(v.secondary);
    let (br, bg, bb) = parse_hex(v.bg);

    format!(
        r#"/* ============================================================================
   Hollyman Skin — styles/theme.uss
   Active Variant: {name} ({slug})
   Generated by Hollyman Skin Companion (Windows & macOS Vanilla FM27)
   ============================================================================ */

:root {{
  /* Hollyman semantic tokens */
  --hollyman-primary: {primary};
  --hollyman-secondary: {secondary};
  --hollyman-on-primary: {on_primary};
  --hollyman-positive-foreground: rgb(45, 218, 92);
  --hollyman-negative-foreground: rgb(255, 107, 138);
  --hollyman-warning-foreground: #ff9f43;
  --hollyman-glass-base: var(--colours-alpha-light-4);
  --hollyman-glass-border: var(--colours-alpha-light-12);
  --hollyman-glass-base-hover: var(--colours-alpha-light-16);
  --hollyman-surface-hover: {surface_hover};
  --hollyman-surface-light: {surface_light};
  --hollyman-surface-raised: {surface_raised};
  --hollyman-surface: {surface};
  --hollyman-surface-dark: {surface_dark};
  --hollyman-background: {bg};
  --hollyman-background-dark: {bg_dark};

  /* Utility */
  --transparent: rgba(0, 0, 0, 0);

  /* High-contrast light alpha ramp (WCAG AA compliant on dark navy surfaces) */
  --colours-alpha-light-90: rgba(235, 242, 250, 0.92);
  --colours-alpha-light-85: rgba(230, 239, 248, 0.84);
  --colours-alpha-light-75: rgba(226, 236, 248, 0.74);
  --colours-alpha-light-65: rgba(226, 236, 248, 0.68);
  --colours-alpha-light-56: rgba(220, 232, 245, 0.54);
  --colours-alpha-light-48: rgba(220, 232, 245, 0.44);
  --colours-alpha-light-40: rgba(220, 232, 245, 0.32);
  --colours-alpha-light-35: rgba(220, 232, 245, 0.24);
  --colours-alpha-light-24: rgba(220, 232, 245, 0.18);
  --colours-alpha-light-20: rgba(220, 232, 245, 0.15);
  --colours-alpha-light-16: rgba(220, 232, 245, 0.12);
  --colours-alpha-light-14: rgba(220, 232, 245, 0.09);
  --colours-alpha-light-12: rgba(220, 232, 245, 0.06);
  --colours-alpha-light-8: rgba(220, 232, 245, 0.04);
  --colours-alpha-light-4: rgba(220, 232, 245, 0.025);

  /* Mirror native FM27 double-alpha aliases so zero tokens fall back to default purple */
  --colours-alpha-light-alpha-4: var(--colours-alpha-light-4);
  --colours-alpha-light-alpha-8: var(--colours-alpha-light-8);
  --colours-alpha-light-alpha-12: var(--colours-alpha-light-12);
  --colours-alpha-light-alpha-14: var(--colours-alpha-light-14);
  --colours-alpha-light-alpha-16: var(--colours-alpha-light-16);
  --colours-alpha-light-alpha-20: var(--colours-alpha-light-20);
  --colours-alpha-light-alpha-35: var(--colours-alpha-light-35);
  --colours-alpha-light-alpha-65: var(--colours-alpha-light-65);
  --colours-alpha-light-alpha-85: var(--colours-alpha-light-85);

  /* Native FM27 purple, ultra-violet, midnight & twinight overrides (prevents pink/purple leaks on vanilla FM27) */
  --colours-brand-fm-purple-dark: var(--hollyman-surface-dark);
  --colours-brand-fm-purple: var(--hollyman-surface-light);
  --colours-brand-fm-purple-light: var(--hollyman-primary);
  --colours-brand-fm-ultra-violet: var(--hollyman-primary);
  --colours-brand-foundation-horizon-base-soft: var(--hollyman-primary);
  --colours-brand-foundation-midnight-100: var(--hollyman-surface);
  --colours-brand-fm25-midnight-60: var(--hollyman-surface);
  --colours-brand-foundation-midnight-60: rgba({br}, {bg_g}, {bb}, 0.72);
  --colours-brand-foundation-midnight-70: rgba({br}, {bg_g}, {bb}, 0.82);
  --colours-brand-foundation-twinight: var(--hollyman-background);
  --colours-brand-foundation-twinight-120: var(--hollyman-surface-dark);
  --colours-brand-tertiary: var(--hollyman-surface);
  --layout-ui-tiles-light-background: var(--hollyman-surface);
  --colours-speak-to-background-default: var(--hollyman-surface);
  --colours-speak-to-background-dark: var(--hollyman-background-dark);
  --layout-modules-tiles-interaction-surface-default: rgba({br}, {bg_g}, {bb}, 0.78);
  --layout-modules-tiles-interaction-surface-hover: rgba({br}, {bg_g}, {bb}, 0.86);
  --layout-modules-tiles-interaction-surface-pressed: rgba({br}, {bg_g}, {bb}, 0.92);
  --global-text-men-primary: #f2f6fb;
  --global-text-men-secondary: #b8c5d9;
  --data-tables-background-focus-cell: var(--hollyman-surface-light);
  --brand-theme-accent-40: rgba({pr}, {pg}, {pb}, 0.40);
  --continue-button-match-default-border: rgba({pr}, {pg}, {pb}, 0.55);

  /* Dark alpha ramp */
  --midnight-alpha-80: rgba({br}, {bg_g}, {bb}, 0.82);
  --midnight-alpha-65: rgba({br}, {bg_g}, {bb}, 0.70);
  --midnight-alpha-35: rgba({br}, {bg_g}, {bb}, 0.40);
  --colours-alpha-dark-alpha-20: rgba({br}, {bg_g}, {bb}, 0.20);
  --colours-alpha-dark-alpha-40: rgba({br}, {bg_g}, {bb}, 0.40);
  --colours-alpha-dark-alpha-48: rgba({br}, {bg_g}, {bb}, 0.70);
  --colours-alpha-dark-alpha-56: rgba({br}, {bg_g}, {bb}, 0.56);
  --colours-alpha-dark-card-alpha-85: rgba({br}, {bg_g}, {bb}, 0.88);
  --colours-brand-tints-midnight-5: rgba({br}, {bg_g}, {bb}, 0.05);
  --colours-brand-tints-midnight-65: rgba({br}, {bg_g}, {bb}, 0.65);
  --colours-brand-tints-midnight-80: rgba({br}, {bg_g}, {bb}, 0.80);
  --colours-brand-tints-midnight-85: rgba({br}, {bg_g}, {bb}, 0.85);

  /* Neutral & UI foundations */
  --colours-ui-deep: var(--hollyman-background-dark);
  --colours-ui-base: var(--hollyman-background);
  --colours-ui-soft: var(--hollyman-surface);
  --colours-ui-strong: var(--hollyman-surface-raised);
  --colours-ui-text-strong: #f2f6fb;
  --colours-ui-text-soft: #b8c5d9;
  --global-text-secondary: #b8c5d9;

  /* Base colours */
  --colours-base-pink-soft: var(--hollyman-primary);
  --colours-base-red-deep: #851515;
  --colours-brand-foundation-midnight: var(--hollyman-background-dark);
  --colours-brand-fm25-midnight: var(--hollyman-background-dark);
  --midnight: var(--hollyman-background-dark);

  /* Brand foundation colours — fully bound to active variant (zero purple leaks) */
  --colours-brand-foundation-horizon: var(--hollyman-primary);
  --colours-brand-foundation-horizon-base: var(--colours-ui-text-strong);
  --colours-brand-foundation-horizon-base-8: rgba({pr}, {pg}, {pb}, 0.08);
  --colours-brand-foundation-horizon-base-20: rgba({pr}, {pg}, {pb}, 0.20);
  --colours-brand-foundation-horizon-soft: var(--hollyman-primary);
  --colours-brand-foundation-twilight: var(--hollyman-primary);
  --colours-brand-foundation-twilight-soft: var(--hollyman-secondary);
  --colours-brand-foundation-twilight-base: var(--hollyman-primary);
  --colours-brand-foundation-twilight-base-0: rgba({pr}, {pg}, {pb}, 0);
  --colours-brand-foundation-twilight-strong: var(--hollyman-primary);
  --colours-brand-foundation-twilight-strong-0: rgba({pr}, {pg}, {pb}, 0);
  --colours-brand-fm25-lilac: var(--hollyman-primary);
  --colours-brand-fm25twlight-light: var(--hollyman-primary);
  --colours-brand-highlight-pink-base: var(--hollyman-primary);
  --colours-brand-highlight-pink: var(--hollyman-primary);
  --colours-brand-tints-horizon-120: var(--colours-ui-text-strong);
  --colours-brand-tints-horizon-alpha-8: rgba({pr}, {pg}, {pb}, 0.08);
  --colours-brand-tints-horizon-alpha-20: rgba({pr}, {pg}, {pb}, 0.20);
  --colours-brand-tints-horizon-alpha-30: rgba({pr}, {pg}, {pb}, 0.30);

  /* Brand theme colours */
  --brand-theme-primary: var(--hollyman-primary);
  --brand-theme-primary-soft: var(--hollyman-primary);
  --brand-theme-primary-accent: var(--hollyman-secondary);
  --brand-theme-primary-accent-soft: var(--hollyman-secondary);
  --brand-theme-light: var(--hollyman-secondary);
  --brand-theme-accent: var(--hollyman-secondary);
  --brand-theme-primary-16: rgba({pr}, {pg}, {pb}, 0.16);
  --brand-theme-primary-70: rgba({pr}, {pg}, {pb}, 0.70);
  --brand-theme-primary-0: rgba({pr}, {pg}, {pb}, 0);
  --brand-theme-primary-08: rgba({sr}, {sg}, {sb}, 0.10);

  /* Surfaces, cards and modals */
  --layout-surfaces-cards-surface: var(--hollyman-surface);
  --layout-surfaces-modal-surface: var(--hollyman-surface-raised);
  --layout-surfaces-modules-modal: var(--hollyman-surface-raised);
  --layout-surfaces-tools-surface: var(--hollyman-background);
  --modal-text-primary: var(--hollyman-primary);

  /* Blocks, tiles and dividers */
  --layout-modules-block-surface: var(--hollyman-glass-base);
  --layout-modules-block-border-colour: var(--hollyman-glass-border);
  --layout-dividers-surface: var(--colours-alpha-light-12);

  /* Data tables */
  --data-tables-background-odd: var(--colours-alpha-light-4);
  --data-tables-background-hover: var(--colours-alpha-light-8);
  --data-tables-background-selected: rgba({pr}, {pg}, {pb}, 0.14);

  /* Average rating badges */
  --data-average-rating-border-default: var(--transparent);
  --data-average-rating-surface-not-available: var(--hollyman-surface-raised);
  --data-average-rating-surface-0-6: #7c2d36;
  --data-average-rating-surface-6-7: #2b3847;
  --data-average-rating-surface-7-8: #1f5c3a;
  --data-average-rating-surface-8-9: #2e7031;
  --data-average-rating-surface-9-10: #0a8237;

  /* Toggle & standard buttons */
  --buttons-toggle-active-primary-surface: rgba({pr}, {pg}, {pb}, 0.22);
  --buttons-toggle-active-base-background: var(--colours-alpha-light-14);
  --buttons-toggle-active-base-surface: var(--colours-alpha-light-14);
  --buttons-toggle-active-base-hover: var(--colours-alpha-light-20);
  --buttons-toggle-active-base-border: rgba({pr}, {pg}, {pb}, 0.35);
  --buttons-toggle-active-primary-hover: rgba({pr}, {pg}, {pb}, 0.32);
  --buttons-toggle-active-primary-border: var(--hollyman-primary);

  --buttons-toggle-notactive-background: var(--colours-alpha-light-8);
  --buttons-toggle-notactive-surface: var(--colours-alpha-light-4);
  --buttons-toggle-notactive-border: var(--transparent);
  --buttons-toggle-notactive-border-hover: var(--colours-alpha-light-12);
  --buttons-toggle-notactive-surface-hover: var(--colours-alpha-light-8);
  --buttons-toggle-disabled-background: var(--transparent);

  --buttons-primary-border-default: var(--transparent);
  --buttons-primary-border-disabled: var(--transparent);
  --buttons-primary-surface-disabled: var(--colours-alpha-light-20);
  --buttons-primary-surface-hover: var(--colours-alpha-light-20);

  --buttons-secondary-border-default: var(--colours-alpha-light-12);
  --buttons-secondary-border-hover: rgba({pr}, {pg}, {pb}, 0.45);
  --buttons-secondary-border-disabled: var(--colours-alpha-light-4);

  /* Continue button */
  --continue-button-default-grad-l: var(--hollyman-surface-raised);
  --continue-button-default-grad-r: var(--hollyman-surface-light);
  --continue-button-default-background: var(--hollyman-surface-raised);
  --continue-button-default-background-hover: var(--hollyman-surface-hover);
  --continue-button-default-border: rgba({pr}, {pg}, {pb}, 0.55);
  --continue-button-default-background-secondary: var(--hollyman-surface-raised);

  --continue-button-must-respond-background: #e11d48;
  --continue-button-must-respond-background-secondary: #e11d48;
  --continue-button-must-respond-border: #fb7185;
  --continue-button-must-respond-background-hover: #f43f5e;

  /* Transfer Deadline Day */
  --colours-transfer-deadline-day-primary: var(--hollyman-primary);
  --colours-transfer-deadline-day-background: var(--hollyman-background-dark);
  --colours-transfer-deadline-day-background-gradient-start: var(--hollyman-background-dark);
  --colours-transfer-deadline-day-background-gradient-end: var(--hollyman-background);

  /* Tactics screen */
  --hollyman-tactics-surface: rgba(45, 218, 92, 0.14);
  --colours-tactics-base-00: var(--colours-alpha-light-16);
  --colours-tactics-base-20: var(--hollyman-primary);
  --colours-tactics-base-40: var(--hollyman-surface-light);
  --colours-tactics-base-50: var(--hollyman-surface);
  --colours-tactics-base-60: var(--hollyman-surface-dark);
  --colours-tactics-base-80: var(--hollyman-background-dark);
  --colours-feature-tactics-base-20: var(--hollyman-primary);
  --colours-feature-tactics-base-20-a16: rgba({pr}, {pg}, {pb}, 0.16);
  --colours-feature-tactics-base-40: var(--hollyman-surface-light);
  --colours-feature-tactics-base-50: var(--hollyman-surface);
  --colours-feature-tactics-base-60: var(--hollyman-surface-dark);
  --colours-feature-tactics-base-80: var(--hollyman-background-dark);
  --pitch-tile-default-background: var(--hollyman-surface);

  /* Contract negotiation surfaces */
  --contract-negotiation-fail-background: rgba(242, 44, 44, 0.12);
  --contract-negotiation-invalid-background: rgba(248, 131, 32, 0.12);
  --contract-negotiation-neutral-background: rgba(255, 255, 255, 0.05);
  --contract-negotiation-success-background: rgba(45, 218, 92, 0.12);
  --contract-negotiation-warning-background: rgba(255, 196, 0, 0.12);

  /* Conversation semantic surfaces (zero hardcoded hexes in conversations.uss) */
  --hollyman-speech-reply-bg: rgba({sr}, {sg}, {sb}, 0.22);
  --hollyman-speech-positive-bg: rgba(45, 218, 92, 0.16);
  --hollyman-speech-negative-bg: rgba(255, 107, 138, 0.16);
  --hollyman-speech-advice-bg: var(--hollyman-surface-light);
}}
"#,
        name = v.name,
        slug = v.slug,
        primary = v.primary,
        secondary = v.secondary,
        on_primary = v.on_primary,
        surface_hover = v.surface_hover,
        surface_light = v.surface_light,
        surface_raised = v.surface_raised,
        surface = v.surface,
        surface_dark = v.surface_dark,
        bg = v.bg,
        bg_dark = v.bg_dark,
        pr = pr,
        pg = pg,
        pb = pb,
        sr = sr,
        sg = sg,
        sb = sb,
        br = br,
        bg_g = bg,
        bb = bb,
    )
}

/// Renders `styles/attributes.uss` tailored to the active variant's key & preferable highlights.
pub fn render_attributes_uss(v: &ThemeVariant) -> String {
    let (kr, kg, kb) = parse_hex(v.key_attr);
    let (pr, pg, pb) = parse_hex(v.pref_attr);
    format!(
        r#"/* Hollyman Skin — styles/attributes.uss ({name}) */

.data_display-string-thematic-accent.min-width-28px {{
  border-width: 1px;
}}

.attributes-key-ip {{
  padding: 8px 16px;
  border-radius: 6px;
  border-width: 0px;
  background-color: var(--colours-alpha-light-8);
}}

/* Key attributes */
.attributes-row-number-key {{
  border-left-color: rgba({kr}, {kg}, {kb}, 0.45);
  background-color: rgba({kr}, {kg}, {kb}, 0.11);
}}
.attributes-row-number-key-no-border {{
  background-color: rgba({kr}, {kg}, {kb}, 0.11);
}}
.attributes-key-key {{
  -unity-background-image-tint-color: rgba({kr}, {kg}, {kb}, 0.36);
}}

/* Preferred attributes */
.attributes-row-number-preference {{
  border-left-color: rgba({pr}, {pg}, {pb}, 0.35);
  background-color: rgba({pr}, {pg}, {pb}, 0.08);
}}
.attributes-row-number-preference-no-border {{
  background-color: rgba({pr}, {pg}, {pb}, 0.08);
}}
.attributes-key-preferable {{
  -unity-background-image-tint-color: rgba({pr}, {pg}, {pb}, 0.24);
}}

/* Out-of-possession highlights */
.attributes-row-number-key-oop {{
  border-left-color: rgba(244, 114, 182, 0.40);
  background-color: rgba(244, 114, 182, 0.10);
}}
.attributes-key-key-oop {{
  -unity-background-image-tint-color: rgba(244, 114, 182, 0.42);
}}

.attributes-row-number-preference-oop {{
  border-left-color: rgba(167, 139, 250, 0.38);
  background-color: rgba(167, 139, 250, 0.09);
}}
.attributes-key-preferable-oop {{
  -unity-background-image-tint-color: rgba(167, 139, 250, 0.38);
}}

/* Training focus */
.attributes-row-number-training-focus {{
  border-left-color: rgba(251, 146, 60, 0.42);
  background-color: rgba(251, 146, 60, 0.10);
}}
.attributes-row-number-training-focus-no-border {{
  background-color: rgba(251, 146, 60, 0.10);
}}
"#,
        name = v.name,
        kr = kr,
        kg = kg,
        kb = kb,
        pr = pr,
        pg = pg,
        pb = pb,
    )
}

/// Applies the chosen colour/club variant to the installed skin folder and saves
/// it in state so future skin updates preserve the user's choice.
pub fn apply(ctx: &Context<'_>, slug: &str) -> Result<VariantStatus> {
    let variant = find(slug).ok_or_else(|| Error::other(format!("Unknown theme variant: {slug}")))?;
    let mut state = State::load(&ctx.dirs);
    state.active_variant = Some(variant.slug.to_string());

    if let Some(user_dir) = state.user_dir.clone() {
        let skin_dir = plan::skin_dir(&user_dir);
        if skin_dir.is_dir() && !plan::is_dev_copy(&skin_dir) {
            write_variant_files(&skin_dir, variant, &mut state)?;
            ctx.log(format!("Applied theme variant '{}' to {}", variant.name, skin_dir.display()));
        }
    }

    state.save(&ctx.dirs)?;
    Ok(status(ctx))
}

/// Writes `styles/theme.uss` and `styles/attributes.uss` into `skin_dir` and
/// refreshes their recorded SHA-256 hashes inside `state.installed.skin.files`.
pub fn write_variant_files(skin_dir: &Path, variant: &ThemeVariant, state: &mut State) -> Result<()> {
    let styles_dir = skin_dir.join("styles");
    fs::create_dir_all(&styles_dir).ctx(|| format!("Could not create {}", styles_dir.display()))?;

    let theme_path = styles_dir.join("theme.uss");
    let theme_bytes = render_theme_uss(variant).into_bytes();
    util::write_atomic(&theme_path, &theme_bytes)?;
    update_recorded_hash(state, "styles/theme.uss", &util::sha256_bytes(&theme_bytes));

    let attr_path = styles_dir.join("attributes.uss");
    let attr_bytes = render_attributes_uss(variant).into_bytes();
    util::write_atomic(&attr_path, &attr_bytes)?;
    update_recorded_hash(state, "styles/attributes.uss", &util::sha256_bytes(&attr_bytes));

    // Swap skin-root main-menu.uss #intro-panel background & tint to match the active variant
    let menu_uss = skin_dir.join("main-menu.uss");
    if menu_uss.is_file() {
        if let Ok(content) = fs::read_to_string(&menu_uss) {
            let updated = swap_intro_panel_bg(&content, variant.menu_bg, variant.menu_tint);
            let menu_bytes = updated.into_bytes();
            util::write_atomic(&menu_uss, &menu_bytes)?;
            update_recorded_hash(state, "main-menu.uss", &util::sha256_bytes(&menu_bytes));
        }
    }

    // Preserve the skin's cyclic pitch.uss (.hm-pitch-1..5 & .hm-pitch-switch) untouched.
    Ok(())
}

/// Renders `pitch.uss` so the user's chosen tactics pitch is active on every FM27 launch
/// without needing BepInEx, while keeping the in-game bottom-right switcher working for all 8 pitches.
pub fn render_pitch_uss(pitch_id: &str) -> String {
    let (bg_col, bg_img, line_col) = match pitch_id {
        "fm-default" => ("var(--hollyman-surface-dark)", "none", "rgba(216, 228, 240, 0.36)"),
        "pitch-2" => ("rgb(24, 66, 38)", "url(\"assets/tactics-pitch-2.png\")", "rgba(218, 238, 222, 0.46)"),
        "pitch-3" => ("rgb(22, 62, 36)", "url(\"assets/tactics-pitch-3.png\")", "rgba(218, 240, 222, 0.48)"),
        "pitch-4" => ("rgb(14, 42, 26)", "url(\"assets/tactics-pitch-4.png\")", "rgba(206, 232, 214, 0.44)"),
        "pitch-5" => ("rgb(32, 84, 44)", "url(\"assets/tactics-pitch-5.png\")", "rgba(235, 248, 235, 0.52)"),
        "pitch-6" => ("rgb(19, 58, 36)", "url(\"assets/tactics-pitch-6.png\")", "rgba(216, 238, 222, 0.46)"),
        "pitch-7" => ("rgb(18, 46, 32)", "url(\"assets/tactics-pitch-7.png\")", "rgba(210, 234, 218, 0.42)"),
        _ => ("rgb(20, 56, 33)", "url(\"assets/tactics-pitch-1.png\")", "rgba(214, 236, 218, 0.46)"),
    };
    format!(
        "/* Hollyman Skin 2.0 — Default Tactics Pitch ({pitch_id}) */\n\
.tactics-pitch-block,\n\
.tactics-collapsable-pitch-grass-colour {{\n\
  background-color: {bg_col};\n\
  background-image: {bg_img};\n\
  -unity-background-scale-mode: scale-and-crop;\n\
  --pitch-line-color: {line_col};\n\
}}\n"
    )
}

pub fn write_pitch_file(skin_dir: &Path, pitch_id: &str, state: &mut State) -> Result<()> {
    let pitch_path = skin_dir.join("pitch.uss");
    let bytes = render_pitch_uss(pitch_id).into_bytes();
    util::write_atomic(&pitch_path, &bytes)?;
    update_recorded_hash(state, "pitch.uss", &util::sha256_bytes(&bytes));
    Ok(())
}

/// Applies the chosen default tactics pitch to `skin/hollyman-27/pitch.uss` and persists it in state.
pub fn apply_pitch(ctx: &Context<'_>, pitch_id: &str) -> Result<VariantStatus> {
    if !PITCH_IDS.contains(&pitch_id) {
        return Err(Error::other(format!("Unknown tactics pitch preset: {pitch_id}")));
    }
    let mut state = State::load(&ctx.dirs);
    state.active_pitch = Some(pitch_id.to_string());

    if let Some(user_dir) = state.user_dir.clone() {
        let skin_dir = plan::skin_dir(&user_dir);
        if skin_dir.is_dir() && !plan::is_dev_copy(&skin_dir) {
            write_pitch_file(&skin_dir, pitch_id, &mut state)?;
            ctx.log(format!("Applied default tactics pitch '{pitch_id}' to {}", skin_dir.display()));
        }
    }

    state.save(&ctx.dirs)?;
    Ok(status(ctx))
}

fn swap_intro_panel_bg(uss: &str, menu_bg: &str, menu_tint: &str) -> String {
    let mut out = String::with_capacity(uss.len() + 64);
    let mut in_intro = false;
    for line in uss.split_inclusive('\n') {
        let trimmed = line.trim();
        // Match ONLY the fullscreen wallpaper rule (`#intro-panel,` or `#intro-panel {`),
        // NEVER descendant rules such as `#intro-panel #MarketingBanner,` (FEA SKIN logo).
        if trimmed == "#intro-panel," || trimmed == "#intro-panel {" || trimmed == "#intro-panel" {
            in_intro = true;
        }
        if in_intro && trimmed.starts_with("background-image:") {
            out.push_str(&format!("  background-image: url(\"{menu_bg}\");\n"));
            continue;
        }
        if in_intro && trimmed.starts_with("-unity-background-image-tint-color:") {
            out.push_str(&format!("  -unity-background-image-tint-color: {menu_tint};\n"));
            continue;
        }
        if in_intro && trimmed.contains('}') {
            in_intro = false;
        }
        out.push_str(line);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swap_intro_panel_bg_preserves_fea_skin_banner_logo() {
        let sample = include_str!("../../../skin/hollyman-27/main-menu.uss");
        let swapped = swap_intro_panel_bg(sample, "assets/clubs/mancity-etihad.jpg", "#ffffff");
        assert!(swapped.contains("background-image: url(\"assets/clubs/mancity-etihad.jpg\");"));
        assert!(swapped.contains("background-image: url(\"assets/fea-skin-logo.png\");"));
        assert!(swapped.contains("-unity-background-image-tint-color: var(--hollyman-primary);"));
    }
}

pub(crate) fn update_recorded_hash(state: &mut State, rel_path: &str, sha256: &str) {
    let Some(skin) = state.installed.as_mut().and_then(|i| i.skin.as_mut()) else {
        return;
    };
    if let Some(entry) = skin.files.iter_mut().find(|f| f.path == rel_path) {
        entry.sha256 = sha256.to_string();
    } else {
        skin.files.push(crate::state::PlacedFile {
            path: rel_path.to_string(),
            sha256: sha256.to_string(),
        });
        skin.files.sort_by(|a, b| a.path.cmp(&b.path));
    }
}
