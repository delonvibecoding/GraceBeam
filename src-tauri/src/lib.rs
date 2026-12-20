//! Mimbar desktop shell: windows, IPC commands and live-state broadcasting.

mod commands;
mod display;
mod seed;

use std::sync::Mutex;

use mimbar_core::live::LiveState;
use mimbar_core::Db;
use tauri::{Manager, WindowEvent};

pub struct AppState {
    pub db: Mutex<Db>,
    pub live: Mutex<LiveState>,
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let db = Db::open(dir.join("mimbar.db"))?;
            seed::seed_if_empty(&db)?;
            let theme = db.load_theme()?;
            commands::allow_theme_media(app.handle(), &theme);
            app.manage(AppState { db: Mutex::new(db), live: Mutex::new(LiveState::new()) });
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                match window.label() {
                    // The output window is only hidden, so the operator can bring it back.
                    display::LIVE_LABEL => {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                    // Closing the operator window quits the whole app.
                    _ => window.app_handle().exit(0),
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::search_songs,
            commands::get_song,
            commands::song_text,
            commands::save_song,
            commands::delete_song,
            commands::import_songs,
            commands::export_song,
            commands::list_bibles,
            commands::import_bible,
            commands::delete_bible,
            commands::bible_lookup,
            commands::bible_search,
            commands::list_schedules,
            commands::save_schedule,
            commands::load_schedule,
            commands::delete_schedule,
            commands::presentation_for,
            commands::live_go,
            commands::live_next,
            commands::live_prev,
            commands::live_goto,
            commands::live_toggle,
            commands::live_set_mode,
            commands::live_unload,
            commands::live_frame,
            commands::get_theme,
            commands::set_theme,
            commands::pick_media,
            display::list_monitors,
            display::show_live,
            display::hide_live,
            display::live_visible,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Mimbar");
}
