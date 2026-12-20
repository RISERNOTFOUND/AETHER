# Privacy

AETHER is designed for local-first browsing. It does not require an account and does not include product telemetry by default.

## Local data

Bookmarks, history, settings, downloads metadata, permissions, and other browser state are stored locally under `%LOCALAPPDATA%\Aether`, unless `AETHER_DATA_DIR` is configured. Private tabs are excluded from normal history. AETHER MAX is intended to use temporary isolated state once its WebView2 environment integration is complete.

## Network behavior

Ordinary browsing connects to the websites and search providers selected by the user. Search suggestions are local-only unless a future provider integration explicitly documents otherwise. Optional threat-intelligence or reputation integrations must be opt-in and must not transmit complete browsing histories.

## Honest limitations

Closing a private or MAX session cannot erase records held by websites, DNS resolvers, routers, employers, ISPs, or other external systems. HTTPS protects transport to a site but does not prove that the site is trustworthy. AETHER does not claim anonymity.
