use tauri::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, include_image};

use super::show_dashboard::show_dashboard;
use super::toggle_popover::toggle_popover;

/// Puts the icon into the menu bar.
pub fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    // The menu is the way out that works even if the popover does not.
    let open = MenuItem::with_id(app, "open", "Open dashboard", true, None::<&str>)?;
    let quit = PredefinedMenuItem::quit(app, None)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;

    // A template image is only a shape: macOS colours it to suit the menu bar.
    let builder = TrayIconBuilder::new().icon_templated(include_image!("icons/tray.png"));
    let builder = builder.menu(&menu).show_menu_on_left_click(false);
    let builder = builder.on_menu_event(on_menu).on_tray_icon_event(on_tray);

    builder.build(app)?;
    Ok(())
}

fn on_menu(app: &AppHandle, event: MenuEvent) {
    if event.id() == "open" {
        show_dashboard(app);
    }
}

fn on_tray(tray: &TrayIcon, event: TrayIconEvent) {
    let app = tray.app_handle();

    // The positioner remembers where the icon is, to put the popover under it.
    tauri_plugin_positioner::on_tray_event(app, &event);

    let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event else {
        return;
    };
    toggle_popover(app);
}
