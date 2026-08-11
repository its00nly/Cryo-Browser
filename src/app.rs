//! Core browser application (feature extensions via `cfg`).

use crate::chrome::{chrome_height, chrome_html};
use crate::homepage::homepage_html;
use crate::settings::{chrome_theme, theme_bg, Settings, ThemeVars};
use serde::Deserialize;
use tao::{
    dpi::{LogicalPosition, LogicalSize, PhysicalSize},
    event_loop::EventLoopProxy,
    window::Window,
};
use wry::{Rect, WebView, WebViewBuilder};

#[cfg(any(feature = "bookmarks", feature = "history", feature = "privacy-mode", feature = "download-manager"))]
use std::path::PathBuf;

#[cfg(feature = "bookmarks")]
use crate::bookmarks::BookmarkStore;
#[cfg(feature = "history")]
use crate::history::HistoryStore;
#[cfg(feature = "privacy-mode")]
use crate::blocklist::Blocklist;
#[cfg(feature = "download-manager")]
use crate::downloads::{DownloadManager, DownloadStatus};
#[cfg(any(feature = "history", feature = "bookmarks", feature = "privacy-mode"))]
use crate::pages::{internal_page, is_internal};
#[cfg(feature = "session-restore")]
use crate::config::ensure_data_dir;
#[cfg(feature = "session-restore")]
use crate::settings::{Session, SessionTab};

/// Commands routed through the event loop.
#[derive(Debug, Clone)]
pub enum BrowserCommand {
    Navigate { url: String },
    Back,
    Forward,
    Refresh,
    NewTab {
        #[cfg(feature = "privacy-mode")]
        private: bool,
    },
    CloseTab { index: Option<usize> },
    SelectTab { index: usize },
    ToggleSplit,
    TitleChanged { tab: usize, title: String },
    UrlChanged { tab: usize, url: String },
    #[cfg(feature = "tab-ux")]
    LoadingChanged { tab: usize, loading: bool },
    #[cfg(feature = "global-shortcuts")]
    NextTab,
    #[cfg(feature = "global-shortcuts")]
    PrevTab,
    #[cfg(feature = "global-shortcuts")]
    JumpTab { index: usize },
    #[cfg(feature = "bookmarks")]
    ToggleBookmark,
    #[cfg(feature = "history")]
    Suggest { query: String },
    #[cfg(feature = "find-in-page")]
    FindOpen,
    #[cfg(feature = "find-in-page")]
    Find { query: String, forward: bool },
    #[cfg(feature = "find-in-page")]
    FindClose,
    #[cfg(feature = "devtools")]
    OpenDevTools,
    #[cfg(feature = "download-manager")]
    ToggleDownloads,
    #[cfg(feature = "download-manager")]
    OpenDownload { id: usize },
    #[cfg(feature = "download-manager")]
    DownloadStarted {
        url: String,
        filename: String,
        path: PathBuf,
    },
    #[cfg(feature = "download-manager")]
    DownloadCompleted {
        url: String,
        path: Option<PathBuf>,
        success: bool,
    },
    #[cfg(feature = "privacy-mode")]
    ShowBlocked { tab: usize, host: String },
    FocusAddress,
    #[cfg(feature = "session-restore")]
    SaveAndExit,
}

#[derive(Debug, Deserialize)]
struct IpcMessage {
    cmd: String,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    index: Option<usize>,
    #[serde(default)]
    query: Option<String>,
    #[serde(default)]
    forward: Option<bool>,
    #[serde(default)]
    private: Option<bool>,
    #[serde(default)]
    id: Option<usize>,
}

struct Tab {
    title: String,
    url: String,
    #[cfg(feature = "tab-ux")]
    loading: bool,
    #[cfg(feature = "privacy-mode")]
    private: bool,
    primary: WebView,
    secondary: Option<WebView>,
    split: bool,
    id: usize,
}

