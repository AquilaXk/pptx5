# pptx5 Architecture Specification

`pptx5` is a zero-external-dependency, pure-Rust ECMA-376 PresentationML (`.pptx`) engine structured as an 11-crate layered workspace targeting both native platforms (Linux, macOS, Windows) and `wasm32-unknown-unknown`.

## 1. Layered 11-Crate Dependency Graph

```text
pptx5-cli ──┐
            ├──> pptx5 (facade) ──> pptx5-engine
pptx5-wasm ─┘                           │
                    ┌───────────────────┼───────────────────┐
                    v                   v                   v
               pptx5-query        pptx5-raster        pptx5-layout
                    │                   │                   │
                    └─────────┬─────────┴─────────┬─────────┘
                              v                   v
                         pptx5-model         pptx5-geom
                              │                   │
                              └─────────┬─────────┘
                                        v
                                   pptx5-xml
                                        │
                                        v
                                   pptx5-opc
```

### Layer Boundaries (Strictly Enforced)
- `pptx5-opc`: Fail-Closed ZIP / Open Packaging Conventions (ECMA-376 Part 2) container, pure-Rust RFC 1951/1950 DEFLATE/ZLIB/CRC32, ZIP64/overlap/path-traversal/bomb guards (`ArchiveLimits`), CFBF OLE10 packager, and relationship graph auditor.
- `pptx5-xml`: SWAR-accelerated XML prescanner, zero-copy streaming tokenizer, namespace resolution, and canonical XML serializer.
- `pptx5-geom`: EMU fixed-point math, 17-operator guide evaluator, all 187 OOXML preset geometries, `<a:custGeom>` DAG compiler, 41 WordArt text warps, and 2D/3D transforms.
- `pptx5-model`: PresentationML / DrawingML / ChartML / Table / SmartArt / OMML / 3D scene domain model and 78 built-in table style presets.
- `pptx5-layout`: 9-level text style cascade, pure-Rust SFNT (`glyf` + `CFF `) glyph engine, UAX #9 BiDi, JIS X 4051 Kinsoku, `FontRegistry` with `PPTX5_FONT_DIR` + bundled OFL `Carlito` fallback, SmartArt constraint solver, and `compiled_scene` IR.
- `pptx5-query`: Trade-off-aware cost-based query optimizer (`Balanced`, `LowLatency`, `LowMemory`, `InteractiveTile`), Morton Z-order / FlatRTree / UniformSpatialGrid indices, ChartML & Table compilers, Okapi BM25 search, and WCAG 2.1 accessibility audit.
- `pptx5-raster`: Pure-Rust 4x4 MSAA software rasterizer, 64-bit `DirtyTileBitboard`, SWAR dual-pixel span blending, DrawingML effects pipeline, WebGPU NDC triangle batching, PNG/JPEG/GIF/BMP/TIFF/WMF/EMF/SVG codecs, and `compare_raster_surfaces`. Depends **only** on `pptx5-opc`, `pptx5-geom`, `pptx5-model`, and `pptx5-layout` (never `pptx5-query`).
- `pptx5-engine`: `PresentationSession`, `IncrementalSlideEditor`, multi-part transactional `undo`/`redo`, fluent `PresentationBuilder` / `build_sample_presentation`, SMIL animation & 52 slide transitions (including Morph), and deterministic `.pptx`, vector PDF 1.4, ODF 1.2 `.odp`, standalone HTML5 player, SVG, Markdown, and storyboard exporters.
- `pptx5`: Unified public facade crate with executable doctests.
- `pptx5-cli`: Native `pptx5_cli` binary (`init-sample`, `render`, `render-diff`, `inspect`, `diff`, `validate`, `explain-query`, `export-pdf`, `export-html`, `export-odp`, `roundtrip`, `bench --json`).
- `pptx5-wasm`: Zero-copy `wasm32-unknown-unknown` `cdylib` (`76` C-ABI exports, `publish = false`) powering the private local `web/` (`pptx5-web`) Studio and embed runtime.

## 2. Security & Fail-Closed Invariants

1. **Zero External Dependencies**: `Cargo.lock` contains only the 11 workspace crates; `web/package.json` ships zero runtime dependencies.
2. **Memory Safety**: `#![forbid(unsafe_code)]` across all 11 workspace crates (`0` `unsafe` blocks, `0` `allow(unsafe_code)`).
3. **Production Error Hygiene**: Zero `.unwrap()`, `todo!()`, or `unimplemented!()` in library production code.
4. **Untrusted Input Bounds**: Explicit `ArchiveLimits` on entry count, uncompressed bytes, compression ratio, XML nesting depth, and WASM staging buffer (`256 MiB` ceiling; `64 MiB` embed `loadFile` ceiling).

## 3. Related Architecture Docs

- [docs/01_MASTER_PLAN.md](01_MASTER_PLAN.md) — Phase 1–6 & PR-1–PR-8 completion summary
- [docs/02_ECMA376_ARCHITECTURE.md](02_ECMA376_ARCHITECTURE.md) — Detailed ECMA-376 subsystem specification
- [docs/03_CORE_ENGINE_100_PARITY_PLAN.md](03_CORE_ENGINE_100_PARITY_PLAN.md) — Core engine feature matrix
- [docs/PIXEL_PARITY_REPORT.md](PIXEL_PARITY_REPORT.md) — Visual parity & determinism benchmarks
- [docs/policy-decisions.md](policy-decisions.md) — Engineering policy & default decisions
