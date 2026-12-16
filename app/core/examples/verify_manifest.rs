//! Verifies a manifest and its detached signature against the app's trusted keys.
//!
//! `cargo run -p hollyman-core --example verify_manifest -- <manifest> <signature>`

use std::fs;

fn main() {
    let mut args = std::env::args().skip(1);
    let manifest_path = args.next().expect("pass a manifest path");
    let signature_path = args.next().expect("pass a signature path");
    let bytes = fs::read(&manifest_path).expect("read manifest");
    let signature = fs::read_to_string(&signature_path).expect("read signature");
    let keys = hollyman_core::manifest::trusted_keys();
    println!("trusted keys: {}", keys.len());
    match hollyman_core::manifest::verify(&bytes, &signature, &keys) {
        Ok(manifest) => println!("OK: skin version {} ({} bytes)", manifest.skin.version, bytes.len()),
        Err(error) => {
            println!("FAILED: {error}");
            std::process::exit(1);
        }
    }
}
