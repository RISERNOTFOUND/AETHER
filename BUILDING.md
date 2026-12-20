# Building AETHER

## Requirements

- Windows 10 or later.
- A current stable Rust toolchain.
- Microsoft Edge WebView2 Runtime.
- Windows SDK tooling supported by the selected Rust target.

## Build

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

## Workspace checks

```powershell
cargo check --workspace
cargo test --workspace
cargo bench -p aether-benchmarks
```

The UI checks under `tests/ui` require Node.js and the dependencies declared by `tests/ui/package.json`.

## Runtime notes

Web content is rendered by Edge WebView2 through Wry. Some browser features, including deep resource interception, certificate inspection, virtual-camera registration, and download progress, depend on the WebView2 and Windows APIs exposed by the selected integration.
