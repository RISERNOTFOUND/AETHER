# Changelog

## 0.20.0-prealpha.0

- Added a browser-first New Tab redesign with AETHER-native cinematic motion controls.
- Added direct History (`Ctrl+H`) and Downloads (`Ctrl+J`) pages and an Extensions Manager entry point.
- Added a separate AETHER Feature Control window (`Ctrl+Shift+F`) for visible feature controls.
- Added configurable download-folder selection with native folder picking and collision-safe filenames.
- Added session restore and opt-in automatic background-tab hibernation.
- Added AETHER MAX as a separate process/profile with scoped MAX history cleanup, DNS flush reporting, and an explicit IP release/renew prompt on close.
- Fixed back-navigation state reporting and VEIL Network scroll/focus jumps during live refresh.
- Added an opt-in generic device-profile mode for standardized browser signals; it is not Tor and does not hide an IP address.
- Added macOS compatibility documentation and marked Windows/WebView2-only features explicitly.

This is a pre-alpha release. Chrome Web Store extension installation is not included yet; the manager UI is present, but native extension runtime support remains a follow-up rendering-stack project.

## Unreleased

- Added configurable search providers and bang shortcuts.
- Added IPC payload validation and page-message allowlisting.
- Added profile-path foundations and AETHER MAX lifecycle state.
- Added encrypted Vault integration boundaries and local password analysis.
- Added explicit reduced-motion fallback and public repository documentation.
- Documented WebView2-dependent limitations instead of claiming unsupported browser parity.

## 0.1.0

- Initial Rust/Tao/Wry browser foundation.
- Per-tab WebViews, local storage, bookmarks, history, downloads, themes, and navigation policy.
