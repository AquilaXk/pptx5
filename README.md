# pptx5

Clean-room pure-Rust ECMA-376 PowerPoint (`.pptx`) engine, 4x4 MSAA vector/raster renderer, trade-off-aware cost-based query optimizer, fluent DOM authoring SDK, and zero-copy `wasm32-unknown-unknown` Canvas2D/WebGPU runtime.

## Verified Architecture & Live Metrics

- **Zero External Crate Dependencies**: `Cargo.lock` contains only the 9 workspace crates (`pptx5-xml`, `pptx5-opc`, `pptx5-geom`, `pptx5-model`, `pptx5-layout`, `pptx5-query`, `pptx5-raster`, `pptx5-engine`, `pptx5-wasm`).
- **Memory & Safety Guarantees**: `#![forbid(unsafe_code)]` across all 9/9 native crates (`0` `unsafe` blocks, `0` production library `.unwrap()` or `todo!()`, Fail-Closed ZIP/XML/codec bomb guards).
- **Production Codebase**: `82,125` Rust production LOC + `2,409` TypeScript runtime/bridge LOC (`84,534` total production LOC), plus `4,937` LOC of non-duplicated unit, integration, security, visual-parity, and corpus tests (`90 passed, 0 failed`, `0` compiler/clippy warnings under `RUSTFLAGS="-D warnings"` and `cargo clippy --workspace --all-targets --locked -- -D warnings`).
- **Real Upstream `.pptx` Corpus**: `160` unique permissive-licensed `.pptx` decks under `tests/fixtures/upstream_samples/` verified by SHA-256 in `MANIFEST.sha256.tsv` and attributed in `THIRD_PARTY_NOTICES.md`:
  - `apache/poi` (Apache-2.0): `84` decks (`83` valid + `1` corrupt-CRC32 crash fixture verified Fail-Closed)
  - `scanny/python-pptx` (MIT): `65` decks
  - `PPTX2HTML` (MIT): `5` decks
  - `pptx-renderer` (Apache-2.0): `4` decks
  - `PPTXjs` (MIT): `1` deck
  - `pptxtojson` (MIT): `1` deck
  - Verified live across `850` slides (`5,992` shapes, `66` tables / `1,084` cells, `155` charts / `1,388` data points, `133,737` positioned glyphs with `108,420` glyph CSE hits — `81.1%` cache reuse).

## Headless LibreOffice Visual Parity (96 DPI)

Measured live by the zero-pip-dependency `scripts/visual_parity_libreoffice.py` oracle comparing live `pptx5_cli` output against headless LibreOffice Impress (`soffice --headless --convert-to pdf` + `pdftoppm -r 96`) on `18` real upstream benchmark slides:

| Metric | 18-Slide Mean |
| --- | ---: |
| Whole-Slide Exact `0-LSB` | **88.025%** |
| Whole-Slide `within16` | **94.070%** |
| **Foreground-Only `within16`** (non-white-margin) | **69.702%** |
| Mean Absolute Error (`MAE`, 0–255) | **6.626** |
| Structural Similarity (`SSIM`) | **0.8964** |

Selected upstream highlights:
- `dml-effect.pptx#0`: `within16 99.70%`, `FG_w16 89.98%`, `MAE 0.169`, `SSIM 0.9969`
- `docs__example__table-stale-frame__source.pptx#0`: `within16 99.02%`, `FG_w16 93.82%`, `MAE 0.848`, `SSIM 0.9805`
- `objects.pptx#16` (SmartArt): `within16 98.90%`, `FG_w16 89.73%`, `MAE 1.247`, `SSIM 0.9842`
- `drawing.pptx#5`: `within16 98.26%`, `FG_w16 89.09%`, `MAE 2.624`, `SSIM 0.9717`
- `docs__example__embedded-font__source.pptx#0`: `within16 96.07%`, `FG_w16 95.14%`, `MAE 4.683`, `SSIM 0.9292`
- `objects.pptx#3` (Dark/Light/Medium tables): `within16 95.73%`, `FG_w16 82.83%`, `MAE 6.016`, `SSIM 0.9055`
- `sample.pptx#17` (3D Pie + CJK): `within16 90.19%`, `FG_w16 63.71%`, `MAE 12.995`, `SSIM 0.8759`

