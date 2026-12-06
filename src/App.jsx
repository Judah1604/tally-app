import { invoke } from '@tauri-apps/api/core';
import "@fontsource-variable/geist";
import "@fontsource-variable/geist-mono";
import "./App.css";
import { useEffect } from "react";
 
const APPS = [
  { name: "Zed.exe", seconds: 8460 },
  { name: "firefox.exe", seconds: 3180 },
  { name: "WindowsTerminal.exe", seconds: 2340 },
  { name: "Figma.exe", seconds: 1620 },
  { name: "Spotify.exe", seconds: 900 },
  { name: "explorer.exe", seconds: 240 },
];


const TOP_N = 6;

// --- helpers ---
const pad = (n) => String(n).padStart(2, "0");

function formatDuration(seconds) {
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  if (h > 0) return `${h}h ${m}m`;
  if (m > 0) return `${m}m`;
  return `${Math.floor(seconds)}s`;
}

const cleanName = (name) => name.replace(/\.exe$/i, "");

export default function App() {
  const total = APPS.reduce((sum, a) => sum + a.seconds, 0);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = Math.floor(total % 60);

  const top = APPS.slice(0, TOP_N);
  const max = top[0]?.seconds ?? 1;
  const tracking = APPS[0];

  useEffect(() => {
    const id = setInterval(async () => {
      console.log(await invoke("get_summary"));
    }, 1000);
    return () => clearInterval(id);
  }, []);

  return (
    <main className="popup">
      <header className="top" data-tauri-drag-region>
        <div className="title">
          <span className="dot" />
          <span>Today</span>
        </div>
        <div className="tracking">
          <span className="tracking-label">tracking</span>
          <span className="pill">{cleanName(tracking.name)}</span>
        </div>
      </header>

      <section className="hero">
        <div className="clock" aria-label="Total time today">
          <span>{h}</span>
          <span className="seconds">h</span>
          <span> {pad(m)}</span>
          <span className="seconds">{pad(s)}s</span>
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
                    width: `${(app.seconds / max) * 100}%`,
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
