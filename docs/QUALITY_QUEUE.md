# pptx5 Worst-Slide Quality Queue

This document tracks every gated slide below `30%` Foreground `within16` (`FG_w16`) against the open-source headless reference renderer (`soffice --headless --convert-to pdf` + `pdftoppm -png -r 96`, 210 slides / 103 decks, `PPTX5_FONT_DIR="$PWD/assets/fonts"`), along with root causes and measured progress.

> **Policy**: `scripts/visual_parity_slides.py --write-baseline` enforces a monotonic baseline guard that refuses to lower existing per-slide/per-deck baselines or drop slides unless `--allow-regression --reason "..."` is explicitly passed. `.github/workflows/regression.yml` enforces both absolute floors (`--min-slide-fg-w16 11.0`, `--min-deck-fg-w16 11.0`, `--min-slide-ink-iou 40.0`, `--min-deck-ink-iou 40.0`, `--min-slide-ssim 0.38`, `--min-deck-ssim 0.65`) and per-slide/per-deck baseline ratchets against `docs/visual-baseline.json`.

---

## 1. Round 3 Progress Summary

Round 3 fixed six real rendering and layout root causes across `pptx5-model`, `pptx5-layout`, `pptx5-query`, and `pptx5-engine`:

1. **Standard OOXML Single-Spaced Line Height & Baseline Offset (`> 14pt`)**: Normalized single-spaced line height (`1.20 * em`) and baseline (`0.995 * em`, descent `0.205 * em`) for `> 14pt` non-math runs while preserving native `win_ascent/win_descent` for `<= 14pt` footer/body text (`crates/pptx5-layout/src/lib.rs`). Eliminated systemic `-1px` to `-3px` vertical baseline drift on 18pt–44pt titles and body paragraphs.
2. **Placeholder Type-Family Inheritance Guard**: Prevented `body`/`obj` placeholders (`idx="2"`) from inheriting master `dt`/`ftr`/`sldNum`/`hdr` placeholders in both `pptx5_model::match_placeholder` and `pptx5_engine::dom_placeholders` (`layouts.pptx#7`: FG `16.55% -> 28.95%`, `IoU±1` `64.78% -> 88.19%`).
3. **Default-Only `<a:bodyPr>` Inheritance**: Ignored default-only `<a:bodyPr rtlCol="0"/>` / `compatLnSpc="1"` / `fromWordArt="0"` overrides so master `anchor="ctr"` inherits properly (`GeomLec1.pptx#7`: FG `23.19% -> 26.40%`, `IoU±1` `59.36% -> 67.74%`).
4. **Hyperlink Run Text Fill**: `<a:hlinkClick>` now sets `text_fill` (`RunPropMask::TEXT_FILL`) alongside `color`, fixing uncolored hyperlinks when parent fill masks override `color` (`txt-text.pptx#0`: FG `23.59% -> 29.20%`, `IoU±1` `100.00%`).
5. **RTL Alignment Precedence & UAX #9 Paired Brackets**: Preserved explicit cascaded `algn="l"` on `rtl="1"` paragraphs and implemented UAX #9 Rule N0 paired bracket mirroring in `crates/pptx5-layout/src/bidi_rtl.rs`.
6. **ChartML 3D Stacking, Hidden Axis Ticks & Explicit Empty Categories**: Added `Area3D`/`Bar3D` percent-stacked and stacked Y-axis scaling, mid-category clamping on `Area`/`Area3D`, `<c:tickLblPos val="none"/>` + `<c:majorTickMark val="none"/>` axis hiding, and explicit empty category slot preservation (`cht-chart-type.pptx#0`: SSIM `0.6835 -> 0.7540`, FG `30.98% -> 37.68%`).

### Aggregate Impact (210 Slides / 103 Decks)

