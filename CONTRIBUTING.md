# Contributing

## Before changing code

Read `README.md`, `AETHER_V2_IMPLEMENTATION_STATUS.md`, `docs/ARCHITECTURE.md`, `SECURITY.md`, and the relevant crate documentation. Preserve the existing Rust/Tao/Wry architecture unless a change is justified by a documented limitation.

## Change expectations

- Keep browser behavior real; do not add decorative controls for unsupported functionality.
- Validate privileged IPC inputs and keep secrets out of logs.
- Preserve private-browsing exclusions and local-only data guarantees.
- Update the feature status and relevant documentation when behavior changes.
- Keep licenses and third-party notices accurate.
- Add focused tests for non-UI logic where practical. The release owner performs Windows/WebView2 validation.

## Pull requests

Describe the user-visible behavior, files changed, platform limitations, and checks performed. Do not include local databases, credentials, browsing history, build outputs, or machine-specific paths.
