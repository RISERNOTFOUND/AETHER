# Security Architecture

## Trust boundaries

The privileged browser chrome is a local UI rendered by Wry. Web content is untrusted and receives only the page script bridge needed for navigation metadata and allowlisted keyboard forwarding. Rust owns tab state, navigation policy, storage, permissions, filtering, and native operations.

## IPC

Chrome commands are deserialized into typed `IpcCommand` values and pass payload bounds before dispatch. Page messages are deserialized into `PageMsg` and restricted to metadata and allowlisted keys. User-controlled strings are escaped in the UI and are not placed into inline event handlers.

## Storage and secrets

Browser data is local SQLite state. Vault primitives derive keys with Argon2 and encrypt entries with AES-GCM. The master password is not stored. Vault entries are cleared from the unlocked in-memory structure when the Vault locks. Persistent encrypted-blob storage and Windows credential protection remain integration work.

## Privacy modes

Private tabs use the supported Wry incognito option. AETHER MAX currently tracks an explicit ephemeral-mode lifecycle and suppresses normal history writes. A separate temporary WebView2 environment and cleanup verification are required before MAX can be described as fully isolated.

## Filtering

AETHER Shields evaluates navigation requests with the bundled filter engine and custom rules. Current Wry hooks do not provide complete resource interception or cosmetic filtering parity with Chromium extensions.

## Security limitations

The application does not claim anonymity, complete phishing protection, certificate-lab parity, packet capture, or a clean-download verdict solely from hashing. Platform-dependent capabilities are marked in `AETHER_V2_IMPLEMENTATION_STATUS.md`.
