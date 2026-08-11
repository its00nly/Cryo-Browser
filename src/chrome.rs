//! Browser chrome UI (sections gated by Cargo features).

use crate::settings::{Settings, ThemeVars};

pub fn chrome_height(settings: &Settings, find_visible: bool, downloads_visible: bool) -> f64 {
    let mut h = 78.0;
    #[cfg(feature = "bookmarks")]
    if settings.show_bookmarks_bar {
        h += 30.0;
    }
    #[cfg(feature = "find-in-page")]
    if find_visible {
        h += 36.0;
    }
    #[cfg(feature = "download-manager")]
    if downloads_visible {
        h += 100.0;
    }
    h
}

pub fn chrome_html(theme: &dyn ThemeVars) -> String {
    format!(
        r##"<!DOCTYPE html><html><head><meta charset="utf-8"><style>
:root{{--bg:{bg};--surface:{surface};--surface2:{surface2};--text:{text};--muted:{muted};
--border:{border};--accent:{accent};--tab-bg:{tab_bg};--tab-active:{tab_active};
--input-bg:{input_bg};--private:{private}}}
*{{box-sizing:border-box;margin:0;padding:0}}
html,body{{height:100%;background:var(--bg);color:var(--text);font-family:Arial,sans-serif;user-select:none;overflow:hidden}}
#root{{display:flex;flex-direction:column;height:100%}}
#tabs{{display:flex;gap:2px;padding:4px 6px 0;background:var(--surface);min-height:32px;overflow-x:auto}}
.tab{{display:flex;align-items:center;gap:6px;max-width:180px;min-width:80px;padding:6px 8px 6px 10px;
background:var(--tab-bg);color:var(--muted);border-top-left-radius:4px;border-top-right-radius:4px;cursor:pointer;font-size:12px}}
.tab.selected{{background:var(--tab-active);color:var(--text);border-bottom:2px solid var(--accent)}}
.tab.private{{background:var(--private)}}
.tab .title{{flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}}
{tab_extra_css}
#toolbar{{display:flex;align-items:center;gap:5px;padding:6px 8px;background:var(--bg);border-bottom:1px solid var(--border)}}
button{{background:var(--surface2);border:1px solid var(--border);border-radius:4px;color:var(--text);
min-width:30px;height:28px;cursor:pointer;font-size:13px;flex-shrink:0;padding:0 6px}}
button:hover{{background:var(--border)}}
button.active{{border-color:var(--accent);color:var(--accent)}}
#address-wrap{{flex:1;position:relative}}
#address{{width:100%;height:28px;background:var(--input-bg);border:1px solid var(--border);border-radius:4px;padding:0 8px;color:var(--text);font-size:13px;outline:none}}
{extra_css}
</style></head><body>
<div id="root"><div id="tabs"></div>{bookmarks_html}<div id="toolbar">
<button id="back">&lt;</button><button id="forward">&gt;</button><button id="refresh">⟳</button>
<div id="address-wrap"><input id="address" placeholder="Enter URL or search..." spellcheck="false" autocomplete="off"/>{suggestions_html}</div>
{toolbar_extra}
<button id="newtab">+</button>{close_btn}
</div>{find_html}{downloads_html}</div>
<script>
const tabsEl=document.getElementById('tabs'),address=document.getElementById('address');
function send(cmd,payload){{const msg=JSON.stringify({{cmd,...payload||{{}}}});
if(window.ipc&&window.ipc.postMessage)window.ipc.postMessage(msg);
else if(window.chrome&&window.chrome.webview)window.chrome.webview.postMessage(msg);}}
function renderTabs(state){{
tabsEl.innerHTML='';(state.tabs||[]).forEach((t,i)=>{{
const el=document.createElement('div');
el.className='tab'+(i===state.active?' selected':'')+(t.private?' private':'');
{tab_render_extra}
const span=document.createElement('span');span.className='title';
span.textContent=(t.private?'⛉ ':'')+(t.title||'New Tab');el.appendChild(span);
{tab_close_js}
el.onclick=()=>send('select_tab',{{index:i}});
el.onauxclick=e=>{{if(e.button===1){{e.preventDefault();send('close_tab',{{index:i}});}}}};
tabsEl.appendChild(el);}});
if(typeof state.url==='string'&&document.activeElement!==address)address.value=state.url;
{state_extra_js}
}}
{extra_js}
document.getElementById('back').onclick=()=>send('back');
document.getElementById('forward').onclick=()=>send('forward');
document.getElementById('refresh').onclick=()=>send('refresh');
document.getElementById('newtab').onclick=()=>send('new_tab');
{toolbar_js}
{shortcut_js}
window.__cryo_setState=renderTabs;
window.__cryo_focusAddress=()=>{{address.focus();address.select();}};
{find_helpers}
window.__cryo_setState({{tabs:[{{title:'New Tab'}}],active:0,url:''}});
</script></body></html>"##,
        bg = theme.bg(),
        surface = theme.surface(),
        surface2 = theme.surface2(),
        text = theme.text(),
        muted = theme.muted(),
        border = theme.border(),
        accent = theme.accent(),
        tab_bg = theme.tab_bg(),
        tab_active = theme.tab_active(),
        input_bg = theme.input_bg(),
        private = theme.private_color(),
        tab_extra_css = tab_extra_css(),
        extra_css = extra_css(),
        bookmarks_html = bookmarks_html(),
        suggestions_html = suggestions_html(),
        toolbar_extra = toolbar_extra(),
        close_btn = close_btn(),
        find_html = find_html(),
        downloads_html = downloads_html(),
        tab_render_extra = tab_render_extra(),
        tab_close_js = tab_close_js(),
        state_extra_js = state_extra_js(),
        extra_js = extra_js(),
        toolbar_js = toolbar_js(),
        shortcut_js = shortcut_js(),
        find_helpers = find_helpers(),
    )
}

