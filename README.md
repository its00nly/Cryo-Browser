# Cryo Browser

A lightweight tabbed web browser, rewritten in Rust using [`tao`](https://github.com/tauri-apps/tao) (windowing) and [`wry`](https://github.com/tauri-apps/wry) (WebView2/WebKit rendering). This replaces the original PySide6 + QtWebEngine prototype (`CryoBrowser.py` / `CyroBrowser.py`, kept for reference) with a smaller, faster native binary.

## This branch: core

This is the minimal, always-on foundation: tabs, an address bar, and back/forward/reload. It has no optional features enabled and depends on nothing beyond `tao`, `wry`, `serde`, and `dirs`.

Everything else — bookmarks, history, find-in-page, downloads, privacy mode, split view, theming, global shortcuts, devtools, session restore — ships as its own pull request layered on top of this branch, gated behind its own Cargo feature flag. Any subset of those PRs can be merged, in any order, without breaking this core app.

## Building

```powershell
cargo build --release
```

The binary is written to `target/release/cryo-browser.exe`.

## Project layout

- `src/main.rs` – entry point
- `src/app.rs` – window/webview lifecycle, tab management, IPC dispatch
- `src/chrome.rs` – tab bar / address bar / toolbar UI (HTML/CSS/JS)
- `src/homepage.rs` – new-tab homepage
- `src/settings.rs` – theme + settings persistence
- `src/config.rs` – app data directory helpers (`%APPDATA%/Cryo-Browser`)

---

You can check virus total btw, its not a virus.
