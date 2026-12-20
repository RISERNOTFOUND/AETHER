// Headless DOM harness: assembles ui/*.html exactly like src/app.rs and mocks window.ipc.
const { JSDOM } = require('jsdom'); const fs = require('fs'); const path = require('path');
const UI = path.join(__dirname, '..', '..', 'ui');
const rd = (f) => fs.readFileSync(path.join(UI, f), 'utf8');
function assemble(f) { return rd(f).replace('/*@CSS*/', () => rd('aether.css')).replace('//@COMMON', () => rd('common.js')).replace('//@PAGES', () => rd('pages.js')); }
function load(file) {
  const sent = [];
  const dom = new JSDOM(assemble(file), { runScripts: 'dangerously', pretendToBeVisual: true, url: 'https://aether.test/',
    beforeParse(w) {
      w.ipc = { postMessage: (m) => sent.push(JSON.parse(m)) };
      if (!w.crypto || !w.crypto.getRandomValues) Object.defineProperty(w, 'crypto', { value: require('crypto').webcrypto });
      w.HTMLElement.prototype.scrollIntoView = function () {};
      w.navigator.clipboard = { writeText: (t) => { w.__clip = t; return Promise.resolve(); } };
    } });
  return { w: dom.window, d: dom.window.document, sent, last: () => sent[sent.length - 1], take: () => sent.splice(0) };
}
const tab = (o) => Object.assign({ id: 't1', title: 'New Tab', url: 'aether://newtab', is_loading: false, is_suspended: false, is_private: false, last_active_unix: 0, favicon: null, can_go_back: false, can_go_forward: false, pinned: false }, o);
const PREFS = { 'ui.accent': '#3b82f6', 'ui.density': 'comfortable', 'ui.motion': 'full', 'ui.tab_style': 'rounded', 'ui.sidebar_open': 'false', 'ui.sidebar_width': '300', 'ui.sidebar_section': 'bookmarks', 'ui.startup_anim': 'true', 'ui.search_suggest': 'true', 'ui.nt_clock': 'true', 'ui.nt_shortcuts': 'true', 'ui.nt_recent': 'true', 'ui.nt_bookmarks': 'true', 'ui.nt_layout': 'centered', 'ui.notes': '' };
function state(o) {
  const tabs = (o && o.tabs) || [tab({})];
  const st = Object.assign({ tabs, active_tab_id: tabs[0].id, current_url: tabs[0].url, is_bookmarked: false, zoom: 1, zoom_supported: false, can_reopen: false, live_views: 0,
    privacy: { trackers_blocked: 2, https_upgrades: 1, filtering_enabled: true }, privacy_rules: 22, power_profile: 'Balanced', https_first: true, theme: 'midnight', prefs: Object.assign({}, PREFS, (o && o.prefs) || {}),
    wallpaper_kind: 'aurora', bookmarks: [], history: [], downloads: [], top_sites: [], diagnostics: { app_version: '0.1.0' }, startup: [{ label: 'Data folder ready', ms: 3 }, { label: 'Interface loaded', ms: 40 }],
    maximized: false, fullscreen: false, sidebar_width: 300, data_dir: 'C:\\Users\\x\\AppData\\Local\\Aether' }, o || {});
  st.prefs = Object.assign({}, PREFS, (o && o.prefs) || {});
  return st;
}
module.exports = { load, state, tab, PREFS };
