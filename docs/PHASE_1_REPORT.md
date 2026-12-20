# PROJECT AETHER — Phase 1 Report: Browser Engine Foundation

Baseline: handover `v0.1.0` (tag `baseline-v0.1.0` in the working repo, not shipped in the ZIP).
Everything below is split into what was **actually verified in the development environment**
(a non-Windows environment with no display) and what is **not yet verified**
because it needs a real Windows + WebView2 run. Nothing in the "not verified" column
should be assumed to work until you have tested it.

## 1. Findings in the prototype (audit)

| # | Finding | Severity |
|---|---------|----------|
| 1 | One shared content WebView for all tabs; switching tabs just reloaded the URL (no per-tab history/scroll/state) | Critical |
| 2 | No page events: titles, loading state, favicons, back/forward state and downloads never reached the UI; history stored the URL as the title | Critical |
| 3 | Chrome UI put page-controlled strings (titles/URLs) into `innerHTML` and inline `onclick` in the *privileged* UI that can send IPC commands, i.e. HTML/script injection into the browser chrome | Critical (security) |
| 4 | Only the theme persisted (WebView `localStorage`); power profile, HTTPS-first and filtering reset every launch | High |
| 5 | Data DB was created in the *current working directory* (data scattered per launch location) | High |
| 6 | `event_loop.run` never returns on Windows, so no orderly shutdown/drop of WebViews | Medium |
| 7 | Omnibox text was overwritten on every state sync (would be unusable once title/loading events exist) | Medium |
| 8 | Tracker blocking covers top-level navigations only, with 22 built-in rules; sub-resource blocking is not implemented | Known limitation (not changed) |
| 9 | Startup splash status text is a timer, not real initialisation events | Brief violation, scheduled for Phase 2 |
| 10 | "Aether Vault: Locked (Zeroized)" is static text; the password generator runs in page JS, not in `security-suite`, and uses `x % alphabet.length` (slight modulo bias) | Scheduled for Phase 4 |

## 2. Change report

### Files created
`src/ipc.rs`, `src/views.rs`, `src/paths.rs`, `src/downloads.rs`, `.gitignore`, `docs/PHASE_1_REPORT.md`

### Files modified
`src/app.rs` (rewritten), `src/main.rs`, `ui/index.html` (targeted edits only),
`crates/tab-manager`, `crates/storage`, `crates/network-manager`, `crates/power-manager`,
`crates/browser-core`, `Cargo.toml`, `Cargo.lock`, `README.md`, `docs/ARCHITECTURE.md`,
plus dependency-hygiene edits in three crate manifests.

### Files removed
None.

### Architecture changes
* Independent WebView per web tab (lazy; destroyed on tab close). See `docs/ARCHITECTURE.md`.
* Per-tab state in Rust: URL, title, favicon, loading, can-go-back/forward.
* Per-WebView handlers: navigation policy, page load start/finish, title, new-window
  (opens a new tab), downloads.
* Injected main-frame script reports favicon + back/forward availability (validated in Rust).
* Layout/focus management: only the active WebView is visible; focus follows tab switches
  and window re-activation.
* Persistent settings table (theme, power profile, HTTPS-first, filtering).
* Data moved to `%LOCALAPPDATA%\Aether` (override `AETHER_DATA_DIR`), one-time copy of a
  prototype DB from the working directory.
* Orderly shutdown via `run_return` and explicit field drop order.
* Chrome UI hardened against injection (escape everything page-controlled; no URL in inline JS).
* Stop-loading, disabled back/forward states, favicon, loading spinner, blocked/error toast.

### Dependencies
* Removed from the root binary: `tokio`, `security-suite` (neither was used by the binary;
  the `security-suite` crate is still in the workspace and tested). `security-suite` is
  reconnected in Phase 4.
* Removed unused `chrono` (power-manager, security-suite) and `tracing` (privacy-engine).
* Added `tracing` to `browser-core` (already a workspace dependency).
* No new external crates. `wry 0.50.5`, `tao 0.32.8` unchanged.

## 3. What was verified, and how

| Item | Status | Evidence |
|------|--------|----------|
| Whole workspace type-checks for Windows | **Environment-tested** | `cargo check/clippy --target x86_64-pc-windows-gnu --workspace --all-targets`, clippy clean. API calls were checked against the real wry 0.50.5 / tao 0.32.8 source. This is the GNU target, not MSVC. |
| Rust unit tests (23) | **Environment-tested (Linux)** | storage (settings, history titles, download lifecycle), tab-manager (create/close/restore, private tabs), network-manager (HTTPS-first rules, schemes), power-manager, browser-core (**settings survive a restart**), privacy-engine, security-suite, paths, downloads |
| Chrome UI behaviour (20 checks) | **Environment-tested (headless DOM)** | jsdom with mocked IPC: hostile titles/URLs do not execute or inject elements (same test **fails** on the prototype UI), nav button states, stop/reload toggle, favicon/spinner, omnibox not clobbered while typing, theme sent to Rust, toast is text-only |
| Per-tab WebViews, navigation, loading/title/favicon events, downloads, focus, layout, shutdown, private tabs | **Implemented, code-inspected, NOT run** | Needs Windows + WebView2 |
| Everything visual | **Not verified** | No display available |
| Performance (startup, memory, CPU) | **Not measured** | No Windows runtime. No claims made. |

## 4. Known risks / limitations after Phase 1

