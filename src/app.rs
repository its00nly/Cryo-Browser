use std::cell::RefCell;
use std::rc::Rc;

use serde_json::json;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::window::{Window, WindowBuilder};
use wry::http::Request;
use wry::{Rect, WebView, WebViewBuilder};

use crate::bookmarks::BookmarkStore;
use crate::chrome;
use crate::homepage;
use crate::pages_bookmarks::bookmarks_page;
use crate::settings::{Settings, Theme};

struct Tab {
    id: u64,
    webview: WebView,
    url: String,
    title: String,
}

struct AppState {
    window: Window,
    chrome: Option<WebView>,
    tabs: Vec<Tab>,
    active_id: u64,
    next_id: u64,
    settings: Settings,
    theme: Theme,
    bookmarks: BookmarkStore,
    panel: Option<String>,
}

type SharedState = Rc<RefCell<AppState>>;

pub fn run() {
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Cryo Browser")
        .with_inner_size(LogicalSize::new(1200u32, 800u32))
        .build(&event_loop)
        .expect("failed to create window");

    let settings = Settings::load();
    let theme = settings.theme.clone();

    let state: SharedState = Rc::new(RefCell::new(AppState {
        window,
        chrome: None,
        tabs: Vec::new(),
        active_id: 0,
        next_id: 1,
        settings,
        theme,
        bookmarks: BookmarkStore::load(),
        panel: None,
    }));

    let chrome_html = chrome::html(&state.borrow().theme);
    let ipc_shared = state.clone();
    let chrome_webview = {
        let st = state.borrow();
        WebViewBuilder::new()
            .with_html(chrome_html)
            .with_ipc_handler(move |req: Request<String>| {
                handle_ipc(&ipc_shared, req.body());
            })
            .with_bounds(Rect {
                position: LogicalPosition::new(0, 0).into(),
                size: LogicalSize::new(1200u32, chrome::BASE_HEIGHT).into(),
            })
            .build_as_child(&st.window)
            .expect("failed to build chrome webview")
    };
    state.borrow_mut().chrome = Some(chrome_webview);

    spawn_tab(&state, None);

    relayout(&mut state.borrow_mut());
    push_render(&state.borrow());

    event_loop.run(move |event, _target, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                state.borrow().settings.save();
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                relayout(&mut state.borrow_mut());
            }
            _ => {}
        }
    });
}

fn active_tab(st: &AppState) -> Option<&Tab> {
    st.tabs.iter().find(|t| t.id == st.active_id)
}

fn chrome_height(st: &AppState) -> u32 {
    let mut h = chrome::BASE_HEIGHT;
    if st.panel.is_some() {
        h += chrome::PANEL_HEIGHT;
    }
    h
}

fn relayout(st: &mut AppState) {
    let size = st
        .window
        .inner_size()
        .to_logical::<u32>(st.window.scale_factor());
    let ch = chrome_height(st);
    if let Some(chrome) = &st.chrome {
        let _ = chrome.set_bounds(Rect {
            position: LogicalPosition::new(0, 0).into(),
            size: LogicalSize::new(size.width, ch).into(),
        });
    }
    let content_h = size.height.saturating_sub(ch);
    for tab in &st.tabs {
        if tab.id == st.active_id {
            let _ = tab.webview.set_bounds(Rect {
                position: LogicalPosition::new(0, ch).into(),
                size: LogicalSize::new(size.width, content_h).into(),
            });
            let _ = tab.webview.set_visible(true);
        } else {
            let _ = tab.webview.set_visible(false);
        }
    }
}

fn push_render(st: &AppState) {
    let Some(chrome) = &st.chrome else { return };
    let tabs_json: Vec<_> = st
        .tabs
        .iter()
        .map(|t| json!({ "id": t.id, "title": t.title, "url": t.url }))
        .collect();
    let bookmarked = active_tab(st)
        .map(|t| st.bookmarks.is_bookmarked(&t.url))
        .unwrap_or(false);
    let bookmarks_list: Vec<_> = st
        .bookmarks
        .items
        .iter()
        .map(|b| json!({ "title": b.title, "url": b.url }))
        .collect();
    let payload = json!({
        "tabs": tabs_json,
        "activeId": st.active_id,
        "bookmarked": bookmarked,
        "panel": st.panel,
        "bookmarksList": bookmarks_list,
    });
    let _ = chrome.evaluate_script(&format!("window.__cryoRender({payload})"));
}

fn build_content_webview(shared: SharedState, window: &Window, id: u64) -> WebView {
    let ipc_shared = shared.clone();
    let title_shared = shared.clone();

    WebViewBuilder::new()
        .with_visible(false)
        .with_ipc_handler(move |req: Request<String>| {
            handle_ipc(&ipc_shared, req.body());
        })
        .with_document_title_changed_handler(move |title: String| {
            update_tab_title(&title_shared, id, &title);
        })
        .build_as_child(window)
        .expect("failed to build content webview")
}

fn spawn_tab(shared: &SharedState, initial_url: Option<String>) -> u64 {
    let id = {
        let mut st = shared.borrow_mut();
        let id = st.next_id;
        st.next_id += 1;
        id
    };
    let webview = {
        let st = shared.borrow();
        build_content_webview(shared.clone(), &st.window, id)
    };
    let display_url = if let Some(u) = &initial_url {
        let _ = webview.load_url(u);
        u.clone()
    } else {
        let html = homepage::html(&shared.borrow().theme);
        let _ = webview.load_html(&html);
        homepage::HOME_URL.to_string()
    };
    {
        let mut st = shared.borrow_mut();
        st.tabs.push(Tab {
            id,
            webview,
            url: display_url,
            title: "New Tab".into(),
        });
        st.active_id = id;
    }
    relayout(&mut shared.borrow_mut());
    push_render(&shared.borrow());
    id
}

