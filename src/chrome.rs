use crate::settings::Theme;

pub const BASE_HEIGHT: u32 = 76;

/// Returns the full chrome UI document (tab strip, address bar, toolbar).
/// State is pushed in from Rust via `window.__cryoRender(json)` after every
/// mutation. Feature branches append their own buttons/panels/CSS to this
/// file without touching the core render/dispatch plumbing below.
pub fn html(theme: &Theme) -> String {
    format!(
        r#"<!DOCTYPE html>
<html data-theme="{theme_name}">
<head>
<meta charset="utf-8">
<style>
{css}
</style>
</head>
<body>
  <div id="tabstrip" class="tabstrip"></div>
  <div class="toolbar">
    <button id="btn-back" class="nav-btn" title="Back">&#8592;</button>
    <button id="btn-forward" class="nav-btn" title="Forward">&#8594;</button>
    <button id="btn-reload" class="nav-btn" title="Reload">&#8635;</button>
    <div class="address-wrap">
      <input id="address-bar" autocomplete="off" spellcheck="false" placeholder="Search or enter a URL">
    </div>
    <button id="btn-find" class="nav-btn" title="Find in page">&#128269;</button>
    <button id="btn-new-tab" class="nav-btn" title="New tab">+</button>
  </div>
  <div id="findbar" class="findbar hidden">
    <input id="find-input" autocomplete="off" spellcheck="false" placeholder="Find in page">
    <span id="find-count" class="find-count">0/0</span>
    <button id="find-prev" class="nav-btn" title="Previous">&#8593;</button>
    <button id="find-next" class="nav-btn" title="Next">&#8595;</button>
    <button id="find-close" class="nav-btn" title="Close">&#10005;</button>
  </div>

<script>
{js}
</script>
</body>
</html>"#,
        theme_name = theme.name,
        css = css(theme),
        js = js(),
    )
}

pub fn css(theme: &Theme) -> String {
    format!(
        r#"
* {{ box-sizing: border-box; }}
html, body {{ margin: 0; padding: 0; overflow: hidden; font-family: 'Segoe UI', Arial, sans-serif; }}
body {{ background: {bg}; color: {text}; user-select: none; }}
.tabstrip {{ display: flex; height: 34px; align-items: flex-end; padding: 4px 4px 0 4px; gap: 2px; overflow-x: auto; }}
.tab {{ display: flex; align-items: center; gap: 6px; max-width: 180px; min-width: 90px; padding: 6px 8px; background: {panel}; color: {muted}; border-radius: 6px 6px 0 0; cursor: pointer; font-size: 12px; white-space: nowrap; }}
.tab.active {{ background: {bg}; color: {text}; border-bottom: 2px solid {accent}; }}
.tab .title {{ overflow: hidden; text-overflow: ellipsis; flex: 1; }}
.tab .close {{ opacity: 0.6; padding: 0 2px; border-radius: 3px; }}
.tab .close:hover {{ opacity: 1; background: rgba(255,255,255,0.15); }}
.toolbar {{ display: flex; align-items: center; gap: 4px; padding: 6px 8px; height: 42px; }}
.nav-btn {{ background: {panel}; border: 1px solid {border}; color: {text}; border-radius: 5px; width: 30px; height: 28px; cursor: pointer; font-size: 14px; flex-shrink: 0; }}
.nav-btn:hover {{ background: {accent}; }}
.nav-btn.active {{ background: {accent}; color: white; }}
.address-wrap {{ position: relative; flex: 1; }}
#address-bar {{ width: 100%; background: {panel}; border: 1px solid {border}; color: {text}; padding: 6px 10px; border-radius: 14px; font-size: 13px; outline: none; }}
#address-bar:focus {{ border-color: {accent}; }}
.hidden {{ display: none; }}
.findbar {{ display: flex; align-items: center; gap: 6px; padding: 6px 8px; border-top: 1px solid {border}; }}
.findbar #find-input {{ flex: 1; background: {panel}; border: 1px solid {border}; color: {text}; padding: 6px 10px; border-radius: 8px; font-size: 12px; outline: none; }}
.find-count {{ font-size: 11px; color: {muted}; min-width: 44px; text-align: center; }}
"#,
        bg = theme.background,
        panel = theme.panel,
        border = theme.border,
        text = theme.text,
        muted = theme.muted,
        accent = theme.accent,
    )
}

fn js() -> &'static str {
    r#"
let state = { tabs: [], activeId: null };

function post(obj) { window.ipc.postMessage(JSON.stringify(obj)); }

function el(tag, cls, html) { const e = document.createElement(tag); if (cls) e.className = cls; if (html !== undefined) e.innerHTML = html; return e; }

function escapeHtml(s) { const d = document.createElement('div'); d.innerText = s; return d.innerHTML; }

function renderTabs() {
  const strip = document.getElementById('tabstrip');
  strip.innerHTML = '';
  for (const t of state.tabs) {
    const tab = el('div', 'tab' + (t.id === state.activeId ? ' active' : ''));
    tab.dataset.id = t.id;
    const title = el('span', 'title', escapeHtml(t.title || 'New Tab'));
    tab.appendChild(title);
    const close = el('span', 'close', '&#10005;');
    close.onclick = (e) => { e.stopPropagation(); post({action:'close_tab', id: t.id}); };
    tab.appendChild(close);
    tab.onclick = () => post({action:'switch_tab', id: t.id});
    strip.appendChild(tab);
  }
}

function renderToolbar() {
  const bar = document.getElementById('address-bar');
  const active = state.tabs.find(t => t.id === state.activeId);
  if (active && document.activeElement !== bar) bar.value = active.url === 'cryo://home' ? '' : active.url;
}

window.__cryoRender = function(json) {
  state = Object.assign(state, json);
  renderTabs();
  renderToolbar();
  const bar = document.getElementById('findbar');
  if (bar) {
    bar.classList.toggle('hidden', !state.findOpen);
    if (state.findOpen) {
      document.getElementById('find-count').textContent =
        (state.findCount ? state.findIndex + 1 : 0) + '/' + (state.findCount || 0);
    }
  }
};

document.getElementById('btn-back').onclick = () => post({action:'back'});
document.getElementById('btn-forward').onclick = () => post({action:'forward'});
document.getElementById('btn-reload').onclick = () => post({action:'reload'});
document.getElementById('btn-new-tab').onclick = () => post({action:'new_tab'});
document.getElementById('btn-find').onclick = () => post({action:'toggle_find'});
document.getElementById('find-close').onclick = () => post({action:'toggle_find'});
document.getElementById('find-prev').onclick = () => post({action:'find_step', delta: -1});
document.getElementById('find-next').onclick = () => post({action:'find_step', delta: 1});
const findInput = document.getElementById('find-input');
findInput.addEventListener('input', () => post({action:'find_query', q: findInput.value}));
findInput.addEventListener('keydown', (e) => {
  if (e.key === 'Enter') post({action:'find_step', delta: e.shiftKey ? -1 : 1});
  if (e.key === 'Escape') post({action:'toggle_find'});
});
window.__cryoFocusFind = function() { findInput.focus(); findInput.select(); };

const addressBar = document.getElementById('address-bar');
addressBar.addEventListener('keydown', (e) => {
  if (e.key === 'Enter') { post({action:'navigate', url: addressBar.value}); }
  if (e.key === 'Escape') { addressBar.blur(); }
});
addressBar.addEventListener('focus', () => addressBar.select());

window.__cryoFocusAddress = function() { addressBar.focus(); addressBar.select(); };
"#
}
