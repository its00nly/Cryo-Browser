# Cryo Browser

Lightweight multi-tab browser with a dark UI. **Rust rewrite** of the original PySide6 / QtWebEngine app.

## Quick start

```bash
# Core browser only (no optional features)
cargo run

# One or more features
cargo run --features session-restore,bookmarks

# Everything
cargo run --features full
```

See [FEATURES.md](FEATURES.md) for the full feature list and how they compose.

## Stack

- [tao](https://docs.rs/tao) — window
- [wry](https://docs.rs/wry) — WebView2 / WebKit
- [rfd](https://docs.rs/rfd) — native file dialogs

## Requirements

- Rust 1.70+
- **Windows:** [WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)
- **Linux:** WebKitGTK dev packages
- **macOS:** Xcode CLT

## Legacy Python version

Original scripts are in [`legacy/`](legacy/).

You can check VirusTotal if you want — it's not a virus.
