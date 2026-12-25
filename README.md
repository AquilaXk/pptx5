# pptx5

Clean-room pure-Rust ECMA-376 PowerPoint (`.pptx`) engine, 4x4 MSAA vector/raster renderer, trade-off-aware cost-based query optimizer, fluent DOM authoring SDK, zero-copy `wasm32-unknown-unknown` Canvas2D/WebGPU npm package, and ConsorsOffice sandbox embed runtime.

## Verified Architecture & Live Metrics

- **Zero External Crate Dependencies**: `Cargo.lock` contains only the 11 workspace crates (`pptx5`, `pptx5-cli`, `pptx5-xml`, `pptx5-opc`, `pptx5-geom`, `pptx5-model`, `pptx5-layout`, `pptx5-query`, `pptx5-raster`, `pptx5-engine`, `pptx5-wasm`). Centralized `[workspace.package]` (`0.7.0`, `rust-version = "1.80"`), `[workspace.dependencies]`, `[workspace.lints]`, and `deny.toml`.
- **Memory, Safety & Modularity Guarantees**:
  - `#![forbid(unsafe_code)]` across all 11/11 crates (`cfg_attr` only for `wasm32` `#[no_mangle]`), `0` `unsafe` blocks, `0` production library `.unwrap()` / `todo!()`, Fail-Closed ZIP/XML/codec bomb guards.
  - `0` source files `> 2,000` LOC (max `src/*.rs` is `1,897` LOC; all 6 former monoliths decomposed into cohesive submodules `<= 1,500` LOC).
  - `#[non_exhaustive]` on public extensible error & API enums (`OpcError`, `XmlError`, `GeomError`, `EngineError`, `EditCommand`, `A11ySeverity`, `OptimizationProfile`, `CanvasRoundingMode`).
  - `cargo fmt --all -- --check`: **PASS**; `cargo clippy --workspace --all-targets --locked -- -D warnings`: **0 warnings**; `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked`: **0 errors, 0 warnings**.
- **Test, Property/Fuzz & Benchmark Architecture**:
  - `82,100` Rust production LOC + `4,335` TypeScript runtime/embed/adapter LOC + `6,781` Rust test LOC.
  - **195 Rust tests passed, 0 failed** (`194` unit/integration/property/fuzz/corpus/CLI tests + `1` facade doctest), including zero-3P delta-debugging property shrinker & corpus mutation fuzzer (`crates/pptx5-engine/tests/proptest_and_fuzz.rs`).
  - **Pure-Rust Benchmark Suite (`benches/engine_benchmarks.rs`, `harness = false`)**:
    - SWAR XML prescan (`320 KiB`): `153.33 us` median
    - Parse/open `objects.pptx`: `6.53 ms` median
    - Layout resolve (`objects.pptx#3` tables): `196.04 us` median
    - Cost-based optimizer (`4` profiles): `3.62 us` median
    - Full `1280x720` 4x4 MSAA software raster: `1.955 ms` median
    - 64-bit `DirtyTileBitboard` incremental edit: `1.355 ms` median
- **Complete Real Upstream `.pptx` Corpus (`208` Unique Decks)**:
  - Verified by SHA-256 in `tests/fixtures/upstream_samples/MANIFEST.sha256.tsv` (`0` missing, `0` mismatch, `0` duplicate SHA-256) and attributed in `THIRD_PARTY_NOTICES.md`:
    - `apache/poi@ae74620de8a8` (Apache-2.0): **105** decks (`96/96` `test-data/slideshow/*.pptx` + `9` unique repo-wide decks across `integration`, `openxml4j`, `xmldsign`, `poi-ooxml`)
    - `apache/tika@67c71c1e8724` (Apache-2.0): **27** unique decks (`30/30` upstream `.pptx` covered; 3 byte-identical duplicates of `apache/poi` deduplicated)
    - `scanny/python-pptx` (MIT): **65** decks (`65/65` unique)
    - `PPTX2HTML` (MIT): **5** decks
    - `pptx-renderer` (Apache-2.0): **4** decks
    - `PPTXjs` (MIT): **1** deck
    - `pptxtojson@gh-pages` (MIT): **1** deck

## Publishable npm Package, Fresh `wasm32` & ConsorsOffice Embed (`web/`)

