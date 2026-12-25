# pptx5 Corpus Feature Coverage Matrix

Generated deterministically by `python3 scripts/corpus_feature_matrix.py --update` and verified in CI via `--check`.

- **Total fixtures**: `223` `.pptx` decks (`208` upstream corpus + `15` targeted clean-room fixtures, `1073` total slides).
- **Per-file tags**: `tests/fixtures/corpus_feature_tags.tsv`.

## Feature x Sample Coverage Matrix

| Feature Tag | OOXML Scope | Upstream Decks | Targeted Decks | Total Decks | Minimum Gate | Status |
| :--- | :--- | ---: | ---: | ---: | ---: | :---: |
| `shapes` | DrawingML auto-shapes / text boxes (`p:sp`) | `196` | `15` | **`211`** | `>= 50` | PASS |
| `groups` | Nested group shapes (`p:grpSp`) | `196` | `15` | **`211`** | `>= 20` | PASS |
| `tables` | DrawingML tables (`a:tbl`) | `193` | `15` | **`208`** | `>= 20` | PASS |
| `charts` | Native ChartML charts (`ppt/charts/chart*.xml`) | `39` | `15` | **`54`** | `>= 15` | PASS |
| `chartex` | ChartEx modern charts (`cx:chart` / `chartEx*.xml`) | `0` | `3` | **`3`** | `>= 3` | PASS |
| `smartart` | SmartArt diagrams (`ppt/diagrams/data*.xml`) | `15` | `3` | **`18`** | `>= 5` | PASS |
| `uncached_smartart` | SmartArt without cached `drawing*.xml` (live solver) | `0` | `3` | **`3`** | `>= 3` | PASS |
| `animations` | SMIL timing trees (`p:timing`) | `45` | `0` | **`45`** | `>= 10` | PASS |
| `transitions` | Slide transitions (`p:transition`) | `29` | `0` | **`29`** | `>= 5` | PASS |
| `media` | Embedded raster/vector media (`ppt/media/`) | `88` | `0` | **`88`** | `>= 30` | PASS |
| `math` | Office MathML (`m:oMath` / `a14:m`) | `1` | `3` | **`4`** | `>= 3` | PASS |
| `ink` | Digital ink strokes (`ppt/ink/` / `inkML`) | `2` | `3` | **`5`** | `>= 4` | PASS |
| `embedded_fonts` | Embedded font parts (`ppt/fonts/` / `embeddedFontLst`) | `2` | `3` | **`5`** | `>= 4` | PASS |
| `comments` | Slide comments (`ppt/comments/`) | `5` | `0` | **`5`** | `>= 3` | PASS |
| `masters` | Slide masters (`ppt/slideMasters/`) | `196` | `15` | **`211`** | `>= 100` | PASS |
| `wordart` | WordArt text warps (`a:prstTxWarp`) | `35` | `0` | **`35`** | `>= 3` | PASS |
| `hyperlinks` | Action hyperlinks (`a:hlinkClick`) | `31` | `0` | **`31`** | `>= 15` | PASS |
| `notes` | Speaker notes slides (`ppt/notesSlides/`) | `45` | `15` | **`60`** | `>= 15` | PASS |

## Targeted Sparse-Feature Fixtures (`tests/fixtures/targeted_samples/`)

Added to eliminate historical corpus skew in `ink`, `embedded_fonts`, `math`, `chartex`, and `uncached_smartart` while keeping `tests/fixtures/upstream_samples/` strictly immutable.

| Fixture | Slides | Detected Feature Tags |
| :--- | ---: | :--- |
| `chartex_boxwhisker_histogram.pptx` | `3` | `chartex`, `charts`, `groups`, `masters`, `notes`, `shapes`, `tables` |
| `chartex_treemap_sunburst.pptx` | `3` | `chartex`, `charts`, `groups`, `masters`, `notes`, `shapes`, `tables` |
| `chartex_waterfall_funnel.pptx` | `3` | `chartex`, `charts`, `groups`, `masters`, `notes`, `shapes`, `tables` |
| `embedded_font_bold_carlito.pptx` | `3` | `charts`, `embedded_fonts`, `groups`, `masters`, `notes`, `shapes`, `tables` |
| `embedded_font_multislide_carlito.pptx` | `3` | `charts`, `embedded_fonts`, `groups`, `masters`, `notes`, `shapes`, `tables` |
| `embedded_font_regular_carlito.pptx` | `3` | `charts`, `embedded_fonts`, `groups`, `masters`, `notes`, `shapes`, `tables` |
| `ink_freehand_callouts.pptx` | `3` | `charts`, `groups`, `ink`, `masters`, `notes`, `shapes`, `tables` |
| `ink_highlighter_strokes.pptx` | `3` | `charts`, `groups`, `ink`, `masters`, `notes`, `shapes`, `tables` |
| `ink_multistroke_annotations.pptx` | `3` | `charts`, `groups`, `ink`, `masters`, `notes`, `shapes`, `tables` |
| `math_integral_summation.pptx` | `3` | `charts`, `groups`, `masters`, `math`, `notes`, `shapes`, `tables` |
| `math_quadratic_formula.pptx` | `3` | `charts`, `groups`, `masters`, `math`, `notes`, `shapes`, `tables` |
| `math_radical_exponent.pptx` | `3` | `charts`, `groups`, `masters`, `math`, `notes`, `shapes`, `tables` |
| `uncached_smartart_cycle_radial.pptx` | `3` | `charts`, `groups`, `masters`, `notes`, `shapes`, `smartart`, `tables`, `uncached_smartart` |
| `uncached_smartart_hierarchy_org.pptx` | `3` | `charts`, `groups`, `masters`, `notes`, `shapes`, `smartart`, `tables`, `uncached_smartart` |
| `uncached_smartart_process_chevron.pptx` | `3` | `charts`, `groups`, `masters`, `notes`, `shapes`, `smartart`, `tables`, `uncached_smartart` |