fn close_tab(shared: &SharedState, id: u64) {
    let should_exit;
    {
        let mut st = shared.borrow_mut();
        if let Some(pos) = st.tabs.iter().position(|t| t.id == id) {
            st.tabs.remove(pos);
            if st.tabs.is_empty() {
                st.active_id = 0;
            } else if st.active_id == id {
                let new_index = pos.min(st.tabs.len() - 1);
                st.active_id = st.tabs[new_index].id;
            }
        }
        should_exit = st.tabs.is_empty();
        if should_exit {
            st.settings.save();
        }
    }
    if should_exit {
        std::process::exit(0);
    }
    relayout(&mut shared.borrow_mut());
    push_render(&shared.borrow());
}

fn switch_tab(shared: &SharedState, id: u64) {
    {
        let mut st = shared.borrow_mut();
        if st.tabs.iter().any(|t| t.id == id) {
            st.active_id = id;
        }
    }
    relayout(&mut shared.borrow_mut());
    push_render(&shared.borrow());
}

fn update_tab_title(shared: &SharedState, id: u64, title: &str) {
    {
        let mut st = shared.borrow_mut();
        let current_url = st.tabs.iter().find(|t| t.id == id).and_then(|t| t.webview.url().ok());
        if let Some(tab) = st.tabs.iter_mut().find(|t| t.id == id) {
            if !title.is_empty() {
                tab.title = title.to_string();
            }
            if let Some(url_now) = current_url {
                if !url_now.is_empty() && url_now != "about:blank" {
                    tab.url = url_now;
                }
            }
        }
    }
    push_render(&shared.borrow());
}

fn navigate_active(shared: &SharedState, input: &str) {
    let input = input.trim();
    if input.is_empty() {
        return;
    }
    if cfg!(feature = "bookmarks") && input == "cryo://bookmarks" {
        let st = shared.borrow();
        if let Some(tab) = active_tab(&st) {
            let html = bookmarks_page(&st.theme, &st.bookmarks);
            let _ = tab.webview.load_html(&html);
        }
        return;
    }
    let target = normalize_url(input);
    let st = shared.borrow();
    if let Some(tab) = active_tab(&st) {
        let _ = tab.webview.load_url(&target);
    }
}

fn normalize_url(input: &str) -> String {
    if input.starts_with("http://") || input.starts_with("https://") {
        return input.to_string();
    }
    let looks_like_domain = !input.contains(' ') && input.contains('.') && !input.contains("..");
    if looks_like_domain {
        format!("https://{input}")
    } else {
        format!("https://duckduckgo.com/?q={}", urlencode(input))
    }
}

fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn handle_ipc(shared: &SharedState, body: &str) {
    let msg: serde_json::Value = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(_) => return,
    };
    let action = msg.get("action").and_then(|v| v.as_str()).unwrap_or("");
    match action {
        "new_tab" => {
            spawn_tab(shared, None);
        }
        "close_tab" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_u64()) {
                close_tab(shared, id);
            }
        }
        "close_current_tab" => {
            let id = shared.borrow().active_id;
            close_tab(shared, id);
        }
        "switch_tab" => {
            if let Some(id) = msg.get("id").and_then(|v| v.as_u64()) {
                switch_tab(shared, id);
            }
        }
        "navigate" => {
            if let Some(url) = msg.get("url").and_then(|v| v.as_str()) {
                navigate_active(shared, url);
            }
        }
        "back" => {
            let st = shared.borrow();
            if let Some(t) = active_tab(&st) {
                let _ = t.webview.evaluate_script("history.back()");
            }
        }
        "forward" => {
            let st = shared.borrow();
            if let Some(t) = active_tab(&st) {
                let _ = t.webview.evaluate_script("history.forward()");
            }
        }
        "reload" => {
            let st = shared.borrow();
            if let Some(t) = active_tab(&st) {
                let _ = t.webview.evaluate_script("location.reload()");
            }
        }
        "toggle_bookmark" => {
            if cfg!(feature = "bookmarks") {
                toggle_bookmark(shared);
            }
        }
        "open_bookmark" => {
            if cfg!(feature = "bookmarks") {
                if let Some(url) = msg.get("url").and_then(|v| v.as_str()) {
                    navigate_active(shared, url);
                }
            }
        }
        "delete_bookmark" => {
            if cfg!(feature = "bookmarks") {
                if let Some(url) = msg.get("url").and_then(|v| v.as_str()) {
                    shared.borrow_mut().bookmarks.remove(url);
                    push_render(&shared.borrow());
                }
            }
        }
        "toggle_bookmarks_panel" => {
            if cfg!(feature = "bookmarks") {
                toggle_panel(shared, "bookmarks");
            }
        }
        _ => {}
    }
}

fn toggle_panel(shared: &SharedState, name: &str) {
    {
        let mut st = shared.borrow_mut();
        st.panel = if st.panel.as_deref() == Some(name) {
            None
        } else {
            Some(name.to_string())
        };
    }
    relayout(&mut shared.borrow_mut());
    push_render(&shared.borrow());
}

fn toggle_bookmark(shared: &SharedState) {
    let entry = {
        let st = shared.borrow();
        active_tab(&st).map(|t| (t.title.clone(), t.url.clone()))
    };
    if let Some((title, url)) = entry {
        if !url.starts_with("cryo://") {
            shared.borrow_mut().bookmarks.toggle(&title, &url);
        }
    }
    push_render(&shared.borrow());
}
