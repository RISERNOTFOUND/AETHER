# PROJECT AETHER

A privacy-first, power-efficient, open-source desktop browser prototype built in Rust.

## Architecture
- **100% Rust** browser core, tab manager, privacy engine (`adblock`), power manager, SQLite storage (`rusqlite`), permissions, and UI orchestration.
- **Rendering Abstraction (`crates/rendering`)**: Uses `wry` (Edge WebView2 on Windows) behind a clean `RenderingBackend` trait, preserving a migration path to `Servo` (`libservo`).
- **Zero Telemetry**: No accounts, no background phone-home, local-only SQLite storage (`aether_data.db`).

## Build & Run (Windows, `<repo-root>`)

For a guided setup that installs Rust when needed and builds the release executable:

```powershell
powershell -ExecutionPolicy Bypass -File .\setup-aether.ps1
```

The script does not publish, modify Git settings, or require administrator rights. It uses the normal Rust/Cargo toolchain and may ask Windows `winget` to install Rust.

Manual build:

```powershell
$env:CARGO_HOME = "<cargo-home>"
$env:RUSTUP_HOME = "<rustup-home>"
$env:PATH = "<cargo-home>\bin;$env:PATH"
cd <repo-root>
cargo run --release
```

## Run Tests & Benchmarks
```powershell
cargo test --workspace
cargo bench -p aether-benchmarks
```

## Data location
Browser data lives in `%LOCALAPPDATA%\Aether` (override with the `AETHER_DATA_DIR`
environment variable, handy for clean-slate testing). Nothing leaves the machine.

## Documentation
- [Phase 2 change report](docs/PHASE_2_CHANGE_REPORT.md) · [Interaction audit](docs/INTERACTION_AUDIT.md) · [Design system](docs/DESIGN_SYSTEM.md)
- [Phase 1 report](docs/PHASE_1_REPORT.md)
- [Research Report](docs/RESEARCH_REPORT.md)
- [Architecture](docs/ARCHITECTURE.md)

Public repository documents: [Features](FEATURES.md), [Building](BUILDING.md), [Security](SECURITY.md), [Privacy](PRIVACY.md), [Contributing](CONTRIBUTING.md), [Changelog](CHANGELOG.md), [Third-party notices](THIRD_PARTY_NOTICES.md), and [Privacy audit](PRIVACY_AUDIT.md).
