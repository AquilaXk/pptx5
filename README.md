# pptx5

Clean-room pure-Rust ECMA-376 PresentationML (`.pptx`) engine, 4x4 MSAA vector/raster renderer, trade-off-aware cost-based query optimizer, fluent DOM authoring SDK, zero-copy `wasm32-unknown-unknown` WebGPU/Canvas2D npm package, and host office shell sandbox embed runtime.

## Verified Architecture & Live Metrics

- **Zero External Crate Dependencies**: `Cargo.lock` contains only the 11 workspace crates (`pptx5`, `pptx5-cli`, `pptx5-xml`, `pptx5-opc`, `pptx5-geom`, `pptx5-model`, `pptx5-layout`, `pptx5-query`, `pptx5-raster`, `pptx5-engine`, `pptx5-wasm`). Centralized `[workspace.package]` (`0.7.0`, `rust-version = "1.80"`), `[workspace.dependencies]`, `[workspace.lints]` (**zero globally suppressed default Clippy lints**), and `deny.toml`.
- **Clean Layered Dependency Graph**:
  - `pptx5-raster` depends only on `pptx5-opc`, `pptx5-geom`, `pptx5-model`, and `pptx5-layout` (zero `pptx5-raster -> pptx5-query` dependency leak; shared compiled scene types live in `pptx5-layout::compiled_scene`).
  - `pptx5-wasm` routes cleanly through the `pptx5` facade crate.
- **Memory, Safety, Documentation & Modularity Guarantees**:
  - `#![forbid(unsafe_code)]` across all **11/11 crates** (`cfg_attr(not(target_arch = "wasm32"), forbid(unsafe_code))` on `pptx5-wasm` for `#[no_mangle]` exports, `0` `allow(unsafe_code)`, `0` `unsafe` blocks), `0` production library `.unwrap()` / `todo!()`, Fail-Closed ZIP/XML/codec bomb guards.
  - `0` source files `> 2,000` LOC (max `src/*.rs` is `1,899` LOC).
  - Public API rustdoc coverage: **`53.1%` (`886 / 1,670` public items documented)**.
  - `#[non_exhaustive]` on public extensible error & API enums (`OpcError`, `XmlError`, `GeomError`, `EngineError`, `EditCommand`, `A11ySeverity`, `OptimizationProfile`, `CanvasRoundingMode`).
  - `cargo fmt --all -- --check`: **PASS**; `cargo clippy --workspace --all-targets --locked -- -D warnings`: **0 warnings**; `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked`: **0 errors, 0 warnings**; `python3 scripts/cleanroom_audit.py`: **PASS (`violations=0`)**.
- **Test, Property/Fuzz & Benchmark Architecture**:
  - `82,213` Rust production LOC + `5,000+` TypeScript runtime/embed/adapter LOC + `11,663` Rust test LOC (**`14.19%` test/prod Rust code ratio**).
  - **297 Rust tests passed, 0 failed, 0 ignored** (`296` unit/integration/property/fuzz/corpus/CLI tests + `1` facade doctest), including uncapped full-corpus round-trip + undo/redo across all valid upstream decks, 18 end-to-end `pptx5_cli` binary tests, and zero-3P delta-debugging property shrinker & corpus mutation fuzzer (`crates/pptx5-engine/tests/proptest_and_fuzz.rs`).
  - **Pure-Rust Benchmark Suite (`cargo bench --workspace --locked`, `benches/engine_benchmarks.rs`, `harness = false`)**:
    - SWAR XML prescan (`320 KiB`): `148.46 us` median
    - Parse/open `objects.pptx`: `6.98 ms` median
    - Layout resolve (`objects.pptx#3` tables): `194.75 us` median
    - Cost-based optimizer (`4` profiles): `4.04 us` median
    - Full `1280x720` 4x4 MSAA software raster: `2.210 ms` median
    - 64-bit `DirtyTileBitboard` incremental edit: `1.340 ms` median
