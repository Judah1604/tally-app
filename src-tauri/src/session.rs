use rusqlite::Connection;
use std::collections::HashMap;
use std::time::Instant;

pub struct AppSession {
    pub app_name: String,
    pub started_at: Instant,
    pub started_unix: i64,
}

pub fn close_session(
    old: &AppSession,
    totals: &mut HashMap<String, f64>,
    adder: f64,
    conn: &Connection,
) {
    if adder > 1.0 {
        *totals.entry(old.app_name.clone()).or_insert(0.0) += adder;
        conn.execute(
            "INSERT INTO sessions (app_name, started_at, ended_at) VALUES (?1, ?2, ?3)",
            rusqlite::params![
                old.app_name,
                old.started_unix,
                old.started_unix + adder as i64
            ],
        )
        .unwrap();
    }
}
