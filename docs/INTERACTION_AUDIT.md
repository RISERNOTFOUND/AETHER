# AETHER Phase 2 — interaction audit

Every interactive element, its event, the IPC command it sends, implementation status, error handling and persistence.
**Status key:** ✅ implemented and covered by a headless UI test + Rust compile/unit tests · 🖥 additionally needs a Windows run to confirm native behaviour (marked per row) · ⛔ intentionally disabled / labelled *Planned* (no fake behaviour).
"Errors" = what the user sees if it fails. "Persists" = survives restart.

## Title bar and window
| Control | Event → IPC | Status | Errors | Persists |
|---|---|---|---|---|
| Minimise / Maximise-Restore / Close | click → `window_minimize` / `window_toggle_maximize` / `window_close` | ✅🖥 | n/a (native) | — |
| Drag region (empty title area) | mousedown → `window_drag` (buttons and tabs excluded) | ✅🖥 | — | — |
| Double-click title area | dblclick → `window_toggle_maximize` | ✅🖥 | — | — |
| Window edges / corners | native hit-test via 6 px inset | 🖥 only | — | — |
| AETHER logo | click → `navigate aether://newtab` | ✅ | toast | — |

## Tabs
| Control | Event → IPC | Status | Errors | Persists |
|---|---|---|---|---|
| Tab body | mousedown → `switch_tab` (Enter/Space too) | ✅ | — | — |
| Tab ✕ / middle-click / Ctrl+W | `close_tab` | ✅ | — | — |
| New tab (+, Ctrl+T) | `new_tab` | ✅ | — | — |
| Drag to reorder | dragstart/over/drop → `move_tab {id,to}` | ✅ (Rust enforces pinned block, unit-tested) | ignored if invalid | session only |
| Context menu: Reload / Duplicate / Pin / Copy address / Close / Close others / Reopen | `reload_tab` / `duplicate_tab` / `pin_tab` / clipboard / `close_tab` / `close_others` / `restore_tab` | ✅ | copy failure toast | session only |
| Scroll wheel on strip | scrolls overflow | ✅ | — | — |

## Toolbar and omnibox
| Control | Event → IPC | Status | Errors | Persists |
|---|---|---|---|---|
| Back / Forward | `back` / `forward` (disabled from real history state) | ✅🖥 | — | — |
| Reload ⇄ Stop (F5, Esc) | `reload` / `stop` | ✅🖥 | — | — |
| Home | `navigate aether://newtab` | ✅ | — | — |
| Omnibox Enter | `navigate` (Rust decides URL vs DuckDuckGo search, HTTPS-first) | ✅ | toast for invalid input / blocked | — |
| Omnibox typing | `suggest` → local bookmarks + history | ✅ | empty list | pref `ui.search_suggest` |
| ↑ ↓ Enter Esc, clear ✕, focus (Ctrl+L) | local + `open_url` / `navigate` | ✅ | — | — |
| Security icon | popover with real URL/connection/stats | ✅ | — | — |
| Bookmark (Ctrl+D) | `toggle_bookmark` (disabled on internal pages) | ✅ | error toast on DB failure | DB |
| Downloads | popover (real list); row button → `show_in_folder` | ✅🖥 | toast if file missing | DB |
| Shield | popover: live toggles `toggle_filtering`, `toggle_https_first`; link to settings | ✅ | error toast, control snaps back | settings table |
| Workspaces | **disabled** with explanatory tooltip | ⛔ | — | — |
| Sidebar toggle (Ctrl+B) | `toggle_sidebar` | ✅🖥 | error toast | `ui.sidebar_open` |
| Main menu → New tab, New private tab, Reopen closed | `new_tab`, `restore_tab` | ✅ | — | — |
| Menu → Bookmarks / History / Downloads | `open_sidebar` | ✅🖥 | — | `ui.sidebar_section` |
| Menu → Zoom − / % / + (Ctrl +/−/0) | `zoom` (disabled on internal pages) | ✅🖥 | toast | session only |
| Menu → Full screen (F11) | `toggle_fullscreen` | ✅🖥 | — | — |
| Menu → Print (Ctrl+P) | `print` (disabled on internal pages) | ✅🖥 | toast | — |
| Menu → AETHER Generate / Command centre / Settings / About | navigate / local | ✅ | — | — |
| Menu → Exit | `exit` | ✅🖥 | — | — |
| Menu → New Window | **not offered** (unsupported) | ⛔ | — | — |
| Command Centre (Ctrl+Shift+P) | 40+ commands → the same IPC actions as above | ✅ | per action | recent list in `localStorage` (UI convenience) |
| Page-focused shortcuts (Ctrl+T/W/Shift+T/L/D/Shift+P/B, F11, Ctrl+,) | page script → `key` (allow-listed in Rust) | ✅🖥 | ignored if not allow-listed | — |

