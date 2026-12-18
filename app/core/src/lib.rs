//! Install, theme-variant, fixture-art and trophy engine for Hollyman Skin.
//!
//! This crate has no UI code. The desktop app and the command line tool are
//! both thin layers over it. Everything that touches the game or skins folder
//! lives here so it can be tested against temporary folders.

pub mod apply;
pub mod cleanup;
pub mod discover;
pub mod error;
pub mod fixture_art;
pub mod fonts;
pub mod gamever;
pub mod graphics_packs;
pub mod journal;
pub mod manifest;
pub mod net;
pub mod paths;
pub mod plan;
pub mod platform;
pub mod process;
pub mod publish;
pub mod quick_advance;
pub mod report;
pub mod restore;
pub mod slots;
pub mod stadiums;
pub mod startup_boost;
pub mod state;
pub mod status;
pub mod trophies;
pub mod util;
pub mod variants;
pub mod vdf;

pub use error::{Error, Result};
pub use platform::Platform;

/// Folder name of the skin inside the user's `skins` folder.
pub const SKIN_FOLDER: &str = "hollyman-27";

/// Where the app reads the stable channel from. Read as a plain file so the
/// GitHub API and its anonymous rate limit are never involved.
pub const DEFAULT_MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/Holymanrepo/hollyman-skin/main/channels/stable.json";

/// Fallback manifest URL (same host or mirror when configured).
pub const FALLBACK_MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/Holymanrepo/hollyman-skin/main/channels/stable.json";

/// Manual install steps, linked from errors the app cannot fix itself.
pub const MANUAL_STEPS_URL: &str = "https://github.com/Holymanrepo/hollyman-skin#manual-install";

/// The manifest URL in use. `HOLLYMAN_MANIFEST_URL` overrides it for testing.
/// The signature is checked either way.
pub fn manifest_url() -> String {
    std::env::var("HOLLYMAN_MANIFEST_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_MANIFEST_URL.to_string())
}