| Metric | Linux CI R2 Baseline | macOS R2 Baseline | macOS R3 Measured | R3 Delta (macOS) |
| :--- | ---: | ---: | ---: | ---: |
| Whole-Slide `within16` | `94.954%` | `95.144%` | **`95.346%`** | `+0.202pp` |
| **Foreground `within16`** | `69.036%` | `69.240%` | **`72.661%`** | **`+3.421pp`** |
| **Ink IoU** | `81.678%` | `81.795%` | **`85.757%`** | **`+3.962pp`** |
| **Ink IoU `±1px`** | `90.634%` | `90.897%` | **`93.590%`** | **`+2.693pp`** |
| Mean `MAE` (0–255) | `4.622` | `4.352` | **`3.911`** | **`-0.441`** |
| Mean `SSIM` | `0.9316` | `0.9349` | **`0.9403`** | **`+0.0054`** |
| Gated Slides `< 30% FG` (non-CJK) | `25` | `28` | **`10`** | **`-18` slides** |

### Slides Lifted Above `30% FG` in Round 3 (18 Slides)

| Slide | Linux R2 FG | macOS R2 FG | macOS R3 FG | Gain | macOS `IoU±1` | Primary Fix |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| `testComment.pptx#0` | `7.63%` | `25.75%` | **`57.55%`** | `+31.80pp` | `74.17% -> 100.00%` | `>14pt` line-height/baseline |
| `testPPT_custom_props.pptx#0` | `24.50%` | `24.50%` | **`53.42%`** | `+28.92pp` | `68.96% -> 99.61%` | `>14pt` line-height/baseline |
| `layouts.pptx#0` | `30.49%` | `29.18%` | **`57.16%`** | `+27.98pp` | `78.97% -> 99.98%` | `>14pt` line-height/baseline |
| `testPPT.pptx#0` | `30.83%` | `29.80%` | **`57.39%`** | `+27.59pp` | `78.64% -> 99.38%` | `>14pt` line-height/baseline |
| `OverlappingRelations.pptx#0` | `28.88%` | `28.88%` | **`56.16%`** | `+27.28pp` | `77.82% -> 99.96%` | `>14pt` line-height/baseline |
| `sections-replies fixture #2` | `21.77%` | `21.77%` | **`43.79%`** | `+22.02pp` | `99.83% -> 100.00%` | `>14pt` line-height/baseline |
| `testPPTX_Thumbnail.pptx#0` | `29.67%` | `29.09%` | **`51.09%`** | `+22.01pp` | `76.54% -> 98.59%` | `>14pt` line-height/baseline |
| `sections-replies fixture #1` | `23.28%` | `23.28%` | **`44.38%`** | `+21.10pp` | `100.00% -> 100.00%` | `>14pt` line-height/baseline |
| `bug58144-headers-footers-2007.pptx#0` | `33.39%` | `29.03%` | **`47.59%`** | `+18.55pp` | `87.12% -> 98.42%` | `>14pt` line-height/baseline |
| `sample.pptx#1` (apache-poi) | `29.39%` | `28.16%` | **`46.11%`** | `+17.95pp` | `78.34% -> 91.99%` | `>14pt` line-height/baseline |
| `layouts.pptx#1` | `20.72%` | `19.51%` | **`36.50%`** | `+16.99pp` | `75.06% -> 89.69%` | `>14pt` line-height/baseline |
| `sample.pptx#0` (apache-poi) | `32.70%` | `29.09%` | **`44.17%`** | `+15.08pp` | `86.36% -> 99.05%` | `>14pt` line-height/baseline |
| `SampleShow.pptx#1` | `26.24%` | `25.62%` | **`39.88%`** | `+14.25pp` | `82.88% -> 92.60%` | `>14pt` line-height/baseline |
| `OverlappingRelations.pptx#3` | `33.28%` | `27.73%` | **`40.21%`** | `+12.48pp` | `92.59% -> 96.98%` | `>14pt` line-height/baseline |
| `OverlappingRelations.pptx#2` | `33.66%` | `27.49%` | **`39.35%`** | `+11.86pp` | `92.66% -> 96.40%` | `>14pt` line-height/baseline |
| `layouts.pptx#9` | `24.06%` | `22.50%` | **`33.32%`** | `+10.82pp` | `82.73% -> 91.19%` | `>14pt` line-height/baseline |
| `copy-slide-demo.pptx#0` | `19.82%` | `27.53%` | **`34.19%`** | `+6.66pp` | `63.69% -> 83.88%` | `>14pt` line-height/baseline |
| `bug65673.pptx#0` | `22.99%` | `29.29%` | **`31.25%`** | `+1.96pp` | `57.87% -> 64.67%` | `>14pt` line-height/baseline |

