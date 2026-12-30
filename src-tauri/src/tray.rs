use tauri::{App, AppHandle, Emitter, Wry};
use tauri::menu::{IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use crate::utils::show_main_window;

#[derive(serde::Deserialize)]
pub struct Page {
    route: String,
    label: String,
}

fn open_page(app: &AppHandle, route: &str) {
    show_main_window(app);
    let _ = app.emit_to("main", "navigate", route);
}

#[tauri::command]
pub fn set_tray_pages(app: AppHandle, pages: Vec<Page>) -> tauri::Result<()> {
    if let Some(tray) = app.tray_by_id("main") {
        tray.set_menu(Some(create_menu(&app, &pages)?))?;
    }
    Ok(())
}

fn create_tray_pages(app: &AppHandle, pages: &[Page]) -> tauri::Result<Vec<MenuItem<Wry>>> {
    pages
        .iter()
        .map(|page| MenuItem::with_id(app, &page.route, &page.label, true, None::<&str>))
        .collect()
}

fn create_menu(app: &AppHandle, pages: &[Page]) -> tauri::Result<Menu<Wry>> {
    let open = MenuItem::with_id(app, "open", "Abrir", true, None::<&str>)?;
    let close = MenuItem::with_id(app, "close", "Fechar", true, None::<&str>)?;
    let top = PredefinedMenuItem::separator(app)?;
    let bottom = PredefinedMenuItem::separator(app)?;
    let pages = create_tray_pages(app, pages)?;

    let mut items: Vec<&dyn IsMenuItem<Wry>> = vec![&open, &top];
    items.extend(pages.iter().map(|page| page as &dyn IsMenuItem<Wry>));
    items.push(&bottom);
    items.push(&close);

    Menu::with_items(app, &items)
}

fn menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id.as_ref() {
        "open" => show_main_window(app),
        "close" => app.exit(0),
        route if route.starts_with('/') => open_page(app, route),
        _ => {}
    }
}

fn tray_event(tray: &TrayIcon, event: TrayIconEvent) {
    match event {
        TrayIconEvent::Click {
            button,
            button_state: MouseButtonState::Up,
            ..
        } => match button {
            MouseButton::Left => show_main_window(tray.app_handle()),
            MouseButton::Middle => tray.app_handle().exit(0),
            _ => {}
        },
        _ => {}
    }
}

pub fn create_tray(app: &App) -> tauri::Result<()> {
    let menu = create_menu(app.handle(), &[])?;

    let icon = app
        .default_window_icon()
        .expect("no default window icon")
        .clone();

    let name = app
        .config()
        .product_name
        .as_deref()
        .unwrap_or(env!("CARGO_PKG_NAME"));

    TrayIconBuilder::with_id("main")
        .icon(icon)
        .tooltip(name)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(menu_event)
        .on_tray_icon_event(tray_event)
        .build(app)?;

    Ok(())
}