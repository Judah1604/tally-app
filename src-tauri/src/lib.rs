// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod db;
mod session;
mod winapi;

use db::{fetch_db_today, open_db};
use session::{AppSession, close_session};
use winapi::{focused_app, idle_seconds};

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct TrackerState {
    totals: HashMap<String, f64>,
    current: Option<AppSession>,
}

fn run_tracker(state: Arc<Mutex<TrackerState>>) {
    let conn = open_db();
    let rows_today = fetch_db_today(&conn);
    let own_name = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_default();
    let ignored = [
        own_name.to_lowercase(),
        "powertoys.powerlauncher.exe".to_string(),
        "msedgewebview2.exe".to_string(),
        "SearchHost.exe".to_string(),
        "SnippingTool.exe".to_string(),
    ];

    {
        let mut guard = state.lock().unwrap();
        guard.totals.extend(rows_today);
    }

    loop {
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
    std::thread::spawn(move || run_tracker(tracker_state));

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_summary])
        .manage(state)
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
