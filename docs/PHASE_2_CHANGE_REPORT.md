# PROJECT AETHER — Phase 2 Change Report: Complete UI Foundation

Built on the Phase 1 engine (per-tab WebViews). Windows/WebView2 runtime verification remains
the responsibility of the person performing the release build. If something is
broken at launch, please first check Phase 1's checklist items (tabs, navigation) so we can tell
which phase a problem belongs to.

## 0. Honest status summary

| Level | What it covers |
|---|---|
| **Environment-tested** | Everything Rust except the GUI shell: 28 unit tests pass on Linux (storage, tab manager, preferences + validation, persistence across restart, settings reset, HTTPS-first rules, paths, downloads, icon). The whole workspace **type-checks and is clippy-clean for Windows** (`x86_64-pc-windows-gnu`) against the real wry 0.50.5 / tao 0.32.8 APIs. All UI JavaScript (3 HTML files, ~2,000 lines) is exercised by **170 headless-DOM checks** with a mocked IPC channel (tabs, drag-reorder, window-control events, omnibox, menus, command centre, every setting, New Tab, lists, generator, sidebar, startup overlay, hostile-input safety). |
| **Implemented, code-inspected, NOT run** | Everything that needs a real window + WebView2: native window controls, dragging/resizing, layout of the child WebViews, the sidebar WebView, overlay mode, focus, zoom, print, fullscreen, downloads, favicon loading, the visual result. |
| **Not verified at all** | How it *looks*. No display or screenshots were available, so spacing, contrast and animation feel are unreviewed. Performance (startup, memory, CPU) is **not measured**. |

## 1. What was delivered

### Window system
* Native title bar removed; custom title bar with AETHER logo, tab strip and Minimise / Maximise-Restore / Close.
* Controls call real tao operations (`set_minimized`, `set_maximized`, close → orderly shutdown). Drag region calls `drag_window()`; double-click toggles maximise; the maximise icon reflects the real state (pushed from Rust on every resize).
* Resizing uses tao's own border hit-testing: all WebViews are inset 6 px from the window edge (0 when maximised/fullscreen) so Windows receives the edge mouse events. Minimum size 720×480.
* Procedurally generated window/taskbar icon (no image files, no new crates). Logo also in `assets/aether-logo.svg`.

### Design system (`ui/aether.css`, documented in `docs/DESIGN_SYSTEM.md`)
Colour/spacing/radius/type/elevation/motion/density tokens, six themes (Midnight, Obsidian, Arctic Blue, Cyber Neon, OLED Black, Light), user accent colour, shared component styles. Original logo (hexagon + "A" + node) and wordmark.

### Tabs (driven by the Rust tab manager)
Favicons, real titles, loading spinner, active/pinned/private styling, close button, overflow scrolling (wheel scrolls the strip), animated open/close (opacity/transform; close collapses width), drag-and-drop reorder with a drop indicator (Rust enforces the pinned block), context menu (Reload, Duplicate, Pin/Unpin, Copy address, Close, Close others, Reopen closed tab), middle-click close. New Rust tab operations: pin, move, duplicate, close-others (all unit-tested).

### Navigation bar & omnibox
Back, Forward, Reload⇄Stop, Home, omnibox, bookmark, downloads popover (real list + "show in folder"), Shield popover (real counters + live toggles), sidebar toggle, main menu. Omnibox: security icon (HTTPS / HTTP / internal) with a details popover, search-engine badge, loading bar, clear button, Esc to restore, never overwritten while typing, keyboard navigation (↑ ↓ Enter Esc), suggestion panel built from **real local bookmarks and history** (SQL search in Rust; honours the preference). DuckDuckGo behaviour is unchanged.

### New Tab, Sidebar, Menu, Settings, Command Centre, Startup
See the interaction audit (`docs/INTERACTION_AUDIT.md`) for every control.
* **New Tab:** logo, greeting, clock + date (updates once per minute, not per second), search box, most-visited tiles (from local history), recent, bookmarks, quick actions; layout, widget visibility, accent and wallpaper (4 local presets or a local image you pick; shrunk client-side, stored only on-device, validated in Rust).
* **Sidebar:** separate WebView, collapsible (Ctrl+B / button / menu), resizable (drag edge or arrow keys), width/section/open-state persisted. Bookmarks, History, Downloads, Notes (autosaving scratchpad), Privacy Centre (live toggles), Resource Monitor (exact counts only). Workspaces and Reading List are visible but labelled **Planned** and do nothing.
* **Settings:** 8 sections; every control is wired to Rust and persisted (`ui.*` preferences are validated against an allow-list in `browser-core/src/prefs.rs`; failures raise an error toast and the control snaps back to the real state). Reset-settings with confirmation.
* **Command Centre (Ctrl+Shift+P):** fuzzy search, categories, recent commands, 40+ commands that each call a real action.
* **Startup:** original animated intro; the listed steps and millisecond timings are measured by Rust during real initialisation (data folder, database, privacy engine, window, interface). Skippable with click/any key/Skip, can be disabled, respects reduced-motion, ends on its own; the browser is already running underneath.
* **Animation engine:** tokens for duration/easing; effects use transform/opacity (the tab-collapse and sidebar width use layout, briefly); intensity Full/Reduced/Off plus the OS reduced-motion setting; decorative animation pauses when the window is hidden; no idle timers (the only timers are the per-minute clock, and ~9 short frames during a sidebar open/close).

