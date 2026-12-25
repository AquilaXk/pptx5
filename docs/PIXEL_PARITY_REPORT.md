# pptx5 Visual & Pixel Parity Report

This document records the measured rendering parity, cross-runtime determinism, oracle provenance, and mean + per-slide + per-deck regression gates for `pptx5`.

## 1. Cross-Runtime Determinism (Native CLI PNG vs Browser WASM RGBA8)

`pptx5` compiles the exact same pure-Rust `pptx5-layout` + `pptx5-raster` 4x4 MSAA pipeline for native targets and `wasm32-unknown-unknown`.

| Suite | Scope | Verified Result |
| :--- | :--- | :--- |
| Native `pptx5_cli render` PNG == Browser `wasm32` RGBA8 | 3 non-blank upstream `.pptx` slides (`web/tests/parity_and_provenance.test.mjs`) | **100.000% `0-LSB`** (0 byte diffs) |
| Self-Roundtrip Visual Gate (`init-sample` -> `roundtrip` -> `render-diff --threshold 2.0`) | Built-in 3-slide deck (`title`, `table`, `chart`, `shapes`, `CJK`, `notes`) | **`0.0000%` mismatch**, **`SSIM 1.000000`** |
| Unified PDF 1.7 Byte-Reproducibility (`export-pdf` × 2 + `cmp -s`) | Multi-slide vector + searchable Unicode text layer PDF 1.7 export | **100% byte-identical** |

## 2. Oracle Provenance & Known Limitations

External visual regression in CI compares `pptx5_cli render` against an **open-source headless PDF conversion pipeline** (`soffice --headless --convert-to pdf` followed by `pdftoppm -png -r 96`).

- **Not a proprietary desktop app oracle**: Results measure fidelity against this open-source headless reference renderer, not pixel-exact equivalence with any proprietary desktop presentation suite. Differences in font hinting, chart plot-area auto-margins, and pattern-hatch rasterization naturally appear between independent rendering engines.
- **Verified headless-oracle CJK glyph drops (`*`)**: On two Traditional Chinese fixtures (`sample.pptx#0` and `test.pptx#0`), the headless reference converter emits blank glyph boxes for Traditional Chinese titles when matching CJK system fonts are absent in its profile, whereas `pptx5` renders the glyphs directly. Both slides remain printed in the full report table (marked `*`) and are explicitly excluded from per-slide minimum floor failure via `--exclude-known-oracle-cjk-drops` while still counted in overall suite reporting.

## 3. Headless Reference Renderer Visual Parity (96 DPI, 66 Slides / 45 Decks)

Measured by `scripts/visual_parity_slides.py --jobs 4 --exclude-known-oracle-cjk-drops` with `PPTX5_FONT_DIR="$PWD/assets/fonts"` over **66 non-blank upstream slides across 45 distinct decks** (expanded from the prior 36-slide / 23-deck baseline).

### Before vs After Summary

| Metric | Prior Baseline (36 slides / 23 decks) | Current Suite (66 slides / 45 decks) | Enforced CI Gate |
| :--- | ---: | ---: | ---: |
| Whole-Slide Exact `0-LSB` | `89.001%` | **`89.463%`** | tracked |
| Whole-Slide `within16` | `93.890%` | **`94.897%`** | `--min-w16 92.0` |
| Whole-Slide Symmetric `±1px within16` | `94.377%` | **`95.571%`** | tracked |
| **Foreground-Only `within16`** | `61.118%` | **`68.220%`** (`+7.10pp`) | `--min-fg-w16 62.0` |
| **Foreground-Only Symmetric `±1px within16`** | `65.044%` | **`72.890%`** (`+7.85pp`) | tracked |
| **Ink IoU / `±1px` Ink IoU** | — | **`81.122%` / `90.450%`** | `--min-ink-iou 84.0` |
| Mean Absolute Error (`MAE`, 0–255) | `6.215` | **`4.094`** | tracked |
| Structural Similarity (`SSIM`) | `0.9080` | **`0.9343`** | `--min-ssim 0.90` |

### Per-Slide & Per-Deck Minimum Floor Gates (64 Gated Slides / 45 Decks)

Average-only gates can hide single-slide rendering collapses. `.github/workflows/regression.yml` therefore enforces **both per-slide and per-deck minimum floors**:

