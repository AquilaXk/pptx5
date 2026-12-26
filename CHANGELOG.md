# Changelog

All notable changes to `pptx5` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.9.0] - 2026-12-26

### Breaking Changes
- **`ZipSecurityPolicy::external_relationships` (`pptx5-opc`)**: Added the `external_relationships: ExternalRelationshipPolicy` field (default `Quarantine`); struct literals must add the field or use `..ZipSecurityPolicy::default()`. `OpcPackage::from_bytes*` now rewrites local-file, network-share, and script-scheme relationship targets to `about:blank` at open, and rejects part names that differ only in ASCII case.
- **Optional facade features (`pptx5`)**: `pptx5::layout`, `pptx5::query`, `pptx5::raster`, and `pptx5::engine` are now behind the `layout`/`query`/`raster`/`engine` features (all on by default). Dependents using `default-features = false` must enable the layers they use.
- **`XmlElement` Lexical Namespace Scope Field (`pptx5-xml`)**: Added private lexical namespace scope tracking to `pptx5_xml::XmlElement` so `matches_tag`, `find_child`, `find_children`, `find_child_mut`, `ensure_child_mut`, `attr`, and `effective_children` automatically resolve canonical OOXML prefixes and default `xmlns` bindings by namespace URI (use `XmlElement::new` or `XmlElement::from_parts` instead of struct literals).
- **Public API Surface Reduction (`4,410 -> 4,392` items)**: Privatized 14 internal low-level helper functions to `pub(crate)` across `pptx5-xml` (`swar_scan_name_end`), `pptx5-geom` (`eval_cubic_bezier`, `eval_quad_bezier`, `flatten_quad_adaptive`, `point_to_segment_distance`, `polygon_winding_number`, `evaluate_polar_warp_point`), `pptx5-raster` (`decode_emf_rgba_sized`, `decode_wmf_rgba_sized`), and `pptx5-model` (`dilate_u16_to_u32`, `quantize_slide_coord`, `parse_single_fill_element_with_ph`, `parse_fill_from_container_with_ph`, `parse_stroke_element_with_ph`).

### Added
- **DOM-Wide Namespace-URI Resolution (`pptx5-xml`)**: Added `ns::uri_for_canonical_prefix`, `XmlElement::from_parts`, `XmlElement::ns_uri`, `XmlElement::matches_ns`, `XmlElement::find_children`, `XmlElement::find_child_uri`, `XmlElement::find_children_uri`, and `XmlElement::attr_uri`, upgrading all workspace parser `find_child`/`attr` call sites to namespace-URI-aware resolution and verified pixel-identical (`100.0% 0-LSB`) rendering after rewriting every prefix across full `.pptx` packages.
- **Monotonic Visual Baseline Guard & Quality Queue**: Added `--allow-regression --reason "..."` monotonic enforcement to `scripts/visual_parity_slides.py --write-baseline` (refusing baseline drops or dropped slides by default) and committed `docs/QUALITY_QUEUE.md` tracking remaining `< 30% FG` slides with root causes.
- **Post-Edit Export Roundtrip + LibreOffice Reopen Verification**: Added `pptx5_cli edit-roundtrip` and upgraded `scripts/verify_export_libreoffice.py` to verify real post-edit `.pptx` persistence (text edit, shape move, fill update, added shape, added slide) via headless `soffice` PDF conversion, `pdftotext` preserved + edited token extraction, and `pdftoppm` reopened visual parity (`SSIM >= 0.98`, `Ink IoU >= 95%`).
- **All-11-Family SmartArt External Comparison**: Added `scripts/verify_smartart_11_families.py` (wired into `.github/workflows/regression.yml`) and expanded `crates/pptx5-engine/tests/corpus_feature_matrix.rs` to verify all 11 `SmartArtFamily` algorithms uncached against cached/LibreOffice references using SSIM, `±1px` Ink IoU, and BBox IoU floors.
- **Non-Bypass SemVer Governance (`scripts/run_semver_checks.sh`)**: Forbids same-commit baseline bypass (`baseline == HEAD`), forbids in-place baseline SHA advances within the same `X.Y.Z` version, requires a non-empty `### Breaking Changes` section in `CHANGELOG.md` for breaking bumps or baseline advances, and always runs `cargo-semver-checks` against the prior release baseline (`0.8.0`).
- **External Relationship Open Policy (`pptx5-opc`)**: Added `ExternalRelationshipPolicy` (`Reject`/`Quarantine`/`Allow`), `classify_external_target`, `ExternalTargetKind`, `QuarantinedRelationship`, `OpcPackage::apply_external_relationship_policy`, `OpcPackage::quarantined_external_relationships`, `OpcError::UnsafeExternalRelationship`, and an `OPC_UNSAFE_EXTERNAL_REL` / `OPC_MALFORMED_RELS` audit finding; the `.rels` scanner decodes entities and skips comments/CDATA so obfuscated targets cannot slip through.
- **Session Entry Points for Host-Decrypted Packages (`pptx5-engine`)**: Added `PresentationSession::open_with_policy` and `PresentationSession::from_package`; hosts decrypt `[MS-OFFCRYPTO]` containers themselves and hand plain package bytes to `pptx5`.
- **Isolated Host Font Mode (`pptx5-layout`, `pptx5-engine`)**: Added `FontRegistry::new_isolated`, `with_isolated_shared_font_db`, `set_isolated_fonts`, `SfntFont::{raw_data, face_index, is_truetype}`, `OpenOptions`, and `PresentationSession::{open_with_options, from_package_with_options, set_isolated_fonts, is_isolated_fonts}` so hosts can supply font bytes with zero filesystem probing across layout, rasterization, and PDF export.
- **OOXML `.thmx` Theme Package Support (`pptx5-engine`)**: Added Fail-Closed `read_thmx_bytes`, `parse_theme_xml_package`, `write_thmx_bytes`, and `PresentationSession::{apply_thmx_bytes, apply_theme_package, export_thmx_bytes}` with undo/redo support.
- **Fail-Closed MS-CFB v3 Container, Legacy `.ppt` R/W, & `.ppsx` Support (`pptx5-opc`, `pptx5-engine`)**: Added `CfbContainer`/`CfbLimits` with container-wide FAT/MiniFAT cycle and shared-sector rejection, `PresentationSession::{open_ppt, open_ppt_with_options, export_ppt, export_ppsx, is_slideshow_package}`, and `is_legacy_ppt_bytes`.
- **OASIS ODF 1.2 `.odp` Presentation Importer (`pptx5-engine`)**: Added Fail-Closed `PresentationSession::{open_odp, open_odp_with_options}` and `is_odp_bytes` supporting masters/styles, backgrounds, shapes (`draw:custom-shape` + `draw:enhanced-geometry`), rich text, embedded images, tables, notes, SMIL transitions, animations, and sections.
- **PDF Color Modes, Notes Pages, Handouts, & TrueType Subsetting (`pptx5-engine`)**: Extended `PdfVectorExportOptions` with `PdfColorMode` (`Color`, `Grayscale`, `PureBlackAndWhite`), `PdfLayoutMode` (`Slides`, `NotesPages`, `Handouts` for 1/2/3/4/6/9 per page), and `PdfFontEmbeddingMode` (`OutlinedPaths` default, `TrueTypeSubset` embedding `/FontFile2` + `/CIDToGIDMap /Identity` + `/ToUnicode`).

