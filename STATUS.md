# AETHER Product Status

This page summarizes the current state of the AETHER browser project for users, contributors, and reviewers.

## Available functionality

### 0.20.0-prealpha.0 release scope

- New Tab feature controls, direct History/Downloads pages, Feature Control window, download-folder chooser, session restore, automatic tab hibernation, scoped AETHER MAX cleanup, and VEIL refresh stability are implemented in this pre-alpha branch.
- macOS uses the Wry/WKWebView path and the platform data directory documented in [BUILDING.md](BUILDING.md). Windows-only items are listed below instead of being presented as cross-platform guarantees.

- Rust/Tao/Wry desktop browser shell.
- Multi-tab browsing with independent WebViews.
- Back, forward, reload, stop, home, URL validation, and HTTPS-first navigation.
- Local bookmarks, browsing history, download metadata, notes, and saved pages.
- Configurable search providers and bang shortcuts.
- Themes, density controls, wallpapers, sidebar controls, and reduced-motion support.
- AETHER Shields navigation filtering with bundled public filter data, custom rules, and per-site exceptions.
- Bounded host-level Network Observatory logging.
- Password generation, local password analysis, and encrypted Vault primitives.
- Typed IPC command validation and page-message allowlisting.

## In active development

- Tab groups, multiple browser windows, and complete session restoration.
- Custom search-engine management and provider-specific suggestions.
- Download progress, pause/resume, hashing, and Windows Defender integration.
- Native extension runtime and Chrome Web Store installation compatibility.
- Profile switching and isolated WebView2 environments.
- Vault persistence, credential management UI, and consent-based autofill.
- Broader cookie, storage, DoH, and WebRTC privacy controls.
- Certificate, DNS, threat-intelligence, and download-security modules.
- Cosmetic filtering, subscription updates, and deeper resource interception.
- Windows runtime profiling and performance tuning.

## Platform-dependent functionality

- AETHER MAX uses a separate process/profile in the pre-alpha build; deeper temporary WebView2 isolation and cleanup verification remain in development.
- Native extension installation is Windows/WebView2-dependent and is not enabled in this release.
- Virtual Camera requires Windows virtual-camera media-device registration and WebView2 integration.
- Certificate details, deep resource interception, download scanning, and some permission controls depend on APIs exposed by the Windows/WebView2 integration.

## Verification

Windows build and runtime verification should follow the instructions in [BUILDING.md](BUILDING.md). Feature descriptions on this page reflect implemented source behavior and documented platform limitations; they do not represent unsupported browser parity or anonymity guarantees.
