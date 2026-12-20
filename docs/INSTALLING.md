# Installing AETHER

## Windows

Download `AETHER-Windows-x64.exe` from GitHub Releases and run it. The installer creates Start Menu and desktop shortcuts. Windows WebView2 Runtime is required by the browser engine; it is present on most supported Windows installations. If AETHER does not start, install the current Microsoft Edge WebView2 Runtime.

## macOS

Download `AETHER-macOS.dmg`, open it, and launch AETHER from the disk image or copy `AETHER.app` to Applications. Until Apple signing and notarization are configured, macOS may show a security warning for this unsigned application.

Release packages contain the compiled application and embedded interface resources. Rust, Cargo, and development tools are not required.

Official releases are published from version tags such as `v0.1.0` after the Windows and macOS jobs succeed. Each release contains both installers.
