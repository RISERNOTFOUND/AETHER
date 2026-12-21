# Building AETHER

## Platform compatibility in 0.20.0-prealpha.0

| Area | Windows | macOS |
|---|---|---|
| Windowing | Tao + Wry + Edge WebView2 | Tao + Wry + WKWebView |
| Data directory | `%LOCALAPPDATA%\Aether` | `~/Library/Application Support/Aether` |
| Core browsing, tabs, history, bookmarks | Supported | Supported through the Wry platform backend |
| Native folder chooser | Supported | Supported through `rfd` |
| WebView2 request interception and Windows DNS commands | Supported | Not available |
| AETHER MAX network refresh prompt | Windows `ipconfig` commands | Not available |
| Chrome extension runtime | Not enabled in this pre-alpha | Not enabled in this pre-alpha |

The shared Rust core is intended to compile on both platforms. Platform-specific behavior is guarded in the application layer; Windows/WebView2 functionality must not be described as available on macOS.

## Requirements

- Windows 10 or later.
- A current stable Rust toolchain.
- Microsoft Edge WebView2 Runtime.
- Windows SDK tooling supported by the selected Rust target.

### macOS

- macOS 12 or later.
- A current stable Rust toolchain.
- Xcode Command Line Tools (`xcode-select --install`).

## Build

### Easiest setup

From the repository root, run PowerShell as a normal user:

```powershell
powershell -ExecutionPolicy Bypass -File .\setup-aether.ps1
```

The script installs Rust through `winget` when Rust is missing, downloads Cargo dependencies during the build, creates the release executable, and optionally launches AETHER. If Rust was just installed, reopen PowerShell and run the script again.

From the repository root:

```powershell
cargo build --release
```

The executable is written to `target\release\aether-browser.exe`.

## Run

```powershell
cargo run --release
```

AETHER stores browser data under `%LOCALAPPDATA%\Aether`. For an isolated development profile:

```powershell
$env:AETHER_DATA_DIR = "$env:TEMP\aether-development"
cargo run --release
```

### macOS

```sh
cargo build --release
cargo run --release
```

The executable is written to `target/release/aether-browser`.
Browser data lives in `~/Library/Application Support/Aether`. Set `AETHER_DATA_DIR` for an isolated profile:

```sh
AETHER_DATA_DIR="$TMPDIR/aether-development" cargo run --release
```

## Workspace checks

```powershell
cargo check --workspace
cargo test --workspace
cargo bench -p aether-benchmarks
```

The UI checks under `tests/ui` require Node.js and the dependencies declared by `tests/ui/package.json`.

## Runtime notes

Web content is rendered by Edge WebView2 through Wry. Some browser features, including deep resource interception, certificate inspection, virtual-camera registration, and download progress, depend on the WebView2 and Windows APIs exposed by the selected integration.

On macOS, web content is rendered by WKWebView through Wry. Platform-integrated features use the macOS application support and Finder APIs where available.
