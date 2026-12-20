# Release and privacy notes

AETHER desktop packages are built on GitHub-hosted Windows and macOS runners. The packaging workflow copies only the compiled application, embedded interface resources, and the platform icon into the distributable files.

The repository was checked after packaging changes for user-directory paths, machine-specific configuration, credentials, and private source locations. The remaining `/Users/alice` and `C:\Users\x` values are isolated test fixtures, and public filter-list matches are upstream data rather than personal information.

The pre-alpha installers are unsigned. Windows may show SmartScreen warnings, and macOS may require an approval in System Settings. Future releases should use trusted Windows code signing and Apple Developer signing/notarization.