- **Package**: `@consorsoffice/pptx5-wasm@0.7.0` (`web/package.json` + root `package.json` delegating `dev` / `build` / `test` / `verify:provenance` / `pack:check`), zero external npm dependencies, compiled ESM (`web/dist/*.js`) + TypeScript declarations (`web/dist/*.d.ts`) + fresh `web/dist/pptx5_wasm.wasm` (`2,686,467` bytes, **73 exports** including all 7 `dx_exports.rs` symbols, `pptx5_export_pdf`, `pptx5_verify_bytes_staged`, `pptx5_register_font_staged`).
- **Concrete Browser Runtime**: `HtmlCanvas2dSink`, `BrowserWebGpuSink`, CSP-safe `web/index.html` Studio + zero-dependency `web/dev-server.mjs`, React / Vue / Custom-Element (`<pptx5-slide-surface>`) adapters, and full **ConsorsOffice Embed Contract** (`web/embed/protocol.ts` + `web/embed/host-fonts.ts`: `pptx5-connect`, `ready`, `loadFile` <= 64 MiB transferable `ArrayBuffer`, `createBlankDocument`, `exportPptx`/`exportHtml`/`exportOdp`/`exportPdf`, `verifyBytes`, `getDocumentState`, `notifySaved`, `getPrintPages`, `chrome.set`, `automation.execute`, `setShellContext`, `setDragOver`, `getCaretRect`, `host-fonts-v1`, `shell_shortcut`, `shell_command`, `document-change-events-v1`).
- **Provenance & Live Verification**:
  - `npm run verify:provenance`: **PASS** (`schemaVersion: 1`, `22` artifacts SHA-256 verified, zero stale `.wasm`).
  - `npm test`: **8/8 PASS** (including **100.000% `0-LSB` exact byte parity** between native `pptx5_cli` PNG and browser `wasm32` RGBA8 on real upstream slides).
  - `npm run pack:check`: **PASS** (`29` files, `907.3 kB` tarball).
  - `node scripts/verify_wasm_runtime.mjs`: **PASS** (`1280x720` dirty-tile median **`3.486 ms` (`287 FPS`)**, `12/64` dirty tiles, WebGPU `8` draws / `5,405` triangles, PPTX/PDF/HTML/ODP/SVG/DX exports).

## Headless LibreOffice Visual Parity (96 DPI, 36 Slides / 22 Decks)

Measured live by `scripts/visual_parity_libreoffice.py` comparing `pptx5_cli render` against headless LibreOffice Impress (`soffice --headless --convert-to pdf` + `pdftoppm -r 96`) with enforced CI regression thresholds (`--min-w16 90.0 --min-fg-w16 55.0 --min-ssim 0.88`):

| Metric | 36-Slide / 22-Deck Mean |
| --- | ---: |
| Whole-Slide Exact `0-LSB` | **89.004%** |
| Whole-Slide `within16` | **94.062%** |
| Whole-Slide `±1px within16` | **95.613%** |
| **Foreground-Only `within16`** | **61.570%** |
| **Foreground-Only `±1px within16`** | **71.961%** |
| Mean Absolute Error (`MAE`, 0–255) | **6.079** |
| Structural Similarity (`SSIM`) | **0.9062** |

Selected upstream highlights:
- `testPPT_groups.pptx#0`: `0-LSB 100.00%`, `FG_w16 100.00%`, `MAE 0.000`, `SSIM 1.0000`
- `shp-autoshape-adjustments.pptx#0`: `w16 99.96%`, `FG±1 95.67%`, `MAE 0.019`, `SSIM 0.9998`
- `SmartArt.pptx#0`: `w16 99.55%`, `FG_w16 98.27%`, `MAE 0.231`, `SSIM 0.9984`
- `dml-effect.pptx#0`: `w16 99.70%`, `FG±1 96.51%`, `MAE 0.169`, `SSIM 0.9969`
- `test.pptx#2`: `w16 99.25%`, `FG±1 99.32%`, `MAE 0.937`, `SSIM 0.9827`
- `docs__example__table-stale-frame__source.pptx#0`: `w16 99.02%`, `FG±1 96.68%`, `MAE 0.848`, `SSIM 0.9805`
- `objects.pptx#16` (SmartArt): `w16 98.90%`, `FG±1 93.49%`, `MAE 1.247`, `SSIM 0.9842`
- `docs__example__embedded-font__source.pptx#0`: `w16 96.07%`, `FG±1 97.55%`, `MAE 4.683`, `SSIM 0.9292`

## Quick Start

```bash
# Build CLI & WASM
CARGO_BUILD_JOBS=2 cargo build --release -p pptx5-cli --bin pptx5_cli --locked
CARGO_BUILD_JOBS=2 cargo build --release -p pptx5-wasm --target wasm32-unknown-unknown --locked

# Build & test npm package / launch CSP-safe Studio dev server
npm run build
npm run verify:provenance
npm test
npm run pack:check
npm run dev

# Run clean-room audit, Rust tests, rustdoc, benchmarks, and LibreOffice visual parity
python3 scripts/cleanroom_audit.py
CARGO_BUILD_JOBS=2 cargo test --release --workspace --locked
CARGO_BUILD_JOBS=2 RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
CARGO_BUILD_JOBS=2 cargo bench -p pptx5 --bench engine_benchmarks --locked -- --quick
python3 scripts/visual_parity_libreoffice.py --min-w16 90.0 --min-fg-w16 55.0 --min-ssim 0.88
node scripts/verify_wasm_runtime.mjs
```

## License

Dual-licensed under `MIT OR Apache-2.0`. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
