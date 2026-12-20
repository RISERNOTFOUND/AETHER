# PROJECT AETHER — Architecture Documentation

## 1. Design Principles
- **Privacy-First:** Zero telemetry, no mandatory accounts, local-only SQLite storage, built-in `adblock` tracker/ad filtering, HTTPS-first navigation upgrading, and per-site permission controls.
- **Power-Efficient:** Event-driven `tao` event loop (no busy-wait polling), configurable tab suspension for inactive tabs, and minimal background timers.
- **Modular Rust Workspace:** Clean separation of concerns across dedicated crates.

## 2. Workspace Structure
```text
AETHER/
├── Cargo.toml                  # Workspace manifest
├── README.md                   # Setup, build, run, and feature status
├── LICENSE                     # MIT / Apache-2.0
├── docs/
│   ├── RESEARCH_REPORT.md      # Ecosystem research & engine decision
│   └── ARCHITECTURE.md         # System architecture & security model
├── crates/
│   ├── browser-core/           # Central browser state, navigation, shortcuts, commands
│   ├── rendering/              # WebViewBackend trait + Wry (WebView2) implementation
│   ├── privacy-engine/         # Brave adblock filter engine, HTTPS-first, tracker stats
│   ├── network-manager/        # URL validation, scheme sanitization, DoH config
│   ├── power-manager/          # Tab suspension policies, idle tracking, power profiles
│   ├── tab-manager/            # Multi-tab lifecycle, active/suspended state, history stack
│   ├── storage/                # SQLite (rusqlite) for bookmarks, history, downloads, settings
│   └── permissions/            # Per-origin permission store (camera, mic, location, etc.)
├── benchmarks/                 # Criterion & system resource benchmark harness
└── src/
    ├── main.rs                 # Application entry point & event loop
    └── app.rs                  # Window, chrome UI, IPC bridge, and tab WebView orchestration
```

## 3. Security Model
- **Privilege Separation:** The browser chrome (toolbar, tabs, settings, privacy dashboard, bookmarks, history, downloads) runs in a dedicated privileged `aether://` / custom-protocol UI WebView, while untrusted web content runs in isolated tab WebViews.
- **URL & Navigation Validation:** `network-manager` validates all URLs, blocks dangerous schemes (`javascript:` in address bar, unintended `file://` access from web content), and upgrades `http://` to `https://` when HTTPS-first is enabled.
- **No Custom Crypto:** Uses OS-backed facilities and standard crates.
- **Untrusted Downloads:** Downloads are tracked in `storage` and quarantined/saved to the user's designated downloads directory without auto-execution.

## 4. Servo Migration Path
The `crates/rendering` crate exposes a backend-agnostic `RenderingBackend` / `TabView` abstraction. Replacing `WryBackend` with `ServoBackend` requires implementing those traits against `libservo`'s `Servo` and `WebView` delegates without modifying `browser-core`, `privacy-engine`, `power-manager`, `tab-manager`, or `storage`.

---

## Phase 1 — Browser engine foundation (current)

### Window / WebView ownership

```
tao Window
 ├─ chrome WebView   (trusted UI: ui/index.html; full window for aether:// pages,
 │                    only the top 92px strip while a web page is shown)
 └─ one content WebView per *web* tab   (untrusted; created lazily, destroyed on close)
```

* A tab on an `aether://` page owns **no** WebView. Navigating a tab to an `aether://`
  URL destroys that tab's WebView (its page history is lost, by design for now).
* Only the active tab's WebView is visible. Hidden WebViews are not rendered.
* All WebViews share one `WebContext` whose user-data folder is `<data dir>\WebView2`.
  Private tabs set `with_incognito(true)` on their own WebView.
* `App` field order guarantees WebViews are dropped before the window. The loop uses
  `run_return`, so the `App` is dropped normally on exit (plain `run` never returns on
  Windows and would skip destructors).

### Event flow

```
page WebView ──(navigation / page-load / title / new-window / download handlers,
                injected-script IPC)──► EventLoopProxy ──► UserEvent ──► App::handle_*
chrome UI    ──(window.ipc.postMessage)────────────────► UserEvent::Chrome ► App::handle_chrome
App          ──(evaluate_script __aetherSync / __aetherNotice)──► chrome UI
```

Tab identity always comes from the Rust closure that owns the WebView, never from the
page. Page-originated IPC is limited to one validated `meta` message
(favicon URL, back/forward availability). No timers or polling are used.

### Navigation policy (per WebView navigation handler)

1. `javascript:`, `vbscript:`, `file:` top-level navigations are refused.
2. http(s) URLs are checked by the Brave `adblock` engine (top-level documents only).
3. HTTPS-first: link/redirect navigations to `http://` are replaced by `https://`
   (not for localhost, single-label hosts, `.local`, IP literals or explicit ports).

### Persistence

`<data dir>` = `%AETHER_DATA_DIR%` if set, else `%LOCALAPPDATA%\Aether`.
SQLite `aether_data.db` holds bookmarks, history, downloads and a `settings` table
(theme, power profile, HTTPS-first, filtering). A prototype `aether_data.db` found in
the working directory is copied once into the data dir.


---

## Phase 2 — Window, chrome and sidebar

```
tao Window (undecorated, 6 px inset frame for native resize hit-testing)
 ├─ chrome WebView   ui/chrome.html  (title bar + tabs + toolbar; internal pages; overlays)
 │                   full window for aether:// pages and while an overlay is open, else top 88 px
 ├─ sidebar WebView  ui/sidebar.html (created on first open; x = frame, width animated by Rust)
 └─ page WebViews    one per web tab (Phase 1)
```
* `ui/aether.css` (tokens + components), `ui/common.js` (IPC, escaping, icons, prefs), `ui/pages.js` (New Tab, Settings, lists, Generate, About) are inlined into the two HTML files at start-up by `app.rs::assemble`.
* **Overlay mode:** the chrome sends `overlay {open}`; Rust grows the chrome to full height, hides the page and sidebar WebViews, and restores them when it closes (native WebViews cannot be stacked).
* **State flow:** Rust owns all state. `__aetherSync` (full) is pushed after commands, history/download changes; `__aetherTabs` (small) after title/loading/favicon events. Both views receive both.
* **Preferences:** `browser-core::prefs` holds an allow-list with a validator per key; `set_pref` validates, saves to SQLite, then applies — a failed save leaves state unchanged and the UI re-renders from Rust's state.
* **Sidebar animation:** a thread sends ~9 `SidebarFrame` events (14 ms apart, generation-checked) per open/close; no timers run otherwise.
