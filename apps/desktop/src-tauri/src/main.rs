//! The Bytewinter desktop app.
//!
//! It stays a thin shell around `bytewinter-core`: anything that decides something
//! belongs in the core, where the CLI can use it and tests can reach it.

mod commands;
mod menu_bar;
mod start_scheduler;

use commands::*;
use menu_bar::{build_tray, handle_run_event, handle_window_event};
use start_scheduler::start_scheduler;
use tauri::Manager;
use tauri_plugin_autostart::MacosLauncher;

fn main() -> tauri::Result<()> {
    let builder = tauri::Builder::default();
    // Started at login, the app should only appear in the menu bar. The flag tells
    // that start apart from one the user asked for.
    let autostart = tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec!["--hidden"]));
    let builder = builder.plugin(autostart);
    let builder = builder.plugin(tauri_plugin_dialog::init());
    let builder = builder.plugin(tauri_plugin_notification::init());
    let builder = builder.plugin(tauri_plugin_positioner::init());
    let builder = builder.manage(Session::default());
    let builder = builder.invoke_handler(tauri::generate_handler![
        overview,
        repo_detail,
        roots,
        add_root,
        remove_root,
        open_privacy_settings,
        reveal_repo,
        edit_repo,
        plan_sweep,
        run_sweep,
        restore,
        review_delete,
        confirm_delete,
        sweep_now,
        open_dashboard,
        get_settings,
        update_settings,
        pin_repo,
        cancel_job
    ]);
    let builder = builder.on_window_event(handle_window_event);
    let builder = builder.setup(|app| {
        build_tray(app.handle())?;
        start_scheduler(app.handle().clone());

        let hidden = std::env::args().any(|argument| argument == "--hidden");
        if let Some(window) = app.get_webview_window("main").filter(|_| hidden) {
            window.hide()?;
        }
        Ok(())
    });

    // `generate_context!` bakes `tauri.conf.json`, the icons and the built UI into
    // the program at compile time.
    let app = builder.build(tauri::generate_context!())?;
    app.run(handle_run_event);

    Ok(())
}
