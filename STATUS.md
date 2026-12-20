# AETHER Status

This document describes the current public product state. It intentionally omits private development notes, internal phase history, and machine-specific information.

## Working

- Rust/Tao/Wry desktop browser shell.
- Multi-tab browsing with independent WebViews.
- Back, forward, reload, stop, home, URL validation, and HTTPS-first navigation.
- Local bookmarks, browsing history, downloads metadata, notes, and saved pages.
- Search providers and bang shortcuts.
- Themes, density controls, wallpapers, sidebar controls, and reduced-motion support.
- AETHER Shields navigation filtering with bundled public filter data, custom rules, and per-site exceptions.
- Bounded host-level Network Observatory logging.
- Password generation, local password analysis, and encrypted Vault primitives.
- Typed IPC command validation and page-message allowlisting.

## Partially complete

- Browser tabs: tab groups, multi-window support, and full session restoration remain.
- Search Hub: custom search-engine management and provider-specific suggestions remain.
- Downloads: progress, pause/resume, custom locations, hashing, and Windows Defender integration remain.
- Profiles: profile model and separated storage paths exist; profile switching and WebView2 environment isolation remain.
- Vault: encrypted primitives and lock/unlock boundaries exist; persistent blob storage, management UI, and autofill remain.
- Privacy controls: broader cookie, storage, DoH, and WebRTC controls remain.
- Security Center: core counters and hardening data exist; certificate, DNS, threat-intelligence, and download-security labs remain.
- Shields: network filtering works through the available hooks; cosmetic filtering and subscription updates remain.
- Performance: core resource bounds exist; Windows runtime profiling remains.

## Platform blocked or configuration-dependent

- AETHER MAX requires separate temporary WebView2 environments and cleanup verification.
- Virtual Camera requires Windows virtual-camera media-device registration and WebView2 plumbing.
- Deep resource interception, certificate details, download scanning, and some permission controls depend on Windows/WebView2 APIs exposed by the integration.

## Verification

The release owner should run the Windows build and hands-on browser checks described in [BUILDING.md](BUILDING.md). No feature is described here as complete solely because a visual control exists.
