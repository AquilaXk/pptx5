<h1 align="center">pptx5</h1>

<p align="center">
  Clean-room pure-Rust ECMA-376 PresentationML (<code>.pptx</code>) engine, 4x4 MSAA renderer, and WebAssembly SDK.
</p>

<p align="center">
  <a href="https://github.com/AquilaXk/pptx5/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/AquilaXk/pptx5/actions/workflows/ci.yml/badge.svg?branch=main&style=flat-square"></a>
  <a href="https://github.com/AquilaXk/pptx5/actions/workflows/security.yml"><img alt="Security" src="https://github.com/AquilaXk/pptx5/actions/workflows/security.yml/badge.svg?branch=main&style=flat-square"></a>
  <a href="https://github.com/AquilaXk/pptx5/releases"><img alt="Release" src="https://img.shields.io/github/v/release/AquilaXk/pptx5?include_prereleases&style=flat-square"></a>
  <a href="https://www.npmjs.com/package/@aquilaxk/pptx5-wasm"><img alt="npm" src="https://img.shields.io/npm/v/%40aquilaxk%2Fpptx5-wasm?style=flat-square&logo=npm"></a>
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square"></a>
  <a href="https://github.com/sponsors/AquilaXk"><img alt="GitHub Sponsors" src="https://img.shields.io/github/sponsors/AquilaXk?style=flat-square&logo=githubsponsors&label=Sponsors"></a>
</p>

<p align="center">
  <a href="#quick-start"><b>Quick start</b></a> ·
  <a href="#npm--webassembly-sdk"><b>npm SDK</b></a> ·
  <a href="#architecture"><b>Architecture</b></a> ·
  <a href="#development"><b>Development</b></a> ·
  English | <a href="README.ko.md">한국어</a>
</p>

`pptx5` parses, queries, edits, renders, and exports ECMA-376 PresentationML (`.pptx`) decks across **11 zero-dependency Rust crates** and a zero-dependency **WebAssembly npm package** (`@aquilaxk/pptx5-wasm`), verified against **208 deduplicated upstream `.pptx` decks**.

## Highlights

- **Zero external dependencies.** `Cargo.lock` contains only the 11 workspace crates, and `@aquilaxk/pptx5-wasm` ships with zero external npm runtime dependencies.
- **Memory-safe and fail-closed.** `#![forbid(unsafe_code)]` across all 11 crates (`0` `unsafe` blocks, `0` `allow(unsafe_code)`, `0` library `.unwrap()` or `todo!()`), backed by strict `ArchiveLimits` ZIP/XML/codec bomb guards that refuse malformed or oversized inputs.
- **4x4 MSAA vector/raster engine.** Pure-Rust software rasterizer and SVG exporter with 64-bit `DirtyTileBitboard` incremental redraw (`1.340 ms` median incremental edit at `1280x720`) and **100.000% `0-LSB` exact byte parity** between native `pptx5_cli` PNG and browser `wasm32` RGBA8 output.
- **Trade-off-aware query optimizer.** Cost-based slide query planner (`Balanced`, `LowLatency`, `LowMemory`, `InteractiveTile`) with `explain-query`, full-text BM25 search, semantic deck diff, and accessibility auditing.
- **Fluent authoring & multi-format export.** Create or mutate decks with undo/redo, charts, tables, and notes, and export to `.pptx`, `.pdf`, `.odp`, standalone HTML player, SVG, Markdown, and storyboard JSON.
- **Browser WebGPU/Canvas2D runtime & sandbox embed.** `createSlideRenderer` (WebGPU with automatic Canvas2D fallback), React/Vue/CustomElement (`<pptx5-slide-surface>`) adapters, CSP-safe interactive Studio, and the **19/19 host office shell `MessagePort` embed contract** (`pptx5-connect`, `host-fonts-v1`, `document-change-events-v1`, 64 MiB transferable `ArrayBuffer` `loadFile`).

<details>
<summary>Headless reference renderer visual parity (96 DPI, 36 non-blank slides / 23 decks)</summary>

Measured with bidirectional symmetric `±1px` (`(our->ref) AND (ref->our)`), zero blank slides, and enforced CI regression thresholds (`--min-w16 90.0 --min-fg-w16 55.0 --min-ssim 0.88`) in `.github/workflows/regression.yml`:

| Metric | 36-Slide / 23-Deck Mean |
| :--- | ---: |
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

</details>

## Quick start

Requirements: Rust 1.80 or newer (with the `wasm32-unknown-unknown` target for WASM builds) and Node.js 24 or newer.

