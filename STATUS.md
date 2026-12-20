# AETHER Product Status

This page summarizes the current state of the AETHER browser project for users, contributors, and reviewers.

## Available functionality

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
- Download progress, pause/resume, custom locations, hashing, and Windows Defender integration.
- Profile switching and isolated WebView2 environments.
- Vault persistence, credential management UI, and consent-based autofill.
- Broader cookie, storage, DoH, and WebRTC privacy controls.
- Certificate, DNS, threat-intelligence, and download-security modules.
- Cosmetic filtering, subscription updates, and deeper resource interception.
- Windows runtime profiling and performance tuning.

## Platform-dependent functionality

- AETHER MAX requires separate temporary WebView2 environments and cleanup verification.
- Virtual Camera requires Windows virtual-camera media-device registration and WebView2 integration.
- Certificate details, deep resource interception, download scanning, and some permission controls depend on APIs exposed by the Windows/WebView2 integration.

## Verification

Windows build and runtime verification should follow the instructions in [BUILDING.md](BUILDING.md). Feature descriptions on this page reflect implemented source behavior and documented platform limitations; they do not represent unsupported browser parity or anonymity guarantees.
