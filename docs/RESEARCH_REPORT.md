# PROJECT AETHER — Technical Research Report

## 1. Executive Summary
This report evaluates the Rust browser, UI, async runtime, storage, and privacy ecosystem to determine the most realistic, maintainable, and high-performance architecture for **Project Aether**, a privacy-first, power-efficient desktop browser.

## 2. Ecosystem Evaluation

| Component | Project / Crate | Latest Version | License | Maintenance | Embedding / Maturity |
|---|---|---|---|---|---|
| **Rendering (Rust)** | `servo/servo` (`libservo`) | Rolling / Nightly | MPL-2.0 | Active (LF Europe / Igalia) | Rapid API churn; GStreamer media deps; partial WPT compat |
| **Rendering (Native)** | `tauri-apps/wry` | `0.58.2` | Apache-2.0 / MIT | Active (Tauri) | Mature; uses WebView2 (Windows), WKWebView (macOS), WebKitGTK (Linux) |
| **Windowing** | `tauri-apps/tao` | `0.34.x` | Apache-2.0 / MIT | Active (Tauri) | Mature cross-platform windowing & event loop; native `wry` integration |
| **Async Runtime** | `tokio-rs/tokio` | `1.x` | MIT | Active | Industry-standard async runtime for Rust |
| **Storage** | `rusqlite` (SQLite) | `0.44.0` | MIT | Active | Mature, zero-config embedded SQL database |
| **Privacy / Filtering** | `adblock` (Brave) | `0.13.6` | MPL-2.0 | Active (Brave) | Production-grade Rust EasyList/uBO filter engine |
| **UI** | `emilk/egui` | `0.38.0` | MIT / Apache-2.0 | Active | Immediate-mode Rust GUI; `EmbeddedView` added in 0.38.0 |

## 3. Detailed Findings

### 3.1 Servo (`https://github.com/servo/servo`, `https://book.servo.org/`)
- **Status:** Actively developed under Linux Foundation Europe with strong Igalia backing.
- **Architecture:** Pure Rust, memory-safe, parallel CSS/layout (`Stylo`), `WebRender` GPU compositing.
- **Limitations for Immediate Prototype:** Embedding APIs (`Servo`, `WebView` delegates) are still evolving with frequent breaking changes. Full multimedia requires GStreamer, and complex modern web apps can still hit edge-case compatibility gaps.

### 3.2 Wry (`https://github.com/tauri-apps/wry`) & WebView2
- **Status:** Mature, actively maintained (`v0.58.2`).
- **Windows Backend:** Uses Microsoft Edge WebView2 (Chromium/Blink) via COM, providing full modern web compatibility, hardware-accelerated video, and low-friction deployment on Windows 10/11.
- **Limitations:** Not a pure-Rust rendering engine; WebView2 runs out-of-process Chromium subprocesses.

### 3.3 Privacy & Storage (`adblock`, `rusqlite`)
- `adblock` (`0.13.6`) provides Brave's production Rust adblock/tracker-blocking engine with EasyList/EasyPrivacy rule parsing.
- `rusqlite` (`0.44.0` with `bundled` feature) embeds SQLite directly with zero external DLLs, ideal for bookmarks, history, permissions, and settings.

## 4. Architectural Decision
We evaluated three approaches:
1. **Approach A (Pure Servo):** High risk of build/API instability and web-compat gaps for an initial functional prototype.
2. **Approach B (Pure Wry/WebView2):** Fast to ship, but couples browser logic to Wry if not abstracted.
3. **Approach C (Modular Hybrid Architecture — SELECTED):**
   - **100% Rust** browser core, tab manager, privacy engine, power manager, storage, permissions, and UI orchestration.
   - **Trait-abstracted rendering (`crates/rendering`)**: Defines `WebViewBackend` / `BrowserEngine` traits. The Windows prototype implements `WryBackend` (WebView2), while preserving a clean migration path to `ServoBackend` (`libservo`).
   - **Transparency:** This prototype explicitly documents that web content rendering on Windows is powered by WebView2 via `wry`, not a Rust rendering engine.
