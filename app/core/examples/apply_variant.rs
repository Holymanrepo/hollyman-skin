//! Applies a club/signature variant to the installed skin, exactly like the
//! Companion's Themes screen (theme.uss, attributes.uss, main-menu.uss and the
//! recorded hashes in state.json).
//!
//! `cargo run -p hollyman-core --example apply_variant -- sc-braga`

use hollyman_core::paths::AppDirs;
use hollyman_core::report::{Context, Reporter};
use hollyman_core::{variants, Platform};

struct Console;

impl Reporter for Console {
    fn log(&self, line: &str) {
        println!("{line}");
    }
}

fn main() {
    let slug = std::env::args()
        .nth(1)
        .unwrap_or_else(|| variants::DEFAULT_VARIANT.to_string());
    let platform = Platform::current().expect("unsupported platform");
    let dirs = AppDirs::default_location().expect("app folder");
    let ctx = Context::new(dirs, platform, "dev", &Console);
    let status = variants::apply(&ctx, &slug).expect("could not apply the variant");
    println!("Active variant: {} (pitch {})", status.active, status.active_pitch);
}