### AETHER Generate
Password generator moved onto the new design. **Fixed a modulo bias** in the prototype (now rejection sampling), guarantees each selected class appears, excludes look-alike characters, strength shown as entropy. Nothing is stored, logged or sent to Rust. The prototype's static "Vault: Locked" text was removed (there is no vault).

### Visual polish pass (Riser UI Pro techniques)
After the first build I applied the techniques from the *Riser UI Pro* skill. The skill is written for React/Tailwind/shadcn/GSAP, which do not fit this project (plain HTML in WebView2, "no unnecessary dependencies"), so the **techniques** were implemented natively, with no new packages:
* **Cursor halo / spotlight** on tiles, panels, settings groups and lists (radial gradient follows the pointer; opacity-only reveal).
* **3D tilt** on New Tab tiles (±5°, spring return) and a **magnetic** Search button — full-motion mode only.
* **Border beam:** a conic gradient rotates behind a 1 px inset fill on the focused omnibox and New Tab search; it runs only while focused.
* **Aurora:** three blurred drifting blobs behind the New Tab hero (transform-only drift, shown only for the Aurora/Midnight wallpapers).
* **Shimmer wordmark** (plays once), floating logo, staggered tile entrance, glow under the active tab, accent hairline on the title bar, soft halo behind the startup logo, dock-style spring scaling on sidebar icons.
All of these are `transform`/`opacity` (plus one static blur per blob), pause when the window is hidden, and are disabled by Animation intensity *Reduced/Off* and the Windows reduce-motion setting. Text sits on dark surfaces with the standard token contrast. **Not measured:** the GPU/CPU cost of the aurora blur on your hardware — if idle CPU/GPU on the New Tab page looks high in Task Manager, set Animation to *Reduced* and tell me; I will remove the blobs.

## 2. Files

**Created:** `ui/aether.css`, `ui/common.js`, `ui/chrome.html`, `ui/pages.js`, `ui/sidebar.html`, `src/icon.rs`, `assets/aether-logo.svg`, `crates/browser-core/src/prefs.rs`, `tests/ui/*` (harness, 3 suites, `run.sh`, `package.json`), `docs/DESIGN_SYSTEM.md`, `docs/INTERACTION_AUDIT.md`, `docs/PHASE_2_CHANGE_REPORT.md`.
**Modified:** `src/app.rs` (rewritten), `src/ipc.rs`, `src/views.rs`, `src/main.rs`, `crates/tab-manager`, `crates/storage`, `crates/browser-core`, `crates/privacy-engine`, `Cargo.toml`, `Cargo.lock`, `README.md`, `docs/ARCHITECTURE.md`.
**Removed:** `ui/index.html` (replaced by the five UI files). Dropped with it: the `aether://tabs` overview and `aether://site` pages (tab strip, context menu and the security popover cover them), the cosmetic Workspace selector (it only changed local text), the static Vault status. `aether://privacy` and `aether://diagnostics` still work and open the matching Settings section.

## 3. IPC and backend changes

New commands (chrome → Rust): `window_minimize`, `window_toggle_maximize`, `window_close`, `window_drag`, `toggle_fullscreen`, `exit`, `open_url`, `suggest`, `close_others`, `duplicate_tab`, `pin_tab`, `move_tab`, `reload_tab`, `toggle_sidebar`, `open_sidebar`, `set_sidebar_width`, `overlay`, `zoom`, `print`, `remove_bookmark`, `clear_downloads`, `show_in_folder`, `set_pref`, `reset_settings`. Rust → UI: `__aetherSync` (full), `__aetherTabs` (light, used for title/loading/favicon changes), `__aetherWin`, `__aetherWallpaper`, `__aetherSuggestions`, `__aetherNotice`, `__aetherFocusOmni`, `__aetherCommand`.
Page → Rust (untrusted, allow-listed): `meta` and `key` (only Ctrl+T/W/Shift+T/L/D/Shift+P/B, F11, Ctrl+, are acted on, and only from the active tab) so shortcuts work while a web page has focus.
Backend: validated preference store + reset, setters now return errors instead of swallowing them, search/top-sites/is-bookmarked/get-download SQL, tab pin/move/duplicate/close-others, real startup timings, per-tab zoom, `Print`, show-in-folder (`explorer /select`), orderly shutdown.
**Dependencies:** none added. Removed the unused `tokio` workspace dependency.

## 4. Known limitations (please read)

