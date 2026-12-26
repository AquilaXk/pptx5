<p align="center">
  <img src="assets/pptx5-logo.svg" width="80" alt="pptx5">
</p>

<h1 align="center">pptx5</h1>

<p align="center">
  Pure-Rust ECMA-376 PresentationML (<code>.pptx</code>) engine, 4x4 MSAA renderer, and WebAssembly SDK.
</p>

<p align="center">
  <a href="https://github.com/AquilaXk/pptx5/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/AquilaXk/pptx5/actions/workflows/ci.yml/badge.svg?branch=main&style=flat-square"></a>
  <a href="https://github.com/AquilaXk/pptx5/actions/workflows/security.yml"><img alt="Security" src="https://github.com/AquilaXk/pptx5/actions/workflows/security.yml/badge.svg?branch=main&style=flat-square"></a>
  <a href="https://github.com/AquilaXk/pptx5/releases"><img alt="Release" src="https://img.shields.io/github/v/release/AquilaXk/pptx5?include_prereleases&style=flat-square"></a>
  <a href="https://crates.io/crates/pptx5"><img alt="crates.io" src="https://img.shields.io/crates/v/pptx5?style=flat-square&logo=rust"></a>
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square"></a>
  <a href="https://github.com/sponsors/AquilaXk"><img alt="GitHub Sponsors" src="https://img.shields.io/github/sponsors/AquilaXk?style=flat-square&logo=githubsponsors&label=Sponsors"></a>
</p>

<p align="center">
  <a href="#quick-start"><b>Quick start</b></a> ·
  <a href="#api--cli"><b>API &amp; CLI</b></a> ·
  <a href="#benchmarks--visual-parity"><b>Benchmarks</b></a> ·
  <a href="#architecture"><b>Architecture</b></a> ·
  <a href="#documentation"><b>Docs</b></a> ·
  <b>English</b> | <a href="README.ko.md">한국어</a>
</p>

`pptx5` parses, queries, edits, renders, and exports ECMA-376 PresentationML (`.pptx`) decks across **11 zero-dependency Rust crates** and a private zero-dependency **WebAssembly Studio & embed runtime** (`web/`), verified against **223 `.pptx` decks** (`208` SHA-256 verified upstream fixtures + `15` targeted sparse-feature fixtures across `18` feature tags in [docs/CORPUS_FEATURE_MATRIX.md](docs/CORPUS_FEATURE_MATRIX.md)).

## Highlights

- **Zero external dependencies.** `Cargo.lock` contains only the 11 workspace crates, and the local `web/` Studio & embed runtime ships with zero external JS runtime dependencies.
- **Memory-safe and fail-closed.** `#![forbid(unsafe_code)]` across all 11 crates (`0` `unsafe` blocks, `0` `allow(unsafe_code)`, `0` library `.unwrap()` or `todo!()`), backed by strict `ArchiveLimits` ZIP/XML/codec bomb guards that refuse malformed or oversized inputs.
- **4x4 MSAA vector/raster engine & host-font determinism.** Pure-Rust software rasterizer and SVG exporter with 64-bit `DirtyTileBitboard` incremental redraw (`1.340 ms` median incremental edit at `1280x720`), bundled SIL OFL 1.1 `Carlito` fonts (`PPTX5_FONT_DIR`), and **100.000% `0-LSB` exact byte parity** between native `pptx5_cli` PNG and browser `wasm32` RGBA8 output.
- **Trade-off-aware query optimizer.** Cost-based slide query planner (`Balanced`, `LowLatency`, `LowMemory`, `InteractiveTile`) with `explain-query`, full-text BM25 search, semantic deck diff, visual `render-diff`, and WCAG 2.1 accessibility auditing.
- **Fluent authoring & multi-format export.** Create or mutate decks with undo/redo, charts, tables, CJK text, and notes (`init-sample` & WASM `createSample()`), and export to `.pptx`, deterministic `.pdf`, `.odp`, standalone HTML player, SVG, Markdown, and storyboard JSON.
- **Browser WebGPU/Canvas2D runtime & sandbox embed.** `createSlideRenderer` (WebGPU with automatic Canvas2D fallback), React/Vue/CustomElement (`<pptx5-slide-surface>`) adapters, CSP-safe interactive Studio, and the **19/19 host office shell `MessagePort` embed contract** (`pptx5-connect`, `host-fonts-v1`, `document-change-events-v1`, 64 MiB transferable `ArrayBuffer` `loadFile`).

