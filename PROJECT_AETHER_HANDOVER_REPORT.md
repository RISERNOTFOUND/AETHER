# PROJECT AETHER — Source Handover Report

## 1. Prototype Completion Summary
Project Aether is a working, privacy-first, power-efficient desktop browser prototype built in Rust (`rustc 1.100.1`) on Windows using `tao` (windowing/event loop) and `wry` (Edge WebView2 rendering), with Brave's `adblock-rust` (`adblock 0.13.7`) for tracker/ad blocking, `rusqlite` for local-only SQLite storage, and `security-suite` (`argon2` + `aes-gcm` + `zeroize`) for password generation and encrypted credential storage.

## 2. Current Directory Structure
- `Cargo.toml` / `Cargo.lock` — Workspace manifest and locked dependencies
- `src/main.rs`, `src/app.rs` — Application entry point, windowing, IPC, and tab WebView orchestration
- `ui/index.html` — Privileged browser chrome UI (tabs, omnibox, themes, startup sequence, Command Centre, internal pages)
- `assets/branding/` — Original SVG brand assets (`aether-symbol.svg`, `aether-wordmark.svg`, `aether-favicon.svg`)
- `crates/browser-core/` — Central state & `DiagnosticsReport`
- `crates/rendering/` — `RenderingBackend` trait + `WryBackend` (Servo migration path)
- `crates/privacy-engine/` — Brave `adblock 0.13.7` filter engine
- `crates/network-manager/` — URL validation, dangerous-scheme blocking, HTTPS-first upgrade
- `crates/power-manager/` — `Eco` / `Balanced` / `Performance` profiles
- `crates/tab-manager/` — Multi-tab lifecycle, recently closed tabs, duplicate detection, suspension
- `crates/storage/` — Local SQLite (`rusqlite`) for bookmarks, history, and downloads
- `crates/permissions/` — Per-origin permission store
- `crates/security-suite/` — Aether Generate (`OsRng`) & Aether Vault (`Argon2` + `Aes256Gcm`)
- `benchmarks/` — Criterion benchmark harness
- `docs/` — `RESEARCH_REPORT.md` and `ARCHITECTURE.md`

## 3. Functional Feature Inventory
- **Working:** Multi-tab browsing, back/forward/reload/home, DuckDuckGo search + URL validation, HTTPS-first upgrading, Brave `adblock-rust` navigation blocking, bookmarks & local history (SQLite), Power Profiles (`Eco`/`Balanced`/`Performance`), Command Centre (`Ctrl+Shift+P`), Themes (`Midnight`, `Arctic Blue`, `Obsidian`, `Cyber Neon`, `OLED Black`, `Light`), Tab Overview, Site Intelligence, Diagnostics, Focus Mode, and `security-suite` unit-tested crypto/generator.
- **Known Limitations:** Web content rendering on Windows uses Edge WebView2 (`wry`) rather than `libservo`; `aether://security` UI is currently client-side for generation while `crates/security-suite` holds the Rust Vault backend; sub-resource network interception inside WebView2 is limited by `wry`’s navigation/resource hooks.

## 4. Build & Launch Procedure
```powershell
$env:CARGO_HOME = "<cargo-home>"
$env:RUSTUP_HOME = "<rustup-home>"
$env:PATH = "<cargo-home>\bin;$env:PATH"
cd <repo-root>
cargo test --workspace
cargo build --release
.\target\release\aether-browser.exe
```