1. **Popups cover the page.** Native WebViews cannot be layered, so while a menu, popover, suggestion panel or the command palette is open the page WebView is hidden and the chrome shows a dimmed backdrop in its place; it returns when the panel closes. Typing in the omnibox therefore hides the page while suggestions show.
2. **Sidebar is its own WebView** and its open/close animation is ~9 timed frames driven from Rust, not CSS. Resizing relies on pointer capture continuing outside the sidebar's bounds — unverified.
3. **Window edge:** a 6 px dark frame surrounds the window (needed for resize hit-testing). If it shows as white, or resizing from edges/corners fails, tell me — I could not test it.
4. **Chrome page origin:** the UI is loaded with `NavigateToString`; clipboard uses a fallback, `localStorage` is only used for the recent-commands list inside try/catch.
5. **Not implemented (shown disabled or labelled Planned, never faked):** Workspaces, Reading List, additional search engines and keywords, restore previous session, tab hibernation, tab groups, tab search, keyboard-shortcut rebinding (the list is documentation of fixed shortcuts), download progress and custom download folder, New Window (hidden), remote search suggestions, passphrases/vault, per-site notes, clipboard auto-clear.
6. Downloads show `in_progress` → `completed/failed` only (WebView2 exposes no progress through wry).
7. Tracker filtering still only checks the address of top-level navigations.
8. A page can forge the allow-listed shortcut messages (e.g. open a new tab). This is no more powerful than `window.open`.
9. Favicons are fetched by the chrome WebView from the site (or host named by its `<link rel=icon>`); not for private tabs.
10. Performance was not measured. Expect three WebView2 renderers in use when the sidebar is open (chrome, sidebar, page). The sidebar WebView is created only when first opened.

## 5. Windows build, run and test

```powershell
cd "PATH_TO\PROJECT_AETHER"
# optional, only if your Rust lives on D: as in the handover
$env:CARGO_HOME="<cargo-home>"; $env:RUSTUP_HOME="<rustup-home>"; $env:PATH="<cargo-home>\bin;$env:PATH"

cargo check
cargo test --workspace
cargo run --release
```
Optional UI tests (needs Node 18+): `cd tests\ui; npm install; npm test`.
Clean-slate run: `$env:AETHER_DATA_DIR="$env:TEMP\aether-t"; cargo run --release`.
Please send exact compiler errors, console output, and a screenshot of anything that looks wrong.

### Manual checklist (Pass / Fail / notes)
**Window:** 1 Minimise/Maximise/Restore/Close buttons work · 2 Double-click empty title area maximises/restores · 3 Drag by empty title area moves window; dragging a maximised window restores it · 4 Resize from all 4 edges and corners; cursor changes · 5 Resize/maximise: toolbar, page and sidebar stay aligned, no gaps/overlap · 6 Dark frame colour looks right (not white) · 7 Window and taskbar icon show the AETHER hexagon · 8 Close button exits cleanly (no leftover `msedgewebview2.exe`).
**Tabs:** 9 Open/close animations; no flicker · 10 Switching restores page state/scroll · 11 Drag a tab to reorder (drop bar shows) · 12 Pin via right-click: moves to the front, shrinks to icon; cannot be dragged out of the pinned block · 13 Duplicate, Close others, Reopen closed tab · 14 Private tab styling and no favicon · 15 Open 20+ tabs: strip scrolls, nothing breaks · 16 Favicon and real title appear; spinner while loading.
**Address bar:** 17 Type text → panel with Search/Open row + bookmark/history matches; ↑↓ Enter Esc work · 18 Suggestions disappear when turned off in Settings → Search · 19 Typing is not interrupted when other tabs load · 20 Lock/warning icon matches https/http · 21 Loading bar while loading; ✕ stops · 22 Back/Forward enable/disable correctly.
**Chrome features:** 23 Shield popover toggles take effect (reload and re-check) · 24 Downloads popover and "show in folder" · 25 Main menu items all act (zoom ± on a web page, full screen, print) · 26 Ctrl+Shift+P command centre; try 5 commands · 27 Shortcuts work **while a web page has focus** (Ctrl+T/W/L/D/B, F11).
**Sidebar:** 28 Ctrl+B opens/closes with animation, page shifts right · 29 Drag the right edge to resize (also beyond the edge); width remembered after restart · 30 Each section shows real data; filters work · 31 Notes autosave and survive restart · 32 Workspaces/Reading List clearly say Planned.
**New Tab/Settings:** 33 Clock/date, shortcuts after browsing, recent, bookmarks · 34 Choose a wallpaper image; restart; still there · 35 Every setting changes behaviour/appearance and survives restart (theme, accent, density, tab shape, animation, new-tab options, HTTPS-first, filtering, power profile, startup animation) · 36 Reset settings restores defaults · 37 Animation Off / Reduced / Windows "reduce motion" behave.
**Startup:** 38 Intro plays once per launch, not on new tabs; click/key skips; setting disables it; listed steps show real ms.
**Responsiveness:** 39 Narrow the window to ~720 px: buttons collapse, nothing overflows · 40 Memory/CPU idle (Task Manager) feels reasonable; tell me the numbers.

## 6. Next phase (not started)
Phase 3 — advanced browser experience (search engines & keywords, session restore, workspaces, tab groups, reading list, reader mode, split view, command palette extensions). I will start only after you report Phase 1 + Phase 2 test results.