1. **Runtime behaviour on WebView2 is untested.** Most likely trouble spots: child-WebView z-order/focus after tab switches, `with_incognito` on a shared environment, first-time creation inside the event loop.
2. Navigating a tab to any `aether://` page (including Home) destroys its WebView, so that tab's page history is lost. Restoring a closed tab opens a fresh WebView (no history).
3. Back/forward enabled-state comes from the page script (`navigation.canGoBack`, Chromium Navigation API; fallback `history.length` for back only) and can lag a moment behind navigation.
4. HTTPS-first for *link* navigations has no "continue over HTTP" fallback yet: an HTTP-only site will show a load error. Toggle it off in Aether Shield (`aether://privacy`) if that bites. (Planned in Phase 4.)
5. Blocking is still top-level-navigation only with the built-in 22 rules; the "Trackers blocked" counter counts only those.
6. Downloads are auto-saved to WebView2's default Downloads folder with no Save-As prompt. WebView2 exposes no progress through wry, so status is `in_progress` → `completed`/`failed` (or `interrupted` if the app exits mid-download). Downloads from private tabs are not recorded.
7. The Command Centre and toast live in the chrome WebView, which is only 92px tall while a web page is showing, so the Command Centre is clipped on web pages (pre-existing). Phase 2's title-bar/overlay work addresses this.
8. Favicons are fetched by the chrome WebView from the URL the page names (the site you are already visiting, or whatever host its `<link rel=icon>` points to). Private tabs never show favicons.
9. Every page can call `window.ipc.postMessage` (a wry property). The Rust side accepts only the single validated `meta` message and ignores everything else.
10. Tab suspension (`is_suspended`) exists in the model but nothing calls it yet — Hibernate is Phase 4.
11. Data location changed (see above). Old prototype DB is copied, not moved.

## 5. Windows build and run

PowerShell, from the extracted project folder:

```powershell
cd "PATH_TO\PROJECT_AETHER"
# (optional) only if your Rust lives on D:, as in the handover
$env:CARGO_HOME  = "<cargo-home>"
$env:RUSTUP_HOME = "<rustup-home>"
$env:PATH        = "<cargo-home>\bin;$env:PATH"

cargo check
cargo test --workspace
cargo run --release
```

Useful while testing:

```powershell
$env:RUST_LOG = "debug"                      # more console logging
$env:AETHER_DATA_DIR = "$env:TEMP\aether-t"  # clean slate, leaves your real data alone
```

Data lives in `%LOCALAPPDATA%\Aether` (`aether_data.db`, `WebView2\`).
Please send me: the exact text of any compiler error, any panic/console error, and
which checklist items below fail.

## 6. Manual test checklist

Mark each Pass / Fail / Notes.

**Startup & shutdown**
1. App starts; new-tab page appears; console shows "Data directory: …".
2. Close the window: process exits within a couple of seconds (check Task Manager for leftover `aether-browser.exe` and `msedgewebview2.exe` processes).

**Tabs are independent (the core of this phase)**
3. Tab 1 → `https://en.wikipedia.org`, scroll down. `+` Tab 2 → `https://example.com`. Switch back to Tab 1: **scroll position kept, page not reloaded.**
4. In Tab 1 click two or three links, then Back/Forward: works per-tab; Tab 2 history is unaffected.
5. Back/Forward buttons grey out correctly at the start/end of a tab's history.
6. Tab titles update to the real page title; favicon appears for sites that have one.
7. Spinner shows in the tab while loading; Reload turns into ✕ (Stop) while loading; Stop halts the load.
8. Close a tab: its page stops (check a video/audio page is silent). Open ~5 tabs, close all but one, confirm `msedgewebview2.exe` memory drops.
9. A `target="_blank"` link or `window.open` opens a new tab.
10. Restore Closed Tab (Command Centre → `Ctrl+Shift+P` on a new-tab page) reopens the last closed page.

**Address bar & policy**
11. Type `example.com`, `http://example.com`, `rust browser` → HTTPS site / HTTPS site / DuckDuckGo search.
12. Click a plain-`http://` link on a page (e.g. an old site): it is upgraded to https; "HTTPS Upgrades" count increases on `aether://privacy`.
13. `javascript:alert(1)` and `file:///C:/Windows` in the omnibox: refused with a toast, nothing loads.
14. Visit `https://www.google-analytics.com/analytics.js` directly: blocked toast; counter increases.
15. Typing in the omnibox is not disturbed when a background tab finishes loading.

**Persistence**
16. Change theme, power profile, HTTPS-first, tracker filtering; quit; relaunch: all four are remembered.
17. Add a bookmark, browse, quit, relaunch: bookmark and history (with real page titles) are present.
18. Launch from a different folder: same data is found (no new empty DB).

**Downloads**
19. Download a small file from any download page: appears in `aether://downloads` as `in_progress` then `completed`, file is in your Downloads folder; download the same file again: gets ` (1)` suffix.
20. Download from a Private Tab: file saves but is not listed.

**Private tabs / misc**
21. New Private Tab → log into a test site; open the same site in a normal tab: not logged in (isolated).
22. Resize and maximise/minimise/restore the window: content and toolbar resize correctly; no stuck blank area.
23. Alt-Tab away and back: keyboard focus returns to the page / address bar sensibly.
24. Open a page whose title contains `<b>x</b>` or similar (or just view History with odd titles): shown as plain text.

## 7. Next phase (not started)

**Phase 2 — Complete UI foundation:** custom title bar and native window controls, the
AETHER design system and visual identity, redesigned tab strip / address bar / new-tab /
sidebar / menu / settings, and a real (event-driven) startup sequence. I will only begin
after you report Phase 1 test results.
