import { invoke } from "@tauri-apps/api/core";
import "@fontsource-variable/geist";
import "@fontsource-variable/geist-mono";
import "./App.css";
import { useEffect, useState } from "react";

const pad = (n) => String(n).padStart(2, "0");
const cleanName = (name) => name.replace(/\.exe$/i, "");
const toUnix = (date) => Math.floor(date.getTime() / 1000);
const DAY_LETTERS = ["M", "T", "W", "T", "F", "S", "S"];

function formatDuration(totalSeconds) {
  const secs = Math.max(0, Math.floor(totalSeconds || 0));
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  const s = secs % 60;
  const two = (n) => String(n).padStart(2, "0");

  if (h > 0) return `${h}h ${two(m)}m`;
  if (m > 0) return `${m}m ${two(s)}s`;
  return `${s}s`;
}

// Local [start, end) for a week (Monday to Sunday) or month, `offset` periods back from now.
function periodRange(view, offset) {
  const now = new Date();
  if (view === "week") {
    const sinceMonday = (now.getDay() + 6) % 7;
    const start = new Date(
      now.getFullYear(),
      now.getMonth(),
      now.getDate() - sinceMonday + offset * 7,
    );
    const end = new Date(start.getFullYear(), start.getMonth(), start.getDate() + 7);
    return { start, end };
  }
  const start = new Date(now.getFullYear(), now.getMonth() + offset, 1);
  const end = new Date(now.getFullYear(), now.getMonth() + offset + 1, 1);
  return { start, end };
}

function periodLabel(view, { start, end }) {
  if (view === "month") {
    return start.toLocaleDateString(undefined, { month: "long", year: "numeric" });
  }
  const last = new Date(end.getFullYear(), end.getMonth(), end.getDate() - 1);
  const first = start.toLocaleDateString(undefined, { month: "short", day: "numeric" });
  const lastFmt =
    last.getMonth() === start.getMonth()
      ? { day: "numeric" }
      : { month: "short", day: "numeric" };
  return `${first} – ${last.toLocaleDateString(undefined, lastFmt)}`;
}

export default function App() {
  const [view, setView] = useState("day");
  const [offset, setOffset] = useState(0);
  const [apps, setApps] = useState([]);
  const [days, setDays] = useState([]);

  useEffect(() => {
    let cancelled = false;

    const load = async () => {
      try {
        if (view === "day") {
          const rows = await invoke("get_summary");
          if (!cancelled) setApps(rows.map(([name, seconds]) => ({ name, seconds })));
          return;
        }
        const range = periodRange(view, offset);
        const args = { start: toUnix(range.start), end: toUnix(range.end) };
        const [rows, daily] = await Promise.all([
          invoke("get_history", args),
          view === "week" ? invoke("get_daily_totals", args) : Promise.resolve([]),
        ]);
        if (cancelled) return;
        setApps(rows.map(([name, seconds]) => ({ name, seconds })));
        setDays(daily.map(([start, seconds]) => ({ start, seconds })));
      } catch (e) {
        console.error(e);
      }
    };

    load();
    // Day is live every second. The current week/month re-reads the DB every 5s;
    // past periods can't change, so they load once.
    const interval = view === "day" ? 1000 : offset === 0 ? 5000 : null;
    const id = interval ? setInterval(load, interval) : null;
    return () => {
      cancelled = true;
      if (id) clearInterval(id);
    };
  }, [view, offset]);

  const switchView = (next) => {
    if (next === view) return;
    setView(next);
    setOffset(0);
    setApps([]);
    setDays([]);
  };

  const isDay = view === "day";
  const range = isDay ? null : periodRange(view, offset);
  const label = range ? periodLabel(view, range) : "";
  const title = isDay
    ? "Today"
    : offset === 0
      ? `This ${view}`
      : label;
  const heroSub = isDay
    ? "screen time so far"
    : offset === 0
      ? `screen time this ${view}`
      : `screen time in ${label}`;

  const total = apps.reduce((sum, a) => sum + a.seconds, 0);
  const top = isDay ? apps.slice(0, 6) : apps;
  const max = top[0]?.seconds || 1;
  const tracking = apps[0];
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = Math.floor(total % 60);

  const dayMax = Math.max(1, ...days.map((d) => d.seconds));
  const todayStart = toUnix(
    new Date(new Date().getFullYear(), new Date().getMonth(), new Date().getDate()),
  );

  return (
    <main className="popup" data-tauri-drag-region>
      <header className="top">
        <div className="title">
          <span className="dot" />
          <span>{title}</span>
        </div>
        <div className="tracking">
          <span className="tracking-label">{isDay ? "tracking" : "top"}</span>
          <span className="pill">
            {tracking ? cleanName(tracking.name) : "—"}
          </span>
        </div>
      </header>

      <section className="hero">
        <div className="clock" aria-label={`Total ${heroSub}`}>
          <span>{h}</span>
          <span className="seconds">h</span>
          <span>{pad(m)}</span>
          <span className="seconds">m</span>
          <span>{pad(s)}</span>
          <span className="seconds">s</span>
        </div>
        <p className="hero-sub">{heroSub}</p>
      </section>

      <div className="controls">
        <div className="switch" role="tablist">
          {["day", "week", "month"].map((v) => (
            <button
              key={v}
              role="tab"
              aria-selected={view === v}
              className={`switch-btn${view === v ? " active" : ""}`}
              onClick={() => switchView(v)}
            >
              {v[0].toUpperCase() + v.slice(1)}
            </button>
          ))}
        </div>
        {!isDay && (
          <div className="nav">
            <button
              className="nav-btn"
              aria-label={`Previous ${view}`}
              onClick={() => setOffset((o) => o - 1)}
            >
              ‹
            </button>
            <span className="nav-label">{label}</span>
            <button
              className="nav-btn"
              aria-label={`Next ${view}`}
              disabled={offset === 0}
              onClick={() => setOffset((o) => Math.min(0, o + 1))}
            >
              ›
            </button>
          </div>
        )}
      </div>

      {view === "week" && days.length > 0 && (
        <div className="chart">
          {days.map((day, i) => (
            <div
              className="chart-col"
              key={day.start}
              title={formatDuration(day.seconds)}
            >
              <span className="chart-track">
                <span
                  className={`chart-fill${day.start === todayStart ? " today" : ""}`}
                  style={{
                    height: `${day.seconds > 0 ? Math.max(4, (day.seconds / dayMax) * 100) : 0}%`,
                  }}
                />
              </span>
              <span className="chart-label">{DAY_LETTERS[i]}</span>
            </div>
          ))}
        </div>
      )}

      <ul className="list">
        {!isDay && top.length === 0 && <li className="row-empty">nothing tracked</li>}
        {top.map((app, index) => (
          <li className="row" key={app.name}>
            <span className="row-num">{index + 1}</span>
            <div className="row-main">
              <span className="row-name">{cleanName(app.name)}</span>
              <span className="bar">
                <span
                  className="bar-fill"
                  style={{
                    width: `${Math.max(2, (app.seconds / max) * 100)}%`,
                  }}
                />
              </span>
            </div>
            <span className="row-time">{formatDuration(app.seconds)}</span>
          </li>
        ))}
      </ul>
    </main>
  );
}
