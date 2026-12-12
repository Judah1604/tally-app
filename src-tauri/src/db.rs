use chrono::{Local, NaiveDate, TimeZone};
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

/// Per-app totals for [start, end). Sessions crossing either edge are clipped,
/// so only the part inside the range counts.
pub fn summary_between(conn: &Connection, start: i64, end: i64) -> Vec<(String, f64)> {
    let mut statement = conn
        .prepare(
            "SELECT app_name, SUM(MIN(ended_at, ?2) - MAX(started_at, ?1)) AS secs
            FROM sessions
            WHERE ended_at > ?1 AND started_at < ?2
            GROUP BY app_name
            ORDER BY secs DESC",
        )
        .unwrap();

    let rows = statement
        .query_map([start, end], |row| {
            let app: String = row.get(0)?;
            let secs: i64 = row.get(1)?;
            Ok((app, secs as f64))
        })
        .unwrap();

    rows.collect::<rusqlite::Result<Vec<(String, f64)>>>()
        .unwrap()
}

/// Total tracked seconds per local day in [start, end), as (day start, seconds).
/// Days with no data are included as 0. Sessions are clipped at day boundaries.
pub fn daily_totals_between(conn: &Connection, start: i64, end: i64) -> Vec<(i64, f64)> {
    let mut statement = conn
        .prepare(
            "SELECT COALESCE(SUM(MIN(ended_at, ?2) - MAX(started_at, ?1)), 0)
            FROM sessions
            WHERE ended_at > ?1 AND started_at < ?2",
        )
        .unwrap();

    let mut date = Local
        .timestamp_opt(start, 0)
        .single()
        .unwrap()
        .date_naive();
    let mut days = Vec::new();

    loop {
        let day_start = local_midnight(date);
        if day_start >= end {
            break;
        }
        let next = date.succ_opt().unwrap();
        let day_end = local_midnight(next);

        let secs: i64 = statement
            .query_row([day_start.max(start), day_end.min(end)], |row| row.get(0))
            .unwrap();
        days.push((day_start, secs as f64));

        date = next;
    }

    days
}

/// Unix timestamp of local midnight for `date`. Uses real local midnights, so
/// days that cross a DST change are 23h or 25h long.
fn local_midnight(date: NaiveDate) -> i64 {
    let naive = date.and_hms_opt(0, 0, 0).unwrap();
    naive
        .and_local_timezone(Local)
        .earliest()
        // Midnight doesn't exist in some zones on DST days; use 1am instead.
        .or_else(|| (naive + chrono::Duration::hours(1)).and_local_timezone(Local).earliest())
        .unwrap()
        .timestamp()
}
