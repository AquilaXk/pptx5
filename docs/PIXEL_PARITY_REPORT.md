# pptx5 Visual & Pixel Parity Report

This document records the measured rendering parity, cross-runtime determinism, and regression gates for `pptx5`.

## 1. Cross-Runtime Determinism (Native CLI PNG vs Browser WASM RGBA8)

`pptx5` compiles the exact same pure-Rust `pptx5-layout` + `pptx5-raster` 4x4 MSAA pipeline for native targets and `wasm32-unknown-unknown`.

| Suite | Scope | Verified Result |
| :--- | :--- | :--- |
| Native `pptx5_cli render` PNG == Browser `wasm32` RGBA8 | 3 non-blank upstream `.pptx` slides (`web/tests/parity_and_provenance.test.mjs`) | **100.000% `0-LSB`** (0 byte diffs) |
| Self-Roundtrip Visual Gate (`init-sample` -> `roundtrip` -> `render-diff --threshold 2.0`) | Built-in 3-slide deck (`title`, `table`, `chart`, `shapes`, `CJK`, `notes`) | **`0.0000%` mismatch**, **`SSIM 1.000000`** |
| Vector PDF Byte-Reproducibility (`export-pdf` × 2 + `cmp -s`) | Multi-slide vector PDF 1.4 export | **100% byte-identical** |

## 2. Headless Reference Renderer Visual Parity (96 DPI)

Measured by `scripts/visual_parity_slides.py` against a headless reference renderer (`soffice --headless --convert-to pdf` + `pdftoppm -png -r 96`) over **36 non-blank upstream slides across 23 decks** with bidirectional symmetric `±1px` (`(our->ref) AND (ref->our)`).

Enforced CI regression thresholds in `.github/workflows/regression.yml`:
- `--min-w16 90.0`
- `--min-fg-w16 55.0`
- `--min-ssim 0.88`

| Metric | 36-Slide / 23-Deck Mean |
| :--- | ---: |
| Whole-Slide Exact `0-LSB` | **89.001%** |
| Whole-Slide `within16` | **93.890%** |
| Whole-Slide Symmetric `±1px within16` | **94.377%** |
| **Foreground-Only `within16`** | **61.118%** |
| **Foreground-Only Symmetric `±1px within16`** | **65.044%** |
| Mean Absolute Error (`MAE`, 0–255) | **6.215** |
| Structural Similarity (`SSIM`) | **0.9080** |

### Selected Per-Slide Highlights

| Upstream Fixture & Slide | Whole `within16` | FG `within16` / `±1px` | MAE | SSIM |
| :--- | ---: | ---: | ---: | ---: |
| `shp-autoshape-adjustments.pptx#0` | `99.96%` | `FG±1 93.97%` | `0.019` | `0.9998` |
| `SmartArt.pptx#0` | `99.55%` | `FG_w16 98.27%` | `0.231` | `0.9984` |
| `dml-effect.pptx#0` | `99.70%` | `FG±1 94.01%` | `0.169` | `0.9969` |
| `test.pptx#2` | `99.28%` | `FG±1 99.33%` | `0.924` | `0.9840` |
| `objects.pptx#16` (SmartArt) | `98.90%` | `FG±1 90.90%` | `1.247` | `0.9842` |
| `docs__example__table-stale-frame__source.pptx#0` | `99.02%` | `FG±1 95.50%` | `0.848` | `0.9805` |
| `pie-chart.pptx#0` | `95.83%` | `FG_w16 73.58%` | `5.835` | `0.9301` |
| `docs__example__embedded-font__source.pptx#0` | `96.07%` | `FG±1 96.04%` | `4.683` | `0.9292` |

## 3. Host-Font-Independent Deterministic Rendering (`PPTX5_FONT_DIR`)

To prevent cross-OS font-metric drift between Linux, macOS, and Windows runners, `pptx5` bundles SIL OFL 1.1 metric-compatible `Carlito` fonts in `assets/fonts/` (`Carlito-Regular.ttf`, `Carlito-Bold.ttf`, `Carlito-Italic.ttf`, `Carlito-BoldItalic.ttf`, notice in `THIRD_PARTY_NOTICES.md`) and resolves `PPTX5_FONT_DIR` ahead of host system font directories.

```bash
export PPTX5_FONT_DIR="$PWD/assets/fonts"
./target/release/pptx5_cli init-sample -o sample.pptx
./target/release/pptx5_cli roundtrip sample.pptx sample_rt.pptx sample_rt.svg
./target/release/pptx5_cli render sample.pptx 0 a.png a.svg 96
./target/release/pptx5_cli render sample_rt.pptx 0 b.png b.svg 96
./target/release/pptx5_cli render-diff a.png b.png --threshold 2.0 --diff-out diff.png
```
