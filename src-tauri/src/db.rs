use chrono::Local;
use rusqlite::Connection;
use std::path::Path;

pub fn open_db(db_path: &Path) -> Connection {
    let conn = rusqlite::Connection::open(db_path).unwrap();
    conn.execute(
        "CREATE TABLE IF NOT EXISTS sessions (
            id INTEGER PRIMARY KEY,
            app_name TEXT NOT NULL,
            started_at INTEGER NOT NULL,
            ended_at INTEGER NOT NULL
        )",
        [],
    )
    .unwrap();

    conn
}

pub fn fetch_db_today(conn: &Connection) -> Vec<(String, f64)> {
    let midnight = Local::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_local_timezone(Local)
        .single()
        .unwrap()
        .timestamp();

    let mut statement = conn
        .prepare(
            "SELECT app_name, COALESCE(SUM(ended_at - started_at), 0)
            FROM sessions
            WHERE started_at >= ?1
            GROUP BY app_name",
        )
        .unwrap();

    let rows = statement
        .query_map([midnight], |row| {
            let app: String = row.get(0)?;
            let secs: i64 = row.get(1)?;
            Ok((app, secs as f64))
        })
        .unwrap();

    rows.collect::<rusqlite::Result<Vec<(String, f64)>>>()
        .unwrap()
}
