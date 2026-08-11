# Cryo Browser — Feature flags

Each optional feature is a Cargo feature. Build the core browser alone:

```bash
cargo run
```

Build with one feature:

```bash
cargo run --features session-restore
cargo run --features bookmarks
```

Build everything:

```bash
cargo run --features full
```

## Features

| Feature | Description |
|---------|-------------|
| `session-restore` | Save/restore tabs and window size |
| `bookmarks` | Bookmarks bar, star button, manager page |
| `history` | History log and address-bar autocomplete |
| `tab-ux` | Per-tab close, loading spinner, middle-click close |
| `global-shortcuts` | Ctrl+Tab, Ctrl+1–9, extended shortcuts in main |
| `find-in-page` | Ctrl+F find bar |
| `download-manager` | Downloads panel and save dialog flow |
| `privacy-mode` | Private tabs and tracker blocklist |
| `devtools` | F12 / DevTools (requires `wry/devtools`) |
| `theming` | Theme presets, quick links, customizable homepage |

Features compose: any subset can be enabled together without code changes.
