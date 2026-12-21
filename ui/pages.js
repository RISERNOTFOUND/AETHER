// ================================================================ internal pages (rendered by the chrome)
const PAGE_ALIAS = { privacy: ['settings', 'privacy'], diagnostics: ['settings', 'advanced'] };
let lastSig = '', lastRoute = '';
function route(url) { const m = /^aether:\/\/([a-z]+)(?:#([a-z]+))?/.exec(url || ''); return m ? { name: m[1], sec: m[2] || '' } : null; }

function renderPage(kind) {
  const s = S(), at = activeTab(), page = $('#page'), r = route(at.url);
  if (!r) { page.hidden = true; lastSig = ''; clearTimeout(AE.clockT); return; }
  page.hidden = false;
  let { name, sec } = r; if (PAGE_ALIAS[name]) [name, sec] = PAGE_ALIAS[name];
  const sig = JSON.stringify([name, sec, s.theme, s.prefs, s.power_profile, s.https_first, s.privacy, s.history.length ? s.history[0].id : 0, s.bookmarks, s.downloads, s.top_sites, s.data_dir, s.wallpaper_kind, s.diagnostics && s.diagnostics.active_tabs, s.tabs.length]);
  if (sig === lastSig) return;
  const prev = lastRoute; lastSig = sig; lastRoute = name + '#' + sec; const st = page.scrollTop;
  if (prev && prev !== lastRoute) {
    AE.navStack = AE.navStack || [];
    if (AE.navStack[AE.navStack.length - 1] !== prev) AE.navStack.push(prev);
    if (AE.navStack.length > 16) AE.navStack.shift();
  }
  clearTimeout(AE.clockT); page.className = 'pg-' + name; page.onclick = page.onchange = page.oninput = null;
  ({ newtab: pgNewtab, settings: pgSettings, history: pgList, bookmarks: pgList, downloads: pgList, extensions: pgExtensions, security: pgGenerate, cyber: pgCyber, about: pgAbout }[name] || pgMissing)(page, name, sec);
  if (prev === lastRoute) page.scrollTop = st;
}

function pgExtensions(page) {
  page.innerHTML = `<div class="pgwrap"><div class="listhead"><div class="grow"><h1>Extensions</h1><p class="lead">Manage extensions installed in AETHER.</p></div><button class="btn primary" data-do="extension-install">Install extension…</button></div>
    <section class="card" style="display:flex;align-items:center;justify-content:space-between;gap:18px;padding:16px;margin-bottom:16px;border-color:var(--line-2)"><div><b>Chrome Web Store compatibility</b><p class="muted" style="margin:4px 0 0;font-size:12px;max-width:620px">Store browsing is available, but extensions require AETHER’s isolated extension runtime before they can be installed safely.</p></div><button class="btn" data-do="extension-store">Open Web Store</button></section>
    <section class="card"><div class="empty">${ic('layers')}<b>No extensions installed</b>Install a trusted extension package to manage it here.</div></section><p class="faint" style="font-size:12px;margin-top:14px">AETHER will request permissions before an extension is enabled. Extensions never receive access to private MAX windows.</p></div>`;
  page.onclick = (e) => { const t = e.target.closest('[data-do]'); if (!t) return; if (t.dataset.do === 'extension-store') send({ action: 'navigate', url: 'https://chromewebstore.google.com/' }); if (t.dataset.do === 'extension-install') toast('blocked', 'Extension runtime is not enabled yet.'); };
}
const openUrl = (url, e) => send({ action: 'open_url', url, new_tab: !!(e && (e.ctrlKey || e.metaKey || e.button === 1)) });
const favTile = (x) => `<button class="tile halo tilt" data-url="${esc(x.url)}" title="${esc(x.url)}"><span class="fav">${esc(AE.letter(x.title, x.url))}</span><span class="t trunc">${esc(x.title && x.title !== x.url ? x.title : AE.hostOf(x.url))}</span></button>`;

// ---------------------------------------------------------------- New Tab
function pgNewtab(page) {
  const s = S(), p = s.prefs, on = (k) => p[k] === 'true', web = (x) => !isInternal(x.url);
  const tiles = on('ui.nt_shortcuts') ? s.top_sites.filter(web).slice(0, 8) : [];
  const recent = on('ui.nt_recent') ? s.history.filter(web).slice(0, 6) : [];
  const marks = on('ui.nt_bookmarks') ? s.bookmarks.slice(0, 6) : [];
  const showPrivacy = on('ui.nt_privacy_stats');
  const showDownloads = on('ui.nt_downloads');
  const recentDownloads = showDownloads ? s.downloads.slice(0, 4) : [];
  const rowOf = (x) => `<div class="row link" role="button" tabindex="0" data-url="${esc(x.url)}"><span class="fav">${esc(AE.letter(x.title, x.url))}</span><span class="grow"><div class="trunc">${esc(x.title || x.url)}</div><div class="meta trunc">${esc(AE.hostOf(x.url))}</div></span></div>`;
  const hr = new Date().getHours(), hello = hr < 5 ? 'Working late' : hr < 12 ? 'Good morning' : hr < 18 ? 'Good afternoon' : 'Good evening';
  page.innerHTML = `<div class="nt ae-panel-enter ${p['ui.nt_layout'] === 'compact' ? 'compact' : ''}">${['aurora', 'midnight'].includes(s.wallpaper_kind) ? '<div class="aurora" aria-hidden="true"><i></i><i></i><i></i></div>' : ''}
    <div class="nt-shell"><header class="nt-hero">${logo(64, 'ntl')}<div class="nt-kicker">LOCAL START PAGE <span></span> ZERO TELEMETRY</div><div class="nt-word">AETHER</div><div class="nt-hello">${hello}. Your browsing space, kept on this device.</div></header>
    ${on('ui.nt_clock') ? '<div class="nt-clock"><div id="nt-time"></div><div id="nt-date"></div></div>' : ''}
    <form class="nt-search" role="search" id="nt-form">${ic('search')}<input id="nt-q" type="text" autocomplete="off" spellcheck="false" aria-label="Search the web or enter an address" placeholder="Search the web or enter an address"><span class="nt-search-hint">DuckDuckGo</span><button class="btn primary magnet" type="submit">Go</button></form>
    ${tiles.length ? `<section class="nt-sec" aria-label="Most visited"><h2>Most visited</h2><div class="tiles ae-stagger">${tiles.map(favTile).join('')}</div></section>` : (on('ui.nt_shortcuts') ? `<section class="nt-sec"><div class="panel empty">${ic('globe')}<b>No shortcuts yet</b>Sites you visit often will appear here.</div></section>` : '')}
    ${recent.length || marks.length ? `<div class="nt-cols">${recent.length ? `<section class="panel halo"><h2 class="muted" style="margin:4px 8px;font-size:12px">RECENTLY VISITED</h2>${recent.map(rowOf).join('')}</section>` : '<div></div>'}${marks.length ? `<section class="panel halo"><h2 class="muted" style="margin:4px 8px;font-size:12px">BOOKMARKS</h2>${marks.map(rowOf).join('')}</section>` : '<div></div>'}</div>` : ''}
    ${showPrivacy ? `<section class="nt-sec" aria-label="Privacy statistics"><h2>Privacy (this session)</h2><div class="nt-stats"><div class="nt-stat"><b>${Number(s.privacy && s.privacy.trackers_blocked || 0)}</b><span>Blocked requests</span></div><div class="nt-stat"><b>${Number(s.privacy && s.privacy.https_upgrades || 0)}</b><span>HTTPS upgrades</span></div><div class="nt-stat"><b>${Number(s.privacy_rules || 0)}</b><span>Active filter rules</span></div></div></section>` : ''}
    ${showDownloads ? `<section class="nt-sec" aria-label="Recent downloads"><h2>Downloads</h2><div class="panel halo">${recentDownloads.length ? recentDownloads.map(d => `<div class="row"><span class="fav">${ic('download', 14)}</span><span class="grow"><div class="trunc">${esc(d.filename || d.path || d.url)}</div><div class="meta trunc">${esc(d.state || '')}</div></span></div>`).join('') : '<div class="empty"><b>No downloads yet</b></div>'}</div></section>` : ''}
    <div class="quick">
      <button class="btn" data-do="side" data-v="bookmarks">${ic('bookmark')}Bookmarks</button><button class="btn" data-do="side" data-v="history">${ic('clock')}History</button>
      <button class="btn" data-do="side" data-v="downloads">${ic('download')}Downloads</button><button class="btn" data-url="aether://security">${ic('key')}Generate password</button>
      <button class="btn primary" data-url="aether://cyber">${ic('shield')}Cybersecurity</button>
      <button class="btn" data-do="side" data-v="veil">${ic('activity')}Live Network</button>
      <button class="btn" data-do="side" data-v="radar">${ic('globe')}Site Radar</button>
      <button class="btn" data-url="aether://settings#newtab">${ic('settings')}Customise this page</button><button class="btn primary" data-do="feature-control">${ic('settings')}Feature Control</button></div></div><footer class="nt-foot"><span>AETHER / PRIVATE BY DESIGN</span><span>Ctrl + L focuses the address bar</span></footer></div>`;
  const q = $('#nt-q'); setTimeout(() => { if (!ovKind && document.activeElement !== $('#omni') && route(activeTab().url)) q.focus(); }, 30);
  $('#nt-form').onsubmit = (e) => { e.preventDefault(); const v = q.value.trim(); if (v) send({ action: 'navigate', url: v }); };
  page.onclick = (e) => {
    const t = e.target.closest('[data-url],[data-do]'); if (!t) return;
    if (t.dataset.do === 'side') send({ action: 'open_sidebar', section: t.dataset.v }); else if (t.dataset.do === 'feature-control') send({ action: 'open_feature_control' }); else openUrl(t.dataset.url, e);
  };
  page.onkeydown = (e) => { if ((e.key === 'Enter' || e.key === ' ') && e.target.dataset && e.target.dataset.url && e.target.getAttribute('role') === 'button') { e.preventDefault(); openUrl(e.target.dataset.url); } };
  if (on('ui.nt_clock')) {
    const tick = () => { const d = new Date(); const t = $('#nt-time'); if (!t) return;
      t.textContent = d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }); $('#nt-date').textContent = d.toLocaleDateString([], { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' });
      AE.clockT = setTimeout(tick, (61 - d.getSeconds()) * 1000); }; // once per minute, no polling
    tick();
  }
}

// ---------------------------------------------------------------- Settings
const SECTIONS = [['appearance', 'settings', 'Appearance'], ['newtab', 'home', 'New Tab'], ['search', 'search', 'Search'], ['privacy', 'shield', 'Privacy & Security'], ['performance', 'activity', 'Performance'], ['downloads', 'download', 'Downloads'], ['startup', 'power', 'Startup'], ['advanced', 'info', 'Advanced']];
const sRow = (label, desc, ctl) => `<div class="srow"><div class="grow"><div class="slabel">${label}</div><div class="sdesc">${desc}</div></div>${ctl}</div>`;
const sSwitch = (attrs, on, dis) => `<label class="switch"><input type="checkbox" ${attrs} ${on ? 'checked' : ''} ${dis ? 'disabled' : ''}><i></i></label>`;
const sSelect = (attrs, opts, cur, dis) => `<select class="input" ${attrs} ${dis ? 'disabled' : ''}>${opts.map(o => `<option value="${esc(o[0])}" ${o[0] === cur ? 'selected' : ''}>${esc(o[1])}</option>`).join('')}</select>`;
const ACCENTS = ['#3b82f6', '#22d3ee', '#6366f1', '#a855f7', '#ec4899', '#f97316', '#10b981', '#eab308'];
const MOD = typeof MOD_KEY === 'string' ? MOD_KEY : 'Ctrl';
const SHORTCUTS = [['New tab', MOD+'+T'], ['Close tab', MOD+'+W'], ['Reopen closed tab', MOD+'+Shift+T'], ['Focus address bar', MOD+'+L'], ['Bookmark page', MOD+'+D'], ['Command centre', MOD+'+Shift+P'], ['Toggle sidebar', MOD+'+B'], ['Settings', MOD+','], ['Full screen', 'F11'], ['Back / Forward', IS_MAC ? '⌘+[ / ⌘+]' : 'Alt+← / Alt+→'], ['Reload', IS_MAC ? '⌘+R / F5' : 'F5 / Ctrl+R'], ['Stop loading', 'Esc'], ['Zoom in / out / reset', MOD+'+ / '+MOD+'- / '+MOD+'+0'], ['Print', MOD+'+P']];

function pgSettings(page, name, sec) {
  const s = S(), p = s.prefs; sec = SECTIONS.some(x => x[0] === sec) ? sec : 'appearance';
  const pr = (k) => p[k] === 'true';
  const body = {
    appearance: () => `<div class="sgroup halo">
      ${sRow('Theme', 'Colour scheme for the whole browser.', sSelect('data-core="theme"', [['midnight', 'Midnight Blue (default)'], ['obsidian', 'Obsidian'], ['graphite', 'Graphite'], ['arctic', 'Arctic'], ['aurora', 'Aurora'], ['purple', 'Deep Purple'], ['crimson', 'Crimson'], ['emerald', 'Emerald'], ['monochrome', 'Monochrome'], ['cyber', 'Cyber Neon'], ['oled', 'OLED Black'], ['light', 'Light'], ['system', 'System']], s.theme))}
      ${sRow('Accent colour', 'Highlights, focus rings and active tabs.', `<div class="swatches">${ACCENTS.map(c => `<button class="swatch ${p['ui.accent'] === c ? 'on' : ''}" style="background:${c}" data-do="accent" data-v="${c}" aria-label="Accent ${c}"></button>`).join('')}<input type="color" id="accent-in" value="${esc(p['ui.accent'])}" aria-label="Custom accent colour"></div>`)}
      ${sRow('Corner radius', 'Adjust rounded corners across controls and panels.', sSelect('data-pref="ui.radius"', [['sharp', 'Sharp'], ['standard', 'Standard'], ['pill', 'Soft / Pill']], p['ui.radius'] || 'standard'))}
      ${sRow('Interface density', 'Compact reduces control and tab heights.', sSelect('data-pref="ui.density"', [['comfortable', 'Comfortable'], ['compact', 'Compact']], p['ui.density']))}
      ${sRow('Tab shape', 'Rounded or flat tab corners.', sSelect('data-pref="ui.tab_style"', [['rounded', 'Rounded'], ['flat', 'Flat']], p['ui.tab_style']))}
      ${sRow('Animation intensity', 'Controls homepage cinematic effects, panel reveals, aurora motion and cursor interactions.', sSelect('data-pref="ui.motion"', [['full', 'Full'], ['reduced', 'Reduced'], ['off', 'Off']], p['ui.motion']))}
      ${sRow('Animation speed', 'Scales centralized motion durations.', sSelect('data-pref="ui.motion_speed"', [['0.5', 'Fast (0.5x)'], ['0.75', 'Snappy (0.75x)'], ['1', 'Normal (1x)'], ['1.25', 'Relaxed (1.25x)'], ['1.5', 'Slow (1.5x)']], p['ui.motion_speed'] || '1'))}
      ${sRow('Sidebar', `Show the sidebar (${MOD_KEY}+B). Drag its right edge to resize.`, sSwitch('data-core="sidebar"', pr('ui.sidebar_open')))}
      ${sRow('Sidebar position', 'Choose which side hosts the sidebar.', sSelect('data-pref="ui.sidebar_side"', [['left', 'Left'], ['right', 'Right']], p['ui.sidebar_side'] || 'left'))}
      ${sRow('Sidebar width', `${p['ui.sidebar_width']} px`, `<input type="range" min="220" max="520" step="10" value="${esc(p['ui.sidebar_width'])}" data-range="ui.sidebar_width" aria-label="Sidebar width">`)}
      ${sRow('Theme profile', 'Export or import your appearance settings as a local JSON file.', `<div style="display:flex;gap:8px"><button class="btn small" data-do="export-theme">Export JSON</button><button class="btn small" data-do="import-theme">Import JSON</button><input type="file" id="themefile" accept="application/json,.json" hidden></div>`)}</div>`,
    newtab: () => `<div class="sgroup halo">
      ${sRow('Wallpaper', 'Presets are drawn locally. A chosen image is read from your computer, shrunk, and stored only on this device.', `<div class="walls">${['aurora', 'midnight', 'grid', 'none'].map(w => `<button class="wallbtn ${s.wallpaper_kind === w ? 'on' : ''}" data-do="wall" data-v="${w}" style="background:${WALLS[w]};background-size:${w === 'grid' ? 'auto' : 'cover'}">${w}</button>`).join('')}<button class="wallbtn ${s.wallpaper_kind === 'custom' ? 'on' : ''}" data-do="pickwall">${s.wallpaper_kind === 'custom' ? 'Custom ✓' : 'Choose image…'}</button><input type="file" id="wallfile" accept="image/png,image/jpeg,image/webp" hidden></div>`)}
      ${sRow('Layout', 'Centered is spacious; compact moves everything up.', sSelect('data-pref="ui.nt_layout"', [['centered', 'Centered'], ['compact', 'Compact']], p['ui.nt_layout']))}
      ${sRow('Clock and date', 'Shown on the New Tab page.', sSwitch('data-pref="ui.nt_clock"', pr('ui.nt_clock')))}
      ${sRow('Most visited shortcuts', 'Built from your local history. Nothing is fetched from the internet.', sSwitch('data-pref="ui.nt_shortcuts"', pr('ui.nt_shortcuts')))}
      ${sRow('Recently visited', 'Latest pages from your history.', sSwitch('data-pref="ui.nt_recent"', pr('ui.nt_recent')))}
      ${sRow('Bookmarks', 'Your latest bookmarks.', sSwitch('data-pref="ui.nt_bookmarks"', pr('ui.nt_bookmarks')))}
      ${sRow('Privacy statistics', 'Real session blocking and HTTPS upgrade counts.', sSwitch('data-pref="ui.nt_privacy_stats"', pr('ui.nt_privacy_stats')))}
      ${sRow('Downloads overview', 'Show recent downloads on New Tab.', sSwitch('data-pref="ui.nt_downloads"', pr('ui.nt_downloads')))}</div>`,
    search: () => `<div class="sgroup halo">
      ${sRow('Default search engine', 'Choose the provider used for ordinary address-bar searches. Use !g, !wiki, !yt, !gh or !so for a one-off search.', sSelect('data-pref="search.engine"', [['ddg', 'DuckDuckGo'], ['g', 'Google'], ['b', 'Bing'], ['brave', 'Brave Search'], ['startpage', 'Startpage'], ['ecosia', 'Ecosia'], ['qwant', 'Qwant'], ['mojeek', 'Mojeek'], ['yahoo', 'Yahoo'], ['yandex', 'Yandex'], ['kagi', 'Kagi'], ['searxng', 'SearXNG']], p['search.engine'] || 'ddg'))}
      ${sRow('Suggestions from my data', 'While you type, suggest matching bookmarks and history. This stays on this device; nothing is sent to a search engine.', sSwitch('data-pref="ui.search_suggest"', pr('ui.search_suggest')))}
      <div class="row"><div class="grow"><div class="slabel">Search shortcuts</div><div class="sdesc mono">!g · !b · !ddg · !brave · !wiki · !yt · !gh · !reddit · !so</div></div></div></div>`,
    privacy: () => `<div class="sgroup halo">
      ${sRow('HTTPS-first', 'Upgrade http:// addresses and link navigations to https://. Local addresses are left alone. If a site only supports HTTP it will fail to load (a “continue anyway” option is planned).', sSwitch('data-core="https"', s.https_first))}
      ${sRow('Block known trackers', `Checks the address of each page you navigate to against ${s.privacy_rules} built-in rules. It does not yet filter embedded scripts or images.`, sSwitch('data-core="filter"', s.privacy.filtering_enabled))}
      ${sRow('Generic device profile', 'Present a common Windows-like device profile to websites. This reduces uniqueness; it is not Tor and does not hide your IP address.', sSwitch('data-pref="ui.fingerprint_mode"', pr('ui.fingerprint_mode')))}
      ${sRow('Tor routing <span class="badge soon">Optional · requires Tor</span>', 'Route browser traffic through a locally running Tor SOCKS proxy when configured. This control is disabled until AETHER detects a Tor service; it does not claim anonymity by itself.', sSwitch('data-core="tor"', false, true))}
      ${sRow('Statistics', `${s.privacy.trackers_blocked} navigations blocked · ${s.privacy.https_upgrades} HTTPS upgrades (since this launch)`, '')}
      ${sRow('Browsing history', 'Delete all saved history from this device.', `<button class="btn danger" data-do="clearhist">${ic('trash')}Clear history</button>`)}</div>
      <div class="sgroup halo">
      ${sRow('Browser hardening audit', 'Inspect live security configuration from the running Rust core.', `<button class="btn small" data-do="sec-audit">${ic('shield')}Run audit</button>`)}
      <div id="sec-audit-out" style="padding:0 16px 12px;display:grid;gap:8px"></div>
      ${sRow('Security event center', 'Redacted, bounded in-memory log of security events.', `<div style="display:flex;gap:8px"><button class="btn small" data-do="sec-events">Refresh</button><button class="btn small danger" data-do="sec-events-clear">Clear</button></div>`)}
      <div id="sec-events-out" style="padding:0 16px 12px;display:grid;gap:6px"></div></div>`,
    performance: () => `<div class="sgroup halo">
      ${sRow('Power profile', 'Eco, Balanced or Performance. The choice is saved and shared with the power manager; tab hibernation will use it in Phase 4.', sSelect('data-core="power"', [['Eco', 'Eco'], ['Balanced', 'Balanced'], ['Performance', 'Performance']], s.power_profile))}
      ${sRow('Hibernate inactive tabs <span class="badge soon">Planned · Phase 4</span>', 'Automatically suspend tabs you are not using. Not implemented yet, so there is no control here.', '')}</div>`,
    downloads: () => `<div class="sgroup halo">
      ${sRow('Download location', esc(p['ui.download_dir'] || 'System Downloads folder'), `<button class="btn" data-do="choose-download-folder">${ic('folder')}Choose folder</button>`)}
      ${sRow('Naming', 'Downloads start immediately without a prompt. If a file already exists it is saved as “name (1)”.', '')}
      ${sRow('Download list', `${s.downloads.length} entr${s.downloads.length === 1 ? 'y' : 'ies'} saved. Clearing removes the list only, not the files.`, `<button class="btn" data-do="cleardl">Clear list</button>`)}</div>`,
    startup: () => `<div class="sgroup halo">
      ${sRow('Startup animation', 'Shows the AETHER intro with the real start-up steps. You can skip it with any key or click.', sSwitch('data-pref="ui.startup_anim"', pr('ui.startup_anim')))}
      ${sRow('On launch', 'AETHER opens the New Tab page.', '')}
      ${sRow('Restore previous session', 'Reopen non-private web tabs from the last clean shutdown.', sSwitch('data-pref="ui.restore_session"', pr('ui.restore_session')))}
      ${sRow('Hibernate inactive tabs', 'Automatically suspend background web tabs after inactivity. Active, pinned and private tabs are excluded.', sSwitch('data-pref="ui.hibernate_inactive"', pr('ui.hibernate_inactive')))}
      ${sRow('Restore previous session <span class="badge soon">Planned · Phase 3</span>', 'Reopen the tabs from last time. Not implemented yet.', '')}</div>`,
    advanced: () => `<div class="sgroup halo">
      ${sRow('Data location', 'Bookmarks, history, settings and browser web data are stored here.', `<code class="mono" style="font-size:12px;word-break:break-all;max-width:340px">${esc(s.data_dir)}</code>`)}
      ${sRow('Diagnostics', 'Live numbers from the running browser.', `<div style="text-align:right;font-size:12px">${esc((s.diagnostics.app_version || ''))}<br>${s.tabs.length} tabs · ${s.live_views} live web views</div>`)}
      ${sRow('Reset settings', 'Restore every setting to its default. Bookmarks, history and downloads are kept.', `<button class="btn danger" data-do="reset">Reset…</button>`)}</div>
      <div class="sgroup halo"><table class="keytab">${SHORTCUTS.map(k => `<tr><td>${esc(k[0])}</td><td><span class="kbd">${esc(k[1])}</span></td></tr>`).join('')}</table></div>
      <p class="faint" style="font-size:12px">Shortcuts are fixed for now; rebinding is planned.</p>`
  }[sec]();
  page.innerHTML = `<div class="set ae-panel-enter"><nav class="setnav" aria-label="Settings sections">${SECTIONS.map(x => `<button class="${x[0] === sec ? 'on' : ''}" data-sec="${x[0]}" ${x[0] === sec ? 'aria-current="page"' : ''}>${ic(x[1])}${esc(x[2])}</button>`).join('')}</nav>
    <section class="sset ae-panel-enter"><h2>${esc(SECTIONS.find(x => x[0] === sec)[2])}</h2>${body}</section></div>`;
  page.onchange = (e) => {
    const t = e.target, v = t.type === 'checkbox' ? String(t.checked) : t.value;
    if (t.dataset.pref) send({ action: 'set_pref', key: t.dataset.pref, value: v });
    else if (t.dataset.range) send({ action: 'set_pref', key: t.dataset.range, value: v });
    else if (t.dataset.core === 'theme') send({ action: 'set_theme', theme: v });
    else if (t.dataset.core === 'power') send({ action: 'set_power_profile', profile: v });
    else if (t.dataset.core === 'https') send({ action: 'toggle_https_first', enabled: t.checked });
    else if (t.dataset.core === 'filter') send({ action: 'toggle_filtering', enabled: t.checked });
    else if (t.dataset.core === 'sidebar') { if (t.checked !== pr('ui.sidebar_open')) send({ action: 'toggle_sidebar' }); }
    else if (t.id === 'wallfile' && t.files[0]) chooseWallpaper(t.files[0]);
    else if (t.id === 'themefile' && t.files[0]) {
      const r = new FileReader();
      r.onload = () => {
        try {
          const data = JSON.parse(String(r.result || '{}'));
          if (typeof data.theme === 'string') send({ action: 'set_theme', theme: data.theme });
          const allowed = ['ui.accent', 'ui.radius', 'ui.density', 'ui.tab_style', 'ui.motion', 'ui.motion_speed', 'ui.sidebar_side'];
          allowed.forEach(k => { if (typeof data[k] === 'string') send({ action: 'set_pref', key: k, value: data[k] }); });
          toast('ok', 'Theme settings imported.');
        } catch (_) {
          toast('error', 'Invalid theme JSON file.');
        }
      };
      r.readAsText(t.files[0]);
      t.value = '';
    }
    else if (t.id === 'accent-in') send({ action: 'set_pref', key: 'ui.accent', value: v });
  };
  page.oninput = (e) => { const t = e.target; if (t.dataset.range) { send({ action: 'set_sidebar_width', width: +t.value }); t.closest('.srow').querySelector('.sdesc').textContent = t.value + ' px'; } };
  page.onclick = (e) => {
    const t = e.target.closest('[data-do],[data-sec],[data-url]'); if (!t) return;
    if (t.dataset.sec) { send({ action: 'navigate', url: 'aether://settings#' + t.dataset.sec }); return; }
    if (t.dataset.url) { openUrl(t.dataset.url, e); return; }
    const d = t.dataset.do, v = t.dataset.v;
    if (d === 'accent') send({ action: 'set_pref', key: 'ui.accent', value: v });
    else if (d === 'wall') send({ action: 'set_pref', key: 'ui.wallpaper', value: v });
    else if (d === 'pickwall') $('#wallfile').click();
    else if (d === 'import-theme') $('#themefile').click();
    else if (d === 'export-theme') {
      const payload = {
        theme: s.theme,
        'ui.accent': p['ui.accent'],
        'ui.radius': p['ui.radius'] || 'standard',
        'ui.density': p['ui.density'] || 'comfortable',
        'ui.tab_style': p['ui.tab_style'] || 'rounded',
        'ui.motion': p['ui.motion'] || 'full',
        'ui.motion_speed': p['ui.motion_speed'] || '1',
        'ui.sidebar_side': p['ui.sidebar_side'] || 'left',
      };
      const blob = new Blob([JSON.stringify(payload, null, 2)], { type: 'application/json' });
      const a = document.createElement('a');
      a.href = URL.createObjectURL(blob);
      a.download = 'aether-theme.json';
      a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 1000);
      toast('ok', 'Theme profile exported.');
    }
    else if (d === 'cleardl') send({ action: 'clear_downloads' });
    else if (d === 'choose-download-folder') send({ action: 'choose_download_folder' });
    else if (d === 'sec-audit') send({ action: 'security_audit' });
    else if (d === 'sec-events') send({ action: 'security_events' });
    else if (d === 'sec-events-clear') { send({ action: 'clear_security_events' }); const el = $('#sec-events-out'); if (el) el.innerHTML = ''; }
    else if (d === 'clearhist') confirmDlg('Clear history?', 'All saved browsing history will be deleted from this device.', 'Clear history', () => send({ action: 'clear_history' }));
    else if (d === 'reset') confirmDlg('Reset all settings?', 'Theme, accent, layout, privacy and performance settings return to their defaults. Bookmarks and history are kept.', 'Reset settings', () => send({ action: 'reset_settings' }));
  };
}
// Read a local image, shrink it, and hand it to Rust (which validates type and size).
function chooseWallpaper(file) {
  if (!/^image\/(png|jpeg|webp)$/.test(file.type)) { toast('error', 'Choose a PNG, JPEG or WebP image.'); return; }
  const fr = new FileReader();
  fr.onerror = () => toast('error', 'Could not read that file.');
  fr.onload = () => { const img = new Image();
    img.onerror = () => toast('error', 'That file is not a valid image.');
    img.onload = () => {
      const k = Math.min(1, 1920 / img.width), c = document.createElement('canvas'); c.width = Math.round(img.width * k); c.height = Math.round(img.height * k);
      c.getContext('2d').drawImage(img, 0, 0, c.width, c.height);
      let out = ''; for (const q of [0.82, 0.65, 0.5, 0.35]) { out = c.toDataURL('image/jpeg', q); if (out.length < 1400000) break; }
      if (out.length >= 1400000) toast('error', 'Image is too large even after shrinking.'); else send({ action: 'set_pref', key: 'ui.wallpaper', value: out });
    }; img.src = fr.result; };
  fr.readAsDataURL(file);
}

// ---------------------------------------------------------------- History / Bookmarks / Downloads pages
function pgList(page, name) {
  const cfg = { history: ['History', 'clock', 'Pages you have visited on this device.', 'Search history', () => S().history, 'Clear history'],
    bookmarks: ['Bookmarks', 'bookmark', 'Pages you saved.', 'Search bookmarks', () => S().bookmarks, ''],
    downloads: ['Downloads', 'download', 'Files downloaded in normal (non-private) tabs.', 'Filter downloads', () => S().downloads, 'Clear list'] }[name];
  page.innerHTML = `<div class="pgwrap"><h1>${cfg[0]}</h1><p class="lead">${cfg[2]}</p><div class="listhead"><input class="input" id="flt" placeholder="${cfg[3]}" aria-label="${cfg[3]}">${cfg[5] ? `<button class="btn danger" id="clr-list">${ic('trash')}${cfg[5]}</button>` : ''}</div><div id="items" class="card halo" style="padding:6px"></div></div>`;
  const fill = () => {
    const q = $('#flt').value.trim().toLowerCase(), box = $('#items'), all = cfg[4](), items = all.filter(x => !q || ((x.title || x.filename || '') + ' ' + (x.url || '')).toLowerCase().includes(q));
    if (!items.length) { box.innerHTML = `<div class="empty">${ic(cfg[1])}<b>${q ? 'No matches' : 'Nothing here yet'}</b>${q ? 'Try a different search.' : cfg[2]}</div>`; return; }
    box.innerHTML = items.map(x => name === 'downloads'
      ? `<div class="row"><span class="fav">${ic('download', 12)}</span><span class="grow"><div class="trunc">${esc(x.filename)}</div><div class="meta trunc">${esc(x.url)}</div></span><span class="badge ${x.status === 'completed' ? 'ok' : x.status === 'in_progress' ? 'soon' : 'bad'}">${esc(x.status.replace('_', ' '))}</span><span class="acts" style="display:flex"><button class="icon-btn" data-folder="${x.id}" title="Show in folder" aria-label="Show in folder" ${x.status === 'completed' ? '' : 'disabled'}>${ic('folder')}</button></span></div>`
      : `<div class="row link" role="button" tabindex="0" data-url="${esc(x.url)}"><span class="fav">${esc(AE.letter(x.title, x.url))}</span><span class="grow"><div class="trunc">${esc(x.title || x.url)}</div><div class="meta trunc">${esc(x.url)}${x.visited_at ? ' · ' + esc(AE.when(x.visited_at)) : ''}</div></span>${name === 'bookmarks' ? `<span class="acts"><button class="icon-btn" data-rm="${esc(x.url)}" title="Remove bookmark" aria-label="Remove bookmark">${ic('trash')}</button></span>` : ''}</div>`).join('');
  };
  fill(); $('#flt').oninput = fill;
  page.onclick = (e) => {
    const f = e.target.closest('[data-folder]'), r = e.target.closest('[data-rm]'), u = e.target.closest('[data-url]');
    if (f) send({ action: 'show_in_folder', id: +f.dataset.folder }); else if (r) send({ action: 'remove_bookmark', url: r.dataset.rm }); else if (u) openUrl(u.dataset.url, e);
    else if (e.target.closest('#clr-list')) { if (name === 'history') confirmDlg('Clear history?', 'All saved browsing history will be deleted from this device.', 'Clear history', () => send({ action: 'clear_history' })); else send({ action: 'clear_downloads' }); }
  };
}

// ---------------------------------------------------------------- AETHER Generate (password generator, runs locally, never stored or logged)
const CLASSES = { lower: 'abcdefghijkmnopqrstuvwxyz', upper: 'ABCDEFGHJKLMNPQRSTUVWXYZ', digits: '23456789', symbols: '!@#$%^&*()-_=+[]{};:,.?' };
function randInt(n) { // rejection sampling: no modulo bias
  const lim = Math.floor(4294967296 / n) * n, a = new Uint32Array(1);
  do { crypto.getRandomValues(a); } while (a[0] >= lim); return a[0] % n;
}
function genPassword(len, sets) {
  const pool = sets.map(k => CLASSES[k]); if (!pool.length) return null;
  const all = pool.join(''), out = pool.map(p => p[randInt(p.length)]);
  while (out.length < len) out.push(all[randInt(all.length)]);
  for (let i = out.length - 1; i > 0; i--) { const j = randInt(i + 1); [out[i], out[j]] = [out[j], out[i]]; }
  return out.slice(0, len).join('');
}
const entropyBits = (len, sets) => len * Math.log2(sets.reduce((n, k) => n + CLASSES[k].length, 0) || 1);
function pgGenerate(page) {
  page.innerHTML = `<div class="pgwrap"><h1>AETHER Generate</h1><p class="lead">Create strong random passwords with your browser’s cryptographic random number generator. Passwords are never saved, logged or sent anywhere.</p>
    <div class="card" style="padding:16px"><div class="gen-out"><input class="input" id="g-out" readonly aria-label="Generated password" aria-live="polite"><button class="btn" id="g-copy">${ic('copy')}Copy</button><button class="btn primary" id="g-new">${ic('refresh')}Generate</button></div>
    <div class="meter"><i id="g-bar"></i></div><div class="muted" id="g-str" style="font-size:12px"></div><div class="faint" id="g-warn" style="font-size:12px;margin-top:5px"></div>
    <div class="srow" style="padding-left:0;padding-right:0"><div class="grow"><div class="slabel">Length: <span id="g-len-v">20</span></div></div><input type="range" id="g-len" min="8" max="64" value="20" aria-label="Password length" style="width:260px"></div>
    <div style="display:flex;gap:18px;flex-wrap:wrap">${[['lower', 'abc'], ['upper', 'ABC'], ['digits', '123'], ['symbols', '#$%']].map(c => `<label style="display:flex;gap:8px;align-items:center"><span class="switch"><input type="checkbox" data-set="${c[0]}" checked><i></i></span>${c[1]}</label>`).join('')}</div>
    <p class="faint" style="font-size:12px;margin:14px 0 0">Look-alike characters are excluded. Analysis is local; no password is sent or saved.</p></div></div>`;
  const out = $('#g-out'), len = $('#g-len');
  const sets = () => [...page.querySelectorAll('[data-set]')].filter(c => c.checked).map(c => c.dataset.set);
  const run = () => { const sl = sets(), n = +len.value; $('#g-len-v').textContent = n;
    const pw = genPassword(n, sl); out.value = pw || ''; if (!pw) { $('#g-str').textContent = 'Select at least one character type.'; $('#g-bar').style.width = '0'; return; }
    const b = entropyBits(n, sl), lab = b < 40 ? 'Weak' : b < 60 ? 'Fair' : b < 80 ? 'Strong' : 'Excellent';
    $('#g-bar').style.width = Math.min(100, b / 1.4) + '%'; $('#g-bar').style.background = b < 40 ? 'var(--danger)' : b < 60 ? 'var(--warn)' : 'var(--ok)'; $('#g-str').textContent = `${lab} · about ${Math.round(b)} bits of entropy`; const warnings = []; if (n < 12) warnings.push('Use at least 12 characters.'); if (sl.length < 3) warnings.push('Use three or more character types.'); $('#g-warn').textContent = warnings.join(' '); };
  $('#g-new').onclick = run; len.oninput = run; page.querySelectorAll('[data-set]').forEach(c => c.onchange = run);
  $('#g-copy').onclick = () => { if (!out.value) return; copyText(out.value).then(() => toast('ok', 'Password copied'), () => toast('error', 'Could not access the clipboard')); };
  run();
}

// ---------------------------------------------------------------- About / missing
function pgCyber(page, _name, sec) {
  const s = S(), p = s.privacy || {}, at = activeTab() || {};
  sec = ['overview', 'password'].includes(sec) ? sec : 'overview';
  const isHttps = String(at.url || '').startsWith('https://');
  const statusBadge = (ok, yes, no) => `<span class="badge ${ok ? 'ok' : 'warn'}">${ok ? yes : no}</span>`;
  const overviewHtml = `
      <div class="nt-stats" style="margin-bottom:16px">
        <div class="nt-stat"><b>${Number(p.trackers_blocked || 0)}</b><span>Blocked requests (session)</span></div>
        <div class="nt-stat"><b>${Number(p.https_upgrades || 0)}</b><span>HTTPS upgrades (session)</span></div>
        <div class="nt-stat"><b>${Number(s.privacy_rules || 0)}</b><span>Active filter rules</span></div>
        <div class="nt-stat"><b>${Number((s.downloads || []).length)}</b><span>Downloads recorded</span></div>
      </div>
      <div class="sgroup halo">
        ${sRow('HTTPS-first navigation', 'Upgrade plain HTTP navigations to HTTPS automatically.', sSwitch('data-core="https"', s.https_first))}
        ${sRow('AETHER Shields filtering', 'Block known ad and tracker requests using Brave adblock-rust.', sSwitch('data-core="filter"', p.filtering_enabled))}
        ${sRow('Active tab protocol', esc(at.url || 'New Tab'), statusBadge(isHttps, 'HTTPS', 'INTERNAL / HTTP'))}
        ${sRow('AETHER MAX mode', 'Ephemeral session flag. Private tabs close when MAX ends.', s.max_active ? `<div style="display:flex;gap:8px"><button class="btn small" data-do="refresh-network">Refresh network</button><button class="btn small danger" data-do="exit-max">Exit MAX</button></div>` : `<button class="btn small" data-do="enter-max">Enter MAX</button>`)}
      </div>
      <div class="sgroup halo">
        ${sRow('Browser hardening audit', 'Real configuration check from the running Rust core.', `<button class="btn small" data-do="sec-audit">${ic('shield')}Run audit</button>`)}
        <div id="sec-audit-out" style="padding:0 16px 12px;display:grid;gap:8px"></div>
        ${sRow('Security event center', 'Redacted, bounded in-memory log (max 500 entries).', `<div style="display:flex;gap:8px"><button class="btn small" data-do="sec-events">Refresh</button><button class="btn small danger" data-do="sec-events-clear">Clear</button></div>`)}
        <div id="sec-events-out" style="padding:0 16px 12px;display:grid;gap:6px"></div>
      </div>
      <p class="faint" style="font-size:12px;margin-top:12px">All counters reflect live runtime state from this browser session. No fake statistics or external history uploads.</p>`;
  page.innerHTML = `<div class="set ae-panel-enter">
    <nav class="setnav" aria-label="Cybersecurity Center">
      <button class="${sec === 'overview' ? 'on' : ''}" data-csec="overview" ${sec === 'overview' ? 'aria-current="page"' : ''}>${ic('shield')}Overview</button>
      <button class="${sec === 'password' ? 'on' : ''}" data-csec="password" ${sec === 'password' ? 'aria-current="page"' : ''}>${ic('key')}Password Lab</button>
      <button data-do="open-veil">${ic('activity')}Live Network</button>
      <button data-do="open-radar">${ic('globe')}Site Radar</button>
      <button data-url="aether://settings#privacy">${ic('lock')}Privacy Settings</button>
    </nav>
    <section class="sset ae-panel-enter">
      <div style="display:flex;align-items:center;justify-content:space-between;gap:12px;margin-bottom:12px">
        <div style="display:flex;align-items:center;gap:10px">
          ${(AE.navStack && AE.navStack.length) ? `<button class="btn small" data-do="nav-rollback" title="Return to previous view">${ic('back', 14)}Back</button>` : ''}
          <h2 style="margin:0">Cybersecurity Center</h2>
        </div>
        <span class="badge ${s.https_first && p.filtering_enabled ? 'ok' : 'warn'}">${s.https_first && p.filtering_enabled ? 'PROTECTED' : 'ATTENTION REQUIRED'}</span>
      </div>
      <div id="cyber-body">${sec === 'overview' ? overviewHtml : ''}</div>
    </section>
  </div>`;
  if (sec === 'password' && typeof pgGenerate === 'function') {
    const bodyEl = $('#cyber-body');
    if (bodyEl) pgGenerate(bodyEl);
  }
  page.onchange = (e) => {
    const t = e.target;
    if (t.dataset.core === 'https') send({ action: 'toggle_https_first', enabled: t.checked });
    else if (t.dataset.core === 'filter') send({ action: 'toggle_filtering', enabled: t.checked });
  };
  page.onclick = (e) => {
    const t = e.target.closest('[data-do],[data-url],[data-csec]'); if (!t) return;
    if (t.dataset.csec) { send({ action: 'navigate', url: 'aether://cyber#' + t.dataset.csec }); return; }
    if (t.dataset.url) { openUrl(t.dataset.url, e); return; }
    const d = t.dataset.do;
    if (d === 'sec-audit') send({ action: 'security_audit' });
    else if (d === 'nav-rollback') {
      const target = AE.navStack && AE.navStack.pop();
      if (target) send({ action: 'navigate', url: 'aether://' + target.replace(/#$/, '') });
    }
    else if (d === 'sec-events') send({ action: 'security_events' });
    else if (d === 'sec-events-clear') { send({ action: 'clear_security_events' }); const el = $('#sec-events-out'); if (el) el.innerHTML = ''; }
    else if (d === 'enter-max') send({ action: 'enter_max' });
    else if (d === 'exit-max') send({ action: 'exit_max' });
    else if (d === 'refresh-network') confirmDlg('Refresh network lease?', 'AETHER will release and renew this computer’s network lease. Your connection may briefly drop and every app will be affected.', 'Run commands', () => send({ action: 'refresh_network_lease' }));
    else if (d === 'open-veil') send({ action: 'open_sidebar', section: 'veil' });
    else if (d === 'open-radar') send({ action: 'open_sidebar', section: 'radar' });
  };
  if (sec === 'overview') {
    send({ action: 'security_audit' });
    send({ action: 'security_events' });
  }
}

function pgAbout(page) {
  const d = S().diagnostics || {};
  page.innerHTML = `<div class="about">${logo(96, 'abl')}<h1 style="font:600 28px var(--font-display);letter-spacing:.4em;margin:10px 0 4px;padding-left:.4em">AETHER</h1><p class="muted">Privacy-first desktop browser</p>
    <p class="muted" style="font-size:12px">${esc(d.app_version || '')} · Rust · Tao + Wry · ${IS_MAC ? 'WKWebView' : 'Microsoft Edge WebView2'}</p><p class="faint" style="max-width:520px;margin:18px auto;font-size:12px">Free and open source. No account, no telemetry, no injected ads. Everything you save stays on this device.</p>
    <button class="btn" data-url="aether://newtab">Back to New Tab</button></div>`;
  page.onclick = (e) => { const t = e.target.closest('[data-url]'); if (t) openUrl(t.dataset.url); };
}
function pgMissing(page) {
  page.innerHTML = `<div class="about"><div class="empty">${ic('alert')}<b>This page does not exist</b>${esc(activeTab().url)}</div><button class="btn" data-url="aether://newtab">New Tab</button></div>`;
  page.onclick = (e) => { const t = e.target.closest('[data-url]'); if (t) openUrl(t.dataset.url); };
}

// ---------------------------------------------------------------- halo / tilt / magnet (delegated on #page; one passive listener, rAF-throttled)
(function () {
  const page = document.getElementById('page'); let raf = 0, ev = null;
  const motionFull = () => document.documentElement.getAttribute('data-motion') === 'full';
  function apply() {
    raf = 0; if (!ev) return; const e = ev; ev = null;
    const h = e.target.closest && e.target.closest('.halo'); if (h) {
      const r = h.getBoundingClientRect(); h.style.setProperty('--mx', (e.clientX - r.left) + 'px'); h.style.setProperty('--my', (e.clientY - r.top) + 'px');
      if (h.classList.contains('tilt') && motionFull()) { h.style.setProperty('--ry', (((e.clientX - r.left) / r.width - .5) * 10).toFixed(2) + 'deg'); h.style.setProperty('--rx', ((.5 - (e.clientY - r.top) / r.height) * 10).toFixed(2) + 'deg'); }
    }
    const m = e.target.closest && e.target.closest('.magnet'); if (m && motionFull()) { const r = m.getBoundingClientRect(); m.style.transform = `translate(${((e.clientX - r.left) / r.width - .5) * 8}px,${((e.clientY - r.top) / r.height - .5) * 6}px)`; }
  }
  page.addEventListener('pointermove', (e) => { ev = e; if (!raf) raf = requestAnimationFrame(apply); }, { passive: true });
  page.addEventListener('pointerout', (e) => { const t = e.target.closest && e.target.closest('.tilt,.magnet'); if (t && !t.contains(e.relatedTarget)) { t.style.removeProperty('--rx'); t.style.removeProperty('--ry'); if (t.classList.contains('magnet')) t.style.transform = ''; } }, { passive: true });
})();

// ---------------------------------------------------------------- Live Security Audit & Event Center callbacks
window.__aetherSecurityAudit = (findings) => {
  const el = document.getElementById('sec-audit-out');
  if (!el) return;
  if (!Array.isArray(findings) || !findings.length) { el.innerHTML = '<div class="faint" style="font-size:12px">No findings returned.</div>'; return; }
  el.innerHTML = findings.map(f => {
    const cls = f.severity === 'ok' ? 'ok' : (f.severity === 'warn' ? 'warn' : 'soon');
    return `<div class="row" style="align-items:flex-start;padding:8px 10px;background:var(--bg-2);border:1px solid var(--line)"><div class="grow"><div style="display:flex;align-items:center;gap:8px;margin-bottom:2px"><b>${esc(f.title)}</b><span class="badge ${cls}">${esc(f.status)}</span></div><div class="meta">${esc(f.detail)}</div><div class="faint" style="font-size:11px;margin-top:2px">${esc(f.remediation)}</div></div></div>`;
  }).join('');
};
window.__aetherSecurityEvents = (events) => {
  const el = document.getElementById('sec-events-out');
  if (!el) return;
  if (!Array.isArray(events) || !events.length) { el.innerHTML = '<div class="faint" style="font-size:12px">No security events recorded in this session.</div>'; return; }
  el.innerHTML = events.slice(0, 50).map(ev => `<div class="row" style="padding:6px 10px;background:var(--bg-2);border:1px solid var(--line)"><span class="badge">${esc(ev.category)}</span><span class="grow trunc" style="font-size:12px">${esc(ev.detail)}</span><span class="meta">${esc(AE.when(ev.at))}</span></div>`).join('');
};