## Core Capabilities & Benchmarks

- **Low-Level Bit & SWAR Optimization**:
  - 64-bit `DirtyTileBitboard(u64)` incremental rasterization (`objects.pptx#3` 1280x720: `15,392 us` full -> `309 us` incremental = **`49.76x` speedup**, `8/64` dirty tiles, `0` pixel parity mismatches).
  - 8-byte `u64` SWAR XML scanner (`1,024,000` tags in `24.23 us`), 64-bit clip/pattern bitmasks, 16-bit 4x4 MSAA coverage masks, and bit-exact premultiplied alpha blending.
- **Trade-Off-Aware Cost-Based Query Optimizer**:
  - Explicit `CostModel` (`Balanced`, `LowLatency`, `LowMemory`, `InteractiveTile`) selecting across `SequentialLinearScan`, `UniformGrid64`, `FlatRTree`, `MortonZOrder`, and `ShapeDependencyDag` pruning with `explain_plan()` diagnostics.
- **Full Subsystems**:
  - All 187 OOXML preset geometries + 41 WordArt text warps + 3D extrusion/bevel Blinn-Phong pipeline + Bezier/clipping/stroke expansion.
  - All 11 SmartArt layout algorithms (`dgm:layoutDef`), UAX #9 BiDi, JIS X 4051 Kinsoku, OpenType variable fonts (`fvar`/`avar`/`gvar` IUP), ODTTF font deobfuscation, procedural Emoji vector fallback.
  - DrawingML effects pipeline (Gaussian blur, glow, softEdge chamfer SDF, reflection, 3D bevel, 8 blip color transforms), Color Management (Display-P3/AdobeRGB/Rec2020 -> sRGB, CIEDE2000, OKLab, WCAG 2.1).
  - ChartML 2D/3D/combo/trendline regression + R² / collision-free data labels / Treemap / Sunburst / Box-and-Whisker + Excel worksheet formula evaluator.
  - `p:timing` SMIL timing curves, arc-length motion paths, `!!` Morph shape matching & interpolation, and 52 slide transitions.
  - Exporters & DX: Fluent `PresentationBuilder` / `SlideBuilder` / `RenderConfig`, pure-Rust PDF 1.7 vector writer, standalone HTML5 player, OASIS ODP 1.2 exporter, semantic diff, template mail-merge, WCAG 2.1 accessibility auditor, Okapi BM25 search, and storyboard telemetry.
- **Zero-Copy WASM Runtime (`web/`)**:
  - Verified live via `node scripts/verify_wasm_runtime.mjs`: `1280x720` incremental dirty-tile editing at **`5.402 ms` median frame (`185 FPS`)**, `12/64` dirty tiles, WebGPU `8` draws / `5,379` triangles, lossless `.pptx` / `.html` / `.odp` export.

## Quick Start

```bash
# Build CLI
cargo build --release --bin pptx5_cli --locked

# Inspect, validate, explain query plan, render PNG, and export
./target/release/pptx5_cli inspect deck.pptx
./target/release/pptx5_cli validate deck.pptx
./target/release/pptx5_cli explain-query deck.pptx 0
./target/release/pptx5_cli render deck.pptx 0 slide0.png 96
./target/release/pptx5_cli export-pdf deck.pptx deck.pdf
./target/release/pptx5_cli export-html deck.pptx deck.html
./target/release/pptx5_cli export-odp deck.pptx deck.odp
./target/release/pptx5_cli diff a.pptx b.pptx
./target/release/pptx5_cli bench-swar

# Run clean-room audit, full test suite, and LibreOffice visual parity
python3 scripts/cleanroom_audit.py
RUSTFLAGS="-D warnings" cargo test --release --workspace --locked
python3 scripts/visual_parity_libreoffice.py
node scripts/verify_wasm_runtime.mjs
```

## License

Dual-licensed under `MIT OR Apache-2.0`. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
