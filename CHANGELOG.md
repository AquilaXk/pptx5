# Changelog

All notable changes to `pptx5` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.8.0] - 2026-12-25

### Changed (Public API & SemVer Baseline Boundary)
- **Public API Surface Tightening**: Encapsulated 72 internal submodules across the workspace crates while preserving curated facade re-exports (`pptx5`, `pptx5-opc`, `pptx5-xml`, `pptx5-geom`, `pptx5-model`, `pptx5-layout`, `pptx5-query`, `pptx5-raster`, `pptx5-engine`).
- **`ChartPlotGroup` Analytics Fields**: Added `drop_lines: Option<StrokeStyle>`, `hi_low_lines: Option<StrokeStyle>`, and `up_down_bars: Option<UpDownBarsSpec>` to `pptx5_model::ChartPlotGroup`, plus `pptx5_model::UpDownBarsSpec` and `pptx5_raster::probe_image_dpi`.
- **SemVer Policy Guard**: `scripts/run_semver_checks.sh` now enforces that `docs/api/semver-baseline.txt` carries an explicit `# baseline-version: <X.Y.Z>` header matching `Cargo.toml` `[workspace.package].version` and a documented `## [<X.Y.Z>]` section in `CHANGELOG.md` (preventing silent baseline resets).

### Added
- **200+ Slide Visual Parity Oracle & Per-Slide/Per-Deck Ratchet**: Expanded `scripts/visual_parity_slides.py` to 200+ slides across 100+ upstream decks with committed `docs/visual-baseline.json` per-slide and per-deck regression ratchet enforcement, and installed metric-compatible `fonts-crosextra-carlito` and `fonts-crosextra-caladea` in `.github/workflows/regression.yml`.
- **Chart Analytics (`c:upDownBars`, `c:hiLowLines`, `c:dropLines`) & ChartEx Structural Assertions**: Parsed and compiled up/down candlestick bars, high-low lines, and vertical drop lines across Line, Area, and Stock charts with structural primitive/color/label assertions.
- **Deterministic OpenType Shaping Golden Tests**: Added `crates/pptx5-layout/tests/shaping_golden.rs` pinning exact glyph IDs, positions, spans, and short-slice bounds safety across GSUB LookupType 4/5/6, GPOS LookupType 4/6 marks, Arabic joining/Lam-Alef ligatures, and Indic syllable/Reph/matra reordering.
- **Real Uncached SmartArt Pixel-Similarity Gate**: Stripped cached `diagrams/drawing*.xml` parts on real upstream SmartArt decks and enforced real SSIM, `±1px` Ink IoU, and bounding-box overlap IoU floors.
- **Export-Reopen & Headless Reference Converter Verification**: Added round-trip structural + pixel parity tests across corpus decks and `scripts/verify_export_libreoffice.py` wired into `.github/workflows/regression.yml`.
- **Tight `<= 2.0x` Benchmark Regression Ratchet & Seeded Fuzz Corpus**: Upgraded `pptx5_cli bench --json` to warm-up + median-of-N measurement, enforced a strict `<= 2.0x` ratio cap in `scripts/check_bench_regression.py` and `benches/baseline.json`, populated `fuzz/corpus/<target>/` with minimized real seeds, and added scheduled 60s extended fuzz runs in `.github/workflows/security.yml`.

### Fixed
- **Embedded Image DPI for Tiled Blip Fills**: Probed JPEG JFIF, PNG `pHYs`, and BMP physical DPI (`probe_image_dpi`) so 75 DPI tiled textures render at exact scale (`chart-slide-bg.pptx#0` SSIM `0.4650 -> 0.8626`, `chart-texture-bg.pptx#0` SSIM `0.6934 -> 0.8073`).
- **Chart Auto-Title, Clustered Bar Overlap, Axis `noFill`, & Right-Legend Margins**: Rendered default `"Chart Title"` with `<c:title><c:txPr>` styling on multi-series charts, honored `c:overlap` on clustered bars, respected `<a:ln><a:noFill/>` on chart axes, and sized right-legend plot margins dynamically.
- **Uncached SmartArt Solver Geometry & Colors**: Respected `show_connectors`, `PresetId::RECT`, per-point `<dgm:spPr>` fills, `node1` color-list priority, 2-column centered grid layout for `layout/default` lists, and OrgChart proportions (`SmartArt.pptx#0` Ink IoU `42.8% -> 66.0%`, `testPPT_groups.pptx#1` Ink IoU `75.4% -> 90.3%`).

## [0.7.0] - 2026-12-25

### Added
- **11-Crate Layered Pure-Rust Workspace**: `pptx5`, `pptx5-cli`, `pptx5-opc`, `pptx5-xml`, `pptx5-geom`, `pptx5-model`, `pptx5-layout`, `pptx5-query`, `pptx5-raster`, `pptx5-engine`, and `pptx5-wasm` with zero external crate dependencies (`Cargo.lock` workspace-only) and MSRV `1.80`.
- **ECMA-376 PresentationML Engine & Authoring SDK**: Lossless OPC ZIP/XML round-trip, 187 preset geometries, 41 WordArt warps, 9-level text cascade, SFNT TrueType/CFF vector glyph layout, 78 built-in table styles, native SmartArt layout solver, 73 chart types with embedded `.xlsx` sync, 22 OMML math constructs, 52 slide transitions + Morph, SMIL `<p:timing>`, and PDF / standalone HTML5 / ODF 1.2 `.odp` / SVG exporters.
- **4x4 MSAA Rasterizer & Query Optimizer**: Cost-based rule/viewport optimizer, 64-bit `DirtyTileBitboard` incremental updates, and WebGPU NDC triangle batch compilation.
- **Zero-Dependency Local WebAssembly Studio & Embed Runtime (`web/`, `pptx5-web`)**:
  - `createSlideRenderer` with automatic WebGPU -> Canvas2D fallback.
  - Real `getCaretRect` calculation during inline text editing in both `Pptx5InteractiveEditor` and Studio (`web/studio.js`).
  - React, Vue, and Custom-Element (`<pptx5-slide-surface>`) live canvas adapters.
  - Complete 19/19 host office shell `<iframe>` + `MessagePort` embed protocol (`pptx5-connect`, `host-fonts-v1`, `document-change-events-v1`, 64 MiB Fail-Closed `loadFile`).
  - Deterministic `--remap-path-prefix` `.wasm` build and non-circular SHA-256 `PROVENANCE.json` verification (`web/build.mjs --no-provenance` + `verify-provenance.mjs`).
- **DevSecOps & Release Automation**:
  - Security workflow with pinned Trivy (`vuln`, `secret`, `misconfig`) and Semgrep static analysis.
  - SonarCloud coverage (`cargo-llvm-cov` LCOV) and quality gate integration in CI.
  - Release workflow publishing 4-target native binaries, `wasm32` Web Studio bundle, CycloneDX SBOM, `SHA256SUMS.txt`, and GitHub Release.
  - Community governance and repository standard files (`CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, `.editorconfig`, `.gitattributes`, PR template).

### Security & Hardening
- Removed redundant `wasm32` `allow(unsafe_code)` from `crates/pptx5-wasm/src/lib.rs`, maintaining `0` `unsafe` blocks and `0` `allow(unsafe_code)` across all 11/11 crates.
- Fixed circular provenance verification in CI and Release workflows so compiled artifacts are verified strictly against committed `PROVENANCE.json`.
- Expanded `scripts/hygiene_audit.py` to enforce zero forbidden external brand/repo references across documentation, Rust crates, and web sources.
