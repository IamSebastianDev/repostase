//! The Bytewinter desktop app.
//!
//! It stays a thin shell around `bytewinter-core`: anything that decides something
//! belongs in the core, where the CLI can use it and tests can reach it.

mod commands;
mod menu_bar;

use commands::*;
use menu_bar::{build_tray, handle_run_event, handle_window_event};

fn main() -> tauri::Result<()> {
    let builder = tauri::Builder::default();
    let builder = builder.plugin(tauri_plugin_dialog::init());
    let builder = builder.plugin(tauri_plugin_notification::init());
    let builder = builder.plugin(tauri_plugin_positioner::init());
    let builder = builder.manage(Session::default());
    let builder = builder.invoke_handler(tauri::generate_handler![
        overview,
        roots,
        choose_root,
        plan_sweep,
        run_sweep,
        restore,
        sweep_now,
        open_dashboard,
        quit,
        get_settings,
        update_settings,
        pin_repo,
        cancel_job
    ]);
    let builder = builder.on_window_event(handle_window_event);
    let builder = builder.setup(|app| Ok(build_tray(app.handle())?));

    // `generate_context!` bakes `tauri.conf.json`, the icons and the built UI into
    // the program at compile time.
    let app = builder.build(tauri::generate_context!())?;
    app.run(handle_run_event);

    Ok(())
}
