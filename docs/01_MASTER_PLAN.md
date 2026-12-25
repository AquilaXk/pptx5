# pptx5 Master Plan

## Scope and Engineering Governance

`pptx5` targets ECMA-376 PresentationML and DrawingML (`.pptx`) exclusively. Specification and reference analysis covers source logic, algorithms, ECMA-376 edge cases, and permissive upstream `.pptx` fixture corpora (MIT and Apache-2.0, attributed in `THIRD_PARTY_NOTICES.md`) to guide independent from-scratch implementation, while copying, direct translation, or mechanical porting of any external codebase (including copyleft implementations) is strictly prohibited. Automated structural verification (`scripts/hygiene_audit.py`) enforces zero identifier carryover, zero forbidden brand/repo mentions, zero external Cargo dependencies, zero `allow(unsafe_code)`, and zero `unsafe` blocks across all 11 workspace crates.

## Phase Roadmap and Completion Status

| Phase | Scope | Status | Verification Artifact |
| :--- | :--- | :--- | :--- |
| Phase 1 | Lossless OPC ZIP storage, 256-byte LUT XML parser, theme/master/layout/slide resolution, undo/redo round-trip | Completed | 100% SHA-256 byte identity on untouched OPC parts |
| Phase 2 | All 187 ECMA-376 preset shapes, `a:custGeom`, nested `p:grpSp` 2D affine transforms, gradients, 64-bit pattern bitboards, cropped blips, outer shadows, rule+cost query optimizer, 4x4 supersampled PNG rasterizer | Completed | `99.902%` interior exact parity vs headless reference renderer `960x720` |
| Phase 3 | 9-level rich-text style cascade, pure-Rust SFNT TrueType (`glyf`) + OpenType (`CFF `) vector glyph engine, Korean/CJK + Latin UAX#14 wrapping, bullets/Wingdings/auto-numbering, `normAutofit`, WordArt warps, 80-deck permissive upstream corpus test suite | Completed | `98.104%` text reftest parity, `80/80` upstream decks (`302` slides) passing |
| Phase 4 | DrawingML Tables (`a:tbl` grid, `<a:tr h="0">` auto-height, `gridSpan`/`rowSpan` merges, 13-region `TableStyleDef` + Office GUID catalog, collapsed borders) and SmartArt (`dsp:drawing` + `dgm:dataModel` synthesizer) | Completed | `97.916%` `objects.pptx` Slide 4 Tables, `99.589%` Slide 17 SmartArt, `99.505%` `table-stale-frame`, `10.14x` 480-cell sub-table pushdown |
| Phase 5 | Native ChartML (`c:chart` all 10 plot families: bar/col/stacked/100%, line/smooth, area, pie/doughnut, scatter+OLS, bubble, radar, stock HLC/OHLC, combo, error bars) and 2D TeX-box Office MathML (`a14:m` / `m:oMath`) with multi-part transactional `undo`/`redo` | Completed | `98.617%` Office MathML parity, `95.036%` `cht-charts.pptx`, `129/129` corpus charts passing, `17.64x` `O(log N)` chart viewport pushdown |
| Phase 6 | Zero-dependency `wasm32-unknown-unknown` build (pure-Rust RFC 1951/1950 DEFLATE + `register_font_bytes`), 64-bit `DirtyTileBitboard(u64)` & `IncrementalSlideEditor`, `ShapeXmlDelta` `O(1)` AST patch, zero-copy Canvas2D `ImageData` RGBA8 & WebGPU (`bgra8unorm` + NDC triangle batch) TypeScript bridge (`web/pptx5-bridge.ts`) | Completed | `0.892 ms` (`892.33 µs`, `65.46x` speedup) median incremental frame latency, `0 LSB` (`0` mismatched pixels) parity, stripped `.wasm` verified live in Node.js WebAssembly |

## PR-1 to PR-8 Full Parity Completion

All 8 parity milestones (`PR-1` through `PR-8`) completed and verified green: permissive upstream `.pptx` sample corpus, automated verification suites (0 failures), 90.491% mean / 95.000% median headless reference renderer 96 DPI `within16` pixel parity across 109 benchmark slides, full DOM authoring SDK with live embedded `.xlsx` chart sync, SMIL animation seeking, Morph transitions, `.html`/`.odp` exporters, and 113.5+ FPS zero-copy WASM runtime.