- **Complete Real Upstream `.pptx` Corpus (`208` Unique Decks)**:
  - Verified by SHA-256 in `tests/fixtures/upstream_samples/MANIFEST.sha256.tsv` (`0` missing, `0` mismatch, `0` duplicate SHA-256) with full upstream license and repository attributions recorded in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md):
    - 7 permissive MIT / Apache-2.0 upstream corpora totaling **208** deduplicated `.pptx` decks (`105 + 27 + 65 + 5 + 4 + 1 + 1` unique fixtures).

## Publishable npm Package, Fresh `wasm32` & Host Office Shell Embed (`web/`)

- **Package**: `@aquilaxk/pptx5-wasm@0.7.0` (`web/package.json` + root `package.json` delegating `dev` / `build` / `test` / `verify:provenance` / `pack:check`), zero external npm dependencies, compiled ESM (`web/dist/*.js`) + TypeScript declarations (`web/dist/*.d.ts`) + `LICENSE` + fresh `--remap-path-prefix` `web/dist/pptx5_wasm.wasm` (**75 exports** including all `dx_exports.rs` symbols, Copilot `pptx5_wasm_read_paragraphs_json` & `pptx5_wasm_apply_copilot_edits_staged`, `pptx5_export_pdf`, `pptx5_verify_bytes_staged`, `pptx5_register_font_staged`, **0 host filesystem path leaks**).
- **Concrete Browser Runtime**: `createSlideRenderer` (WebGPU -> Canvas2D auto-fallback), `HtmlCanvas2dSink`, `BrowserWebGpuSink`, interactive CSP-safe `web/index.html` Studio (click hit-testing, inline text editing overlay with live `getCaretRect`, `+ Textbox`, keyboard shortcuts) + zero-dependency `web/dev-server.mjs`, live canvas-rendering React / Vue / Custom-Element (`<pptx5-slide-surface>`) adapters, and complete **19/19 Host Office Shell Embed Contract** (`web/embed/protocol.ts` + `web/embed/host-fonts.ts`: `pptx5-connect` with `isUsableParentOrigin` validation, `ready`, `loadFile` <= 64 MiB transferable `ArrayBuffer`, `createBlankDocument`, `exportPptx`/`exportHtml`/`exportOdp`/`exportPdf`, `verifyBytes`, `getDocumentState`, `notifySaved`, `getPrintPages`, `chrome.set`, `automation.execute`, `setShellContext`, `setDragOver`, `getCaretRect`, `readParagraphRange`, `applyCopilotEdits`, PD-128 `host-fonts-v1` `enableHostFonts`/`hostFontsReply`/`shell_fonts`, bidirectional `shell_shortcut` & `shell_command`, `document-change-events-v1`).
- **Provenance & Live Verification**:
  - `npm run verify:provenance`: **PASS** (`schemaVersion: 1`, `rustflags` with `--remap-path-prefix`, `26` tarball-shipped artifacts SHA-256 verified against committed `PROVENANCE.json`, passes both in-repo and inside an extracted `npm pack` tarball, `0` host paths).
  - `npm test`: **10/10 PASS** (`0` failed, `0` skipped; includes WebGPU -> Canvas2D auto-fallback, real `getCaretRect` during inline text editing, live `<canvas>` non-white pixel-rendering assertions for React/Vue/CustomElement adapters, all 19/19 host office shell RPCs, and **100.000% `0-LSB` exact byte parity** between native `pptx5_cli` PNG and browser `wasm32` RGBA8 on 3 non-blank real upstream slides).
  - `npm run pack:check`: **PASS** (publishable tarball including `LICENSE` and `PROVENANCE.json`).
  - `node scripts/verify_wasm_runtime.mjs`: **PASS** (`75` exports, `1280x720` dirty-tile sub-4ms interactive updates, WebGPU draw batches, PPTX/PDF/HTML/ODP/SVG/DX exports).
  - `node web/dev-server.mjs --check`: **PASS**.

## Headless Reference Renderer Visual Parity (96 DPI, 36 Non-Blank Slides / 23 Decks)

