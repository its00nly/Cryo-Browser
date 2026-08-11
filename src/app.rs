use std::cell::RefCell;
use std::rc::Rc;

use serde_json::json;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::window::{Window, WindowBuilder};
use wry::http::Request;
use wry::{Rect, WebView, WebViewBuilder};

use crate::chrome;
use crate::homepage;
use crate::scripts::{FIND_SCRIPT, FIND_STEP_SCRIPT};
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
    find_open: bool,
    find_count: usize,
    find_index: i64,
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
        find_open: false,
        find_count: 0,
        find_index: -1,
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

fn relayout(st: &mut AppState) {
    let size = st
        .window
        .inner_size()
        .to_logical::<u32>(st.window.scale_factor());
    let ch = chrome::BASE_HEIGHT;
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
    let payload = json!({
        "tabs": tabs_json,
        "activeId": st.active_id,
        "findOpen": st.find_open,
        "findCount": st.find_count,
        "findIndex": st.find_index,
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
        "toggle_find" => {
            if cfg!(feature = "find-in-page") {
                toggle_find(shared);
            }
        }
        "find_query" => {
            if cfg!(feature = "find-in-page") {
                if let Some(q) = msg.get("q").and_then(|v| v.as_str()) {
                    run_find(shared, q);
                }
            }
        }
        "find_step" => {
            if cfg!(feature = "find-in-page") {
                let delta = msg.get("delta").and_then(|v| v.as_i64()).unwrap_or(1);
                step_find(shared, delta);
            }
        }
        "report_find_result" => {
            if cfg!(feature = "find-in-page") {
                let count = msg.get("count").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let index = msg.get("index").and_then(|v| v.as_i64()).unwrap_or(-1);
                let mut st = shared.borrow_mut();
                st.find_count = count;
                st.find_index = index;
                drop(st);
                push_render(&shared.borrow());
            }
        }
        _ => {}
    }
}

fn toggle_find(shared: &SharedState) {
    let now_open;
    {
        let mut st = shared.borrow_mut();
        st.find_open = !st.find_open;
        now_open = st.find_open;
        if !now_open {
            st.find_count = 0;
            st.find_index = -1;
        }
    }
    if !now_open {
        run_find(shared, "");
    }
    push_render(&shared.borrow());
    if now_open {
        if let Some(chrome) = &shared.borrow().chrome {
            let _ = chrome.evaluate_script("window.__cryoFocusFind && window.__cryoFocusFind()");
        }
    }
}

fn run_find(shared: &SharedState, query: &str) {
    let st = shared.borrow();
    if let Some(tab) = active_tab(&st) {
        let escaped = query.replace('\\', "\\\\").replace('"', "\\\"");
        let script = FIND_SCRIPT.replace("__QUERY__", &escaped);
        let _ = tab.webview.evaluate_script(&script);
    }
}

fn step_find(shared: &SharedState, delta: i64) {
    let st = shared.borrow();
    if let Some(tab) = active_tab(&st) {
        let script = FIND_STEP_SCRIPT.replace("__DELTA__", &delta.to_string());
        let _ = tab.webview.evaluate_script(&script);
    }
}
