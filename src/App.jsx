import { invoke } from "@tauri-apps/api/core";
import "@fontsource-variable/geist";
import "@fontsource-variable/geist-mono";
import "./App.css";
import { useEffect, useState } from "react";

const pad = (n) => String(n).padStart(2, "0");
const cleanName = (name) => name.replace(/\.exe$/i, "");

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

export default function App() {
  const [apps, setApps] = useState([]);

  useEffect(() => {
    const load = async () => {
      try {
        const rows = await invoke("get_summary");
        setApps(rows.map(([name, seconds]) => ({ name, seconds })));
      } catch (e) {
        console.error(e);
      }
    };
    load();
    const id = setInterval(load, 1000);
    return () => clearInterval(id);
  }, []);

  const total = apps.reduce((sum, a) => sum + a.seconds, 0);
  const top = apps.slice(0, 6);
  const max = top[0]?.seconds || 1;
  const tracking = apps[0];
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = Math.floor(total % 60);

  return (
    <main className="popup">
      <header className="top" data-tauri-drag-region>
        <div className="title">
          <span className="dot" />
          <span>Today</span>
        </div>
        <div className="tracking">
          <span className="tracking-label">tracking</span>
          <span className="pill">
            {tracking ? cleanName(tracking.name) : "—"}
          </span>
        </div>
      </header>

      <section className="hero">
        <div className="clock" aria-label="Total time today">
          <span>{h}</span>
          <span className="seconds">h</span>
          <span>{pad(m)}</span>
          <span className="seconds">m</span>
          <span>{pad(s)}</span>
          <span className="seconds">s</span>
        </div>
        <p className="hero-sub">screen time so far</p>
      </section>

      <ul className="list">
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
