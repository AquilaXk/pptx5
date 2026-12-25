# Changelog

All notable changes to `pptx5` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.7.0] - 2026-12-25

### Added
- **11-Crate Layered Pure-Rust Workspace**: `pptx5`, `pptx5-cli`, `pptx5-opc`, `pptx5-xml`, `pptx5-geom`, `pptx5-model`, `pptx5-layout`, `pptx5-query`, `pptx5-raster`, `pptx5-engine`, and `pptx5-wasm` with zero external crate dependencies (`Cargo.lock` workspace-only) and MSRV `1.80`.
- **ECMA-376 PresentationML Engine & Authoring SDK**: Lossless OPC ZIP/XML round-trip, 187 preset geometries, 41 WordArt warps, 9-level text cascade, SFNT TrueType/CFF vector glyph layout, 78 built-in table styles, native SmartArt layout solver, 73 chart types with embedded `.xlsx` sync, 22 OMML math constructs, 52 slide transitions + Morph, SMIL `<p:timing>`, and PDF / standalone HTML5 / ODF 1.2 `.odp` / SVG exporters.
- **4x4 MSAA Rasterizer & Query Optimizer**: Cost-based rule/viewport optimizer, 64-bit `DirtyTileBitboard` incremental updates, and WebGPU NDC triangle batch compilation.
- **Publishable Zero-Dependency npm Package (`@aquilaxk/pptx5-wasm`)**:
  - `createSlideRenderer` with automatic WebGPU -> Canvas2D fallback.
  - Real `getCaretRect` calculation during inline text editing in both `Pptx5InteractiveEditor` and Studio (`web/studio.js`).
  - React, Vue, and Custom-Element (`<pptx5-slide-surface>`) live canvas adapters.
  - Complete 19/19 host office shell `<iframe>` + `MessagePort` embed protocol (`pptx5-connect`, `host-fonts-v1`, `document-change-events-v1`, 64 MiB Fail-Closed `loadFile`).
  - Deterministic `--remap-path-prefix` `.wasm` build and non-circular SHA-256 `PROVENANCE.json` verification (`web/build.mjs --no-provenance` + `verify-provenance.mjs`).
- **DevSecOps & Release Automation**:
  - Security workflow with pinned Trivy (`vuln`, `secret`, `misconfig`) and Semgrep static analysis.
  - SonarCloud coverage (`cargo-llvm-cov` LCOV) and quality gate integration in CI.
  - Release workflow publishing 4-target native binaries, `wasm32` archive, CycloneDX SBOM, `SHA256SUMS.txt`, GitHub Release, and provenance-attested npm package publishing.
  - Community governance and repository standard files (`CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, `.editorconfig`, `.gitattributes`, PR template).

### Security & Hardening
- Removed redundant `wasm32` `allow(unsafe_code)` from `crates/pptx5-wasm/src/lib.rs`, maintaining `0` `unsafe` blocks and `0` `allow(unsafe_code)` across all 11/11 crates.
- Fixed circular provenance verification in CI and Release workflows so compiled artifacts are verified strictly against committed `PROVENANCE.json`.
- Expanded `scripts/cleanroom_audit.py` to enforce zero forbidden external brand/repo references across documentation, Rust crates, and web sources.