### Rust CLI

```bash
git clone https://github.com/AquilaXk/pptx5.git
cd pptx5
cargo build --release -p pptx5-cli --bin pptx5_cli --locked

./target/release/pptx5_cli inspect deck.pptx
./target/release/pptx5_cli render deck.pptx 0 slide0.png slide0.svg 96
./target/release/pptx5_cli export-pdf deck.pptx deck.pdf
```

### npm SDK & interactive Studio

```bash
npm install @aquilaxk/pptx5-wasm
```

Launch the zero-dependency CSP-safe interactive Studio from a source checkout:

```bash
npm run dev   # http://127.0.0.1:4175
```

## npm & WebAssembly SDK

`@aquilaxk/pptx5-wasm` ships compiled ESM modules, TypeScript declarations, the deterministic `--remap-path-prefix` `pptx5_wasm.wasm` binary (**75 exports**, `0` host path leaks), `HtmlCanvas2dSink`, `BrowserWebGpuSink`, React/Vue/CustomElement adapters, and the host office shell `MessagePort` embed runtime. See [web/README.md](web/README.md) for full subpath exports and embed protocol usage.

```ts
import {
  Pptx5PresentationBuilder,
  Pptx5WasmBridge,
  createSlideRenderer,
  instantiatePptx5Wasm,
} from "@aquilaxk/pptx5-wasm";

const wasm = await instantiatePptx5Wasm(new URL("./pptx5_wasm.wasm", import.meta.url));
const created = Pptx5WasmBridge.create(wasm);
if (!created.ok) throw new Error(created.reason);

const bridge = created.value;
const opened = bridge.openSession(pptxBytes);
if (!opened.ok) throw new Error(opened.reason);

const handle = opened.value;
const mounted = bridge.mountSlide({ handle, slideIndex: 0, dpi: 96 });
if (!mounted.ok) throw new Error(mounted.reason);

const renderer = await createSlideRenderer({ canvas, preferWebGpu: true });
renderer.presentFullFrame({
  rgbaView: bridge.zeroCopyRgbaView({ handle }),
  bgraWords: bridge.zeroCopyBgraWordsView({ handle }),
  width: mounted.value.width,
  height: mounted.value.height,
});

const pdfBytes = bridge.exportPdf({ handle });
bridge.closeSession(handle);

// Author a new deck fluently and export lossless .pptx bytes
const builder = Pptx5PresentationBuilder.create({ wasm });
if (builder.ok) {
  const slide = builder.value.addSlide();
  if (slide.ok) {
    slide.value.addText("Quarterly Review", { x: 0.8, y: 0.6, w: 8.4, h: 1.0 });
  }
  const outPptx = builder.value.writePptx();
  builder.value.dispose();
}
```

## Architecture

`pptx5` enforces a strict layered crate graph: `pptx5-raster` depends only on `pptx5-opc`, `pptx5-geom`, `pptx5-model`, and `pptx5-layout` (shared compiled scene types live in `pptx5-layout::compiled_scene`, with zero `pptx5-raster -> pptx5-query` leak), while `pptx5-wasm` and `pptx5-cli` route through the `pptx5` facade crate.

<details>
<summary>Repository layout</summary>

```
pptx5/
├── crates/
│   ├── pptx5-opc/       # Fail-closed ZIP/OPC container parser, relationships & archive limits
│   ├── pptx5-xml/       # SWAR XML prescanner, zero-copy tokenizer & namespace resolver
│   ├── pptx5-geom/      # EMU math, preset geometry paths, transforms & 2D/3D primitives
│   ├── pptx5-model/     # PresentationML DOM, themes, tables, charts, SmartArt & text runs
│   ├── pptx5-layout/    # Master/layout inheritance, text wrapping & compiled scene IR
│   ├── pptx5-query/     # Cost-based query planner, BM25 search, semantic diff & a11y audit
│   ├── pptx5-raster/    # 4x4 MSAA software rasterizer, DirtyTileBitboard & SVG/PDF codecs
│   ├── pptx5-engine/    # PresentationSession, incremental editor, undo/redo & exporters
│   ├── pptx5/           # Unified facade crate & fluent authoring SDK
│   ├── pptx5-cli/       # Native CLI binary (pptx5_cli)
│   └── pptx5-wasm/      # Zero-copy wasm32-unknown-unknown cdylib (75 exports)
├── web/                 # @aquilaxk/pptx5-wasm ESM runtime, WebGPU/Canvas2D, embed & Studio
├── benches/             # Pure-Rust workspace benchmarks (engine_benchmarks.rs)
├── docs/                # Architecture and engine parity plans
├── scripts/             # Clean-room audit, WASM runtime check & parity verification
└── tests/               # 208 SHA-256 verified upstream .pptx corpus fixtures
```