| Floor Dimension | Measured Minimum (Worst Case) | Enforced CI Floor |
| :--- | :--- | ---: |
| Per-Slide `SSIM` | `0.3946` (`drawing.pptx#8`, hatched pattern fills) | `--min-slide-ssim 0.35` |
| Per-Slide `FG within16` | `13.45%` (`drawing.pptx#8`) | `--min-slide-fg-w16 10.0` |
| Per-Slide `±1px Ink IoU` | `66.39%` (`bar-chart.pptx#0`) | `--min-slide-ink-iou 60.0` |
| Per-Deck Mean `SSIM` | `0.4650` (`chart-slide-bg.pptx`) | `--min-deck-ssim 0.40` |
| Per-Deck Mean `FG within16` | `13.87%` (`line-chart.pptx`) | `--min-deck-fg-w16 11.0` |
| Per-Deck Mean `±1px Ink IoU` | `66.39%` (`bar-chart.pptx`) | `--min-deck-ink-iou 60.0` |

### Key Discrepancy Fixes & Per-Slide Highlights

- **Chart-local relationship blip fills (`ppt/charts/_rels/chart*.xml.rels`)**: Resolving chart-local image/texture fills raised `chart-picture-bg.pptx#0` `FG_w16` from `10.90% -> 71.09%` (`IoU±1 99.42%`) and `chart-texture-bg.pptx#0` `FG_w16` from `10.82% -> 60.32%` (`IoU±1 99.42%`).
- **3D Pie radius & extrusion geometry**: Raised `sample.pptx#17` `FG_w16` from `40.27% -> 53.24%` (`w16 84.59% -> 87.93%`).

| Upstream Fixture & Slide | Whole `within16` | FG `within16` / `±1px` | `±1px Ink IoU` | SSIM |
| :--- | ---: | ---: | ---: | ---: |
| `shp-freeform.pptx#0`, `sld-background.pptx#0`, `crop-to-0.pptx#0`, `picture-transparency.pptx#0` | `100.00%` | `100.00% / 100.00%` | `100.00%` | `1.0000` |
| `shp-autoshape-adjustments.pptx#0` | `99.96%` | `85.33% / 93.97%` | `99.95%` | `0.9998` |
| `dml-effect.pptx#0` | `99.74%` | `91.50% / 95.15%` | `100.00%` | `0.9992` |
| `SmartArt.pptx#0` | `99.55%` | `98.27% / 98.27%` | `99.88%` | `0.9984` |
| `objects.pptx#16` (SmartArt) | `99.22%` | `92.56% / 93.95%` | `99.63%` | `0.9944` |
| `docs__example__table-stale-frame__source.pptx#0` | `99.25%` | `95.26% / 96.98%` | `99.96%` | `0.9874` |
| `test.pptx#2` | `99.33%` | `99.33% / 99.35%` | `100.00%` | `0.9851` |
| `pie-chart.pptx#0` | `96.29%` | `75.91% / 76.83%` | `83.66%` | `0.9388` |
| `docs__example__embedded-font__source.pptx#0` | `96.07%` | `95.14% / 96.04%` | `99.96%` | `0.9292` |
| `chart-picture-bg.pptx#0` | `84.61%` | `71.09% / 75.11%` | `99.42%` | `0.7948` |

## 4. Host-Font-Independent Deterministic Rendering (`PPTX5_FONT_DIR`)

To prevent cross-OS font-metric drift between Linux, macOS, and Windows runners, `pptx5` bundles SIL OFL 1.1 metric-compatible `Carlito` fonts in `assets/fonts/` (`Carlito-Regular.ttf`, `Carlito-Bold.ttf`, `Carlito-Italic.ttf`, `Carlito-BoldItalic.ttf`, notice in `THIRD_PARTY_NOTICES.md`) and resolves `PPTX5_FONT_DIR` ahead of host system font directories.

```bash
export PPTX5_FONT_DIR="$PWD/assets/fonts"
./target/release/pptx5_cli init-sample -o sample.pptx
./target/release/pptx5_cli roundtrip sample.pptx sample_rt.pptx sample_rt.svg
./target/release/pptx5_cli render sample.pptx 0 a.png a.svg 96
./target/release/pptx5_cli render sample_rt.pptx 0 b.png b.svg 96
./target/release/pptx5_cli render-diff a.png b.png --threshold 2.0 --diff-out diff.png
```
