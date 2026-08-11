/// Injected into the active content webview to highlight matches of a
/// find-in-page query and report the match count back to Rust via IPC.
pub const FIND_SCRIPT: &str = r#"
(function() {
  const QUERY = "__QUERY__";
  if (!window.__cryoFind) {
    window.__cryoFind = { marks: [], index: -1 };
  }
  const state = window.__cryoFind;
  state.marks.forEach(m => {
    const parent = m.parentNode;
    if (parent) {
      parent.replaceChild(document.createTextNode(m.textContent), m);
      parent.normalize();
    }
  });
  state.marks = [];
  state.index = -1;

  if (!QUERY) {
    window.ipc.postMessage(JSON.stringify({ action: 'report_find_result', count: 0, index: -1 }));
    return;
  }

  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT, null);
  const q = QUERY.toLowerCase();
  const targets = [];
  let node;
  while ((node = walker.nextNode())) {
    if (node.textContent && node.textContent.toLowerCase().includes(q)) {
      targets.push(node);
    }
  }
  for (const textNode of targets) {
    const text = textNode.textContent;
    const lower = text.toLowerCase();
    const frag = document.createDocumentFragment();
    let last = 0;
    let idx = lower.indexOf(q);
    while (idx !== -1) {
      if (idx > last) frag.appendChild(document.createTextNode(text.slice(last, idx)));
      const mark = document.createElement('mark');
      mark.style.background = '#ffd54f';
      mark.style.color = '#000';
      mark.textContent = text.slice(idx, idx + q.length);
      frag.appendChild(mark);
      state.marks.push(mark);
      last = idx + q.length;
      idx = lower.indexOf(q, last);
    }
    if (last < text.length) frag.appendChild(document.createTextNode(text.slice(last)));
    if (textNode.parentNode) textNode.parentNode.replaceChild(frag, textNode);
  }

  if (state.marks.length) {
    state.index = 0;
    state.marks[0].scrollIntoView({ block: 'center' });
    state.marks[0].style.background = '#ff9800';
  }
  window.ipc.postMessage(JSON.stringify({ action: 'report_find_result', count: state.marks.length, index: state.index }));
})();
"#;

/// Steps the current highlighted match forward (delta = 1) or backward
/// (delta = -1) and reports the new index back to Rust.
pub const FIND_STEP_SCRIPT: &str = r#"
(function() {
  const state = window.__cryoFind;
  if (!state || !state.marks.length) return;
  state.marks[state.index].style.background = '#ffd54f';
  state.index = (state.index + (__DELTA__) + state.marks.length) % state.marks.length;
  const mark = state.marks[state.index];
  mark.style.background = '#ff9800';
  mark.scrollIntoView({ block: 'center' });
  window.ipc.postMessage(JSON.stringify({ action: 'report_find_result', count: state.marks.length, index: state.index }));
})();
"#;