Measured live by `scripts/visual_parity_libreoffice.py` comparing `pptx5_cli render` against the headless reference renderer (`soffice --headless --convert-to pdf` + `pdftoppm -r 96`) using **true bidirectional symmetric `±1px`** (`(our->ref) AND (ref->our)`), Fail-Closed missing-file/page handling, zero blank slides, and enforced CI regression thresholds (`--min-w16 90.0 --min-fg-w16 55.0 --min-ssim 0.88`):

| Metric | 36-Slide / 23-Deck Mean |
| --- | ---: |
| Whole-Slide Exact `0-LSB` | **89.001%** |
| Whole-Slide `within16` | **93.890%** |
| Whole-Slide Symmetric `±1px within16` | **94.377%** |
| **Foreground-Only `within16`** | **61.118%** |
| **Foreground-Only Symmetric `±1px within16`** | **65.044%** |
| Mean Absolute Error (`MAE`, 0–255) | **6.215** |
| Structural Similarity (`SSIM`) | **0.9080** |

Selected upstream highlights:
- `shp-autoshape-adjustments.pptx#0`: `w16 99.96%`, `FG±1 93.97%`, `MAE 0.019`, `SSIM 0.9998`
- `SmartArt.pptx#0`: `w16 99.55%`, `FG_w16 98.27%`, `MAE 0.231`, `SSIM 0.9984`
- `dml-effect.pptx#0`: `w16 99.70%`, `FG±1 94.01%`, `MAE 0.169`, `SSIM 0.9969`
- `test.pptx#2`: `w16 99.28%`, `FG±1 99.33%`, `MAE 0.924`, `SSIM 0.9840`
- `objects.pptx#16` (SmartArt): `w16 98.90%`, `FG±1 90.90%`, `MAE 1.247`, `SSIM 0.9842`
- `docs__example__table-stale-frame__source.pptx#0`: `w16 99.02%`, `FG±1 95.50%`, `MAE 0.848`, `SSIM 0.9805`
- `pie-chart.pptx#0`: `w16 95.83%`, `FG_w16 73.58%`, `MAE 5.835`, `SSIM 0.9301`
- `docs__example__embedded-font__source.pptx#0`: `w16 96.07%`, `FG±1 96.04%`, `MAE 4.683`, `SSIM 0.9292`
- `line-chart.pptx#0`: `w16 96.40%`, `FG±1 21.44%`, `MAE 4.922`, `SSIM 0.9045`

## Quick Start

```bash
# Build CLI & remapped deterministic WASM
CARGO_BUILD_JOBS=2 cargo build --release -p pptx5-cli --bin pptx5_cli --locked
CARGO_BUILD_JOBS=2 RUSTFLAGS="--remap-path-prefix=$PWD=/pptx5 --remap-path-prefix=$HOME=/home" \
  cargo build --release -p pptx5-wasm --target wasm32-unknown-unknown --locked

# Build & test npm package / launch CSP-safe Studio dev server
npm run build
npm run verify:provenance
npm test
npm run pack:check
npm run dev

# Run clean-room audit, Rust tests, clippy, rustdoc, benchmarks, and visual parity
python3 scripts/cleanroom_audit.py
CARGO_BUILD_JOBS=2 cargo clippy --workspace --all-targets --locked -- -D warnings
CARGO_BUILD_JOBS=2 cargo test --release --workspace --locked
CARGO_BUILD_JOBS=2 RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
CARGO_BUILD_JOBS=2 cargo bench --workspace --locked
python3 scripts/visual_parity_libreoffice.py --min-w16 90.0 --min-fg-w16 55.0 --min-ssim 0.88
node scripts/verify_wasm_runtime.mjs
```

## Contributing & Security

- Contributions: see [CONTRIBUTING.md](CONTRIBUTING.md) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
- Security policy & vulnerability disclosure: see [SECURITY.md](SECURITY.md).
- Release history: see [CHANGELOG.md](CHANGELOG.md).

## License

Dual-licensed under `MIT OR Apache-2.0`. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
