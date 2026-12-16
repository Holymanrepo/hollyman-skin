//! Prints the startup-boost status and tries to apply it once.
//!
//! `cargo run -p hollyman-core --example startup_boost_probe`

use hollyman_core::paths::AppDirs;
use hollyman_core::report::{Context, Reporter};
use hollyman_core::{
    discover, plan, startup_boost, state::State, status, Platform,
};

struct NullReporter;

impl Reporter for NullReporter {}

fn main() {
    let dirs = AppDirs::default_location().expect("app folder");
    let ctx = Context::new(dirs.clone(), Platform::Win, "dev", &NullReporter);
    let mut state = State::load(&dirs);
    let (game, _, _) = status::resolve_folders(&ctx, &mut state);
    let Some(game) = game else {
        println!("oyun bulunamadi");
        return;
    };
    let Some(user) = status::ensure_user_dir(&ctx, &mut state) else {
        println!("kullanici klasoru bulunamadi");
        return;
    };
    let skin = plan::skin_dir(&user);
    println!("once: {:?}", startup_boost::status(&dirs, &state, Some(&game)));
    match startup_boost::apply(&dirs, &mut state, Platform::Win, &game, &skin) {
        Ok(status) => println!("uygulandi: {status:?}"),
        Err(error) => println!("HATA: {error}"),
    }
    let _ = discover::find_games(Platform::Win);
}
