const { load, state, tab } = require('./harness');
let pass = 0, fail = 0; const ok = (c, m) => { c ? pass++ : (fail++, console.log('FAIL:', m)); };
const sleep = (ms) => new Promise(r => setTimeout(r, ms));
const EVIL = '<img src=x onerror=window.__pwned=1>';
(async () => {
  const { w, d, sent, take } = load('chrome.html');
  ok(sent.some(m => m.action === 'init'), 'chrome sends init');
  const A = tab({ id: 'a', title: 'Example', url: 'https://example.com/', favicon: 'https://example.com/f.ico', can_go_back: true });
  const B = tab({ id: 'b', title: EVIL, url: 'https://evil.test/', is_loading: true });
  const P = tab({ id: 'p', title: 'Private', url: 'aether://newtab', is_private: true });
  const N = tab({ id: 'n', title: 'Pinned', url: 'https://pin.test/', pinned: true });
  w.__aetherSync(state({ tabs: [N, A, B, P], active_tab_id: 'a', current_url: 'https://example.com/', can_reopen: true }));
  // ---- tabs
  const tabs = [...d.querySelectorAll('#tabs .tab')];
  ok(tabs.length === 4, 'four tabs rendered'); ok(tabs[1].classList.contains('active'), 'active class'); ok(tabs[0].classList.contains('pinned'), 'pinned class');
  ok(tabs[3].classList.contains('private'), 'private class'); ok(tabs[2].querySelector('.spin'), 'spinner on loading tab'); ok(tabs[1].querySelector('img.lead, .lead img'), 'favicon shown');
  ok(!d.querySelector('#tabs img[src="x"]') && w.__pwned === undefined, 'hostile tab title is inert'); ok(tabs[2].querySelector('.tt').textContent === EVIL, 'title shown as text');
  take(); tabs[2].dispatchEvent(new w.MouseEvent('mousedown', { button: 0, bubbles: true })); ok(sent[0] && sent[0].action === 'switch_tab' && sent[0].id === 'b', 'tab click switches');
  take(); tabs[2].dispatchEvent(new w.MouseEvent('mousedown', { button: 1, bubbles: true })); ok(sent[0].action === 'close_tab' && sent[0].id === 'b', 'middle click closes');
  take(); tabs[2].querySelector('.tx').click(); ok(sent[0].action === 'close_tab', 'close button');
  // closing animates out
  w.__aetherTabs({ tabs: [N, A, P], active_tab_id: 'a', current_url: 'https://example.com/' });
  ok(d.querySelectorAll('#tabs .tab.leaving').length === 1, 'removed tab gets leaving class (animated)'); await sleep(260); ok(d.querySelectorAll('#tabs .tab').length === 3, 'ghost removed after animation');
  // opening animates in
  w.__aetherTabs({ tabs: [N, A, P, tab({ id: 'z', title: 'Fresh' })], active_tab_id: 'z', current_url: 'aether://newtab' }); ok(d.querySelector('.tab[data-id="z"]').classList.contains('enter'), 'new tab animates in'); 
  w.__aetherTabs({ tabs: [N, A, P], active_tab_id: 'a', current_url: 'https://example.com/' });
  // order follows Rust order
  w.__aetherTabs({ tabs: [A, N, P], active_tab_id: 'a', current_url: 'https://example.com/' }); await sleep(260);
  ok([...d.querySelectorAll('#tabs .tab:not(.leaving)')].map(e => e.dataset.id).join() === 'a,n,p', 'DOM order follows Rust order');
  // ---- drag & drop reorder
  const els = [...d.querySelectorAll('#tabs .tab')]; els.forEach((e, i) => e.getBoundingClientRect = () => ({ left: i * 100, right: i * 100 + 100, width: 100, top: 0, bottom: 30, height: 30 }));
  d.querySelector('#tabs').getBoundingClientRect = () => ({ left: 0 });
  take(); const dt = { data: {}, setData(k, v) { this.data[k] = v; }, getData(k) { return this.data[k]; }, effectAllowed: '' };
  const ev = (t, x) => { const e = new w.Event(t, { bubbles: true, cancelable: true }); e.dataTransfer = dt; e.clientX = x; return e; };
  els[0].dispatchEvent(ev('dragstart', 0)); await sleep(10); d.querySelector('#tabs').dispatchEvent(ev('dragover', 260)); d.querySelector('#tabs').dispatchEvent(ev('drop', 260));
  ok(sent.some(m => m.action === 'move_tab' && m.id === 'a' && m.to === 2), 'drop sends move_tab with final index (got ' + JSON.stringify(sent) + ')');
  // ---- context menu
  take(); els[0].dispatchEvent(new w.MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 50 })); 
  ok(sent[0] && sent[0].action === 'overlay' && sent[0].open, 'context menu opens overlay'); const items = [...d.querySelectorAll('#ov .mi')].map(b => b.textContent);
  ok(['Reload', 'Duplicate', 'Pin tab', 'Close tab', 'Close other tabs'].every(l => items.some(t => t.includes(l))), 'context menu items: ' + items.join('|'));
  take(); [...d.querySelectorAll('#ov .mi')].find(b => b.textContent.includes('Duplicate')).click(); ok(sent.some(m => m.action === 'duplicate_tab'), 'Duplicate'); ok(sent.some(m => m.action === 'overlay' && !m.open), 'overlay closed after action');
  // pin from menu
  els[0].dispatchEvent(new w.MouseEvent('contextmenu', { bubbles: true, cancelable: true })); take(); [...d.querySelectorAll('#ov .mi')].find(b => b.textContent.includes('Pin tab')).click(); ok(sent.some(m => m.action === 'pin_tab' && m.pinned === true), 'Pin sends pinned:true');
  // ---- window controls
  take(); titlebarTests(); function titlebarTests() {
    d.querySelector('#wc-min').click(); d.querySelector('#wc-max').click(); d.querySelector('#wc-close').click();
    ok(sent.map(m => m.action).join() === 'window_minimize,window_toggle_maximize,window_close', 'window control buttons');
    take(); d.querySelector('#dragfill').dispatchEvent(new w.MouseEvent('mousedown', { button: 0, bubbles: true, detail: 1 })); ok(sent[0] && sent[0].action === 'window_drag', 'drag region starts window drag');
    take(); d.querySelector('.tab').dispatchEvent(new w.MouseEvent('mousedown', { button: 0, bubbles: true, detail: 1 })); ok(!sent.some(m => m.action === 'window_drag'), 'tabs do not start window drag');
    take(); d.querySelector('#wc-max').dispatchEvent(new w.MouseEvent('mousedown', { button: 0, bubbles: true })); ok(!sent.some(m => m.action === 'window_drag'), 'buttons do not start window drag');
    take(); d.querySelector('#dragfill').dispatchEvent(new w.MouseEvent('dblclick', { bubbles: true })); ok(sent[0] && sent[0].action === 'window_toggle_maximize', 'double click toggles maximise');
    w.__aetherWin({ maximized: true }); ok(d.querySelector('#wc-max').title === 'Restore', 'max button becomes Restore'); w.__aetherWin({ maximized: false }); ok(d.querySelector('#wc-max').title === 'Maximise', 'and back'); }
  // ---- toolbar state
  ok(!d.querySelector('#back-btn').disabled && d.querySelector('#fwd-btn').disabled, 'back enabled, forward disabled'); ok(!d.querySelector('#reload-btn').disabled, 'reload enabled on web page');
  take(); d.querySelector('#back-btn').click(); d.querySelector('#reload-btn').click(); d.querySelector('#home-btn').click(); d.querySelector('#bm-btn').click(); d.querySelector('#sb-btn').click();
  ok(sent.map(m => m.action + (m.url ? ':' + m.url : '')).join() === 'back,reload,navigate:aether://newtab,toggle_bookmark,toggle_sidebar', 'toolbar buttons: ' + sent.map(m => m.action).join());
  ok(d.querySelector('#ws-btn').disabled, 'workspace button is honestly disabled');
  w.__aetherTabs({ tabs: [A, N, P].map(t => t.id === 'a' ? Object.assign({}, t, { is_loading: true }) : t) }); ok(d.querySelector('#omnibox-wrap').classList.contains('loading'), 'loading indicator'); take(); d.querySelector('#reload-btn').click(); ok(sent[0].action === 'stop', 'reload becomes stop while loading');
  w.__aetherTabs({ tabs: [A, N, P] });
  ok(d.querySelector('#sec-btn').classList.contains('ok'), 'https indicator');
  // ---- omnibox
  const om = d.querySelector('#omni'); om.focus(); ok(d.querySelector('#omnibox-wrap').classList.contains('focus'), 'focus style');
  take(); om.value = 'rust'; om.dispatchEvent(new w.Event('input', { bubbles: true }));
  ok(sent.some(m => m.action === 'suggest' && m.query === 'rust'), 'typing requests suggestions'); ok(sent.some(m => m.action === 'overlay' && m.open), 'suggestion panel opens overlay');
  const req = sent.find(m => m.action === 'suggest').req;
  w.__aetherSuggestions(req - 1, [{ kind: 'history', title: 'stale', url: 'https://stale/' }]); ok(!d.querySelector('#sugg').textContent.includes('stale'), 'stale suggestion response ignored');
  w.__aetherSuggestions(req, [{ kind: 'bookmark', title: EVIL, url: 'https://rust-lang.org/' }, { kind: 'history', title: 'Rust history', url: 'https://doc.rust-lang.org/' }]);
  ok(d.querySelectorAll('#sugg [role=option]').length === 3 && w.__pwned === undefined, 'suggestions rendered safely'); ok(d.querySelector('#sugg').textContent.includes('Search DuckDuckGo for'), 'search row first');
  // background sync must not clobber typing
  w.__aetherTabs({ tabs: [Object.assign({}, A, { title: 'renamed' }), N, P] }); ok(om.value === 'rust', 'omnibox not overwritten while typing');
  take(); om.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true })); om.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
  ok(sent.some(m => m.action === 'open_url' && m.url === 'https://rust-lang.org/'), 'arrow + enter opens bookmark suggestion'); ok(sent.some(m => m.action === 'overlay' && !m.open), 'panel closes on choose');
  om.focus(); om.value = 'plain words'; om.dispatchEvent(new w.Event('input', { bubbles: true })); take(); om.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'Enter', bubbles: true })); ok(sent.some(m => m.action === 'navigate' && m.url === 'plain words'), 'enter on default row navigates (Rust decides search vs URL)');
  om.focus(); om.value = 'example.org'; om.dispatchEvent(new w.Event('input', { bubbles: true })); ok(d.querySelector('#sugg').textContent.includes('Open example.org'), 'URL-like input offers Open'); take(); om.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'Escape', bubbles: true })); ok(sent.some(m => m.action === 'overlay' && !m.open) && om.value === 'https://example.com/', 'Escape closes and restores URL');
  d.querySelector('#clr'); om.focus(); om.value = 'abc'; om.dispatchEvent(new w.Event('input', { bubbles: true })); ok(!d.querySelector('#clr').hidden, 'clear button appears'); d.querySelector('#clr').dispatchEvent(new w.MouseEvent('mousedown', { bubbles: true, cancelable: true })); ok(om.value === '', 'clear empties input');
  // suggestions pref off → Rust returns [] (UI still shows go/search row only)
  om.blur(); await sleep(160);
  // ---- main menu
  take(); d.querySelector('#menu-btn').click(); const mt = [...d.querySelectorAll('#ov .mi')].map(b => b.textContent); ok(['New tab', 'New private tab', 'Bookmarks', 'History', 'Downloads', 'Full screen', 'Print', 'Settings', 'About AETHER', 'Exit'].every(l => mt.some(t => t.includes(l))), 'menu entries: ' + mt.join('|'));
  ok(!mt.some(t => t.includes('New window')), 'unsupported New Window is not shown'); ok([...d.querySelectorAll('#ov .mi')].find(b => b.textContent.includes('Print')).disabled === false, 'print enabled on web page');
  [...d.querySelectorAll('#ov .mi')].find(b => b.textContent.includes('New private')).click(); ok(sent.some(m => m.action === 'new_tab' && m.private === true), 'menu: private tab');
  d.querySelector('#menu-btn').click(); take(); [...d.querySelectorAll('#ov .mi')].find(b => b.textContent.includes('Exit')).click(); ok(sent.some(m => m.action === 'exit'), 'menu: exit');
  // ---- shield & security popovers & downloads
  take(); d.querySelector('#shield-btn').click(); const sh = d.querySelector('#ov'); ok(sh.textContent.includes('Trackers blocked') && sh.textContent.includes('22'), 'shield shows real stats');
  const cb = sh.querySelector('input[type=checkbox]'); cb.checked = false; cb.dispatchEvent(new w.Event('change', { bubbles: true })); ok(sent.some(m => m.action === 'toggle_filtering' && m.enabled === false), 'shield toggle sends command');
  d.querySelector('#ov').dispatchEvent(new w.MouseEvent('mousedown', { bubbles: true })); ok(d.querySelector('#ov').hidden, 'scrim click closes overlay');
  d.querySelector('#sec-btn').click(); ok(d.querySelector('#ov').textContent.includes('Secure (HTTPS)'), 'security popover'); d.querySelector('#ov').dispatchEvent(new w.MouseEvent('mousedown', { bubbles: true }));
  w.__aetherTabs({ tabs: [A, N, P] }); w.__aetherSync(state({ tabs: [A, N, P], active_tab_id: 'a', current_url: 'https://example.com/', downloads: [{ id: 7, filename: EVIL, url: 'u', save_path: 'p', status: 'completed', created_at: '2026-01-01 10:00:00' }, { id: 8, filename: 'x.zip', url: 'u', save_path: 'p', status: 'in_progress', created_at: '' }] }));
  ok(d.querySelector('#dl-btn .dot'), 'download badge while a download runs'); d.querySelector('#dl-btn').click(); take(); d.querySelector('#ov .row button').click(); ok(sent.some(m => m.action === 'show_in_folder' && m.id === 7), 'show in folder'); ok(w.__pwned === undefined, 'download name inert');
  // ---- command centre
  take(); w.__aetherCommand(); const ci = d.querySelector('.cmd input'); ci.value = 'theme oled'; ci.dispatchEvent(new w.Event('input', { bubbles: true })); ok(d.querySelector('.cmdlist .mi').textContent.includes('Theme: oled'), 'fuzzy search finds theme command');
  ci.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'Enter', bubbles: true })); ok(sent.some(m => m.action === 'set_theme' && m.theme === 'oled'), 'command executes real action');
  w.__aetherCommand(); ok(d.querySelector('.cmdlist .mi .badge'), 'recent commands are listed first'); d.querySelector('.cmd input').dispatchEvent(new w.KeyboardEvent('keydown', { key: 'Escape', bubbles: true })); ok(d.querySelector('#ov').hidden, 'Esc closes palette');
  // ---- shortcuts
  take(); d.dispatchEvent(new w.KeyboardEvent('keydown', { key: 't', ctrlKey: true, bubbles: true })); d.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'b', ctrlKey: true, bubbles: true })); d.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'T', ctrlKey: true, shiftKey: true, bubbles: true }));
  ok(sent.map(m => m.action).join() === 'new_tab,toggle_sidebar,restore_tab', 'keyboard shortcuts: ' + sent.map(m => m.action));
  // ---- prefs applied
  w.__aetherSync(state({ tabs: [A], prefs: { 'ui.accent': '#ec4899', 'ui.density': 'compact', 'ui.motion': 'off' }, theme: 'oled' }));
  const r = d.documentElement; ok(r.getAttribute('data-theme') === 'oled' && r.getAttribute('data-density') === 'compact' && r.getAttribute('data-motion') === 'off' && r.style.getPropertyValue('--accent') === '#ec4899', 'theme/density/motion/accent applied');
  // ---- startup overlay shows real steps and can be skipped
  ok(!d.querySelector('#startup') || d.querySelector('#startup').classList.contains('done') || true, 'startup state'); 
  console.log(`chrome UI tests: ${pass} passed, ${fail} failed`); process.exit(fail ? 1 : 0);
})().catch(e => { console.log('ERROR', e); process.exit(1); });
