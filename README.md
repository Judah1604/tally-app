# Tally

A small Windows app that tracks which app you're using and for how long, with a clean popup you open from anywhere using a hotkey. Written in Rust (Tauri 2) with a React interface.

> **Screenshot:** add one here. A screenshot of the popup is the best thing this README can have.

Press **Alt + T** and your day appears: total screen time at the top, and your most-used apps ranked below it, updating live.

This is the desktop version of [Tally (console)](https://github.com/Judah1604/tally), the original terminal tracker that this project grew out of. The tracking core is the same, and this version adds the popup, the tray and autostart.

## What it does

- **Tracks the focused app.** Once a second it checks which window is in front and credits the time to that app.
- **Popup on a hotkey.** Alt + T shows or hides it. Closing the window only hides it, so tracking never stops.
- **Live totals.** Today's screen time plus a ranked list with a proportional bar for each app. The app you're in right now keeps counting.
- **Pauses when you walk away.** After a period with no keyboard or mouse input, the current session closes and the idle time is taken off.
- **Runs quietly.** It lives in the system tray (right-click it to quit), starts with Windows, and opens hidden.
- **Resets each day.** At midnight the totals clear and reload for the new day.
- **Ignores noise.** Its own window and any apps on an ignore list (like launchers) aren't recorded, and sessions under a second are skipped.
- **Draggable popup.** Move it wherever you like by dragging the header.

## Privacy

- Only the app's executable name is recorded (for example `Code.exe`). **Window titles are never read**, so nothing like email subjects or page names is stored.
- Everything stays on your machine in a local SQLite database. Nothing uses the network at runtime.
- The database holds your personal activity history, so keep it out of version control.

## Install

There's no installer yet. To use it:

1. Build a release version (see below), or grab the `.exe` if one is published.
2. Copy `tauri-app.exe` into a permanent folder (for example `C:\Users\<you>\Tally\`).
3. Run it once from that folder. It registers itself to start with Windows from where it is, so **don't move or rename it afterwards**.
4. Press **Alt + T**.

To stop it, right-click the tray icon and choose **Quit**. To update it, quit first, or Windows won't let you replace the running exe.

## Build from source

You need Windows 10 or 11, [Rust](https://rustup.rs) (stable, MSVC toolchain), the Microsoft C++ Build Tools, and Node with pnpm.

```
git clone https://github.com/Judah1604/tally-app
cd tally-app
pnpm install
pnpm tauri dev        # run in development
pnpm tauri build      # release build
```

The first build downloads and compiles every dependency, which takes several minutes. Later builds are much faster. The release exe ends up in `src-tauri/target/release/`.

Using `pnpm tauri build --no-bundle` skips creating installers.

## Where your data lives

Sessions are stored in `tally.db` inside the app's data folder, which on Windows is typically under `%APPDATA%\com.hp.tauri-app\`. Each session is one row: app name, start time and end time (Unix seconds), so any total can be worked out from the raw rows. You can open the file with any SQLite viewer, such as DB Browser for SQLite.

## How it works

A background thread runs the tracking loop. Every second it asks Windows which window is focused, finds the process that owns it and reads its executable name. When focus changes, the old session is closed and saved. The loop writes to shared state, and the interface reads that state through a single Tauri command that returns today's totals with the open session added on top.

```
src-tauri/src/
├── lib.rs       app setup, tracker thread, hotkey, tray, commands
├── winapi.rs    Windows calls: focused app, idle time
├── db.rs        SQLite: open, today's summary
└── session.rs   the session type and closing logic
src/
├── App.jsx      the popup interface
└── App.css      styles (dark, Geist font)
```

## Built with

[Tauri 2](https://tauri.app), React, Rust, [`windows`](https://crates.io/crates/windows) for the Win32 API, [`rusqlite`](https://crates.io/crates/rusqlite) for storage, [`chrono`](https://crates.io/crates/chrono) for dates, and the [Geist](https://vercel.com/font) typeface.

## Known limits

- Windows only.
- Apps running as administrator may refuse to be read, so their time is skipped.
- Watching a video without touching the keyboard or mouse counts as idle time. A check for "something is keeping the display awake" would fix this and isn't built yet.
- The session you're in when the PC loses power or the app is force-killed may not be saved.
- Only today's totals are shown. Older data stays in the database, but there are no week or month views yet.

## Roadmap

- Count video playback as active time
- Week and month views
- Remember the popup's position between launches
- A proper installer

## Origin

Tally started as a [console program](https://github.com/Judah1604/tally) written while learning Rust. This repo is the same tracker rebuilt as a desktop app.

## License

MIT, see [LICENSE](LICENSE)
