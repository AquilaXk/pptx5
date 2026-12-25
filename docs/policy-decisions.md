# Policy Decisions (`pptx5`)

This document records durable engineering policies and default values for `pptx5`. Update this file in the same commit whenever a policy or default changes.

| ID | Policy / Default | Rationale |
| :--- | :--- | :--- |
| **PD-01** | **Zero External Cargo & Web Dependencies** | `Cargo.lock` contains only the 11 internal workspace crates and private `web/package.json` declares zero runtime dependencies, minimizing supply-chain risk and guaranteeing offline deterministic builds across native and `wasm32-unknown-unknown`. |
| **PD-02** | **Unconditional `#![forbid(unsafe_code)]` (11/11 Crates)** | Eliminates memory-safety bug classes across untrusted archive, XML, font, and image decoding paths without relying on C FFI. |
| **PD-03** | **Legacy Binary `.ppt` Out of Scope (Fail-Closed)** | `pptx5` targets ECMA-376 OpenXML PresentationML (`.pptx`) exclusively. Legacy binary OLE2/PPT97-2003 `.ppt` streams are rejected Fail-Closed with structured error diagnostics. |
| **PD-04** | **MSRV `1.80.0` (Rust Edition 2021)** | Enforced in `.github/workflows/ci.yml` (`msrv` job) so downstream Rust projects can adopt `pptx5` without requiring nightly or bleeding-edge toolchains. |
| **PD-05** | **Host-Font-Independent Rendering via Bundled OFL Fonts & `PPTX5_FONT_DIR`** | `assets/fonts/Carlito-*.ttf` (SIL OFL 1.1, attributed in `THIRD_PARTY_NOTICES.md`) is bundled as a metric-compatible fallback and `PPTX5_FONT_DIR` is prioritized before OS system font directories so Linux, macOS, and Windows renders stay deterministic. |
| **PD-06** | **Non-Circular WASM Provenance & Cross-OS CI Verification Order** | Committed `web/dist/pptx5_wasm.wasm` and `web/PROVENANCE.json` are verified *before* CI compiles a fresh Linux `wasm32` binary (which may differ in byte layout across rustc versions/hosts). Fresh Linux builds then emit and self-verify fresh provenance, run 0-LSB native==WASM parity tests, and smoke-test all 12 `web/package.json` ESM exports. |
| **PD-07** | **Zero Commercial Brand Names Outside Attribution Notices** | Automated `scripts/hygiene_audit.py` blocks commercial competitor names across code, docs, and web assets, confining upstream fixture and font attributions to `THIRD_PARTY_NOTICES.md` and `tests/fixtures/upstream_samples/MANIFEST.sha256.tsv`. |
| **PD-08** | **Pinned GitHub Actions Commit SHAs & Env-Only Shell Variables** | All workflow `uses:` references are pinned to immutable 40-character commit SHAs and all dynamic `${{ ... }}` values are passed to shell steps strictly through `env:` bindings to satisfy Semgrep `p/github-actions`. |
| **PD-09** | **crates.io-Only Registry Distribution (No npm Registry Publishing)** | Publishable Rust library and CLI crates target `crates.io` (`pptx5-wasm` is `publish = false`), while `web/` (`pptx5-web`) remains a private local WebAssembly Studio and embed runtime distributed only inside source/GitHub Release archives. |
