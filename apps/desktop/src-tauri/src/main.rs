//! The Bytewinter desktop app.
//!
//! It stays a thin shell around `bytewinter-core`: anything that decides something
//! belongs in the core, where the CLI can use it and tests can reach it.

mod commands;

use commands::*;

fn main() -> tauri::Result<()> {
    let builder = tauri::Builder::default();
    let builder = builder.plugin(tauri_plugin_dialog::init());
    let builder = builder.manage(Session::default());
    let builder = builder.invoke_handler(tauri::generate_handler![
        overview,
        roots,
        choose_root,
        plan_sweep,
        run_sweep,
        restore,
        cancel_job
    ]);

    // `generate_context!` bakes `tauri.conf.json`, the icons and the built UI into
    // the program at compile time.
    builder.run(tauri::generate_context!())
}
