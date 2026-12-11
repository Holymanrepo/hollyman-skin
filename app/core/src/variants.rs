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
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VariantStatus {
    pub active: String,
    pub skin_installed: bool,
    pub variants: Vec<ThemeVariant>,
}

const PRESETS: &[ThemeVariant] = &[
    ThemeVariant {
        slug: "hollyman-crown-gold",
        name: "Hollyman Crown Gold",
        subtitle: "Koyu Lacivert & Altin — X: Holyymann3",
        category: VariantCategory::Signature,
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
    },
    ThemeVariant {
        slug: "frankenstein-fenerbahce",
        name: "Frankenstein — Fenerbahce",
        subtitle: "Belirgin Lacivert, Beyaz & Elektrik Sari + Stadyum",
        category: VariantCategory::Signature,
        bg_dark: "#030714",
        bg: "#050c21",
        surface_dark: "#091433",
        surface: "#0d1d4a",
        surface_raised: "#142a66",
        surface_light: "#1c3885",
        surface_hover: "#2548a8",
        primary: "#ffd400",
        secondary: "#ffffff",
        on_primary: "#050c21",
        key_attr: "#ffd400",
        pref_attr: "#ffffff",
        menu_bg: "assets/frankenstein-menu-bg.jpg",
    },
    ThemeVariant {
        slug: "fenerbahce-kadikoy",
        name: "Fenerbahce Kadikoy",
        subtitle: "Sari Lacivert & Altin Vurgu",
        category: VariantCategory::Club,
        bg_dark: "#040814",
        bg: "#060c1f",
        surface_dark: "#0a132e",
        surface: "#0f1c42",
        surface_raised: "#162859",
        surface_light: "#1f3673",
        surface_hover: "#29458f",
        primary: "#ffd100",
        secondary: "#3b82f6",
        on_primary: "#060c1f",
        key_attr: "#ffd100",
        pref_attr: "#38bdf8",
        menu_bg: "assets/hollyman-menu-bg.png",
    },
    ThemeVariant {
        slug: "galatasaray-aslan",
        name: "Galatasaray",
        subtitle: "Parcali Kirmizi & Altin Sari",
        category: VariantCategory::Club,
        bg_dark: "#100406",
        bg: "#17070a",
        surface_dark: "#210b10",
        surface: "#2b1017",
        surface_raised: "#38161f",
        surface_light: "#471e29",
        surface_hover: "#592634",
        primary: "#fdb912",
        secondary: "#dc2626",
        on_primary: "#17070a",
        key_attr: "#fdb912",
        pref_attr: "#fb7185",
        menu_bg: "assets/hollyman-menu-bg.png",
    },
    ThemeVariant {
        slug: "besiktas-kartal",
        name: "Besiktas Kara Kartal",
        subtitle: "Siyah Beyaz & Kizil Detay",
        category: VariantCategory::Club,
        bg_dark: "#060709",
        bg: "#0a0c10",
        surface_dark: "#11141a",
        surface: "#171b22",
        surface_raised: "#1f242e",
        surface_light: "#29303d",
        surface_hover: "#353d4d",
        primary: "#f4f4f5",
        secondary: "#e11d48",
        on_primary: "#0a0c10",
        key_attr: "#f4f4f5",
        pref_attr: "#fb7185",
        menu_bg: "assets/hollyman-menu-bg.png",
    },
    ThemeVariant {
        slug: "trabzonspor-firtina",
        name: "Trabzonspor",
        subtitle: "Bordo Zemin & Karadeniz Mavisi",
        category: VariantCategory::Club,
        bg_dark: "#0e050c",
        bg: "#150812",
        surface_dark: "#1f0d1b",
        surface: "#2a1224",
        surface_raised: "#371830",
        surface_light: "#47203e",
        surface_hover: "#59294e",
        primary: "#38bdf8",
        secondary: "#e11d48",
        on_primary: "#0c1420",
        key_attr: "#38bdf8",
        pref_attr: "#f472b6",
        menu_bg: "assets/hollyman-menu-bg.png",
    },
    ThemeVariant {
        slug: "gtavi-vice-sunset",
        name: "GTA VI Vice Sunset",
        subtitle: "Neon Magenta & Sunset Gold",
        category: VariantCategory::Special,
        bg_dark: "#050314",
        bg: "#07041a",
        surface_dark: "#0c0721",
        surface: "#120c2d",
        surface_raised: "#1b1340",
        surface_light: "#261c54",
        surface_hover: "#33266e",
        primary: "#ff4fa8",
        secondary: "#ffd13b",
        on_primary: "#07041a",
        key_attr: "#ffd13b",
        pref_attr: "#2ee6e6",
        menu_bg: "assets/hollyman-menu-bg.png",
    },
    ThemeVariant {
        slug: "gtavi-vice-cyan",
        name: "GTA VI Midnight Cyan",
        subtitle: "Vice Turquoise & Deep Indigo",
        category: VariantCategory::Special,
        bg_dark: "#040712",
        bg: "#060918",
        surface_dark: "#0a1024",
        surface: "#0f1733",
        surface_raised: "#162247",
        surface_light: "#1f2e5e",
        surface_hover: "#293c78",
        primary: "#2ee6e6",
        secondary: "#ff4fa8",
        on_primary: "#060918",
        key_attr: "#2ee6e6",
        pref_attr: "#ffd13b",
        menu_bg: "assets/hollyman-menu-bg.png",
    },
    ThemeVariant {
        slug: "liverpool-anfield",
        name: "Liverpool Anfield",
        subtitle: "Anfield Crimson & Teal Glow",
        category: VariantCategory::Club,
        bg_dark: "#100507",
        bg: "#17070b",
        surface_dark: "#210b11",
        surface: "#2b0f17",
        surface_raised: "#38151f",
        surface_light: "#471c28",
        surface_hover: "#592433",
        primary: "#f43f5e",
        secondary: "#00c2b2",
        on_primary: "#ffffff",
        key_attr: "#00d4c2",
        pref_attr: "#fda4af",
        menu_bg: "assets/hollyman-menu-bg.png",
    },
    ThemeVariant {
        slug: "arsenal-emirates",
        name: "Arsenal Emirates",
        subtitle: "North London Red & Cannon Gold",
        category: VariantCategory::Club,
        bg_dark: "#0e0608",
        bg: "#14090c",
        surface_dark: "#1e0e13",
        surface: "#271319",
        surface_raised: "#331a22",
        surface_light: "#42222c",
        surface_hover: "#542c38",
        primary: "#ef4444",
        secondary: "#e5c158",
        on_primary: "#ffffff",
        key_attr: "#e5c158",
        pref_attr: "#fca5a5",
        menu_bg: "assets/hollyman-menu-bg.png",
    },
    ThemeVariant {
        slug: "mancity-etihad",
        name: "Manchester City",
        subtitle: "Etihad Sky Blue & Deep Navy",
        category: VariantCategory::Club,
        bg_dark: "#040b14",
        bg: "#07111f",
        surface_dark: "#0c192c",
        surface: "#11223b",
        surface_raised: "#182e4f",
        surface_light: "#213c66",
        surface_hover: "#2b4d80",
        primary: "#6cabdd",
        secondary: "#fbbf24",
        on_primary: "#07111f",
        key_attr: "#6cabdd",
        pref_attr: "#fde047",
        menu_bg: "assets/hollyman-menu-bg.png",
    },
    ThemeVariant {
        slug: "manutd-oldtrafford",
        name: "Manchester United",
        subtitle: "Theatre Red & Devils Gold",
        category: VariantCategory::Club,
        bg_dark: "#0f0606",
        bg: "#160909",
        surface_dark: "#200d0e",
        surface: "#2a1213",
        surface_raised: "#36181a",
        surface_light: "#452022",
        surface_hover: "#57292c",
        primary: "#e11d48",
        secondary: "#fbe122",
        on_primary: "#ffffff",
        key_attr: "#fbe122",
        pref_attr: "#fda4af",
        menu_bg: "assets/hollyman-menu-bg.png",
    },
    ThemeVariant {
        slug: "chelsea-stamford",
        name: "Chelsea Stamford",
        subtitle: "Royal Blue & Lion Gold",
        category: VariantCategory::Club,
        bg_dark: "#040917",
        bg: "#060e24",
        surface_dark: "#0b1636",
        surface: "#10204a",
        surface_raised: "#172c63",
        surface_light: "#203a80",
        surface_hover: "#2a4a9e",
        primary: "#3b82f6",
        secondary: "#f5b800",
        on_primary: "#ffffff",
        key_attr: "#f5b800",
        pref_attr: "#93c5fd",
        menu_bg: "assets/hollyman-menu-bg.png",
    },
    ThemeVariant {
        slug: "tottenham-lilywhite",
        name: "Tottenham Hotspur",
        subtitle: "Lilywhite Silver & Midnight Navy",
        category: VariantCategory::Club,
        bg_dark: "#050912",
        bg: "#090f1d",
        surface_dark: "#0f182c",
        surface: "#15213b",
        surface_raised: "#1c2c4d",
        surface_light: "#253963",
        surface_hover: "#30497d",
        primary: "#e2e8f0",
        secondary: "#38bdf8",
        on_primary: "#090f1d",
        key_attr: "#38bdf8",
        pref_attr: "#cbd5e1",
        menu_bg: "assets/hollyman-menu-bg.png",
    },
    ThemeVariant {
        slug: "newcastle-magpies",
        name: "Newcastle United",
        subtitle: "St James Monochrome & Tyne Blue",
        category: VariantCategory::Club,
        bg_dark: "#06080c",
        bg: "#0b0e14",
        surface_dark: "#121720",
        surface: "#19202b",
        surface_raised: "#222b3a",
        surface_light: "#2c384b",
        surface_hover: "#38475e",
        primary: "#41b6e6",
        secondary: "#f8fafc",
        on_primary: "#06080c",
        key_attr: "#41b6e6",
        pref_attr: "#f8fafc",
        menu_bg: "assets/hollyman-menu-bg.png",
    },
    ThemeVariant {
        slug: "astonvilla-claret",
        name: "Aston Villa",
        subtitle: "Villa Park Claret & Sky Blue",
        category: VariantCategory::Club,
        bg_dark: "#0d060b",
        bg: "#140912",
        surface_dark: "#1e0e1b",
        surface: "#291325",
        surface_raised: "#361a31",
        surface_light: "#45223f",
        surface_hover: "#572c4f",
        primary: "#95bfe5",
        secondary: "#facc15",
        on_primary: "#140912",
        key_attr: "#95bfe5",
        pref_attr: "#facc15",
        menu_bg: "assets/hollyman-menu-bg.png",
    },
    ThemeVariant {
        slug: "pitch-emerald",
        name: "Pitch Emerald",
        subtitle: "Tactical Floodlight Green & Gold",
        category: VariantCategory::Special,
        bg_dark: "#040d0a",
        bg: "#06140f",
        surface_dark: "#0a1f18",
        surface: "#0f2b21",
        surface_raised: "#163a2d",
        surface_light: "#1e4d3c",
        surface_hover: "#28634e",
        primary: "#22c55e",
        secondary: "#facc15",
        on_primary: "#040d0a",
        key_attr: "#22c55e",
        pref_attr: "#facc15",
        menu_bg: "assets/hollyman-menu-bg.png",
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
    VariantStatus {
        active,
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

    // Swap main-menu.uss #intro-panel background image to match the active variant
    let menu_uss = styles_dir.join("screens").join("main-menu.uss");
    if menu_uss.is_file() {
        if let Ok(content) = fs::read_to_string(&menu_uss) {
            let updated = swap_intro_panel_bg(&content, variant.menu_bg);
            let menu_bytes = updated.into_bytes();
            util::write_atomic(&menu_uss, &menu_bytes)?;
            update_recorded_hash(state, "styles/screens/main-menu.uss", &util::sha256_bytes(&menu_bytes));
        }
    }
    Ok(())
}

fn swap_intro_panel_bg(uss: &str, menu_bg: &str) -> String {
    let mut out = String::with_capacity(uss.len() + 32);
    let mut in_intro = false;
    for line in uss.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with("#intro-panel") {
            in_intro = true;
        }
        if in_intro && trimmed.starts_with("background-image:") {
            out.push_str(&format!("  background-image: url(\"../../{menu_bg}\");\n"));
            continue;
        }
        if in_intro && trimmed.contains('}') {
            in_intro = false;
        }
        out.push_str(line);
    }
    out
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