## New Tab page
| Control | Event → IPC | Status | Persists |
|---|---|---|---|
| Search box / Search button | submit → `navigate` | ✅ | — |
| Most-visited tiles, recent rows, bookmark rows (Ctrl-click = new tab) | `open_url` | ✅ (real data; empty state when none) | DB |
| Quick actions (Bookmarks, History, Downloads, Generate, Customise) | `open_sidebar` / `open_url` | ✅ | — |
| Clock / date | local time, once per minute | ✅ | — |

## Sidebar
| Control | Event → IPC | Status | Errors | Persists |
|---|---|---|---|---|
| Section rail | `set_pref ui.sidebar_section` | ✅ | error toast | ✅ |
| Close ✕ | `toggle_sidebar` | ✅ | — | ✅ |
| Resize grip (pointer or ←/→ keys) | live `set_sidebar_width`, final `set_pref ui.sidebar_width` (220–520) | ✅ / 🖥 pointer capture | clamped | ✅ |
| Bookmarks: open, remove, filter | `open_url`, `remove_bookmark` | ✅ | toast | DB |
| History: open, filter, Clear (two-click confirm) | `open_url`, `clear_history` | ✅ | toast | DB |
| Downloads: show in folder, Clear list, filter | `show_in_folder`, `clear_downloads` | ✅🖥 | toast | DB |
| Notes: type | debounced `set_pref ui.notes` (≤ 20 000 bytes) | ✅ | error toast | ✅ |
| Privacy Centre toggles | `toggle_filtering`, `toggle_https_first` | ✅ | toast | ✅ |
| Resource Monitor | exact counts from Rust state | ✅ (no CPU/memory shown) | — | — |
| Workspaces, Reading List | informational panel labelled *Planned* | ⛔ | — | — |

## Settings page (`aether://settings#…`)
| Setting | IPC | Status | Persists |
|---|---|---|---|
| Theme (6) | `set_theme` | ✅ | ✅ |
| Accent swatches + custom colour | `set_pref ui.accent` (validated `#rrggbb`) | ✅ | ✅ |
| Density, Tab shape, Animation intensity | `set_pref ui.density / ui.tab_style / ui.motion` | ✅ | ✅ |
| Sidebar on/off, width | `toggle_sidebar`, `set_sidebar_width` + `set_pref` | ✅🖥 | ✅ |
| Wallpaper preset / local image / layout / clock / shortcuts / recent / bookmarks | `set_pref ui.wallpaper / ui.nt_*` (image validated: PNG/JPEG/WebP data URL ≤ 1.5 MB) | ✅ | ✅ |
| Default search engine | **disabled** (DuckDuckGo only) | ⛔ | — |
| Suggestions from my data | `set_pref ui.search_suggest` | ✅ | ✅ |
| HTTPS-first, Block trackers | `toggle_https_first`, `toggle_filtering` | ✅ | ✅ |
| Clear history (confirm) / Clear download list | `clear_history` / `clear_downloads` | ✅ | DB |
| Power profile | `set_power_profile` | ✅ saved; hibernate not yet using it | ✅ |
| Hibernate, Restore session | **no control**, labelled *Planned* | ⛔ | — |
| Download location / naming | information only | ✅ | — |
| Startup animation | `set_pref ui.startup_anim` | ✅ | ✅ |
| Shortcuts table, data location, diagnostics | information only | ✅ | — |
| Reset settings (confirm) | `reset_settings` | ✅ (unit-tested persistence) | ✅ |
| Wallpaper pick failure / invalid values | Rust validation error → toast, UI reverts to real state | ✅ | — |

## Other pages
History / Bookmarks / Downloads pages (filter, open, remove, show in folder, clear), AETHER Generate (length, 4 classes, regenerate, copy; nothing stored or sent), About, unknown-page fallback: ✅.

## Startup overlay
Skip button, click, any key → dismiss ✅; auto-ends; disabled by setting; steps/timings are real measurements from Rust ✅.
