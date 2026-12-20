# AETHER Features

## Available foundation

- Multi-tab browsing with independent WebViews.
- Back, forward, reload, stop, home, URL normalization, and HTTPS-first navigation.
- Local bookmarks, browsing history, downloads, notes, and Pocket-style saved pages.
- Search providers and bang shortcuts including `!g`, `!b`, `!ddg`, `!brave`, `!wiki`, `!yt`, `!gh`, `!reddit`, and `!so`.
- Themes, density controls, wallpaper choices, sidebar controls, and reduced-motion support.
- AETHER Shields navigation filtering using bundled public filter data and custom rules.
- Network Observatory host-level request logging with bounded in-memory retention.
- Password generation, local password analysis, and encrypted Vault primitives.
- AETHER MAX lifecycle state with history-write suppression and truthful privacy notices.

## Partial or platform-dependent areas

- Full subresource blocking and cosmetic filtering require deeper WebView2 interception.
- Vault persistence, credential CRUD UI, and origin-validated autofill require further integration.
- MAX requires a separate WebView2 user-data environment and cleanup lifecycle.
- Certificate, DNS, threat-intelligence, download-scanning, and hardening labs require Windows/API integration.
- Virtual Camera is blocked until a Windows virtual-camera media-device implementation is added.

The live checklist is [AETHER_V2_IMPLEMENTATION_STATUS.md](AETHER_V2_IMPLEMENTATION_STATUS.md).
