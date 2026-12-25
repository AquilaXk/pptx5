# Security Policy

## Supported Versions

| Version | Supported |
| ------- | --------- |
| `0.7.x` | Yes |
| `< 0.7` | No |

## Security Architecture

`pptx5` processes untrusted `.pptx` archives, embedded fonts, vector metafiles, and browser `MessagePort` payloads under a Fail-Closed model:

- **Memory Safety**: `forbid(unsafe_code)` across all 11 Rust crates with zero `allow(unsafe_code)` and zero `unsafe` blocks.
- **Zero Third-Party Crate Supply Chain**: No external Cargo or npm runtime dependencies.
- **Resource Exhaustion Guards**: `ArchiveLimits` enforces strict bounds on archive byte size, entry count, uncompressed inflation ratio, XML nesting depth, and image/canvas pixel dimensions.
- **Browser Sandbox Controls**: The iframe embed bridge validates parent origin protocols (`http:`, `https:`, `tauri:`), enforces a 64 MiB transferable `ArrayBuffer` ceiling on `loadFile`, and runs Studio under strict Content Security Policy headers.
- **Automated Scanning**: CI executes Trivy (`vuln`, `secret`, `misconfig`), Semgrep static analysis, SonarCloud quality gates, and deterministic WASM SHA-256 provenance verification.

## Reporting a Vulnerability

Please do **not** open public GitHub issues for suspected security vulnerabilities.

Instead, report vulnerabilities privately through GitHub Security Advisories for this repository (`Security > Advisories > Report a vulnerability`). Include:

- A minimal `.pptx` fixture, XML snippet, or reproduction test case.
- The affected crate or `web/` module and exact version/commit hash.
- Expected versus observed behavior (e.g., panic, memory spike, origin bypass, XSS in SVG/HTML export).

We aim to acknowledge reports within 48 hours and provide a fix or mitigation plan within 7 days for confirmed high-severity issues.
