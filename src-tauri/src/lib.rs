mod tray;
mod utils;

use tauri_plugin_window_state::StateFlags;
use crate::tray::{create_tray, set_tray_pages};
use crate::utils::show_main_window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_main_window(app)))
        .plugin(tauri_plugin_window_state::Builder::new()
            .with_state_flags(
                StateFlags::all()
                    - StateFlags::VISIBLE
                    - StateFlags::DECORATIONS
            )
            .build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            create_tray(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![set_tray_pages])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
