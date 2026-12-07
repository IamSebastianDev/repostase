//! The Bytewinter desktop app.
//!
//! It stays a thin shell around `bytewinter-core`: anything that decides something
//! belongs in the core, where the CLI can use it and tests can reach it.

fn main() -> tauri::Result<()> {
    // `generate_context!` bakes `tauri.conf.json`, the icons and the built UI into
    // the program at compile time.
    tauri::Builder::default().run(tauri::generate_context!())
}