pub struct CryoApp {
    proxy: EventLoopProxy<BrowserCommand>,
    chrome: WebView,
    tabs: Vec<Tab>,
    active: usize,
    next_tab_id: usize,
    size: LogicalSize<f64>,
    #[allow(dead_code)]
    scale: f64,
    settings: Settings,
    #[cfg(feature = "bookmarks")]
    bookmarks: BookmarkStore,
    #[cfg(feature = "history")]
    history: HistoryStore,
    #[cfg(feature = "privacy-mode")]
    blocklist: Blocklist,
    #[cfg(feature = "download-manager")]
    downloads: DownloadManager,
    #[cfg(feature = "find-in-page")]
    find_visible: bool,
    #[cfg(feature = "download-manager")]
    downloads_visible: bool,
}

impl CryoApp {
    pub fn bootstrap(
        window: &Window,
        proxy: EventLoopProxy<BrowserCommand>,
    ) -> wry::Result<Self> {
        #[cfg(feature = "session-restore")]
        let _ = ensure_data_dir();

        let settings = Settings::load();
        let scale = window.scale_factor();
        let physical = window.inner_size();
        let size = LogicalSize::new(
            physical.width as f64 / scale,
            physical.height as f64 / scale,
        );

        let theme = chrome_theme(&settings);
        let chrome = build_chrome(window, &theme, &settings, proxy.clone())?;

        let mut app = Self {
            proxy: proxy.clone(),
            chrome,
            tabs: Vec::new(),
            active: 0,
            next_tab_id: 0,
            size,
            scale,
            settings,
            #[cfg(feature = "bookmarks")]
            bookmarks: BookmarkStore::load(),
            #[cfg(feature = "history")]
            history: HistoryStore::load(),
            #[cfg(feature = "privacy-mode")]
            blocklist: Blocklist::load(),
            #[cfg(feature = "download-manager")]
            downloads: DownloadManager::default(),
            #[cfg(feature = "find-in-page")]
            find_visible: false,
            #[cfg(feature = "download-manager")]
            downloads_visible: false,
        };

        #[cfg(feature = "session-restore")]
        {
            let session = Session::load();
            if app.settings.restore_session && !session.tabs.is_empty() {
                for st in &session.tabs {
                    let url = if st.url.is_empty() {
                        None
                    } else {
                        Some(st.url.as_str())
                    };
                    #[cfg(feature = "privacy-mode")]
                    let private = st.private;
                    #[cfg(not(feature = "privacy-mode"))]
                    let private = false;
                    let _ = app.open_tab(url, private, window);
                }
                if session.active < app.tabs.len() {
                    app.active = session.active;
                }
            } else {
                app.open_tab(None, false, window)?;
            }
        }
        #[cfg(not(feature = "session-restore"))]
        {
            app.open_tab(None, false, window)?;
        }

        app.layout();
        app.push_chrome_state();
        Ok(app)
    }

