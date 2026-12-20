const { load, state, tab } = require('./harness');
let pass = 0, fail = 0; const ok = (c, m) => { c ? pass++ : (fail++, console.log('FAIL:', m)); };
const sleep = (ms) => new Promise(r => setTimeout(r, ms));
const EVIL = '<img src=x onerror=window.__pwned=1>', EVILURL = "x');window.__pwned=2;('";
(async () => {
  const { w, d, sent, take } = load('chrome.html');
  const page = (url, extra) => { w.__aetherSync(state(Object.assign({ tabs: [tab({ url, title: 'T' })], current_url: url }, extra || {}))); return d.querySelector('#page'); };
  const hist = [{ id: 2, title: EVIL, url: EVILURL, visited_at: '2026-01-01 10:00:00' }, { id: 1, title: 'Rust', url: 'https://rust-lang.org/', visited_at: '2026-01-01 09:00:00' }];
  // ---- New tab
  let pg = page('aether://newtab', { history: hist, top_sites: hist, bookmarks: [{ id: 1, title: 'Docs', url: 'https://doc.rust-lang.org/', created_at: '' }] });
  ok(!pg.hidden && pg.className === 'pg-newtab', 'new tab visible'); ok(pg.querySelector('#nt-time').textContent.length >= 4 && pg.querySelector('#nt-date').textContent.length > 6, 'clock and date shown'); ok(w.__pwned === undefined && !pg.querySelector('img[src="x"]'), 'hostile titles inert on new tab');
  ok(pg.querySelectorAll('.tile').length === 2 && pg.querySelectorAll('.nt-cols .row').length === 3, 'shortcuts, recent and bookmarks from real data');
  take(); pg.querySelector('.tile').click(); ok(sent[0].action === 'open_url' && sent[0].url === EVILURL && w.__pwned === undefined, 'tile sends exact url string');
  take(); pg.querySelector('#nt-q').value = 'hello'; pg.querySelector('#nt-form').dispatchEvent(new w.Event('submit', { cancelable: true })); ok(sent[0].action === 'navigate' && sent[0].url === 'hello', 'new tab search navigates');
  take(); pg.querySelector('[data-do=side]').click(); ok(sent[0].action === 'open_sidebar', 'quick action opens sidebar section');
  pg = page('aether://newtab', { prefs: { 'ui.nt_clock': 'false', 'ui.nt_shortcuts': 'false', 'ui.nt_recent': 'false', 'ui.nt_bookmarks': 'false', 'ui.nt_layout': 'compact' }, history: hist, top_sites: hist });
  ok(!pg.querySelector('#nt-time') && !pg.querySelector('.tiles') && pg.querySelector('.nt.compact'), 'widget visibility and layout prefs respected');
  pg = page('aether://newtab'); ok(pg.querySelector('.empty'), 'empty state when no history');
  w.__aetherWallpaper('aurora'); ok(pg.style.getPropertyValue('--wall').includes('radial-gradient'), 'wallpaper preset applied'); w.__aetherWallpaper('data:image/png;base64,AAAA'); ok(pg.style.getPropertyValue('--wall').includes('data:image/png'), 'custom wallpaper applied');
  // ---- web tab hides page
  w.__aetherSync(state({ tabs: [tab({ url: 'https://example.com/' })], current_url: 'https://example.com/' })); ok(d.querySelector('#page').hidden, 'internal page hidden for web tabs');
  // ---- Settings
  pg = page('aether://settings#appearance', { data_dir: EVIL }); ok(pg.querySelector('.setnav button.on').dataset.sec === 'appearance', 'settings section'); 
  const sec = (name) => page('aether://settings#' + name, { data_dir: EVIL });
  take(); pg = sec('appearance'); let sel = pg.querySelector('[data-core=theme]'); sel.value = 'light'; sel.dispatchEvent(new w.Event('change', { bubbles: true })); ok(sent[0].action === 'set_theme' && sent[0].theme === 'light', 'theme select');
  take(); pg.querySelector('[data-do=accent][data-v="#ec4899"]').click(); ok(sent[0].action === 'set_pref' && sent[0].key === 'ui.accent' && sent[0].value === '#ec4899', 'accent swatch');
  take(); sel = pg.querySelector('[data-pref="ui.motion"]'); sel.value = 'reduced'; sel.dispatchEvent(new w.Event('change', { bubbles: true })); ok(sent[0].key === 'ui.motion' && sent[0].value === 'reduced', 'animation intensity');
  take(); sel = pg.querySelector('[data-pref="ui.density"]'); sel.value = 'compact'; sel.dispatchEvent(new w.Event('change', { bubbles: true })); ok(sent[0].value === 'compact', 'density');
  take(); const sb = pg.querySelector('[data-core=sidebar]'); sb.checked = true; sb.dispatchEvent(new w.Event('change', { bubbles: true })); ok(sent[0].action === 'toggle_sidebar', 'sidebar toggle');
  take(); const rg = pg.querySelector('[data-range]'); rg.value = '400'; rg.dispatchEvent(new w.Event('input', { bubbles: true })); ok(sent[0].action === 'set_sidebar_width' && sent[0].width === 400, 'sidebar width live'); rg.dispatchEvent(new w.Event('change', { bubbles: true })); ok(sent[1].key === 'ui.sidebar_width' && sent[1].value === '400', 'sidebar width saved');
  pg = sec('newtab'); take(); pg.querySelector('[data-do=wall][data-v=grid]').click(); ok(sent[0].key === 'ui.wallpaper' && sent[0].value === 'grid', 'wallpaper preset'); take(); const tg = pg.querySelector('[data-pref="ui.nt_clock"]'); tg.checked = false; tg.dispatchEvent(new w.Event('change', { bubbles: true })); ok(sent[0].key === 'ui.nt_clock' && sent[0].value === 'false', 'clock toggle');
  pg = sec('search'); ok(pg.querySelector('select[disabled]') && pg.textContent.includes('Phase 3'), 'extra engines honestly disabled'); take(); const sg = pg.querySelector('[data-pref="ui.search_suggest"]'); sg.checked = false; sg.dispatchEvent(new w.Event('change', { bubbles: true })); ok(sent[0].key === 'ui.search_suggest', 'suggestions pref');
  pg = sec('privacy'); take(); let c = pg.querySelector('[data-core=https]'); c.checked = false; c.dispatchEvent(new w.Event('change', { bubbles: true })); ok(sent[0].action === 'toggle_https_first' && sent[0].enabled === false, 'https-first'); take(); c = pg.querySelector('[data-core=filter]'); c.checked = false; c.dispatchEvent(new w.Event('change', { bubbles: true })); ok(sent[0].action === 'toggle_filtering', 'filtering');
  take(); pg.querySelector('[data-do=clearhist]').click(); ok(!d.querySelector('#ov').hidden && d.querySelector('#ov').textContent.includes('Clear history?'), 'clear history asks for confirmation'); d.querySelector('#c-yes').click(); ok(sent.some(m => m.action === 'clear_history'), 'confirm clears history');
  pg = sec('performance'); take(); sel = pg.querySelector('[data-core=power]'); sel.value = 'Eco'; sel.dispatchEvent(new w.Event('change', { bubbles: true })); ok(sent[0].action === 'set_power_profile' && sent[0].profile === 'Eco', 'power profile'); ok(pg.textContent.includes('Planned'), 'hibernate marked planned, no fake control');
  pg = sec('downloads'); take(); pg.querySelector('[data-do=cleardl]').click(); ok(sent[0].action === 'clear_downloads', 'clear download list');
  pg = sec('startup'); take(); tg2(); function tg2() { const t = pg.querySelector('[data-pref="ui.startup_anim"]'); t.checked = false; t.dispatchEvent(new w.Event('change', { bubbles: true })); } ok(sent[0].key === 'ui.startup_anim' && sent[0].value === 'false', 'startup animation setting');
  pg = sec('advanced'); ok(!pg.querySelector('img[src="x"]') && w.__pwned === undefined, 'data dir text inert'); ok(pg.textContent.includes('Ctrl+Shift+P'), 'shortcut list'); take(); pg.querySelector('[data-do=reset]').click(); d.querySelector('#c-yes').click(); ok(sent.some(m => m.action === 'reset_settings'), 'reset settings after confirm');
  take(); pg.querySelector('[data-sec=privacy]').click(); ok(sent[0].action === 'navigate' && sent[0].url === 'aether://settings#privacy', 'settings navigation');
  pg = page('aether://privacy'); ok(pg.querySelector('.setnav button.on').dataset.sec === 'privacy', 'legacy aether://privacy maps to settings'); pg = page('aether://diagnostics'); ok(pg.querySelector('.setnav button.on').dataset.sec === 'advanced', 'legacy diagnostics maps to settings');
  // ---- lists
  pg = page('aether://history', { history: hist }); ok(pg.querySelectorAll('.row').length === 2 && w.__pwned === undefined && !pg.querySelector('img[src="x"]'), 'history list safe');
  const f = pg.querySelector('#flt'); f.value = 'rust'; f.dispatchEvent(new w.Event('input')); ok(pg.querySelectorAll('.row').length === 1, 'history filter'); f.value = 'zzz'; f.dispatchEvent(new w.Event('input')); ok(pg.querySelector('.empty b').textContent === 'No matches', 'no-match empty state');
  f.value = ''; f.dispatchEvent(new w.Event('input')); take(); pg.querySelectorAll('.row')[0].click(); ok(sent[0].action === 'open_url' && sent[0].url === EVILURL && w.__pwned === undefined, 'history row opens exact url');
  take(); pg.querySelectorAll('.row')[1].dispatchEvent(new w.MouseEvent('click', { bubbles: true, ctrlKey: true })); ok(sent[0].new_tab === true, 'ctrl-click opens new tab');
  pg = page('aether://bookmarks', { bookmarks: [{ id: 1, title: 'Docs', url: 'https://d/', created_at: '' }] }); take(); pg.querySelector('[data-rm]').click(); ok(sent[0].action === 'remove_bookmark' && sent[0].url === 'https://d/', 'remove bookmark');
  pg = page('aether://downloads', { downloads: [{ id: 3, filename: EVIL, url: 'u', save_path: 'p', status: 'completed', created_at: '' }, { id: 4, filename: 'f', url: 'u', save_path: 'p', status: 'failed', created_at: '' }] }); ok(pg.querySelectorAll('.row').length === 2 && w.__pwned === undefined, 'downloads page safe'); take(); pg.querySelector('[data-folder="3"]').click(); ok(sent[0].action === 'show_in_folder' && sent[0].id === 3, 'downloads: show in folder'); ok(pg.querySelector('[data-folder="4"]').disabled, 'failed download cannot be shown');
  pg = page('aether://history', { history: [] }); ok(pg.querySelector('.empty'), 'history empty state');
  // ---- generator
  pg = page('aether://security'); const out = pg.querySelector('#g-out'); ok(out.value.length === 20, 'default length 20'); ok(/[a-z]/.test(out.value) && /[A-Z]/.test(out.value) && /[2-9]/.test(out.value) && /[^a-zA-Z0-9]/.test(out.value), 'contains each selected class');
  const len = pg.querySelector('#g-len'); len.value = '64'; len.dispatchEvent(new w.Event('input')); ok(out.value.length === 64, 'custom length'); 
  pg.querySelectorAll('[data-set]').forEach(c => { if (c.dataset.set !== 'digits') { c.checked = false; c.dispatchEvent(new w.Event('change')); } }); ok(/^[2-9]{64}$/.test(out.value), 'only selected class used'); ok(!/[01OIl]/.test(out.value), 'ambiguous characters excluded');
  pg.querySelector('[data-set=digits]').checked = false; pg.querySelector('[data-set=digits]').dispatchEvent(new w.Event('change')); ok(out.value === '' && pg.querySelector('#g-str').textContent.includes('at least one'), 'no class selected is handled');
  pg.querySelector('[data-set=lower]').checked = true; pg.querySelector('[data-set=lower]').dispatchEvent(new w.Event('change')); const a = out.value; pg.querySelector('#g-new').click(); ok(a !== out.value, 'regenerate gives new value');
  pg.querySelector('#g-copy').click(); await sleep(5); ok(w.__clip === out.value, 'copy writes to clipboard'); ok(!sent.some(m => JSON.stringify(m).includes(out.value)), 'password never sent to Rust');
  // uniformity sanity: randInt over 7 values, 7000 draws, each bucket within 25% of expected
  const cnt = new Array(7).fill(0); for (let i = 0; i < 7000; i++) cnt[w.randInt(7)]++; ok(cnt.every(n => n > 750 && n < 1250), 'randInt roughly uniform: ' + cnt.join(','));
  pg = page('aether://about'); ok(pg.textContent.includes('AETHER') && pg.textContent.includes('0.1.0'), 'about page'); pg = page('aether://nope'); ok(pg.textContent.includes('does not exist'), 'unknown internal page handled');
  // ---- startup overlay
  const { w: w2, d: d2 } = load('chrome.html'); w2.__aetherSync(state({})); ok(d2.querySelectorAll('#su-steps li').length === 2 && d2.querySelector('#su-steps').textContent.includes('Interface loaded'), 'startup shows real steps'); await sleep(1100); await sleep(400); ok(!d2.querySelector('#startup'), 'startup ends by itself');
  const { w: w3, d: d3 } = load('chrome.html'); w3.__aetherSync(state({ prefs: { 'ui.startup_anim': 'false' } })); await sleep(450); ok(!d3.querySelector('#startup'), 'startup animation can be disabled');
  const { w: w4, d: d4 } = load('chrome.html'); d4.querySelector('#su-skip').click(); ok(d4.querySelector('#startup').classList.contains('done'), 'skip button works');
  const { w: w5, d: d5 } = load('chrome.html'); d5.dispatchEvent(new w5.KeyboardEvent('keydown', { key: 'a', bubbles: true })); ok(d5.querySelector('#startup').classList.contains('done'), 'any key skips');
  // ---- halo / tilt / aurora / beam (visual polish layer)
  { const h = load('chrome.html'); const hw = h.w, hd = h.d; hw.requestAnimationFrame = (f) => { f(); return 1; };
    hw.__aetherSync(state({ tabs: [tab({})], top_sites: hist, history: hist, wallpaper_kind: 'aurora' })); const pgx = hd.querySelector('#page');
    ok(pgx.querySelectorAll('.aurora i').length === 3, 'aurora blobs on the aurora wallpaper');
    const tl = pgx.querySelector('.tile'); ok(tl.classList.contains('halo') && tl.classList.contains('tilt'), 'tiles have halo + tilt');
    tl.getBoundingClientRect = () => ({ left: 0, top: 0, width: 100, height: 100 }); const mv = new hw.Event('pointermove', { bubbles: true }); mv.clientX = 90; mv.clientY = 10; tl.dispatchEvent(mv);
    ok(tl.style.getPropertyValue('--mx') === '90px' && tl.style.getPropertyValue('--my') === '10px', 'spotlight follows the cursor'); ok(parseFloat(tl.style.getPropertyValue('--ry')) > 0 && parseFloat(tl.style.getPropertyValue('--rx')) > 0, 'tilt responds to pointer');
    const out = new hw.Event('pointerout', { bubbles: true }); out.relatedTarget = hd.body; tl.dispatchEvent(out); ok(tl.style.getPropertyValue('--rx') === '', 'tilt resets on leave');
    hw.__aetherSync(state({ tabs: [tab({})], top_sites: hist, history: hist, prefs: { 'ui.motion': 'off' } })); const tl2 = hd.querySelector('#page .tile'); tl2.getBoundingClientRect = () => ({ left: 0, top: 0, width: 100, height: 100 }); const mv2 = new hw.Event('pointermove', { bubbles: true }); mv2.clientX = 90; mv2.clientY = 10; tl2.dispatchEvent(mv2);
    ok(tl2.style.getPropertyValue('--ry') === '', 'no tilt when animation is off (spotlight still works)'); 
    hw.__aetherSync(state({ tabs: [tab({})], wallpaper_kind: 'grid' })); ok(!hd.querySelector('#page .aurora'), 'no aurora on other wallpapers'); }
  console.log(`pages UI tests: ${pass} passed, ${fail} failed`); process.exit(fail ? 1 : 0);
})().catch(e => { console.log('ERROR', e); process.exit(1); });
