mod db;
mod session;
mod winapi;
mod tracker;

use crate::session::AppSession;
use std::collections::HashMap;
use tracker::run_tracker;

use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use tauri::{
    Manager, WindowEvent,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut, ShortcutState};

pub struct TrackerState {
    pub totals: HashMap<String, f64>,
    pub current: Option<AppSession>,
}

#[tauri::command]
fn get_summary(state: tauri::State<'_, Arc<Mutex<TrackerState>>>) -> Vec<(String, f64)> {
    let display = {
        let guard = state.lock().unwrap();
        let mut map = guard.totals.clone();
        if let Some(session) = &guard.current {
            *map.entry(session.app_name.clone()).or_insert(0.0) +=
                session.started_at.elapsed().as_secs_f64();
        }
        map
    };

    let mut entries: Vec<(String, f64)> = display.into_iter().collect();
    entries.sort_by(|a, b| b.1.total_cmp(&a.1));

    entries
}

/// Path to tally.db, managed so history commands can open their own connection.
struct DbPath(PathBuf);

#[tauri::command]
fn get_history(db: tauri::State<'_, DbPath>, start: i64, end: i64) -> Vec<(String, f64)> {
    let conn = db::open_db(&db.0);
    db::summary_between(&conn, start, end)
}

#[tauri::command]
fn get_daily_totals(db: tauri::State<'_, DbPath>, start: i64, end: i64) -> Vec<(i64, f64)> {
    let conn = db::open_db(&db.0);
    db::daily_totals_between(&conn, start, end)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let state = Arc::new(Mutex::new(TrackerState {
        totals: HashMap::new(),
        current: None,
    }));

    let tracker_state = Arc::clone(&state);
    let toggle_shortcut = Shortcut::new(Some(Modifiers::ALT), Code::KeyT);

    tauri::Builder::default()
        .setup(move |app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data dir");
            fs::create_dir_all(&app_data_dir).expect("failed to create app data dir");

            let db_path = app_data_dir.join("tally.db");
            app.manage(DbPath(db_path.clone()));

            thread::spawn(move || run_tracker(tracker_state, db_path));

            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&quit_item])?;

            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .on_menu_event(|app, event| {
                    if event.id.as_ref() == "quit" {
                        app.exit(0);
                    }
                })
                .build(app)?;

            #[cfg(desktop)]
            {
                app.handle().plugin(tauri_plugin_autostart::init(
                    MacosLauncher::LaunchAgent,
                    None,
                ))?;

                #[cfg(not(debug_assertions))]
                {
                    use tauri_plugin_autostart::ManagerExt;
                    let _ = app.autolaunch().enable();
                }
            }

            Ok(())
        })
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_shortcut(toggle_shortcut)
                .expect("failed to register shortcut")
                .with_handler(move |app, shortcut, event| {
                    if shortcut == &toggle_shortcut && event.state() == ShortcutState::Pressed {
                        if let Some(window) = app.get_webview_window("main") {
                            if window.is_visible().unwrap_or(false) {
                                let _ = window.hide();
                            } else {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                    }
                })
                .build(),
        )
        .manage(state)
        .invoke_handler(tauri::generate_handler![get_summary, get_history, get_daily_totals])
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                let _ = window.hide();
                api.prevent_close();
            }
            WindowEvent::Focused(false) => {
                let _ = window.hide();
            }
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
