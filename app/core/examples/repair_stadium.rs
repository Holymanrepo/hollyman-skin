//! One-off repair helper: reconfigures a stadium pack with the current engine.
//!
//! `cargo run -p hollyman-core --example repair_stadium -- "C:\...\graphics\Stadium"`

use std::path::Path;

use hollyman_core::paths::AppDirs;
use hollyman_core::report::{Context, Reporter};
use hollyman_core::{stadiums, status, Platform};

struct NullReporter;

impl Reporter for NullReporter {}

fn main() {
    let folder = std::env::args().nth(1).expect("pass the stadium folder");
    let dirs = AppDirs::at(std::env::temp_dir().join("hm-repair"));
    let ctx = Context::new(dirs, Platform::Win, "2.0.0-repair", &NullReporter);
    let report = stadiums::setup(&ctx, Path::new(&folder)).expect("setup failed");
    println!(
        "Configured {}: {} clubs from {} image(s)",
        folder, report.mapped_clubs, report.images
    );
    let mut state = hollyman_core::state::State::load(&ctx.dirs);
    if let Some(user_dir) = status::ensure_user_dir(&ctx, &mut state) {
        let cleaned = stadiums::enforce_single_owner(&ctx, &user_dir);
        println!("Cleaned {cleaned} competing config(s) under {}", user_dir.display());
    }
}
