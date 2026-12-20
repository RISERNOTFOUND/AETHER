// ---- shared by chrome.html and sidebar.html -------------------------------------------------
const send = (m) => { try { window.ipc.postMessage(JSON.stringify(m)); } catch (_) {} };
const IS_MAC = /Mac|iPhone|iPad|iPod/.test(navigator.platform || navigator.userAgent);
const MOD_KEY = IS_MAC ? '⌘' : 'Ctrl';

// Page-controlled strings (titles, URLs) must never reach innerHTML unescaped.
function esc(v) {
  return String(v ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
}

const ICONS = {
  back: '<path d="M15 5l-7 7 7 7"/>', forward: '<path d="M9 5l7 7-7 7"/>',
  reload: '<path d="M20 11a8 8 0 10-2.3 5.7M20 4v7h-7"/>', stop: '<path d="M6 6l12 12M18 6L6 18"/>',
  home: '<path d="M4 11l8-7 8 7v9a1 1 0 01-1 1h-4v-6H9v6H5a1 1 0 01-1-1z"/>',
  lock: '<rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 018 0v3"/>',
  unlock: '<rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 017.5-2"/>',
  shield: '<path d="M12 3l8 3v6c0 4.5-3.2 8-8 9-4.8-1-8-4.5-8-9V6z"/><path d="M9 12l2 2 4-4"/>',
  bookmark: '<path d="M7 4h10a1 1 0 011 1v15l-6-4-6 4V5a1 1 0 011-1z"/>',
  download: '<path d="M12 4v11M7 11l5 5 5-5M5 20h14"/>', layers: '<path d="M12 3l9 5-9 5-9-5z"/><path d="M3 13l9 5 9-5"/>',
  sidebar: '<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16"/>',
  menu: '<circle cx="12" cy="5" r="1.2"/><circle cx="12" cy="12" r="1.2"/><circle cx="12" cy="19" r="1.2"/>',
  plus: '<path d="M12 5v14M5 12h14"/>', close: '<path d="M6 6l12 12M18 6L6 18"/>',
  search: '<circle cx="11" cy="11" r="6.5"/><path d="M20 20l-4-4"/>', clock: '<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/>',
  notes: '<path d="M6 3h9l4 4v14H6z"/><path d="M14 3v5h5M9 13h7M9 17h5"/>', list: '<path d="M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01"/>',
  activity: '<path d="M3 12h4l3-8 4 16 3-8h4"/>', settings: '<circle cx="12" cy="12" r="3"/><path d="M19 12a7 7 0 00-.1-1.2l2-1.5-2-3.4-2.3.9a7 7 0 00-2-1.2L14.2 3h-4l-.4 2.6a7 7 0 00-2 1.2l-2.3-.9-2 3.4 2 1.5A7 7 0 005 12a7 7 0 00.1 1.2l-2 1.5 2 3.4 2.3-.9a7 7 0 002 1.2l.4 2.6h4l.4-2.6a7 7 0 002-1.2l2.3.9 2-3.4-2-1.5c.1-.4.1-.8.1-1.2z"/>',
  min: '<path d="M5 12h14"/>', max: '<rect x="5" y="5" width="14" height="14" rx="1.5"/>',
  restore: '<rect x="4" y="8" width="12" height="12" rx="1.5"/><path d="M8 8V5a1 1 0 011-1h10a1 1 0 011 1v10a1 1 0 01-1 1h-3"/>',
  chevron: '<path d="M9 5l7 7-7 7"/>', pin: '<path d="M9 4h6l-1 6 3 3H7l3-3zM12 13v7"/>',
  copy: '<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M4 16V6a2 2 0 012-2h10"/>',
  check: '<path d="M5 12l5 5 9-10"/>', alert: '<path d="M12 4l9 16H3z"/><path d="M12 10v4M12 17h.01"/>',
  folder: '<path d="M3 7a2 2 0 012-2h4l2 2h8a2 2 0 012 2v9a2 2 0 01-2 2H5a2 2 0 01-2-2z"/>',
  trash: '<path d="M5 7h14M10 7V4h4v3M7 7l1 13h8l1-13"/>', mask: '<path d="M3 9c3-3 15-3 18 0v3c0 4-4 7-9 7s-9-3-9-7z"/><circle cx="8.5" cy="12" r="1.4"/><circle cx="15.5" cy="12" r="1.4"/>',
  zoomin: '<circle cx="11" cy="11" r="6.5"/><path d="M20 20l-4-4M11 8v6M8 11h6"/>', zoomout: '<circle cx="11" cy="11" r="6.5"/><path d="M20 20l-4-4M8 11h6"/>',
  full: '<path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"/>', print: '<path d="M7 9V4h10v5M7 17H5a1 1 0 01-1-1v-5a2 2 0 012-2h12a2 2 0 012 2v5a1 1 0 01-1 1h-2"/><rect x="7" y="14" width="10" height="6"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/>', power: '<path d="M12 3v9M6.5 6.5a8 8 0 1011 0"/>',
  key: '<circle cx="8" cy="15" r="4"/><path d="M11 12l9-9M16 7l3 3"/>', globe: '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18"/>',
  star: '<path d="M12 4l2.5 5.2 5.7.8-4.1 4 1 5.7-5.1-2.7-5.1 2.7 1-5.7-4.1-4 5.7-.8z"/>', external: '<path d="M14 4h6v6M20 4l-9 9M18 14v5H5V6h5"/>',
  refresh: '<path d="M4 12a8 8 0 0114-5l2 2M20 4v5h-5M20 12a8 8 0 01-14 5l-2-2M4 20v-5h5"/>',
};
function ic(name, size) {
  const s = size ? ` style="width:${size}px;height:${size}px"` : '';
  return `<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"${s}>${ICONS[name] || ''}</svg>`;
}
// Original AETHER mark (hexagon ring + "A" + dot); `id` keeps gradient ids unique per instance.
function logo(size, id) {
  id = id || 'lg';
  return `<svg width="${size}" height="${size}" viewBox="0 0 64 64" role="img" aria-label="AETHER logo"><defs>
    <linearGradient id="${id}" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#3b82f6"/><stop offset="1" stop-color="#22d3ee"/></linearGradient></defs>
    <path d="M32 4l24 14v28L32 60 8 46V18z" fill="none" stroke="url(#${id})" stroke-width="3.4" stroke-linejoin="round"/>
    <path d="M32 16L19 46M32 16l13 30" fill="none" stroke="url(#${id})" stroke-width="3.6" stroke-linecap="round"/>
    <circle cx="32" cy="38" r="3.6" fill="url(#${id})"/></svg>`;
}

const AE = { state: null, hostOf(u) { try { return new URL(u).hostname.replace(/^www\./, ''); } catch (_) { return u; } } };
AE.letter = (t, u) => (AE.hostOf(u || '') || t || '?').charAt(0);
AE.when = (iso) => { try { return new Date(iso.replace(' ', 'T') + (/Z|[+-]\d\d:?\d\d$/.test(iso) ? '' : 'Z')).toLocaleString([], { dateStyle: 'medium', timeStyle: 'short' }); } catch (_) { return iso || ''; } };

function applyPrefs(s) {
  const r = document.documentElement, p = s.prefs || {};
  const prefersLight = window.matchMedia && matchMedia('(prefers-color-scheme: light)').matches;
  const effectiveTheme = s.theme === 'system' ? (prefersLight ? 'light' : 'midnight') : s.theme;
  if (r.getAttribute('data-theme') !== effectiveTheme) {
    r.classList.add('theme-xfade');
    r.setAttribute('data-theme', effectiveTheme);
    setTimeout(() => r.classList.remove('theme-xfade'), 260);
  }
  const reduce = window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches;
  r.setAttribute('data-motion', p['ui.motion'] === 'full' && reduce ? 'reduced' : (p['ui.motion'] || 'full'));
  r.style.setProperty('--motion-scale', p['ui.motion_speed'] || '1');
  r.setAttribute('data-density', p['ui.density'] || 'comfortable');
  r.setAttribute('data-tabstyle', p['ui.tab_style'] || 'rounded');
  r.setAttribute('data-radius', p['ui.radius'] || 'standard');
  r.setAttribute('data-sidebar-side', p['ui.sidebar_side'] || 'left');
  if (p['ui.accent']) r.style.setProperty('--accent', p['ui.accent']);
}

// Pause decorative animation while the window is hidden.
document.addEventListener('visibilitychange', () => document.documentElement.classList.toggle('paused', document.hidden));

window.__aetherSync = (s) => { AE.state = s; applyPrefs(s); if (window.onState) window.onState('full'); };
window.__aetherTabs = (t) => { if (!AE.state) { AE.pending = t; return; } Object.assign(AE.state, t); if (window.onState) window.onState('tabs'); };

function toast(kind, text, ms) {
  let box = document.getElementById('toasts');
  if (!box) { box = document.createElement('div'); box.id = 'toasts'; box.setAttribute('role', 'status'); document.body.appendChild(box); }
  const el = document.createElement('div'); el.className = 'toast ' + kind; el.textContent = text; box.appendChild(el);
  while (box.children.length > 3) box.firstChild.remove();
  setTimeout(() => { el.classList.add('out'); setTimeout(() => el.remove(), 220); }, ms || 3600);
}
window.__aetherNotice = (n) => toast(n.kind, n.kind === 'blocked' ? 'Blocked by AETHER Shield: ' + n.detail : n.detail);

// Clipboard write with a fallback for contexts where navigator.clipboard is unavailable.
function copyText(text) {
  if (navigator.clipboard && navigator.clipboard.writeText) return navigator.clipboard.writeText(text);
  return new Promise((res, rej) => {
    const t = document.createElement('textarea'); t.value = text; t.style.cssText = 'position:fixed;opacity:0'; document.body.appendChild(t); t.select();
    let okc = false; try { okc = document.execCommand('copy'); } catch (_) {} t.remove(); okc ? res() : rej(new Error('copy failed'));
  });
}
