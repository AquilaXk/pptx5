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

## 3. Headless Reference Renderer Visual Parity (96 DPI, 210 Slides / 103 Decks)

Measured by `scripts/visual_parity_slides.py --jobs 4 --exclude-known-oracle-cjk-drops --baseline docs/visual-baseline.json` with `PPTX5_FONT_DIR="$PWD/assets/fonts"` over **210 non-blank deterministic upstream slides across 103 distinct decks** (expanded from the prior 66-slide / 45-deck baseline and 36-slide / 23-deck baseline). Linux CI installs `assets/fonts/*.ttf` into `/usr/local/share/fonts/pptx5` alongside `fonts-crosextra-carlito`, `fonts-crosextra-caladea`, `fonts-liberation`, `fonts-dejavu-core`, and `fonts-noto-cjk` so the headless reference converter resolves the exact font binaries bundled in `assets/fonts/`.

### Before vs After Summary

| Metric | Prior Baseline (66 slides / 45 decks) | Current Suite (210 slides / 103 decks) | Enforced CI Gate |
| :--- | ---: | ---: | ---: |
| Whole-Slide Exact `0-LSB` | `89.464%` | **`79.946%`** (210 slides) | tracked |
| Whole-Slide `within16` | `94.898%` | **`95.144%`** | `--min-w16 93.0` |
| **Foreground-Only `within16`** | `68.212%` | **`69.240%`** | `--min-fg-w16 64.0` |
| **Ink IoU `±1px`** | `90.452%` | **`90.897%`** | `--min-ink-iou 86.0` |
| Structural Similarity (`SSIM`) | `0.9344` | **`0.9349`** | `--min-ssim 0.91` |

### Per-Slide, Per-Deck & Committed Baseline Ratchet (`docs/visual-baseline.json`)

Average-only gates can hide single-slide rendering collapses. `.github/workflows/regression.yml` therefore enforces **both raised global/per-slide/per-deck floors AND a per-slide/per-deck baseline ratchet against committed `docs/visual-baseline.json`** (`--max-ssim-drop 0.04 --max-fg-drop 6.0 --max-iou-drop 6.0`, failing if any baseline slide is missing or regresses):

| Floor Dimension | Measured Minimum (Worst Case, 208 Gated Slides / 103 Decks) | Enforced CI Floor |
| :--- | :--- | ---: |
| Per-Slide `SSIM` | `0.3954` (`drawing.pptx#8`, 8x8 preset patterns; all other 207 slides `>= 0.65`) | `--min-slide-ssim 0.35` |
| Per-Slide `FG within16` | `13.49%` (`drawing.pptx#8`) | `--min-slide-fg-w16 11.0` |
| Per-Slide `±1px Ink IoU` | `55.31%` (`objects.pptx#11`) | `--min-slide-ink-iou 50.0` |
| Per-Deck Mean `SSIM` | `0.6775` (`pptx2svg.pptx`, up from `0.4650`) | `--min-deck-ssim 0.60` |
| Per-Deck Mean `FG within16` | `15.19%` (`line-chart.pptx`, up from `13.87%`) | `--min-deck-fg-w16 13.0` |
| Per-Deck Mean `±1px Ink IoU` | `57.87%` (`bug65673.pptx`) | `--min-deck-ink-iou 52.0` |

### Key Discrepancy Fixes & Per-Slide Highlights

- **Embedded Image Physical DPI for Tiled Blip Fills (`probe_image_dpi`) + Multi-Series Auto-Title + Clustered Bar `c:overlap` + Axis `noFill`**:
  - `chart-slide-bg.pptx#0`: `SSIM` **`0.4650 -> 0.8626`** (`+0.3976`), `FG_w16` **`68.39% -> 92.41%`** (`+24.02pp`), `MAE` `15.715 -> 6.593`.
  - `chart-texture-bg.pptx#0`: `SSIM` **`0.6934 -> 0.8073`** (`+0.1139`), `FG_w16` **`60.32% -> 82.29%`** (`+21.97pp`).
  - `chart-picture-bg.pptx#0`: `SSIM` **`0.7948 -> 0.8233`**, `FG_w16` **`71.09% -> 79.34%`** (`+8.25pp`).
- **Dynamic Right-Legend Margins & 2.25pt Default Line Width**:
  - `line-chart.pptx#0`: `±1px Ink IoU` **`73.95% -> 81.18%`** (`+7.23pp`), `FG_w16` **`13.87% -> 15.19%`**, `SSIM` **`0.9146 -> 0.9213`**.
  - `bar-chart.pptx#0`: `±1px Ink IoU` **`66.39% -> 69.42%`** (`+3.03pp`), `FG_w16` **`50.72% -> 52.37%`**, `SSIM` **`0.8847 -> 0.8896`**.
- **Real Uncached SmartArt Solver Pixel-Similarity & Layout-Overlap Verification**: Stripping cached `ppt/diagrams/drawing*.xml` on real upstream SmartArt decks and comparing solver output vs cached drawing yields `SmartArt.pptx#0` (`SSIM 0.8886`, `Ink IoU 66.0%`, `BBox IoU 71.3%`), `testPPT_groups.pptx#1` (`SSIM 0.9572`, `±1px Ink IoU 94.0%`, `BBox IoU 98.2%`), `testPPT_diagramData.pptx#0` (`SSIM 0.8968`, `±1px Ink IoU 50.3%`, `BBox IoU 71.6%`), and `smartart-simple.pptx#0` (`SSIM 0.7141`, `±1px Ink IoU 87.6%`, `BBox IoU 83.5%`).
- **Export-Reopen & Headless Reference Converter Verification**: `scripts/verify_export_libreoffice.py` verifies `pptx5_cli roundtrip` -> `validate` -> `render-diff --threshold 0.05` -> headless `soffice --convert-to pdf` exact slide-count match across 26 decks / 137 slides.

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
| `chart-picture-bg.pptx#0` | `85.59%` | `79.34% / 81.91%` | `99.48%` | `0.8233` |
| `chart-slide-bg.pptx#0` | `92.71%` | `92.41% / 92.81%` | `99.94%` | `0.8626` |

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