    pub fn handle_command(&mut self, cmd: BrowserCommand, window: &Window) -> bool {
        match cmd {
            #[cfg(feature = "session-restore")]
            BrowserCommand::SaveAndExit => {
                self.save_session();
                self.settings.window_width = self.size.width;
                self.settings.window_height = self.size.height;
                self.settings.save();
                return false;
            }
            BrowserCommand::Navigate { url } => self.navigate_active(&url, window),
            BrowserCommand::Back => {
                if let Some(tab) = self.tabs.get(self.active) {
                    let _ = tab.primary.evaluate_script("history.back()");
                }
            }
            BrowserCommand::Forward => {
                if let Some(tab) = self.tabs.get(self.active) {
                    let _ = tab.primary.evaluate_script("history.forward()");
                }
            }
            BrowserCommand::Refresh => {
                if let Some(tab) = self.tabs.get(self.active) {
                    let _ = tab.primary.evaluate_script("location.reload()");
                }
            }
            BrowserCommand::NewTab {
                #[cfg(feature = "privacy-mode")]
                private,
            } => {
                #[cfg(not(feature = "privacy-mode"))]
                let private = false;
                let _ = self.open_tab(None, private, window);
                self.layout();
                self.push_chrome_state();
            }
            BrowserCommand::CloseTab { index } => {
                let idx = index.unwrap_or(self.active);
                if !self.close_tab_at(idx) {
                    return false;
                }
                self.layout();
                self.push_chrome_state();
            }
            BrowserCommand::SelectTab { index } => {
                if index < self.tabs.len() {
                    self.active = index;
                    self.layout();
                    self.push_chrome_state();
                }
            }
            #[cfg(feature = "global-shortcuts")]
            BrowserCommand::NextTab => {
                if !self.tabs.is_empty() {
                    self.active = (self.active + 1) % self.tabs.len();
                    self.layout();
                    self.push_chrome_state();
                }
            }
            #[cfg(feature = "global-shortcuts")]
            BrowserCommand::PrevTab => {
                if !self.tabs.is_empty() {
                    self.active = if self.active == 0 {
                        self.tabs.len() - 1
                    } else {
                        self.active - 1
                    };
                    self.layout();
                    self.push_chrome_state();
                }
            }
            #[cfg(feature = "global-shortcuts")]
            BrowserCommand::JumpTab { index } => {
                if index < self.tabs.len() {
                    self.active = index;
                    self.layout();
                    self.push_chrome_state();
                }
            }
            BrowserCommand::ToggleSplit => {
                let _ = self.toggle_split(window);
                self.layout();
            }
            BrowserCommand::TitleChanged { tab: id, title } => {
                if let Some(t) = self.tabs.iter_mut().find(|t| t.id == id) {
                    t.title = if title.trim().is_empty() {
                        "New Tab".into()
                    } else {
                        title.clone()
                    };
                    #[cfg(all(feature = "history", feature = "privacy-mode"))]
                    if !t.private && !t.url.is_empty() {
                        self.history.record(&t.url, &t.title);
                    }
                    #[cfg(all(feature = "history", not(feature = "privacy-mode")))]
                    if !t.url.is_empty() {
                        self.history.record(&t.url, &t.title);
                    }
                    self.push_chrome_state();
                }
            }
            BrowserCommand::UrlChanged { tab: id, url } => {
                if let Some(t) = self.tabs.iter_mut().find(|t| t.id == id) {
                    t.url = url;
                    self.push_chrome_state();
                }
            }
            #[cfg(feature = "tab-ux")]
            BrowserCommand::LoadingChanged { tab: id, loading } => {
                if let Some(t) = self.tabs.iter_mut().find(|t| t.id == id) {
                    t.loading = loading;
                    self.push_chrome_state();
                }
            }
            #[cfg(feature = "bookmarks")]
            BrowserCommand::ToggleBookmark => {
                if let Some(tab) = self.tabs.get(self.active) {
                    if self.bookmarks.contains(&tab.url) {
                        let url = tab.url.clone();
                        self.bookmarks.remove(&url);
                    } else if !tab.url.is_empty() && !is_internal(&tab.url) {
                        self.bookmarks
                            .add(tab.title.clone(), tab.url.clone());
                    }
                    self.push_chrome_state();
                }
            }
            #[cfg(feature = "history")]
            BrowserCommand::Suggest { query } => {
                let suggestions = self.history.suggest(&query, 8);
                self.push_suggestions(suggestions);
            }
            #[cfg(feature = "find-in-page")]
            BrowserCommand::FindOpen => {
                self.find_visible = true;
                self.layout();
                self.push_chrome_state();
                let _ = self
                    .chrome
                    .evaluate_script("window.__cryo_openFind&&window.__cryo_openFind();");
            }
            #[cfg(feature = "find-in-page")]
            BrowserCommand::Find { query, forward } => self.find_in_page(&query, forward),
            #[cfg(feature = "find-in-page")]
            BrowserCommand::FindClose => {
                self.find_visible = false;
                self.layout();
                self.push_chrome_state();
            }
            #[cfg(feature = "devtools")]
            BrowserCommand::OpenDevTools => {
                if let Some(tab) = self.tabs.get(self.active) {
                    tab.primary.open_devtools();
                }
            }
            #[cfg(feature = "download-manager")]
            BrowserCommand::ToggleDownloads => {
                self.downloads_visible = !self.downloads_visible;
                self.layout();
                self.push_chrome_state();
            }
            #[cfg(feature = "download-manager")]
            BrowserCommand::OpenDownload { id } => {
                if let Some(entry) = self.downloads.items.iter().find(|e| e.id == id) {
                    if let Some(path) = &entry.path {
                        let _ = open_path(path);
                    }
                }
            }
            #[cfg(feature = "download-manager")]
            BrowserCommand::DownloadStarted { url, filename, path } => {
                self.downloads.start(url, filename, path);
                self.downloads_visible = true;
                self.layout();
                self.push_chrome_state();
            }
            #[cfg(feature = "download-manager")]
            BrowserCommand::DownloadCompleted { url, path, success } => {
                self.downloads.complete(&url, path, success);
                self.push_chrome_state();
            }
            #[cfg(feature = "privacy-mode")]
            BrowserCommand::ShowBlocked { tab: id, host } => {
                let blocked_url = format!("cryo://blocked?host={host}");
                let theme = chrome_theme(&self.settings);
                if let Some(tab) = self.tabs.iter().find(|t| t.id == id) {
                    if let Some(html) = internal_page(&blocked_url, &theme as &dyn ThemeVars) {
                        let _ = tab.primary.load_html(&html);
                    }
                }
            }
            BrowserCommand::FocusAddress => {
                let _ = self.chrome.evaluate_script(
                    "window.__cryo_focusAddress&&window.__cryo_focusAddress();",
                );
            }
        }
        true
    }

