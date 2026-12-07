use crate::db;
use crate::session;
use crate::winapi;

use db::{fetch_db_today, open_db};
use winapi::{focused_app, idle_seconds};
use session::{AppSession, close_session};
use crate::TrackerState;

use std::sync::{Arc, Mutex};
use std::thread;
use chrono::Local;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub fn run_tracker(state: Arc<Mutex<TrackerState>>, db_path: PathBuf) {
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