//! Re-applies the Hollyman UI delta to the installed game bundles.
//!
//! `cargo run -p hollyman-core --example apply_ui_patch`

use hollyman_core::paths::AppDirs;
use hollyman_core::report::{Context, Reporter};
use hollyman_core::{discover, plan, quick_advance, state::State, Platform};

struct NullReporter;

impl Reporter for NullReporter {}

fn main() {
    let dirs = AppDirs::default_location().expect("app folder");
    let ctx = Context::new(dirs.clone(), Platform::Win, "2.0.0-dev", &NullReporter);
    let game = discover::find_games(Platform::Win)
        .into_iter()
        .next()
        .expect("game install");
    let mut state = State::load(&dirs);
    let user_dir = state.user_dir.clone().expect("user folder already known");
    let skin_dir = plan::skin_dir(&user_dir);
    println!("game: {}", game.root.display());
    println!("skin: {}", skin_dir.display());
    let outcome = quick_advance::ensure_installed(&ctx, &game, &skin_dir, &mut state)
        .expect("applying the UI delta");
    println!("applied={} warning={:?}", outcome.applied, outcome.warning);
    state.save(&dirs).expect("save state");
}
