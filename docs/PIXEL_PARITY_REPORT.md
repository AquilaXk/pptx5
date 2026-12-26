# pptx5 Visual & Pixel Parity Report

This document records the measured rendering parity, cross-runtime determinism, oracle provenance, and mean + per-slide + per-deck regression gates for `pptx5`. All external visual gates lead with **Linux CI-enforced metrics** alongside **macOS** measurements on the same 210-slide / 103-deck suite. See [docs/QUALITY_QUEUE.md](QUALITY_QUEUE.md) for the tracked worst-slide queue and Round 3 root-cause fixes.

## 1. Cross-Runtime Determinism (Native CLI PNG vs Browser WASM RGBA8)

`pptx5` compiles the exact same pure-Rust `pptx5-layout` + `pptx5-raster` 4x4 MSAA pipeline for native targets and `wasm32-unknown-unknown`.

| Suite | Scope | Verified Result |
| :--- | :--- | :--- |
| Native `pptx5_cli render` PNG == Browser `wasm32` RGBA8 | 3 non-blank upstream `.pptx` slides (`web/tests/parity_and_provenance.test.mjs`) | **100.000% `0-LSB`** (0 byte diffs) |
| Custom Namespace-Prefix Roundtrip (`p:`->`pres:`, `a:`->`draw:`, `r:`->`rel:`, `c:`->`cht:`, `dgm:`->`diag:`) | 5 full `.pptx` packages (`namespace_uri_roundtrip.rs`: sample, SmartArt, chart, OMML, uncached hierarchy) | **100.000% `0-LSB`** (0 byte diffs) |
| Self-Roundtrip Visual Gate (`init-sample` -> `roundtrip` -> `render-diff --threshold 2.0`) | Built-in 3-slide deck (`title`, `table`, `chart`, `shapes`, `CJK`, `notes`) | **`0.0000%` mismatch**, **`SSIM 1.000000`** |
| Unified PDF 1.7 Byte-Reproducibility (`export-pdf` × 2 + `cmp -s`) | Multi-slide vector + searchable Unicode text layer PDF 1.7 export | **100% byte-identical** |

## 2. Oracle Provenance & Known Limitations

External visual regression in CI compares `pptx5_cli render` against an **open-source headless PDF conversion pipeline** (`soffice --headless --convert-to pdf` followed by `pdftoppm -png -r 96`).

- **Not a proprietary desktop app oracle**: Results measure fidelity against this open-source headless reference renderer, not pixel-exact equivalence with any proprietary desktop presentation suite. Differences in font hinting, chart plot-area auto-margins, and pattern-hatch rasterization naturally appear between independent rendering engines.
- **Verified headless-oracle CJK glyph drops (`*`)**: On two Traditional Chinese fixtures (`sample.pptx#0` and `test.pptx#0`), the headless reference converter emits blank glyph boxes for Traditional Chinese titles when matching CJK system fonts are absent in its profile, whereas `pptx5` renders the glyphs directly. Both slides remain printed in the full report table (marked `*`) and are explicitly excluded from per-slide minimum floor failure via `--exclude-known-oracle-cjk-drops` while still counted in overall suite reporting.

## 3. Headless Reference Renderer Visual Parity (96 DPI, 210 Slides / 103 Decks)

Measured by `scripts/visual_parity_slides.py --rounding pdf-ceil --fail-on-dim-mismatch --jobs 4 --exclude-known-oracle-cjk-drops --baseline docs/visual-baseline.json` with `PPTX5_FONT_DIR="$PWD/assets/fonts"` over **210 deterministic upstream slides (204 non-blank + 6 blank reference slides) across 103 distinct decks**. Linux CI installs `assets/fonts/*.ttf` into `/usr/local/share/fonts/pptx5` alongside `fonts-crosextra-carlito`, `fonts-crosextra-caladea`, `fonts-liberation`, `fonts-dejavu-core`, and `fonts-noto-cjk` so the headless reference converter resolves the exact font binaries bundled in `assets/fonts/`.

