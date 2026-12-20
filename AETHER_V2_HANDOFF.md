# AETHER V2 — Implementation Handoff

Repository: `<repo-root>/PROJECT_AETHER`

## Completed This Session (Source Implemented, Not Runtime Tested)

### Phase 2 — Appearance Studio & Centralized Motion Engine
- `crates/browser-core/src/lib.rs`: Expanded `THEMES` to 13 (`midnight`, `obsidian`, `graphite`, `arctic`, `aurora`, `purple`, `crimson`, `emerald`, `monochrome`, `cyber`, `oled`, `light`, `system`).
- `crates/browser-core/src/prefs.rs`: Added validated preferences `ui.motion_speed`, `ui.radius` (`sharp`/`standard`/`pill`), `ui.sidebar_side` (`left`/`right`), `ui.nt_privacy_stats`, `ui.nt_downloads`, and extended `search.engine` validation.
- `ui/aether.css`: Added tokens for the 6 new dark themes, `data-radius` overrides, New Tab stat cards (`.nt-stats`, `.nt-stat`), `--motion-scale` scaling on `--dur-1/2/3`, V2 motion primitives (`ae-tab-in/out`, `ae-panel-in`, `ae-sidebar-in`, `ae-shield-pulse`, `ae-dl-done`, `ae-bookmark-pop`, `ae-stagger-in`), and instant `.ae-security-warn`.
- `ui/common.js`: Updated `applyPrefs()` for `system` theme resolution (`prefers-color-scheme`), `theme-xfade`, `--motion-scale`, `data-radius`, and `data-sidebar-side`.
- `ui/pages.js`: Exposed all 13 themes, corner radius, animation speed, sidebar position, and local JSON theme **Export/Import** in **Settings → Appearance**; added optional real **Privacy statistics** and **Downloads overview** widgets on **New Tab**; exposed all 12 general search providers in **Settings → Search**.

### Search Hub
- `crates/network-manager/src/lib.rs`: Added `yahoo`, `yandex`, `kagi`, `searxng`, and `scholar` (Google Scholar) to `SEARCH_PROVIDERS`.

### Phase 4 — AETHER Vault Backend & IPC
- `crates/security-suite/src/lib.rs`: Added `VaultEntrySummary` (password-redacted), `Vault::list_entries()`, `Vault::update_entry()`, `Vault::delete_entry()`, and `Vault::find_reused_passwords()`.
- `crates/browser-core/src/lib.rs`: Exposed `list_vault_entries`, `update_vault_entry`, `delete_vault_entry`, and `vault_reused_passwords`.
- `src/ipc.rs` & `src/app.rs`: Wired `VaultList`, `VaultDelete { id }`, and `VaultAudit` IPC commands pushing password-redacted JSON to `window.__aetherVaultList` and `window.__aetherVaultAudit`.

### Phase 6 — Browser Hardening Auditor & Security Event Center
- `crates/browser-core/src/lib.rs`: Added `HardeningFinding`, `hardening_audit()`, `security_events_snapshot()`, and `clear_security_events()`.
- `src/ipc.rs` & `src/app.rs`: Wired `SecurityAudit`, `SecurityEvents`, and `ClearSecurityEvents`.
- `ui/pages.js`: Wired **Run audit**, **Refresh**, and **Clear** UI under **Settings → Privacy & Security** with `esc()`-safe callbacks.

## Remaining Work (Next Concrete Tasks)
1. **AETHER Vault UI & DPAPI Persistence**: Build the Vault CRUD UI wired to `VaultList`/`VaultDelete`/`VaultAudit`, persist the `EncryptedVaultBlob` via Windows DPAPI, and add origin-validated autofill consent UX.
2. **AETHER MAX Profile Isolation**: Create a separate temporary WebView2 user-data directory on `EnterMax`, dispose on `ExitMax`, and report honest DNS cleanup status.
3. **AETHER Shields**: Add cosmetic filtering support where WebView2 permits and an optional filter-list update lifecycle.
4. **Browser Core**: Tab groups, session restore across restarts, nested bookmark folders, HTML bookmark import/export, and download pause/resume/custom folder.
5. **Cybersecurity Center**: Dedicated sidebar workspace for Website Security Inspector, Certificate Lab, DNS Diagnostics, Threat Intelligence, and Download Security Lab (Defender scan + SHA-256/512).
6. **Virtual Camera**: Blocked on Windows virtual-camera media-device registration and WebView2 plumbing.

## Build & Verification Environment Note
- `cargo test --workspace --offline` failed in this environment with `Access is denied (os error 5)` when executing build scripts under `target\debug\build`.
- `node tests/ui/*.test.js` requires `npm install` in `tests/ui` (`jsdom` is not installed).
- Run builds and tests from a standard Windows PowerShell terminal:
```powershell
cd "<repo-root>\PROJECT_AETHER"
cargo test --workspace
cargo build --release
.\target\release\aether-browser.exe
```
