# pptx5 Worst-Slide Quality Queue

This document tracks every gated slide below `30%` Foreground `within16` (`FG_w16`) against the open-source headless reference renderer (`soffice --headless --convert-to pdf` + `pdftoppm -png -r 96`, 210 slides / 103 decks, `PPTX5_FONT_DIR="$PWD/assets/fonts"`), leading with **Linux CI-enforced measurements** alongside macOS measurements, root causes, and Round 3 progress.

> **Policy**: `scripts/visual_parity_slides.py --write-baseline` enforces a monotonic baseline guard that refuses to lower existing per-slide/per-deck baselines or drop slides unless `--allow-regression --reason "..."` is explicitly passed. `.github/workflows/regression.yml` enforces both raised absolute Linux CI floors (`--min-slide-fg-w16 9.5`, `--min-deck-fg-w16 9.5`, `--min-slide-ink-iou 35.0`, `--min-deck-ink-iou 35.0`, `--min-slide-ssim 0.38`, `--min-deck-ssim 0.65`, raised from Round 2's `6.0% / 25.0%`) and per-slide/per-deck baseline ratchets against `docs/visual-baseline.json`.

---

## 1. Round 3 Progress Summary

Round 3 fixed six real rendering and layout root causes across `pptx5-model`, `pptx5-layout`, `pptx5-query`, and `pptx5-engine`:

1. **Standard OOXML Single-Spaced Line Height & Baseline Offset (`> 14pt`)**: Normalized single-spaced line height (`1.20 * em`) and baseline (`0.995 * em`, descent `0.205 * em`) for `> 14pt` non-math runs while preserving native `win_ascent/win_descent` for `<= 14pt` footer/body text (`crates/pptx5-layout/src/lib.rs`). Eliminated systemic `-1px` to `-3px` vertical baseline drift on 18pt–44pt titles and body paragraphs.
2. **Placeholder Type-Family Inheritance Guard**: Prevented `body`/`obj` placeholders (`idx="2"`) from inheriting master `dt`/`ftr`/`sldNum`/`hdr` placeholders in both `pptx5_model::match_placeholder` and `pptx5_engine::dom_placeholders` (`layouts.pptx#7`: Linux `17.84% -> 31.75%` FG, macOS `16.55% -> 28.95%` FG).
3. **Default-Only `<a:bodyPr>` Inheritance**: Ignored default-only `<a:bodyPr rtlCol="0"/>` / `compatLnSpc="1"` / `fromWordArt="0"` overrides so master `anchor="ctr"` inherits properly (`GeomLec1.pptx#7`: Linux `18.83% -> 21.22%`, macOS `23.19% -> 26.40%`).
4. **Hyperlink Run Text Fill**: `<a:hlinkClick>` now sets `text_fill` (`RunPropMask::TEXT_FILL`) alongside `color`, fixing uncolored hyperlinks when parent fill masks override `color` (`txt-text.pptx#0`: `23.59% -> 29.20%` FG on both Linux CI and macOS, `IoU±1` `100.00%`).
5. **RTL Alignment Precedence & UAX #9 Paired Brackets**: Preserved explicit cascaded `algn="l"` on `rtl="1"` paragraphs and implemented UAX #9 Rule N0 paired bracket mirroring in `crates/pptx5-layout/src/bidi_rtl.rs`.
6. **ChartML 3D Stacking, Hidden Axis Ticks & Explicit Empty Categories**: Added `Area3D`/`Bar3D` percent-stacked and stacked Y-axis scaling, mid-category clamping on `Area`/`Area3D`, `<c:tickLblPos val="none"/>` + `<c:majorTickMark val="none"/>` axis hiding, and explicit empty category slot preservation (`cht-chart-type.pptx#0`: Linux `29.84% -> 38.12%` FG, SSIM `0.686 -> 0.7539`).

### Aggregate Impact (210 Slides / 103 Decks)

| Metric | Linux CI R2 | Linux CI R3 (Run `51870973882`) | Linux R3 Delta | macOS R2 | macOS R3 |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Whole-Slide `within16` | `94.954%` | **`95.149%`** | `+0.195pp` | `95.144%` | **`95.346%`** |
| **Foreground `within16`** | `69.036%` | **`72.377%`** | **`+3.341pp`** | `69.240%` | **`72.661%`** |
| **Ink IoU** | `81.678%` | **`85.338%`** | **`+3.660pp`** | `81.795%` | **`85.757%`** |
| **Ink IoU `±1px`** | `90.634%` | **`92.749%`** | **`+2.115pp`** | `90.897%` | **`93.590%`** |
| Mean `MAE` (0–255) | `4.622` | **`4.219`** | **`-0.403`** | `4.352` | **`3.911`** |
| Mean `SSIM` | `0.9316` | **`0.9365`** | **`+0.0049`** | `0.9349` | **`0.9403`** |
| Gated Slides `< 30% FG` (non-CJK) | `24` | **`13`** | **`-11` slides** | `28` | **`10`** (`-18`) |

### Major Slides Lifted Above `30% FG` in Round 3

| Slide | Linux R2 -> R3 FG | Linux `IoU±1` | macOS R2 -> R3 FG | Primary Fix |
| :--- | ---: | ---: | ---: | :--- |
| `layouts.pptx#0` | `30.49% -> 60.69%` (`+30.20pp`) | `99.98%` | `29.18% -> 57.16%` | `>14pt` line-height/baseline |
| `testPPT_custom_props.pptx#0` | `24.50% -> 53.42%` (`+28.92pp`) | `99.61%` | `24.50% -> 53.42%` | `>14pt` line-height/baseline |
| `testPPT.pptx#0` | `30.83% -> 59.55%` (`+28.72pp`) | `99.38%` | `29.80% -> 57.39%` | `>14pt` line-height/baseline |
| `OverlappingRelations.pptx#0` | `28.88% -> 56.16%` (`+27.28pp`) | `99.96%` | `28.88% -> 56.16%` | `>14pt` line-height/baseline |
| `testPPTX_Thumbnail.pptx#0` | `29.67% -> 52.76%` (`+23.09pp`) | `98.80%` | `29.09% -> 51.09%` | `>14pt` line-height/baseline |
| `bug58144-headers-footers-2007.pptx#0` | `33.39% -> 56.40%` (`+23.01pp`) | `100.00%` | `29.03% -> 47.59%` | `>14pt` line-height/baseline |
| `sections-replies fixture #2` | `21.77% -> 43.79%` (`+22.02pp`) | `100.00%` | `21.77% -> 43.79%` | `>14pt` line-height/baseline |
| `sections-replies fixture #1` | `23.28% -> 44.38%` (`+21.10pp`) | `100.00%` | `23.28% -> 44.38%` | `>14pt` line-height/baseline |
| `sample.pptx#1` (apache-poi) | `29.39% -> 48.40%` (`+19.01pp`) | `92.06%` | `28.16% -> 46.11%` | `>14pt` line-height/baseline |
| `layouts.pptx#1` | `20.72% -> 38.51%` (`+17.79pp`) | `90.07%` | `19.51% -> 36.50%` | `>14pt` line-height/baseline |
| `SampleShow.pptx#1` | `26.24% -> 41.43%` (`+15.19pp`) | `87.81%` | `25.62% -> 39.88%` | `>14pt` line-height/baseline |
| `layouts.pptx#7` | `17.84% -> 31.75%` (`+13.91pp`) | `88.52%` | `16.55% -> 28.95%` | Placeholder type-family guard |
| `layouts.pptx#9` | `24.06% -> 35.54%` (`+11.48pp`) | `91.24%` | `22.50% -> 33.32%` | `>14pt` line-height/baseline |
| `cht-chart-type.pptx#0` | `29.84% -> 38.12%` (`+8.28pp`) | `80.07%` | `30.98% -> 37.68%` | ChartML Area3D/hidden axis |

---

## 2. Active Quality Queue (Remaining 13 Linux CI Gated Slides `< 30% FG`)

| Priority | Slide | Linux R3 FG | Linux `IoU±1` | Linux SSIM | macOS R3 FG | Root Cause & Next Engineering Action |
| :---: | :--- | ---: | ---: | ---: | ---: | :--- |
| P1 | `testComment.pptx#0` | `10.12%` | `36.86%` | `0.9746` | `57.55%` | Lifted `7.63% -> 10.12%` on Linux and `25.75% -> 57.55%` on macOS; remaining Linux gap is Liberation/Carlito fontconfig substitution for default `Arial` in Linux headless converter. |
| P1 | `line-chart.pptx#0` | `14.17%` | `44.98%` | `0.8849` | `19.76%` | Lifted `10.28% -> 14.17%` on Linux; chart plot-area auto-margin & legend width vs headless reference, plus thin 2.25pt line AA shifts by 1–2px. |
| P1 | `objects.pptx#11` | `14.70%` | `44.06%` | `0.9568` | `23.89%` | Thin stroked callouts/connectors and small text baseline alignment inside diagram shapes. |
| P1 | `copy-slide-demo.pptx#0` | `16.60%` | `44.18%` | `0.9866` | `34.19%` | Linux Fontconfig `Arial` vs `Carlito` metric divergence on short centered text (`macOS R3` already `34.19%`). |
| P2 | `testPPT_oleWorkbook.pptx#1` | `17.89%` | `71.58%` | `0.9906` | `21.20%` | Embedded OLE workbook preview scaling / crisp 1px gridline subpixel phase (`SSIM 0.9906`). |
| P2 | `bug65673.pptx#0` | `20.79%` | `44.12%` | `0.9861` | `31.25%` | Linux Fontconfig horizontal advance width drift on narrow caption text (`macOS R3` already `31.25%`). |
| P2 | `cht-category-access.pptx#0` | `20.94%` | `61.60%` | `0.8455` | `21.13%` | Clustered column plot-area margins, bar gap width, and axis tick label placement vs headless reference. |
| P2 | `ae.ac.uaeu.faculty_nafaachbili_GeomLec1.pptx#7` | `21.22%` | `48.39%` | `0.7706` | `26.40%` | Mixed RTL/LTR math-like text box wrapping and residual font advance differences vs reference serif fallback. |
| P2 | `testPPT_comment.pptx#0` | `22.00%` | `51.59%` | `0.9915` | `42.84%` | Linux Fontconfig heading advance width vs bundled `Carlito` (`macOS R3` already `42.84%`). |
| P2 | `test_embedded_zip.pptx#1` | `27.82%` | `93.54%` | `0.8977` | `27.86%` | Small bulleted list line-advance drift (`IoU±1` already `93.54%`). |
| P3 | `txt-text.pptx#0` | `29.20%` | `100.00%` | `0.9974` | `29.20%` | Lifted `+5.61pp` in Round 3; `IoU±1` is **`100.00%`** (`SSIM 0.9974`), remaining FG gap is 1px thin-stroke glyph AA. |
| P3 | `font-color.pptx#0` | `29.31%` | `100.00%` | `0.9919` | `29.31%` | `IoU±1` is **`100.00%`** (`SSIM 0.9919`); remaining FG gap is subpixel stem hinting vs FreeType autohinter. |
| WontFix (Spec) | `drawing.pptx#8` | `13.63%` | `91.01%` | `0.3981` | `13.63%` | **Headless reference divergence**: ECMA-376 `<a:pattFill>` specifies 8x8 bitmap patterns; the headless reference maps them to diagonal vector hatch lines. `pptx5` follows ECMA-376 literally and will not regress spec fidelity to match hatching. |

---

## 3. Known Headless-Oracle CJK Glyph Drops (2 Excluded Slides)

Both slides remain printed in full parity tables (marked `*`) and counted in suite means, while excluded from per-slide floor failure via `--exclude-known-oracle-cjk-drops`:

- `sample.pptx#0` (`Linux R3 FG 17.24%`, `macOS R3 FG 3.77%`, `SSIM 0.9717`): Headless reference drops Traditional Chinese glyphs on host profiles lacking matching CJK fonts while `pptx5` renders them.
- `test.pptx#0` (`Linux R3 FG 17.18%`, `macOS R3 FG 3.60%`, `SSIM 0.9718`): Same Traditional Chinese headless-oracle glyph drop.
