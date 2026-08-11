/// Injected into every content webview on load so global shortcuts work
/// no matter which page (or which webview) currently has focus.
pub const SHORTCUT_SCRIPT: &str = r#"
window.addEventListener('keydown', function(e) {
  const ctrl = e.ctrlKey || e.metaKey;
  if (ctrl && !e.shiftKey && e.key.toLowerCase() === 't') { e.preventDefault(); window.ipc.postMessage(JSON.stringify({action:'new_tab'})); }
  else if (ctrl && e.key.toLowerCase() === 'w') { e.preventDefault(); window.ipc.postMessage(JSON.stringify({action:'close_current_tab'})); }
  else if (ctrl && e.key.toLowerCase() === 'l') { e.preventDefault(); window.ipc.postMessage(JSON.stringify({action:'focus_address'})); }
  else if (ctrl && e.key.toLowerCase() === 'r') { e.preventDefault(); window.ipc.postMessage(JSON.stringify({action:'reload'})); }
  else if (ctrl && e.key === 'Tab' && !e.shiftKey) { e.preventDefault(); window.ipc.postMessage(JSON.stringify({action:'next_tab'})); }
  else if (ctrl && e.key === 'Tab' && e.shiftKey) { e.preventDefault(); window.ipc.postMessage(JSON.stringify({action:'prev_tab'})); }
  else if (e.altKey && e.key === 'ArrowLeft') { e.preventDefault(); window.ipc.postMessage(JSON.stringify({action:'back'})); }
  else if (e.altKey && e.key === 'ArrowRight') { e.preventDefault(); window.ipc.postMessage(JSON.stringify({action:'forward'})); }
}, true);
"#;
