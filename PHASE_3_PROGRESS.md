# Phase 3 progress (nothing here has been compiled or run)

| System | Status |
|---|---|
| 01 Generate | IMPLEMENTED (earlier UI tests passed; Rust not compiled) |
| 02 Command | IMPLEMENTED: the existing palette now has Pocket and Generate commands. Commands for Shield, Pulse, Radar, Ghost, Hibernate and Veil are still to add. |
| 03 Pocket | IMPLEMENTED (save, note, folder, read/unread, search, delete, SQLite `pocket` table). Reading mode and article extraction are NOT STARTED. |
| 04 Pulse | NOT STARTED (a basic Resource Monitor panel exists from Phase 2) |
| 05 Radar | IMPLEMENTED (basic: domain, HTTPS, Shield status, third-party hosts; no certificate, permissions or cookies; not compiled) |
| 06 Shield | IMPLEMENTED (existing filter engine plus per-site exceptions; not compiled) |
| 07 Ghost | NOT STARTED (the `is_private` tab flag exists; separate WebView2 profile isolation is not built) |
| 08 Hibernate | IMPLEMENTED (manual, via tab menu and palette; restore on tab click; not compiled) |
| 09 Veil | PARTIAL (request-level log only; not compiled) |

## Pocket
- Files: crates/storage/src/lib.rs, src/ipc.rs, src/app.rs, ui/sidebar.html, ui/chrome.html
- IPC: `pocket_save`, `pocket_update`, `pocket_remove`. Pocket items come in the UI state as `pocket`.
- Private tabs are refused. Favicons are not stored yet.
- Sidebar UI tests may need updating, since the `reading` section is no longer a placeholder.

## Build on Windows
    cargo test --workspace
    cargo run --release

## Hibernate
- Files: crates/tab-manager/src/lib.rs, src/ipc.rs, src/app.rs, ui/chrome.html
- IPC: `hibernate_tabs { ids }`. Restore happens when the tab is selected and recreates the web view from the kept URL; if that fails the tab stays hibernated and the user is told.
- Refused: active, pinned, private and internal tabs.
- NOT built: automatic inactivity hibernation (`suspend_inactive` exists but nothing calls it), thresholds, per-site exclusions, and unsaved-form detection. A manual hibernate discards the page's live state, including unsaved form input, so use it only on tabs you can reload.

## Shield
- Existing before Phase 3: filter-list blocking of documents and subresources (WebView2 request hook, answered with HTTP 403) and a real blocked-request counter.
- Added: per-site exceptions (host plus subdomains), saved in the settings store; IPC `shield_exception { host?, allow }` (no host means the active tab's site); palette commands; honest scope note in the Privacy Centre panel.
- Files: crates/privacy-engine/src/lib.rs, crates/browser-core/src/lib.rs, src/ipc.rs, src/app.rs, ui/sidebar.html, ui/chrome.html
- NOT built: third-party cookie controls, per-site permission view, per-protection toggles beyond tracker filtering and HTTPS-first, and a toolbar protection indicator. Counts reset each launch.

## Shield: Brave-style lists (third pass)
- Brave's blocker is the `adblock` Rust engine (already used here) plus default lists. Bundled in crates/privacy-engine/lists/: EasyList, EasyPrivacy, uBlock filters/privacy/unbreak, Brave specific/unbreak (about 4.9 MB; licences in lists/README.md). Loaded once at start via `load_bundled_lists` (startup may take noticeably longer; unmeasured). Lists are snapshots and do not auto-update.
- NOT implemented: Brave's cosmetic filtering (hiding ad slots) and scriptlet injection, which is how Brave handles most YouTube video ads. Expect YouTube video ads to still play.

## Shield: ad and tracker blocking (second pass)
- Built-in list widened (ad networks, social and analytics trackers; existing YouTube ad endpoints kept). User filter lists (EasyList syntax) can be pasted in the Privacy Centre; saved in settings (limit 4 MB), IPC `shield_rules`.
- Limits: network rules only. Cosmetic filtering and scriptlets are not implemented, so YouTube video ads (served from the video servers, often inserted server-side) and many in-page ad slots will NOT be blocked. Lists must be pasted by the user; there is no automatic download or update. Rule syntax support depends on the `adblock` crate. Not compiled or run.

## Linker fix
- Added build.rs linking advapi32 on Windows targets (fixes LNK2019/LNK1120 for EventRegister, EventSetInformation, EventWriteTransfer, EventUnregister, RegOpenKeyExW, RegQueryValueExW, RegCloseKey, RegGetValueW). Not compiled.

## VEIL network log and Radar
- Hook: the existing WebResourceRequested handler in src/views.rs now calls `BrowserCore::log_request` (host, resource type, blocked, third-party; no paths, headers, cookies or bodies). Memory only, 1000 entries, pause and clear supported; includes private tabs' hosts in memory because the hook cannot tell tab type.
- IPC: `net_snapshot` (sidebar polls every 2 s while VEIL or Radar is open), `net_pause`, `net_clear`.
- NOT built: HTTP status, sizes, timing, DNS, IP check, WebRTC, cookies, fingerprinting, certificate data, strict mode. Pulse, Ghost still NOT STARTED; Command lacks Ghost/Pulse commands.
