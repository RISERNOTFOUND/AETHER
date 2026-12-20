# Security Policy

## Scope

AETHER is a desktop browser prototype. Security issues may affect the Rust application, WebView2 integration, IPC boundary, local storage, privacy engine, or bundled UI.

## Reporting

Please do not disclose an exploitable issue publicly before maintainers have had an opportunity to assess it. Use the repository's private security-reporting mechanism when available. If none is configured, open a minimal issue requesting a private contact channel without including exploit details, credentials, personal data, or live targets.

Include:

- Affected version or commit.
- Windows and WebView2 versions.
- Reproduction steps using a harmless local or test page.
- Security impact and required privileges.
- Any logs with secrets, cookies, tokens, or browsing history removed.

## Security principles

- Privileged browser operations are routed through typed IPC commands.
- Untrusted page messages are schema-validated and allowlisted.
- Dangerous navigation schemes are rejected.
- Password primitives use Argon2, AES-GCM, and zeroization support.
- Private and MAX browsing must not be described as anonymous.
- Security indicators must use observed data and must not be fabricated.

## Limitations

The current Wry integration does not expose all WebView2 origin metadata needed for a complete origin-enforcement policy. Resource interception, certificate inspection, download scanning, and virtual-camera support are also platform-dependent. See `docs/SECURITY_ARCHITECTURE.md` and the implementation status file.