</details>

### Verified 11-crate metrics

- **Workspace & safety:** 11 workspace crates (`0.7.0`, MSRV `1.80`), `0` external crates in `Cargo.lock`, centralized `[workspace.lints]` with zero globally suppressed default Clippy lints, `11/11` crates with `#![forbid(unsafe_code)]`, `#[non_exhaustive]` on extensible public error/API enums, `0` source files over 2,000 LOC (max `1,899` LOC), `53.1%` public rustdoc coverage (`886 / 1,670` public items).
- **Codebase & tests:** `82,213` production Rust LOC, `4,256` TypeScript source LOC, `11,663` Rust test LOC (`14.19%` test/prod Rust ratio), **297 Rust tests passed (`0` failed, `0` ignored)** including full-corpus round-trip + undo/redo, 18 `pptx5_cli` tests, and a zero-dependency delta-debugging property shrinker and corpus mutation fuzzer (`crates/pptx5-engine/tests/proptest_and_fuzz.rs`), plus **10/10 npm E2E tests** (`0` skipped, 100.000% `0-LSB` native==WASM parity across 3 non-blank upstream slides).
- **Upstream corpus:** `208` deduplicated `.pptx` decks verified by SHA-256 in `tests/fixtures/upstream_samples/MANIFEST.sha256.tsv` (`0` missing, `0` mismatch, `0` duplicates), with full upstream attributions in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
- **Pure-Rust benchmarks (`cargo bench --workspace --locked`):**
  - SWAR XML prescan (`320 KiB`): `148.46 us` median
  - Parse/open `objects.pptx`: `6.98 ms` median
  - Layout resolve (`objects.pptx#3` tables): `194.75 us` median
  - Cost-based optimizer (`4` profiles): `4.04 us` median
  - Full `1280x720` 4x4 MSAA software raster: `2.210 ms` median
  - 64-bit `DirtyTileBitboard` incremental edit: `1.340 ms` median

## Development

```bash
# Rust checks, tests, docs, and benchmarks
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo test --release --workspace --locked
cargo bench --workspace --locked

# Deterministic WASM build, provenance check, npm tests, and tarball check
RUSTFLAGS="--remap-path-prefix=$PWD=/pptx5 --remap-path-prefix=$HOME=/home" \
  cargo build --release -p pptx5-wasm --target wasm32-unknown-unknown --locked
npm run build
npm run verify:provenance
npm test
npm run pack:check
node web/dev-server.mjs --check
node scripts/verify_wasm_runtime.mjs

# Clean-room, zero-3P, unsafe, and corpus SHA-256 audit
python3 scripts/cleanroom_audit.py
```

- **CI & static analysis.** `.github/workflows/ci.yml` runs the clean-room audit, formatting, strict Clippy, strict rustdoc, benchmarks, MSRV (`1.80.0`), cross-OS tests (Linux, macOS, Windows), non-circular WASM provenance + npm E2E checks, and SonarCloud (`sonar-project.properties`).
- **Security & supply chain.** `.github/workflows/security.yml` runs Trivy (`vuln`, `secret`, `misconfig` via `trivy.yaml`) and pinned Semgrep (`p/default`, `p/rust`, `p/javascript`, `p/secrets`, `p/github-actions`). Release tags generate CycloneDX SBOMs, `SHA256SUMS.txt`, and npm OIDC Trusted Publishing with Sigstore provenance.
- **Contributing & release history.** See [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), and [CHANGELOG.md](CHANGELOG.md).

## Feedback

Found a bug or a rendering gap? [Open an issue](https://github.com/AquilaXk/pptx5/issues/new/choose). Questions, ideas, and integrations belong in [Discussions](https://github.com/AquilaXk/pptx5/discussions).

## Sponsor

`pptx5` is free and open source. Sponsorship supports ongoing engine work and CI maintenance: [github.com/sponsors/AquilaXk](https://github.com/sponsors/AquilaXk).

### Supporters

Your name here — [become a sponsor](https://github.com/sponsors/AquilaXk).

## Security

Report a vulnerability privately as described in [SECURITY.md](SECURITY.md). Do not open a public issue.

## License

Dual-licensed under `MIT OR Apache-2.0`. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