fn tab_extra_css() -> &'static str {
    #[cfg(feature = "tab-ux")]
    {
        ".tab .spinner{width:10px;height:10px;border:2px solid var(--muted);border-top-color:var(--accent);border-radius:50%;animation:spin .8s linear infinite;flex-shrink:0}@keyframes spin{to{transform:rotate(360deg)}}.tab .close{width:16px;height:16px;border:none;background:transparent;color:var(--muted);cursor:pointer;font-size:14px;flex-shrink:0}.tab .close:hover{background:rgba(255,255,255,.1)}"
    }
    #[cfg(not(feature = "tab-ux"))]
    {
        ""
    }
}

fn extra_css() -> &'static str {
    let mut css = String::new();
    #[cfg(feature = "history")]
    {
        css.push_str("#suggestions{display:none;position:absolute;top:100%;left:0;right:0;background:var(--surface2);border:1px solid var(--border);border-radius:4px;margin-top:2px;max-height:200px;overflow-y:auto;z-index:100}#suggestions.visible{display:block}.suggestion{padding:8px 10px;cursor:pointer;font-size:12px;border-bottom:1px solid var(--border)}.suggestion:hover{background:var(--surface)}.suggestion .s-url{color:var(--muted);font-size:11px}");
    }
    #[cfg(feature = "bookmarks")]
    {
        css.push_str("#bookmarks{display:none;align-items:center;gap:4px;padding:4px 8px;background:var(--surface);border-bottom:1px solid var(--border);overflow-x:auto;min-height:28px}#bookmarks.visible{display:flex}#bookmarks a{color:var(--text);text-decoration:none;font-size:12px;padding:3px 10px;border-radius:12px;background:var(--surface2);white-space:nowrap}");
    }
    #[cfg(feature = "find-in-page")]
    {
        css.push_str("#find-bar{display:none;align-items:center;gap:6px;padding:4px 8px;background:var(--surface);border-bottom:1px solid var(--border)}#find-bar.visible{display:flex}#find-input{flex:1;height:26px;background:var(--input-bg);border:1px solid var(--border);border-radius:4px;padding:0 8px;color:var(--text);font-size:12px}#find-count{font-size:11px;color:var(--muted)}");
    }
    #[cfg(feature = "download-manager")]
    {
        css.push_str("#downloads-panel{display:none;max-height:96px;overflow-y:auto;padding:6px 8px;background:var(--surface);border-bottom:1px solid var(--border);font-size:12px}#downloads-panel.visible{display:block}.dl-item{display:flex;align-items:center;gap:8px;padding:4px 0;border-bottom:1px solid var(--border)}.dl-item .name{flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.dl-item .status{color:var(--muted);font-size:11px}");
    }
    Box::leak(css.into_boxed_str())
}

fn bookmarks_html() -> &'static str {
    #[cfg(feature = "bookmarks")]
    {
        r#"<div id="bookmarks"></div>"#
    }
    #[cfg(not(feature = "bookmarks"))]
    {
        ""
    }
}

fn suggestions_html() -> &'static str {
    #[cfg(feature = "history")]
    {
        r#"<div id="suggestions"></div>"#
    }
    #[cfg(not(feature = "history"))]
    {
        ""
    }
}