## Supported Formats & Outputs

| Format / Output | Read | Write | Render | Notes / Standards |
| :--- | :---: | :---: | :---: | :--- |
| **ECMA-376 PresentationML** (`.pptx`) | Yes | Yes | Yes | Lossless OPC ZIP/XML round-trip (preserving comments, PIs, CDATA & namespace URIs), 187 preset shapes, `<a:custGeom>`, 41 WordArt warps, 9-level text cascade, contextual GSUB/GPOS + Arabic/Indic shaping, 78 table styles, 11-family uncached SmartArt solver, 73 `XlChartType` authoring/parse/compile variants + 6 ChartEx (`cx:chart`) modern charts + `c:dTable` + `.xlsx` sync, 22 OMML math constructs, unified SMIL `<p:timing>` seek runtime, 52 transitions + Morph |
| **PNG / RGBA8 / BGRA8** | Yes | Yes | Yes | Pure-Rust 4x4 MSAA rasterizer, 64-bit `DirtyTileBitboard`, zero-copy WASM linear memory, `render-diff` pixel/MAE/RMSE/PSNR/SSIM verifier |
| **SVG** (`.svg`) | Yes | Yes | Yes | Vector slide export (`pptx5_cli render` / `exportSlideSvg`) and `asvg:svgBlip` decoding |
| **Vector PDF 1.7** (`.pdf`) | — | Yes | — | Unified deterministic multi-page vector PDF 1.7 export with searchable Unicode text layer (`Type0` `Identity-H` + `/ToUnicode` CMap, `export-pdf` / `pptx5_export_pdf`) |
| **ODF 1.2 Presentation** (`.odp`) | — | Yes | — | Vector OpenDocument Presentation export with tables, gradients, notes, and transitions |
| **Standalone HTML5 Player** (`.html`) | — | Yes | Yes | Single-file player with CSS3 transitions, click-step SMIL, `?mode=list` grid, and live search |
| **Markdown & Storyboard JSON** | — | Yes | — | Structured slide outline (`export_presentation_markdown_outline`) and speaking-duration storyboard JSON |
| **Embedded Media & Fonts** | Yes | Yes | Yes | PNG, JPEG, GIF, BMP, TIFF, WMF/EMF/EMF+, CFBF OLE10, SFNT TrueType/CFF + ODTTF embedded fonts, bundled OFL `Carlito` (`PPTX5_FONT_DIR`). Audio/video frames render their embedded poster image (static raster/SVG/PDF does not decode video/audio codec streams) while preserving all embedded media parts losslessly on round-trip and emitting HTML5 `<video>`/`<audio>` tags in `export-html`. |

## Quick start

Requirements: Rust 1.80 or newer (with the `wasm32-unknown-unknown` target for WASM builds) and Node.js 24 or newer.

### Rust crate (`crates.io`) & CLI

Add `pptx5` to your Rust project:

```bash
cargo add pptx5
```

