# Third-Party Notices

AETHER uses third-party open-source software. The authoritative versions and license metadata are maintained by `Cargo.toml` and `Cargo.lock`; this file records the principal components used directly by the project.

| Component | Use | License / notice |
|---|---|---|
| Tao | Windows event loop and windowing | See the dependency license metadata |
| Wry | WebView integration | See the dependency license metadata |
| WebView2 SDK bindings | Windows WebView2 integration | Microsoft license terms apply |
| Rust `url` | URL parsing and normalization | MIT/Apache-2.0, see Cargo metadata |
| `rusqlite` with bundled SQLite | Local browser storage | See bundled dependency notices |
| Brave `adblock` | Filter-rule evaluation | See crate and bundled resource notices |
| Argon2 | Vault key derivation | See crate license metadata |
| AES-GCM | Vault authenticated encryption | See crate license metadata |
| zeroize | Secret-memory cleanup support | See crate license metadata |
| EasyList, EasyPrivacy, uBlock-compatible lists | Public filter data | Preserve each upstream list's own notice and terms |

Do not remove upstream filter-list attribution or modify public filter entries as part of personal-data cleanup. Before a release, generate a complete transitive license report from the locked dependency graph and append it here if required by distribution terms.