fn toolbar_extra() -> &'static str {
    let mut html = String::new();
    #[cfg(feature = "bookmarks")]
    {
        html.push_str(r#"<button id="star" title="Bookmark">☆</button>"#);
    }
    #[cfg(feature = "history")]
    {
        html.push_str(r#"<button id="history" title="History">⌚</button>"#);
    }
    html.push_str(r#"<button id="split">◧</button>"#);
    #[cfg(feature = "download-manager")]
    {
        html.push_str(r#"<button id="downloads" title="Downloads">↓</button>"#);
    }
    #[cfg(feature = "devtools")]
    {
        html.push_str(r#"<button id="devtools" title="DevTools">Dev</button>"#);
    }
    #[cfg(feature = "privacy-mode")]
    {
        html.push_str(r#"<button id="private" title="Private tab">⛉</button>"#);
    }
    if html.is_empty() {
        ""
    } else {
        Box::leak(html.into_boxed_str())
    }
}

fn close_btn() -> &'static str {
    #[cfg(feature = "tab-ux")]
    {
        ""
    }
    #[cfg(not(feature = "tab-ux"))]
    {
        r#"<button id="closetab">X</button>"#
    }
}

fn find_html() -> &'static str {
    #[cfg(feature = "find-in-page")]
    {
        r#"<div id="find-bar"><input id="find-input" placeholder="Find in page..."/><span id="find-count"></span><button id="find-prev">↑</button><button id="find-next">↓</button><button id="find-close">×</button></div>"#
    }
    #[cfg(not(feature = "find-in-page"))]
    {
        ""
    }
}

fn downloads_html() -> &'static str {
    #[cfg(feature = "download-manager")]
    {
        r#"<div id="downloads-panel"></div>"#
    }
    #[cfg(not(feature = "download-manager"))]
    {
        ""
    }
}

fn tab_render_extra() -> &'static str {
    #[cfg(feature = "tab-ux")]
    {
        "if(t.loading){const sp=document.createElement('div');sp.className='spinner';el.appendChild(sp);}"
    }
    #[cfg(not(feature = "tab-ux"))]
    {
        ""
    }
}

fn tab_close_js() -> &'static str {
    #[cfg(feature = "tab-ux")]
    {
        "const close=document.createElement('button');close.className='close';close.textContent='×';close.onclick=e=>{e.stopPropagation();send('close_tab',{index:i});};el.appendChild(close);"
    }
    #[cfg(not(feature = "tab-ux"))]
    {
        ""
    }
}

fn state_extra_js() -> &'static str {
    let mut js = String::new();
    #[cfg(feature = "bookmarks")]
    {
        js.push_str("const starBtn=document.getElementById('star');if(starBtn){starBtn.textContent=state.bookmarked?'★':'☆';starBtn.classList.toggle('active',!!state.bookmarked);}const bookmarksEl=document.getElementById('bookmarks');if(bookmarksEl&&state.show_bookmarks_bar){bookmarksEl.classList.add('visible');bookmarksEl.innerHTML='';(state.bookmarks||[]).forEach(b=>{const a=document.createElement('a');a.href='#';a.textContent=b.title;a.onclick=e=>{e.preventDefault();send('navigate',{url:b.url});};bookmarksEl.appendChild(a);});}else if(bookmarksEl){bookmarksEl.classList.remove('visible');}");
    }
    #[cfg(feature = "find-in-page")]
    {
        js.push_str("const findBar=document.getElementById('find-bar');if(findBar&&state.find_visible!==undefined)findBar.classList.toggle('visible',state.find_visible);");
    }
    #[cfg(feature = "download-manager")]
    {
        js.push_str("const dlPanel=document.getElementById('downloads-panel');if(dlPanel&&state.downloads_visible!==undefined)dlPanel.classList.toggle('visible',state.downloads_visible);if(state.downloads)renderDownloads(state.downloads);");
    }
    #[cfg(feature = "history")]
    {
        js.push_str("if(state.suggestions)renderSuggestions(state.suggestions);");
    }
    if js.is_empty() {
        ""
    } else {
        Box::leak(js.into_boxed_str())
    }
}

fn extra_js() -> &'static str {
    let mut js = String::new();
    #[cfg(feature = "history")]
    {
        js.push_str("const suggestionsEl=document.getElementById('suggestions');function renderSuggestions(items){suggestionsEl.innerHTML='';if(!items||!items.length){suggestionsEl.classList.remove('visible');return;}items.forEach(([title,url])=>{const el=document.createElement('div');el.className='suggestion';el.innerHTML=title+'<div class=\\'s-url\\'>'+url+'</div>';el.onclick=()=>{send('navigate',{url});suggestionsEl.classList.remove('visible');};suggestionsEl.appendChild(el);});suggestionsEl.classList.add('visible');}let suggestTimer=null;address.addEventListener('input',()=>{clearTimeout(suggestTimer);suggestTimer=setTimeout(()=>send('suggest',{query:address.value}),120);});address.addEventListener('focus',()=>{if(address.value)send('suggest',{query:address.value});});");
    }
    #[cfg(feature = "download-manager")]
    {
        js.push_str("function renderDownloads(items){const dlPanel=document.getElementById('downloads-panel');if(!dlPanel)return;dlPanel.innerHTML='';if(!items||!items.length){dlPanel.innerHTML='<div style=color:var(--muted)>No downloads</div>';return;}items.forEach(d=>{const el=document.createElement('div');el.className='dl-item';el.innerHTML='<span class=name>'+d.filename+'</span><span class=status>'+d.status+'</span>';if(d.status==='complete'){const btn=document.createElement('button');btn.textContent='Open';btn.onclick=()=>send('open_download',{id:d.id});el.appendChild(btn);}dlPanel.appendChild(el);});}");
    }
    if js.is_empty() {
        ""
    } else {
        Box::leak(js.into_boxed_str())
    }
}