---

## 2. Active Quality Queue (Remaining 10 Gated Slides `< 30% FG` on macOS)

| Priority | Slide | Linux R2 FG | macOS R3 FG | macOS `IoU±1` | macOS SSIM | Root Cause & Next Engineering Action |
| :---: | :--- | ---: | ---: | ---: | ---: | :--- |
| P1 | `line-chart.pptx#0` | `10.28%` | `19.76%` | `85.59%` | `0.9301` | Chart plot-area auto-margin & legend width vs headless reference; thin 2.25pt line AA shifts by 1–2px. Tune chart plot-box margin solver. |
| P1 | `cht-category-access.pptx#0` | `20.94%` | `21.13%` | `61.60%` | `0.8452` | Clustered column plot-area margins, bar gap width, and axis tick label placement vs headless reference. |
| P2 | `objects.pptx#11` | `15.97%` | `23.89%` | `65.56%` | `0.9706` | Thin stroked callouts/connectors and small text baseline alignment inside diagram shapes. |
| P2 | `ae.ac.uaeu.faculty_nafaachbili_GeomLec1.pptx#7` | `18.83%` | `26.40%` | `67.74%` | `0.8379` | Mixed RTL/LTR math-like text box wrapping and residual font advance differences vs reference serif fallback. |
| P2 | `testPPT_oleWorkbook.pptx#1` | `20.17%` | `21.20%` | `84.30%` | `0.9925` | Embedded OLE workbook preview scaling / crisp 1px gridline subpixel phase (`SSIM 0.9925`). |
| P2 | `test_embedded_zip.pptx#1` | `22.03%` | `27.86%` | `93.67%` | `0.8981` | Small bulleted list line-advance drift (`IoU±1` already `93.67%`). |
| P3 | `layouts.pptx#7` | `17.84%` | `28.95%` | `88.19%` | `0.9885` | Lifted `+12.39pp` in Round 3; remaining gap is `Calibri Light` heading weight vs bundled regular `Carlito`. |
| P3 | `txt-text.pptx#0` | `23.59%` | `29.20%` | `100.00%` | `0.9976` | Lifted `+5.60pp` in Round 3; `IoU±1` is **`100.00%`** (`SSIM 0.9976`), remaining FG gap is 1px thin-stroke glyph AA. |
| P3 | `font-color.pptx#0` | `27.06%` | `29.31%` | `100.00%` | `0.9919` | `IoU±1` is **`100.00%`** (`SSIM 0.9919`); remaining FG gap is subpixel stem hinting vs FreeType autohinter. |
| WontFix (Spec) | `drawing.pptx#8` | `13.49%` | `13.63%` | `91.01%` | `0.3981` | **Headless reference divergence**: ECMA-376 `<a:pattFill>` specifies 8x8 bitmap patterns; the headless reference maps them to diagonal vector hatch lines. `pptx5` follows ECMA-376 literally and will not regress spec fidelity to match hatching. |

---

## 3. Known Headless-Oracle CJK Glyph Drops (2 Excluded Slides)

Both slides remain printed in full parity tables (marked `*`) and counted in suite means, while excluded from per-slide floor failure via `--exclude-known-oracle-cjk-drops`:

- `sample.pptx#0` (`macOS R3 FG 3.77%`, `SSIM 0.9717`): Headless reference drops Traditional Chinese glyphs on host profiles lacking matching CJK fonts while `pptx5` renders them.
- `test.pptx#0` (`macOS R3 FG 3.60%`, `SSIM 0.9718`, `Linux R2 FG 17.16%`): Same Traditional Chinese headless-oracle glyph drop.