Or download a prebuilt native CLI binary from [GitHub Releases](https://github.com/AquilaXk/pptx5/releases), install directly from Git (`cargo install --git https://github.com/AquilaXk/pptx5.git pptx5-cli`), or build from source:

```bash
git clone https://github.com/AquilaXk/pptx5.git
cd pptx5
cargo build --release -p pptx5-cli --bin pptx5_cli --locked

export PPTX5_FONT_DIR="$PWD/assets/fonts"
./target/release/pptx5_cli init-sample -o sample.pptx
./target/release/pptx5_cli validate sample.pptx
./target/release/pptx5_cli inspect sample.pptx
./target/release/pptx5_cli render sample.pptx 0 slide0.png slide0.svg 96
./target/release/pptx5_cli export-pdf sample.pptx sample.pdf
```

### Local WebAssembly Studio

Build the full native CLI, local `web/` WASM Studio bundle, provenance, and E2E suite from source, or start the CSP-safe Studio:

```bash
./scripts/build_all.sh
npm run dev   # http://127.0.0.1:4175
```

## API & CLI

### Rust facade (`pptx5`)

```rust
use pptx5::{
    build_sample_presentation, extract_pdf_searchable_text, inspect_presentation,
    validate_presentation,
};

let session = build_sample_presentation()?;
let report = inspect_presentation(&session)?;
assert_eq!(report.slide_count, 3);
assert!(validate_presentation(&session)?.valid);
let pdf = session.export_vector_pdf()?;
assert!(pdf.starts_with(b"%PDF-1.7"));
assert!(extract_pdf_searchable_text(&pdf).contains("Quarterly Metrics"));
```

Runnable examples under `crates/pptx5/examples/`:

```bash
cargo run -p pptx5 --example quickstart_build_and_pdf
cargo run -p pptx5 --example query_and_search
cargo run -p pptx5 --example chart_and_table_authoring
cargo run -p pptx5 --example incremental_edit_and_render
```

### Local WebAssembly Runtime & Embed Bridge (`web/`)

`web/` (`pptx5-web`, private local workspace bundle) builds compiled ESM modules (12 subpath exports), TypeScript declarations, the deterministic `--remap-path-prefix` `pptx5_wasm.wasm` binary (**76 exports**, `0` host path leaks), `HtmlCanvas2dSink`, `BrowserWebGpuSink`, React/Vue/CustomElement adapters, and the host office shell `MessagePort` embed runtime. See [web/README.md](web/README.md) for local module entrypoints and embed protocol usage.

```ts
import {
  Pptx5PresentationBuilder,
  Pptx5WasmBridge,
  createSlideRenderer,
  instantiatePptx5Wasm,
} from "./web/dist/index.js";

const wasm = await instantiatePptx5Wasm(new URL("./dist/pptx5_wasm.wasm", import.meta.url));
const created = Pptx5WasmBridge.create(wasm);
if (!created.ok) throw new Error(created.reason);

const bridge = created.value;
const sample = bridge.createSample();
if (!sample.ok) throw new Error(sample.reason);

const handle = sample.value;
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

<details>
<summary>All CLI subcommands &amp; local <code>web/</code> subpath exports</summary>

| CLI Command | Purpose |
| :--- | :--- |
| `pptx5_cli init-sample -o <out.pptx>` | Generate a 3-slide sample deck (title, styled table, chart, shapes, CJK text, speaker notes) |
| `pptx5_cli render <in.pptx> <slide> <out.png> <out.svg> [dpi]` | Render a slide to 4x4 MSAA RGBA PNG and vector SVG |
| `pptx5_cli render-diff <a.png> <b.png> [--threshold <pct>] [--diff-out <out.png>]` | JSON pixel/MAE/RMSE/PSNR/SSIM comparison + diff PNG; exits `2` over threshold |
| `pptx5_cli inspect <in.pptx>` / `validate <in.pptx>` / `diff <a.pptx> <b.pptx>` | Structural inspection, OPC + PresentationML validation, and semantic slide diff |
| `pptx5_cli explain-query <in.pptx> <slide> [profile] [vp...]` / `explain` | Cost-based query optimizer plan inspection |
| `pptx5_cli export-pdf` / `export-html` / `export-odp` / `roundtrip` | Deterministic searchable PDF 1.7, standalone HTML5 player, ODF 1.2 `.odp`, and lossless round-trip |
| `pptx5_cli bench [<in.pptx>] [iters] [--json]` / `bench_table` / `bench_chart` / `bench_dirty` / `bench-swar` | Structured JSON and text micro-benchmarks |

**Local `web/` (`pptx5-web`) exports (12):** `.`, `./bridge`, `./sdk`, `./editor`, `./renderers`, `./embed/protocol`, `./embed/host-fonts`, `./adapters/react`, `./adapters/vue`, `./adapters/custom-element`, `./wasm`, `./provenance`.

</details>

## Benchmarks & Visual Parity

Full per-slide parity tables, oracle provenance, cross-runtime determinism checks, and `PPTX5_FONT_DIR` usage live in [docs/PIXEL_PARITY_REPORT.md](docs/PIXEL_PARITY_REPORT.md), and the tracked worst-slide queue lives in [docs/QUALITY_QUEUE.md](docs/QUALITY_QUEUE.md). External visual regression compares against an open-source headless PDF-to-PNG converter (`soffice` + `pdftoppm`), **not** a proprietary desktop suite, and enforces **Linux CI mean + per-slide + per-deck minimum floors AND a monotonic per-slide baseline ratchet** in `.github/workflows/regression.yml` across **210 slides / 103 decks**.

| Verification Metric | Linux CI Enforced / Measured (`210` slides / `103` decks) | macOS Measured (`210` slides / `103` decks) |
| :--- | ---: | ---: |
| Native CLI PNG == Browser WASM RGBA8 (`3` upstream slides) | **100.000% `0-LSB`** (`0` byte diffs) | **100.000% `0-LSB`** (`0` byte diffs) |
| Custom Namespace-Prefix Full-Package Render (`5` `.pptx` decks) | **100.000% `0-LSB`** (`0` byte diffs) | **100.000% `0-LSB`** (`0` byte diffs) |
| Post-Edit Export + Headless Reopen (`verify_export_libreoffice.py`) | `26` roundtrip (`137` slides), `8` visual (`SSIM 1.0`), `6` post-edit | `26` roundtrip (`137` slides), `8` visual (`SSIM 1.0`), `6` post-edit |
| Uncached SmartArt All `11` Families External Comparison | CI-gated (`verify_smartart_11_families.py`) | **`11/11` PASS** (`SSIM 0.8272`, `IoU±1 76.73%`, `BBox 93.08%`) |
| Headless Reference Whole-Slide `within16` (`96 DPI`) | **`95.149%`** (`±1px` `95.665%`, gate `>= 93.5%`) | **`95.346%`** (`±1px` **`95.865%`**) |
| Headless Reference Foreground-Only `within16` | **`72.377%`** (`±1px` `76.346%`, gate `>= 66.0%`) | **`72.661%`** (`±1px` **`77.225%`**) |
| Headless Reference Ink IoU / `±1px` Ink IoU | **`85.338%`** / **`92.749%`** (gate `>= 88.0%`) | **`85.757%`** / **`93.590%`** |
| Headless Reference Mean `MAE` (0–255) & `SSIM` | **`4.219`** / **`0.9365`** (gate `>= 0.92`) | **`3.911`** / **`0.9403`** |
| Per-Slide / Per-Deck CI Floor Gates (`208` gated slides / `103` decks) | `slide/deck FG >= 9.5%` (min `10.12%`), `IoU±1 >= 35.0%` (min `36.86%`), `slide SSIM >= 0.38` (`0.3981`), `deck SSIM >= 0.65` (`0.6817`) | `min_slide_ssim 0.3981`, `min_deck_ssim 0.6850`, `min_deck_fg 19.76%`, `min_slide_iou 55.55%` |

Pure-Rust benchmarks (`cargo bench --workspace --locked`):

| Stage | Median Timing |
| :--- | ---: |
| SWAR XML prescan (`320 KiB`) | `148.46 us` |
| Parse/open `objects.pptx` | `6.98 ms` |
| Layout resolve (`objects.pptx#3` tables) | `194.75 us` |
| Cost-based optimizer (`4` profiles) | `4.04 us` |
| Full `1280x720` 4x4 MSAA software raster | `2.210 ms` |
| 64-bit `DirtyTileBitboard` incremental edit | `1.340 ms` |

## Architecture

`pptx5` enforces a strict layered crate graph: `pptx5-raster` depends only on `pptx5-opc`, `pptx5-geom`, `pptx5-model`, and `pptx5-layout` (shared compiled scene types live in `pptx5-layout::compiled_scene`, with zero `pptx5-raster -> pptx5-query` leak), while `pptx5-wasm` and `pptx5-cli` route through the `pptx5` facade crate. See [docs/ARCHITECTURE_SPEC.md](docs/ARCHITECTURE_SPEC.md) for the full architecture specification.

<details>
<summary>Repository layout</summary>

```text
pptx5/
├── assets/
│   ├── pptx5-logo.svg   # Project vector logo
│   └── fonts/           # Bundled SIL OFL 1.1 Carlito reference fonts (PPTX5_FONT_DIR)
├── crates/
│   ├── pptx5-opc/       # Fail-closed ZIP/OPC container parser, relationships & archive limits
│   ├── pptx5-xml/       # SWAR XML prescanner, zero-copy tokenizer & namespace resolver
│   ├── pptx5-geom/      # EMU math, preset geometry paths, transforms & 2D/3D primitives
│   ├── pptx5-model/     # PresentationML DOM, themes, tables, charts, SmartArt & text runs
│   ├── pptx5-layout/    # Master/layout inheritance, text wrapping, FontRegistry & scene IR
│   ├── pptx5-query/     # Cost-based query planner, BM25 search, semantic diff & a11y audit
│   ├── pptx5-raster/    # 4x4 MSAA software rasterizer, DirtyTileBitboard & SVG/PDF codecs
│   ├── pptx5-engine/    # PresentationSession, incremental editor, undo/redo & exporters
│   ├── pptx5/           # Unified facade crate, fluent authoring SDK & executable doctests
│   ├── pptx5-cli/       # Native CLI binary (pptx5_cli)
│   └── pptx5-wasm/      # Zero-copy wasm32-unknown-unknown cdylib (76 exports)
├── web/                 # Private local pptx5-web ESM runtime, WebGPU/Canvas2D, embed & Studio
├── benches/             # Pure-Rust workspace benchmarks (engine_benchmarks.rs)
├── docs/                # Architecture spec, pixel parity report & policy decisions
├── scripts/             # Hygiene audit, build_all.sh, WASM runtime check & visual parity
└── tests/               # 208 SHA-256 verified upstream .pptx corpus fixtures
```

</details>

## Development

```bash
# Full local verification pipeline
./scripts/build_all.sh

# Individual checks
python3 scripts/hygiene_audit.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo test --workspace --all-targets --locked
cargo test --workspace --doc --locked
```

- **CI & static analysis.** `.github/workflows/ci.yml` runs the hygiene audit, formatting, strict Clippy, strict rustdoc, public API snapshot guard, 18-feature corpus coverage matrix guard, benchmarks + baseline regression gate (`benches/baseline.json`), MSRV (`1.80.0`), cross-OS tests + runnable `examples/` (Linux, macOS, Windows), standalone workspace line coverage floor (`cargo-llvm-cov` without external tokens), self-contained roundtrip visual & PDF determinism gate, non-circular WASM provenance + 12-export ESM smoke + Web Studio E2E checks, and optional SonarCloud (`sonar-project.properties`).
- **Security, fuzzing & supply chain.** `.github/workflows/security.yml` runs pinned Trivy (`vuln`, `secret`, `misconfig` via `trivy.yaml`), pinned Semgrep (`p/default`, `p/rust`, `p/javascript`, `p/secrets`, `p/github-actions`), and 4 isolated `cargo-fuzz` libFuzzer targets (`fuzz/fuzz_targets/`: OPC, XML, PPTX decode, layout/render) with all GitHub Actions pinned by 40-char commit SHA. Release tags generate 4-target native binaries, the `wasm32` Web Studio bundle, CycloneDX SBOMs, and `SHA256SUMS.txt` on GitHub Releases.

## Documentation

- [docs/ARCHITECTURE_SPEC.md](docs/ARCHITECTURE_SPEC.md) — 11-crate layered architecture & security invariants
- [docs/PIXEL_PARITY_REPORT.md](docs/PIXEL_PARITY_REPORT.md) — 210-slide / 103-deck Linux CI + macOS visual parity tables, oracle provenance, floors & `PPTX5_FONT_DIR`
- [docs/QUALITY_QUEUE.md](docs/QUALITY_QUEUE.md) — Tracked worst-slide quality queue (`< 30% FG`), root causes & monotonic baseline guard
- [docs/CORPUS_FEATURE_MATRIX.md](docs/CORPUS_FEATURE_MATRIX.md) — 223-deck × 18-feature corpus coverage matrix
- [fuzz/README.md](fuzz/README.md) — Isolated `cargo-fuzz` coverage-guided fuzzing targets
- [docs/policy-decisions.md](docs/policy-decisions.md) — Engineering policies & default decisions
- [docs/01_MASTER_PLAN.md](docs/01_MASTER_PLAN.md), [docs/02_ECMA376_ARCHITECTURE.md](docs/02_ECMA376_ARCHITECTURE.md), [docs/03_CORE_ENGINE_100_PARITY_PLAN.md](docs/03_CORE_ENGINE_100_PARITY_PLAN.md) — Subsystem plans
- [web/README.md](web/README.md) — Local `pptx5-web` Studio & embed protocol reference
- [CHANGELOG.md](CHANGELOG.md), [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), [SECURITY.md](SECURITY.md), [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)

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