fn toolbar_js() -> &'static str {
    let mut js = String::from("document.getElementById('split').onclick=()=>send('split');");
    #[cfg(not(feature = "tab-ux"))]
    {
        js.push_str("document.getElementById('closetab').onclick=()=>send('close_tab');");
    }
    #[cfg(feature = "bookmarks")]
    {
        js.push_str("document.getElementById('star').onclick=()=>send('toggle_bookmark');");
    }
    #[cfg(feature = "history")]
    {
        js.push_str("document.getElementById('history').onclick=()=>send('navigate',{url:'cryo://history'});");
    }
    #[cfg(feature = "download-manager")]
    {
        js.push_str("document.getElementById('downloads').onclick=()=>send('toggle_downloads');");
    }
    #[cfg(feature = "devtools")]
    {
        js.push_str("document.getElementById('devtools').onclick=()=>send('devtools');");
    }
    #[cfg(feature = "privacy-mode")]
    {
        js.push_str("document.getElementById('private').onclick=()=>send('new_tab',{private:true});");
    }
    Box::leak(js.into_boxed_str())
}

fn shortcut_js() -> String {
    r#"address.addEventListener('keydown',e=>{if(e.key==='Enter'){send('navigate',{url:address.value});address.blur();}});
window.addEventListener('keydown',e=>{const mod=e.ctrlKey||e.metaKey;if(!mod)return;const k=e.key.toLowerCase();
if(k==='t'){e.preventDefault();send('new_tab');}else if(k==='w'){e.preventDefault();send('close_tab');}
else if(k==='r'){e.preventDefault();send('refresh');}else if(k==='l'){e.preventDefault();address.focus();address.select();"#
        .to_string()
        + feature_shortcut_js().as_str()
        + "});"
}

fn feature_shortcut_js() -> String {
    let mut js = String::new();
    #[cfg(feature = "find-in-page")]
    {
        js.push_str("else if(k==='f'){e.preventDefault();send('find_open');}");
    }
    #[cfg(feature = "bookmarks")]
    {
        js.push_str("else if(k==='d'){e.preventDefault();send('toggle_bookmark');}");
    }
    #[cfg(feature = "history")]
    {
        js.push_str("else if(k==='h'){e.preventDefault();send('navigate',{url:'cryo://history'});");
    }
    #[cfg(feature = "global-shortcuts")]
    {
        js.push_str("else if(k==='tab'){e.preventDefault();send(e.shiftKey?'prev_tab':'next_tab');}");
        js.push_str("else if(k>='1'&&k<='9'){e.preventDefault();send('jump_tab',{index:parseInt(k)-1});}");
    }
    #[cfg(feature = "privacy-mode")]
    {
        js.push_str("else if(e.shiftKey&&k==='n'){e.preventDefault();send('new_tab',{private:true});}");
    }
    #[cfg(feature = "bookmarks")]
    {
        js.push_str("else if(e.shiftKey&&k==='o'){e.preventDefault();send('navigate',{url:'cryo://bookmarks'});");
    }
    js
}

fn find_helpers() -> &'static str {
    #[cfg(feature = "find-in-page")]
    {
        r#"window.__cryo_openFind=()=>{send('find_open');const fi=document.getElementById('find-input');if(fi){fi.focus();fi.select();}};
const findInput=document.getElementById('find-input');if(findInput){findInput.addEventListener('keydown',e=>{if(e.key==='Enter')send('find',{query:findInput.value,forward:!e.shiftKey});else if(e.key==='Escape')send('find_close');});
document.getElementById('find-prev').onclick=()=>send('find',{query:findInput.value,forward:false});
document.getElementById('find-next').onclick=()=>send('find',{query:findInput.value,forward:true});
document.getElementById('find-close').onclick=()=>send('find_close');}"#
    }
    #[cfg(not(feature = "find-in-page"))]
    {
        ""
    }
}