    pub fn layout(&mut self) {
        #[cfg(any(feature = "find-in-page", feature = "download-manager"))]
        let find_vis = {
            #[cfg(feature = "find-in-page")]
            {
                self.find_visible
            }
            #[cfg(not(feature = "find-in-page"))]
            {
                false
            }
        };
        #[cfg(any(feature = "find-in-page", feature = "download-manager"))]
        let dl_vis = {
            #[cfg(feature = "download-manager")]
            {
                self.downloads_visible
            }
            #[cfg(not(feature = "download-manager"))]
            {
                false
            }
        };

        let chrome_h = {
            #[cfg(any(
                feature = "bookmarks",
                feature = "find-in-page",
                feature = "download-manager"
            ))]
            {
                chrome_height(&self.settings, find_vis, dl_vis)
            }
            #[cfg(not(any(
                feature = "bookmarks",
                feature = "find-in-page",
                feature = "download-manager"
            )))]
            {
                chrome_height(&self.settings, false, false)
            }
        };

        let w = self.size.width;
        let h = self.size.height.max(chrome_h + 40.0);
        let content_h = (h - chrome_h).max(40.0);
        let content_y = chrome_h;

        let _ = self.chrome.set_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(w, chrome_h).into(),
        });

        for (i, tab) in self.tabs.iter().enumerate() {
            let visible = i == self.active;
            if !visible {
                let off = Rect {
                    position: LogicalPosition::new(-10000.0, -10000.0).into(),
                    size: LogicalSize::new(1.0, 1.0).into(),
                };
                let _ = tab.primary.set_bounds(off);
                let _ = tab.primary.set_visible(false);
                if let Some(sec) = tab.secondary.as_ref() {
                    let _ = sec.set_bounds(off);
                    let _ = sec.set_visible(false);
                }
                continue;
            }
            let _ = tab.primary.set_visible(true);
            if tab.split {
                if let Some(sec) = tab.secondary.as_ref() {
                    let half = (w / 2.0).max(80.0);
                    let _ = tab.primary.set_bounds(Rect {
                        position: LogicalPosition::new(0.0, content_y).into(),
                        size: LogicalSize::new(half, content_h).into(),
                    });
                    let _ = sec.set_visible(true);
                    let _ = sec.set_bounds(Rect {
                        position: LogicalPosition::new(half, content_y).into(),
                        size: LogicalSize::new((w - half).max(80.0), content_h).into(),
                    });
                }
            } else {
                let _ = tab.primary.set_bounds(Rect {
                    position: LogicalPosition::new(0.0, content_y).into(),
                    size: LogicalSize::new(w, content_h).into(),
                });
                if let Some(sec) = tab.secondary.as_ref() {
                    let _ = sec.set_visible(false);
                }
            }
        }
    }

    pub fn on_resize(&mut self, physical: PhysicalSize<u32>, scale: f64) {
        self.scale = scale;
        self.size = LogicalSize::new(
            physical.width as f64 / scale,
            physical.height as f64 / scale,
        );
        self.layout();
    }

    fn navigate_active(&mut self, raw: &str, _window: &Window) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return;
        }

        #[cfg(any(feature = "history", feature = "bookmarks", feature = "privacy-mode"))]
        if is_internal(trimmed) {
            self.load_internal(trimmed);
            return;
        }

        let target = normalize_url(trimmed, &self.settings);

        #[cfg(feature = "privacy-mode")]
        if self.settings.block_trackers && self.blocklist.is_blocked(&target) {
            if let Ok(parsed) = url::Url::parse(&target) {
                let host = parsed.host_str().unwrap_or("unknown").to_string();
                let _ = self.proxy.send_event(BrowserCommand::ShowBlocked {
                    tab: self.tabs[self.active].id,
                    host,
                });
            }
            return;
        }

        if let Some(tab) = self.tabs.get_mut(self.active) {
            let _ = tab.primary.load_url(&target);
            tab.url = target;
            #[cfg(feature = "tab-ux")]
            {
                tab.loading = true;
            }
            if let Some(sec) = tab.secondary.as_ref() {
                let _ = sec.load_url(&tab.url);
            }
            self.push_chrome_state();
        }
    }

    #[cfg(any(feature = "history", feature = "bookmarks", feature = "privacy-mode"))]
    fn load_internal(&mut self, url: &str) {
        let theme = chrome_theme(&self.settings);
        if let Some(html) = internal_page(url, &theme as &dyn ThemeVars) {
            if let Some(tab) = self.tabs.get_mut(self.active) {
                let _ = tab.primary.load_html(&html);
                tab.url = url.to_string();
                tab.title = match url {
                    "cryo://history" => "History".into(),
                    "cryo://bookmarks" => "Bookmarks".into(),
                    _ => "Blocked".into(),
                };
                self.push_chrome_state();
            }
        }
    }

    #[cfg(feature = "find-in-page")]
    fn find_in_page(&self, query: &str, forward: bool) {
        if query.is_empty() {
            return;
        }
        let escaped = query.replace('\\', "\\\\").replace('\'', "\\'");
        let script = format!(
            "window.find('{escaped}', false, {}, true, false, false, false);",
            !forward
        );
        if let Some(tab) = self.tabs.get(self.active) {
            let _ = tab.primary.evaluate_script(&script);
        }
    }

    fn open_tab(
        &mut self,
        url: Option<&str>,
        private: bool,
        window: &Window,
    ) -> wry::Result<()> {
        let tab_id = self.next_tab_id;
        self.next_tab_id += 1;
        #[cfg(not(feature = "privacy-mode"))]
        let _ = private;

        let proxy = self.proxy.clone();
        let proxy_title = proxy.clone();
        #[cfg(feature = "tab-ux")]
        let proxy_load = proxy.clone();
        #[cfg(feature = "privacy-mode")]
        let block_hosts = self.blocklist.clone_hosts();
        #[cfg(feature = "privacy-mode")]
        let block_enabled = self.settings.block_trackers;

        let initial = url.map(|s| s.to_string());
        let html = homepage_html(&self.settings);

        let mut builder = WebViewBuilder::new()
            .with_background_color(theme_bg(&self.settings))
            .with_navigation_handler(move |uri: String| {
                #[cfg(feature = "privacy-mode")]
                if block_enabled {
                    let blocked = block_hosts.iter().any(|h| {
                        url::Url::parse(&uri)
                            .ok()
                            .and_then(|u| u.host_str().map(|host| host.to_lowercase()))
                            .map(|host| host == *h || host.ends_with(&format!(".{h}")))
                            .unwrap_or(false)
                    });
                    if blocked {
                        if let Ok(parsed) = url::Url::parse(&uri) {
                            let host = parsed.host_str().unwrap_or("unknown").to_string();
                            let _ = proxy.send_event(BrowserCommand::ShowBlocked {
                                tab: tab_id,
                                host,
                            });
                        }
                        return false;
                    }
                }
                let _ = proxy.send_event(BrowserCommand::UrlChanged {
                    tab: tab_id,
                    url: uri,
                });
                true
            })
            .with_document_title_changed_handler(move |title| {
                let _ = proxy_title.send_event(BrowserCommand::TitleChanged {
                    tab: tab_id,
                    title,
                });
            });

        #[cfg(feature = "tab-ux")]
        {
            builder = builder.with_on_page_load_handler(move |event, url| {
                use wry::PageLoadEvent;
                let loading = matches!(event, PageLoadEvent::Started);
                let _ = proxy_load.send_event(BrowserCommand::LoadingChanged {
                    tab: tab_id,
                    loading,
                });
                if matches!(event, PageLoadEvent::Finished) {
                    let _ = proxy_load.send_event(BrowserCommand::UrlChanged { tab: tab_id, url });
                }
            });
        }

        if let Some(ref u) = initial {
            #[cfg(any(feature = "history", feature = "bookmarks", feature = "privacy-mode"))]
            if is_internal(u) {
                builder = builder.with_html("<html><body></body></html>");
            } else {
                builder = builder.with_url(u);
            }
            #[cfg(not(any(feature = "history", feature = "bookmarks", feature = "privacy-mode")))]
            {
                builder = builder.with_url(u);
            }
        } else {
            builder = builder.with_html(&html);
        }

        #[cfg(feature = "download-manager")]
        {
            let proxy_dl_start = self.proxy.clone();
            let proxy_dl_done = self.proxy.clone();
            builder = builder
                .with_download_started_handler(move |url, path| {
                    let suggested = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("download")
                        .to_string();
                    if let Some(picked) = rfd::FileDialog::new()
                        .set_file_name(&suggested)
                        .set_title("Save File As")
                        .save_file()
                    {
                        let filename = picked
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("download")
                            .to_string();
                        *path = picked.clone();
                        let _ = proxy_dl_start.send_event(BrowserCommand::DownloadStarted {
                            url,
                            filename,
                            path: picked,
                        });
                        true
                    } else {
                        false
                    }
                })
                .with_download_completed_handler(move |url, path, success| {
                    let _ = proxy_dl_done.send_event(BrowserCommand::DownloadCompleted {
                        url,
                        path,
                        success,
                    });
                });
        }

        let primary = builder.build(window)?;

        self.tabs.push(Tab {
            title: "New Tab".into(),
            url: initial.clone().unwrap_or_default(),
            #[cfg(feature = "tab-ux")]
            loading: false,
            #[cfg(feature = "privacy-mode")]
            private,
            primary,
            secondary: None,
            split: false,
            id: tab_id,
        });
        self.active = self.tabs.len() - 1;

        #[cfg(any(feature = "history", feature = "bookmarks", feature = "privacy-mode"))]
        if let Some(u) = initial {
            if is_internal(&u) {
                self.load_internal(&u);
            }
        }

        Ok(())
    }

    fn close_tab_at(&mut self, idx: usize) -> bool {
        if idx >= self.tabs.len() {
            return !self.tabs.is_empty();
        }
        self.tabs.remove(idx);
        if self.tabs.is_empty() {
            return false;
        }
        if self.active >= self.tabs.len() {
            self.active = self.tabs.len() - 1;
        } else if idx < self.active {
            self.active = self.active.saturating_sub(1);
        }
        true
    }

    fn toggle_split(&mut self, window: &Window) -> wry::Result<()> {
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return Ok(());
        };
        if tab.split {
            tab.secondary = None;
            tab.split = false;
            return Ok(());
        }
        let url = if tab.url.is_empty() {
            "about:blank".to_string()
        } else {
            tab.url.clone()
        };
        let secondary = WebViewBuilder::new()
            .with_url(&url)
            .with_background_color(theme_bg(&self.settings))
            .build(window)?;
        tab.secondary = Some(secondary);
        tab.split = true;
        Ok(())
    }

    #[cfg(feature = "session-restore")]
    fn save_session(&self) {
        let mut tabs: Vec<SessionTab> = Vec::new();
        let mut active_saved = 0usize;
        for (i, t) in self.tabs.iter().enumerate() {
            #[cfg(feature = "privacy-mode")]
            if t.private {
                continue;
            }
            if i == self.active {
                active_saved = tabs.len();
            }
            tabs.push(SessionTab {
                url: t.url.clone(),
                title: t.title.clone(),
                #[cfg(feature = "privacy-mode")]
                private: false,
            });
        }
        Session {
            tabs,
            active: active_saved,
        }
        .save();
    }

    fn push_chrome_state(&self) {
        let tabs_json: Vec<serde_json::Value> = self
            .tabs
            .iter()
            .map(|t| {
                let mut v = serde_json::json!({ "title": t.title });
                #[cfg(feature = "tab-ux")]
                {
                    v["loading"] = serde_json::json!(t.loading);
                }
                #[cfg(feature = "privacy-mode")]
                {
                    v["private"] = serde_json::json!(t.private);
                }
                v
            })
            .collect();

        let url = self
            .tabs
            .get(self.active)
            .map(|t| t.url.as_str())
            .unwrap_or("");

        let mut state = serde_json::json!({
            "tabs": tabs_json,
            "active": self.active,
            "url": url,
        });

        #[cfg(feature = "bookmarks")]
        {
            state["bookmarked"] = serde_json::json!(self
                .tabs
                .get(self.active)
                .map(|t| self.bookmarks.contains(&t.url))
                .unwrap_or(false));
            state["show_bookmarks_bar"] = serde_json::json!(self.settings.show_bookmarks_bar);
            state["bookmarks"] = serde_json::json!(self
                .bookmarks
                .items
                .iter()
                .map(|b| serde_json::json!({"title": b.title, "url": b.url}))
                .collect::<Vec<_>>());
        }
        #[cfg(feature = "find-in-page")]
        {
            state["find_visible"] = serde_json::json!(self.find_visible);
        }
        #[cfg(feature = "download-manager")]
        {
            state["downloads_visible"] = serde_json::json!(self.downloads_visible);
            state["downloads"] = serde_json::json!(self
                .downloads
                .items
                .iter()
                .map(|d| {
                    serde_json::json!({
                        "id": d.id,
                        "filename": d.filename,
                        "status": match d.status {
                            DownloadStatus::Downloading => "downloading",
                            DownloadStatus::Complete => "complete",
                            DownloadStatus::Failed => "failed",
                            DownloadStatus::Cancelled => "cancelled",
                        },
                    })
                })
                .collect::<Vec<_>>());
        }

        let script = format!(
            "window.__cryo_setState && window.__cryo_setState({});",
            state
        );
        let _ = self.chrome.evaluate_script(&script);
    }

    #[cfg(feature = "history")]
    fn push_suggestions(&self, suggestions: Vec<(String, String)>) {
        let json = serde_json::to_string(&suggestions).unwrap_or_else(|_| "[]".into());
        let script = format!(
            "window.__cryo_setState && window.__cryo_setState({{ suggestions: {json} }});"
        );
        let _ = self.chrome.evaluate_script(&script);
    }
}

