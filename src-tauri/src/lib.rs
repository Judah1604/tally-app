// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod db;
mod session;
mod winapi;

use db::{fetch_db_today, open_db};
use session::{AppSession, close_session};
use winapi::{focused_app, idle_seconds};

use chrono::Local;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{
    Manager, WindowEvent,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut, ShortcutState};

struct TrackerState {
    totals: HashMap<String, f64>,
    current: Option<AppSession>,
}

fn run_tracker(state: Arc<Mutex<TrackerState>>, db_path: PathBuf) {
    let conn = open_db(&db_path);
    let rows_today = fetch_db_today(&conn);
    let mut current_date = Local::now().date_naive(); // <-- Track today's date

    let own_name = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_default();
    let ignored = [
        own_name.to_lowercase(),
        "powertoys.powerlauncher.exe".to_string(),
        "msedgewebview2.exe".to_string(),
        "searchhost.exe".to_string(),
          "snippingtool.exe".to_string(),
    ];

    {
        let mut guard = state.lock().unwrap();
        guard.totals.extend(rows_today);
    }

    loop {
        let today = Local::now().date_naive();
        if today != current_date {
            let mut guard = state.lock().unwrap();
            if let Some(old) = guard.current.take() {
                close_session(
                    &old,
                    &mut guard.totals,
                    old.started_at.elapsed().as_secs_f64(),
                    &conn,
                );
            }
            guard.totals.clear();
            guard.totals.extend(fetch_db_today(&conn));
            current_date = today;
        }

        let seen = focused_app().filter(|name| !ignored.contains(&name.to_lowercase()));
        let idle = idle_seconds();
        let mut is_idle = false;
        let mut idle_time = 0.0;

        if let Some(seconds) = idle {
            idle_time = seconds;
            if seconds >= 10.0 {
                is_idle = true;
            }
        }

        {
            let mut guard = state.lock().unwrap();
            let tracker = &mut *guard;

            if is_idle {
                if let Some(old) = tracker.current.take() {
                    let trimmed = old.started_at.elapsed().as_secs_f64() - idle_time;
                    close_session(&old, &mut tracker.totals, trimmed.max(0.0), &conn);
                }
            } else if let Some(name) = seen {
                let changed = match &tracker.current {
                    Some(session) => session.app_name != name,
                    None => true,
                };

                if changed {
                    if let Some(old) = tracker.current.take() {
                        close_session(
                            &old,
                            &mut tracker.totals,
                            old.started_at.elapsed().as_secs_f64(),
                            &conn,
                        );
                    }
                    tracker.current = Some(AppSession {
                        app_name: name,
                        started_at: Instant::now(),
                        started_unix: SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .unwrap()
                            .as_secs() as i64,
                    });
                }
            }
        }
        thread::sleep(Duration::from_secs(1));
    }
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
        .invoke_handler(tauri::generate_handler![get_summary])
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