### Changed
- **Bundled Font Discovery Without Build Paths (`pptx5-layout`)**: Removed the compile-time `CARGO_MANIFEST_DIR` probe from release code; bundled fonts are found relative to the working directory or the executable (up to three parent levels).
- **Neutral Embedded Chart Workbook Names (`pptx5-engine`)**: Authored chart data now lives in `ppt/embeddings/embeddedWorkbook{N}.xlsx` (relationships are always followed, so other names keep working).
- **Publishable Benchmark Layout (`pptx5`)**: Moved `engine_benchmarks.rs` into `crates/pptx5/benches/` (excluded from the crate archive) so `cargo package`/`cargo publish --dry-run` succeed for every publishable crate.

### Fixed
- **OOXML Text Baseline & Line-Height Metrics**: Normalized standard single-spaced line advance (`1.20 * em`) and baseline offset (`0.995 * em`) for body/display text (`> 14pt`) while preserving native metrics for small `<= 14pt` footers, lifting 210-slide visual parity (`testComment.pptx#0` `25.75% -> 57.55%` FG, `layouts.pptx#0` `29.18% -> 57.16%` FG, `OverlappingRelations.pptx#0` `28.88% -> 56.16%` FG, `testPPT_custom_props.pptx#0` `24.50% -> 53.42%` FG).
- **Placeholder Inheritance Type Compatibility & No-Op `bodyPr`**: Prevented `body`/`obj` placeholders with `idx="2"` from inheriting `dt`/`ftr`/`sldNum` master slots (`layouts.pptx#7` `16.55% -> 28.95%` FG, `IoU±1` `64.78% -> 88.19%`) and ignored default-only `<a:bodyPr rtlCol="0"/>` elements so master vertical anchors (`anchor="ctr"`) inherit cleanly.
- **Hyperlink Text Fill (`a:hlinkClick`)**: Populated `RunStylePatch::text_fill` alongside `color` with theme `hlink` color so hyperlinks render blue instead of inheriting paragraph black fill (`txt-text.pptx#0` `23.59% -> 29.20%` FG).
- **RTL Explicit Alignment & UAX #9 Paired Bracket Algorithm**: Preserved explicit `algn="l"` cascaded with `rtl="1"` and added UAX #9 Rule N0 paired-bracket resolution in `bidi_rtl.rs` (`GeomLec1.pptx#7`).
- **ChartML 3D Area/Bar Stacking, `midCat` Span, Hidden Date Axes & Empty Categories**: Included `PlotKind::Area3D` and `PlotKind::Bar3D` in stacked/percentStacked Y-axis scaling, enabled `c:crossBetween` `midCat` full-width span on Area charts, honored `tickLblPos="none"` + `majorTickMark="none"` on category/date axes, and preserved explicit empty category slots (`cht-chart-type.pptx#0` SSIM `0.6835 -> 0.7540`, `FG_w16` `30.98% -> 37.68%`).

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