fn build_chrome(
    window: &Window,
    theme: &impl ThemeVars,
    settings: &Settings,
    proxy: EventLoopProxy<BrowserCommand>,
) -> wry::Result<WebView> {
    let html = chrome_html(theme as &dyn ThemeVars);
    WebViewBuilder::new()
        .with_html(&html)
        .with_background_color(theme_bg(settings))
        .with_ipc_handler(move |req| parse_and_forward(req.body(), &proxy))
        .build(window)
}

fn parse_and_forward(body: &str, proxy: &EventLoopProxy<BrowserCommand>) {
    let Ok(parsed) = serde_json::from_str::<IpcMessage>(body) else {
        return;
    };
    let cmd = match parsed.cmd.as_str() {
        "navigate" => BrowserCommand::Navigate {
            url: parsed.url.unwrap_or_default(),
        },
        "back" => BrowserCommand::Back,
        "forward" => BrowserCommand::Forward,
        "refresh" => BrowserCommand::Refresh,
        "new_tab" => BrowserCommand::NewTab {
            #[cfg(feature = "privacy-mode")]
            private: parsed.private.unwrap_or(false),
        },
        "close_tab" => BrowserCommand::CloseTab {
            index: parsed.index,
        },
        "select_tab" => BrowserCommand::SelectTab {
            index: parsed.index.unwrap_or(0),
        },
        #[cfg(feature = "global-shortcuts")]
        "next_tab" => BrowserCommand::NextTab,
        #[cfg(feature = "global-shortcuts")]
        "prev_tab" => BrowserCommand::PrevTab,
        #[cfg(feature = "global-shortcuts")]
        "jump_tab" => BrowserCommand::JumpTab {
            index: parsed.index.unwrap_or(0),
        },
        "split" => BrowserCommand::ToggleSplit,
        #[cfg(feature = "bookmarks")]
        "toggle_bookmark" => BrowserCommand::ToggleBookmark,
        #[cfg(feature = "history")]
        "suggest" => BrowserCommand::Suggest {
            query: parsed.query.unwrap_or_default(),
        },
        #[cfg(feature = "find-in-page")]
        "find_open" => BrowserCommand::FindOpen,
        #[cfg(feature = "find-in-page")]
        "find" => BrowserCommand::Find {
            query: parsed.query.unwrap_or_default(),
            forward: parsed.forward.unwrap_or(true),
        },
        #[cfg(feature = "find-in-page")]
        "find_close" => BrowserCommand::FindClose,
        #[cfg(feature = "devtools")]
        "devtools" => BrowserCommand::OpenDevTools,
        #[cfg(feature = "download-manager")]
        "toggle_downloads" => BrowserCommand::ToggleDownloads,
        #[cfg(feature = "download-manager")]
        "open_download" => BrowserCommand::OpenDownload {
            id: parsed.id.unwrap_or(0),
        },
        _ => return,
    };
    let _ = proxy.send_event(cmd);
}

fn normalize_url(input: &str, settings: &Settings) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return trimmed.to_string();
    }
    #[cfg(any(feature = "history", feature = "bookmarks", feature = "privacy-mode"))]
    if trimmed.starts_with("cryo://") {
        return trimmed.to_string();
    }
    if trimmed.contains(' ') || !trimmed.contains('.') {
        return settings.search_url(trimmed);
    }
    format!("https://{trimmed}")
}

fn open_path(path: &std::path::Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    std::process::Command::new("cmd")
        .args(["/C", "start", "", &path.display().to_string()])
        .spawn()?;
    #[cfg(target_os = "macos")]
    std::process::Command::new("open").arg(path).spawn()?;
    #[cfg(target_os = "linux")]
    std::process::Command::new("xdg-open").arg(path).spawn()?;
    Ok(())
}
