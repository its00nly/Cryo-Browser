use crate::settings::Theme;

pub const BASE_HEIGHT: u32 = 76;
pub const PANEL_HEIGHT: u32 = 240;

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
    <button id="btn-star" class="nav-btn" title="Bookmark this page">&#9734;</button>
    <button id="btn-bookmarks" class="nav-btn" title="Bookmarks">&#9776;</button>
    <button id="btn-new-tab" class="nav-btn" title="New tab">+</button>
  </div>
  <div id="panel" class="panel hidden"></div>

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
.panel {{ padding: 8px; overflow-y: auto; border-top: 1px solid {border}; }}
.panel-item {{ display: flex; align-items: center; gap: 8px; padding: 6px; border-radius: 6px; font-size: 12px; cursor: pointer; }}
.panel-item:hover {{ background: {panel}; }}
.panel-item .meta {{ flex: 1; overflow: hidden; text-overflow: ellipsis; }}
.panel-item .del {{ opacity: 0.6; }}
.panel-item .del:hover {{ opacity: 1; color: #ff6666; }}
.panel-empty {{ color: {muted}; font-size: 12px; padding: 12px; text-align: center; }}
.panel-title {{ font-size: 11px; color: {muted}; text-transform: uppercase; margin-bottom: 6px; }}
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
let state = { tabs: [], activeId: null, bookmarked: false, panel: null, bookmarksList: [] };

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

function renderPanel() {
  const panelEl = document.getElementById('panel');
  if (!panelEl) return;
  if (!state.panel) { panelEl.classList.add('hidden'); panelEl.innerHTML = ''; return; }
  panelEl.classList.remove('hidden');
  if (state.panel === 'bookmarks') {
    let html = '<div class="panel-title">Bookmarks</div>';
    if (!state.bookmarksList.length) html += '<div class="panel-empty">No bookmarks yet</div>';
    for (const b of state.bookmarksList) {
      html += `<div class="panel-item" data-url="${encodeURIComponent(b.url)}"><span class="meta">${escapeHtml(b.title || b.url)}</span><span class="del" data-del="${encodeURIComponent(b.url)}">&#10005;</span></div>`;
    }
    panelEl.innerHTML = html;
    panelEl.querySelectorAll('.panel-item').forEach(item => {
      item.onclick = (e) => {
        if (e.target.dataset.del !== undefined) { post({action:'delete_bookmark', url: decodeURIComponent(e.target.dataset.del)}); return; }
        post({action:'open_bookmark', url: decodeURIComponent(item.dataset.url)});
      };
    });
  }
}

window.__cryoRender = function(json) {
  state = Object.assign(state, json);
  renderTabs();
  renderToolbar();
  const starBtn = document.getElementById('btn-star');
  if (starBtn) starBtn.classList.toggle('active', !!state.bookmarked);
  renderPanel();
};

document.getElementById('btn-back').onclick = () => post({action:'back'});
document.getElementById('btn-forward').onclick = () => post({action:'forward'});
document.getElementById('btn-reload').onclick = () => post({action:'reload'});
document.getElementById('btn-new-tab').onclick = () => post({action:'new_tab'});
document.getElementById('btn-star').onclick = () => post({action:'toggle_bookmark'});
document.getElementById('btn-bookmarks').onclick = () => post({action:'toggle_bookmarks_panel'});

const addressBar = document.getElementById('address-bar');
addressBar.addEventListener('keydown', (e) => {
  if (e.key === 'Enter') { post({action:'navigate', url: addressBar.value}); }
  if (e.key === 'Escape') { addressBar.blur(); }
});
addressBar.addEventListener('focus', () => addressBar.select());

window.__cryoFocusAddress = function() { addressBar.focus(); addressBar.select(); };
"#
}