- **Strict 1:1 Pixel & Dimension Honesty**: With `--rounding pdf-ceil` (`CanvasRoundingMode::PdfCeil100thMm`, matching the headless PDF converter's 1/100 mm ceiling rounding; see `PD-12`), **`210/210` (`100.00%`)** slides match dimensions (`133/210` under default ECMA-376 `ExactOoxml` `1280x720`). Across the **204 non-blank slides**, strict `0-LSB` exact RGB match averages **`79.516%`** whole-slide and **`41.037%`** foreground-only (`1/204` non-blank slide reaches `100.00%` exact pixels). The 6 blank slides (`fg_area == 0.0%`: `shp-freeform.pptx#0`, `sld-background.pptx#0`, `crop-to-0.pptx#0,#1`, `picture-transparency.pptx#3`, `LIBRE_OFFICE-100610-0.pptx#16`) are separated from non-blank averages and never showcased as non-blank `100%` matches.

### Linux CI-Enforced vs macOS Summary (210 Slides / 103 Decks)

| Metric | Linux CI R3 (`51870973882`) | Linux CI Post-Fix (`51882348845`, `pdf-ceil`, All / Non-Blank 204) | Enforced Linux CI Gate (`regression.yml`) | macOS R3 | macOS Post-Fix (`pdf-ceil`, All / Non-Blank 204) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Exact Dimension Match | `133/210` | **`210/210` (`100.0%`)** | **`--fail-on-dim-mismatch`** | `133/210` | **`210/210` (`100.0%`)** |
| Whole-Slide Exact `0-LSB` | `79.985%` | **`79.990%`** / **`79.401%`** | tracked | `80.109%` | **`80.101%`** / **`79.516%`** |
| Foreground Exact `0-LSB` | tracked | **`42.472%`** / **`40.779%`** | tracked | tracked | **`42.722%`** / **`41.037%`** |
| Whole-Slide `within16` | `95.149%` | **`95.351%`** / **`95.214%`** (`±1px` `95.874%`) | **`--min-w16 93.5`** | `95.346%` | **`95.554%`** / **`95.423%`** |
| **Foreground-Only `within16`** | `72.377%` | **`72.848%`** / **`72.050%`** (`+0.47pp`) | **`--min-fg-w16 66.0`** | `72.661%` | **`73.084%`** / **`72.293%`** |
| Ink IoU | `85.338%` | **`85.695%`** / **`85.274%`** (`+0.36pp`) | tracked | `85.757%` | **`86.096%`** / **`85.687%`** |
| **Ink IoU `±1px`** | `92.749%` | **`93.029%`** / **`92.824%`** (`+0.28pp`) | **`--min-ink-iou 88.0`** | `93.590%` | **`93.849%`** / **`93.668%`** |
| Mean `MAE` (0–255) | `4.219` | **`4.145`** / **`4.267`** (`-0.074`) | tracked | `3.911` | **`3.861`** / **`3.975`** |
| Structural Similarity (`SSIM`) | `0.9365` | **`0.9368`** / **`0.9349`** (`+0.0003`) | **`--min-ssim 0.92`** | `0.9403` | **`0.9401`** / **`0.9383`** |

### Per-Slide, Per-Deck & Monotonic Baseline Ratchet (`docs/visual-baseline.json`)

`.github/workflows/regression.yml` enforces **both raised Linux CI absolute floors AND a per-slide/per-deck baseline ratchet against committed `docs/visual-baseline.json`** (`--max-ssim-drop 0.04 --max-fg-drop 6.0 --max-iou-drop 6.0`, failing if any baseline slide is missing or regresses). `scripts/visual_parity_slides.py --write-baseline` also enforces a **monotonic baseline guard** that exits `3` if an update attempts to lower any slide/deck baseline or drop coverage without explicit `--allow-regression --reason "..."`.

| Floor Dimension | Enforced Linux CI Floor (`regression.yml`) | Linux CI R3 Measured Min (208 Gated Slides / 103 Decks) | macOS R3 Measured Min (208 Gated Slides / 103 Decks) |
| :--- | ---: | :--- | :--- |
| Per-Slide `SSIM` | **`--min-slide-ssim 0.38`** | `0.3981` (`drawing.pptx#8`) | `0.3981` (`drawing.pptx#8`) |
| Per-Slide `FG within16` | **`--min-slide-fg-w16 9.5`** | `10.12%` (`testComment.pptx#0`, up from `7.63%`) | `13.63%` (`drawing.pptx#8`) |
| Per-Slide `±1px Ink IoU` | **`--min-slide-ink-iou 35.0`** | `36.86%` (`testComment.pptx#0`, up from `31.07%`) | `55.55%` (`sample.pptx#11`) |
| Per-Deck Mean `SSIM` | **`--min-deck-ssim 0.65`** | `0.6811` (`pptx2svg.pptx`) | `0.6861` (`pptx2svg.pptx`) |
| Per-Deck Mean `FG within16` | **`--min-deck-fg-w16 9.5`** | `10.12%` (`testComment.pptx`, up from `7.63%`) | `19.76%` (`line-chart.pptx`, up from `15.19%`) |
| Per-Deck Mean `±1px Ink IoU` | **`--min-deck-ink-iou 35.0`** | `36.86%` (`testComment.pptx`, up from `31.07%`) | `61.60%` (`cht-category-access.pptx`, up from `57.87%`) |

### Key Discrepancy Fixes & Per-Slide Highlights

- **Round 3 Worst-Slide Quality Push (`24 -> 13` Linux CI and `28 -> 10` macOS gated slides `< 30% FG`; full queue in [docs/QUALITY_QUEUE.md](QUALITY_QUEUE.md))**:
  - Standard OOXML single-spaced line height (`1.20 * em`) and baseline offset (`0.995 * em`) for `> 14pt` runs while preserving native `win_ascent/win_descent` for `<= 14pt`: lifted Linux CI `layouts.pptx#0` (`30.49% -> 60.69%` FG, `IoU±1` `99.98%`), `testPPT_custom_props.pptx#0` (`24.50% -> 53.42%`), `OverlappingRelations.pptx#0` (`28.88% -> 56.16%`), `bug58144-headers-footers-2007.pptx#0` (`33.39% -> 56.40%`), `layouts.pptx#1` (`20.72% -> 38.51%`), and `testComment.pptx#0` (Linux `7.63% -> 10.12%`, macOS `25.75% -> 57.55%`).
  - Placeholder type-family inheritance guard (`body`/`obj` never inherit `dt`/`ftr`/`sldNum`/`hdr`) and default-only `<a:bodyPr>` inheritance: lifted `layouts.pptx#7` (Linux `17.84% -> 31.75%`, macOS `16.55% -> 28.95%`) and `GeomLec1.pptx#7` (Linux `18.83% -> 21.22%`, macOS `23.19% -> 26.40%`).
  - Hyperlink `<a:hlinkClick>` `text_fill` propagation, RTL explicit `algn="l"` precedence + UAX #9 Rule N0 paired brackets, and ChartML `Area3D`/`Bar3D` percent-stacked scaling + hidden `tickLblPos="none"` axis + explicit empty categories: lifted `txt-text.pptx#0` (`23.59% -> 29.20%`, `IoU±1` `100.00%`), `line-chart.pptx#0` (Linux `10.28% -> 14.17%`, macOS `15.19% -> 19.76%`), and `cht-chart-type.pptx#0` (Linux FG `29.84% -> 38.12%`, SSIM `0.686 -> 0.7539`).
- **SmartArt All 11 Layout Families External Comparison (`scripts/verify_smartart_11_families.py`)**: Strips cached `ppt/diagrams/drawing*.xml` and compares uncached solver output against the headless reference renderer across **all 11 `SmartArtFamily` algorithms** (`8` upstream decks + `3` clean-room OOXML decks for `BendingSnakeProcess`, `FunnelStack`, `TimelineSpine`): **`mean_ssim=0.8272`**, **`mean_ink_iou_pm1=76.73%`**, **`mean_bbox_iou=93.08%`** (`11/11` families PASS).
- **Post-Edit Export Roundtrip + Headless Reference Reopen (`scripts/verify_export_libreoffice.py`)**: Verifies all **26 corpus roundtrips (137 slides)** + **8 reopened headless visual parity checks (`lo_ssim=1.0000`, `lo_iou=100.00%`)** + **6 real post-edit decks** (`edit-roundtrip`: edit text, move shape, modify fill, add shape, add slide -> save `.pptx` -> `soffice --convert-to pdf` -> exact `orig+1` slide count + `pdftotext` confirms both preserved and newly edited/added text).

- **Parity & Harness Hardening Fixes**:
  - **Candidate-First `PPTX5_FONT_DIR` Resolution** (`font_registry.rs`): resolves explicit `Arial`/`Liberation Sans` faces before falling back to bundled `Carlito` while keeping `Calibri`/default OOXML faces on `Carlito` (`testPPT_2imgs.pptx#0` `FG 41.70% -> 55.91%`, `IoU±1 76.40% -> 98.29%`; `layouts.pptx#7` `FG 28.95% -> 32.71%`).
  - **SmartArt Diagram Drawing Blip Relationships** (`session_resolve.rs`): namespaces and loads `ppt/diagrams/_rels/drawing*.xml.rels` into slide media resolution so embedded images inside cached SmartArt shapes render (`smartart-simple.pptx#0` `FG 50.13% -> 70.09%`, `SSIM 0.7878 -> 0.8748`, `IoU±1 86.90% -> 99.92%`).
  - **Radial `FocalCircle` Half-Tile Extents, `<a:glow>` Offscreen Halo & Chart Serial Date Formatting** (`background_shader.rs`, `scene_raster.rs`, `chart.rs`): fixes radial gradient tile radius (`Sample_12.pptx#5` `w16 45.78% -> 86.70%`, `FG 44.78% -> 86.10%`, `IoU±1 65.59% -> 95.41%`, `SSIM 0.9182 -> 0.9197`), wires `<a:glow>` to `apply_glow_onto_surface`, and formats OOXML 1900 date serial numbers on chart `<c:numCache><c:formatCode>` axes.
  - **Explicit `--rounding pdf-ceil` & Honest Parity Harness**: eliminates silent dimension cropping (`133/210 -> 210/210` exact dim match), records strict `exact_0lsb_pct`/`fg_exact_pct`, and separates the 6 blank slides from non-blank aggregates.

| Upstream Fixture & Slide (Non-Blank) | Whole `within16` (macOS) | FG `within16` / `±1px` | `±1px Ink IoU` | SSIM |
| :--- | ---: | ---: | ---: | ---: |
| `SmartArt.pptx#0` | `99.55%` | `98.27% / 98.27%` | `99.88%` | `0.9984` |
| `objects.pptx#16` (SmartArt) | `99.36%` | `93.84% / 94.56%` | `100.00%` | `0.9977` |
| `testComment.pptx#0` (Round 3 lifted) | `99.66%` | `57.55% / 75.52%` | `100.00%` | `0.9967` |
| `docs__example__table-stale-frame__source.pptx#0` | `99.25%` | `95.26% / 96.98%` | `99.96%` | `0.9874` |
| `pie-chart.pptx#0` | `96.29%` | `75.91% / 76.83%` | `83.66%` | `0.9388` |
| `Sample_12.pptx#5` (`FocalCircle` lifted) | `86.70%` | `86.10% / 86.64%` | `95.41%` | `0.9197` |
| `smartart-simple.pptx#0` (SmartArt blip lifted) | `89.68%` | `70.09% / 85.15%` | `99.92%` | `0.8748` |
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
