# PROJECT AETHER — v0.20.0-prealpha.0

A privacy-first, power-efficient, open-source desktop browser prototype built in Rust.

## Architecture

- Rust browser core, tab manager, privacy engine, power manager, SQLite storage, permissions, and UI orchestration.
- Wry with Edge WebView2 on Windows or WKWebView on macOS behind a rendering abstraction.
- Local-first storage with no account requirement and no product telemetry by default.

## Install a packaged release

Download the Windows installer or macOS disk image from [GitHub Releases](https://github.com/RISERNOTFOUND/AETHER/releases). You do not need Rust, Cargo, or development tools. See [docs/INSTALLING.md](docs/INSTALLING.md) for beginner instructions.

## Build and run on Windows

The easiest setup is:

```powershell
powershell -ExecutionPolicy Bypass -File .\setup-aether.ps1
```

The script installs Rust through `winget` if needed, builds the release executable, verifies the output, and optionally launches AETHER.

For a manual build:

```powershell
cd <repo-root>
cargo build --release
cargo run --release
```

Browser data lives in `%LOCALAPPDATA%\Aether`. Set `AETHER_DATA_DIR` to use a separate development directory.

## Build and run on macOS

From the repository root:

```sh
./setup-aether.sh
```

Or build manually:

```sh
cargo build --release
cargo run --release
```

Browser data lives in `~/Library/Application Support/Aether`. Set `AETHER_DATA_DIR` to use a separate development directory.

## Documentation

- [Features](FEATURES.md)
- [Current status](STATUS.md)
- [Building](BUILDING.md)
- [Security](SECURITY.md)
- [Privacy](PRIVACY.md)
- [Contributing](CONTRIBUTING.md)
- [Changelog](CHANGELOG.md)
- [Third-party notices](THIRD_PARTY_NOTICES.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Security architecture](docs/SECURITY_ARCHITECTURE.md)
- [Privacy audit](PRIVACY_AUDIT.md)
