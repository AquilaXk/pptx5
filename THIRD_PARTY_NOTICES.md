# Third-Party Notices

`pptx5` has **zero external Rust runtime or build crate dependencies** (`Cargo.lock` contains only the 11 internal workspace crates).

This repository vendors black-box `.pptx` test fixtures under `tests/fixtures/upstream_samples/` strictly for automated parsing, layout, rendering, round-trip, and regression testing. Every vendored fixture is sourced from permissive open-source repositories (MIT or Apache-2.0 only) and tracked by SHA-256 in `tests/fixtures/upstream_samples/MANIFEST.sha256.tsv`.

## Vendored Test Fixture Sources

| Directory | Upstream Repository | License | Fixtures | Scope |
| :--- | :--- | :--- | ---: | :--- |
| `apache-poi/` | `https://github.com/apache/poi` (`@ae74620de8a8`, 96/96 `test-data/slideshow/` + `integration`, `openxml4j`, `xmldsign`, `poi-ooxml`) | Apache-2.0 | 105 | Real-world XSLF slideshows, SmartArt, cropped bitmaps, artistic effects, embedded audio/video, comments, headers/footers, masters, OLE, tables, charts, signed decks, ClusterFuzz crash/corrupt-ZIP hardening cases |
| `apache-tika/` | `https://github.com/apache/tika` (`@67c71c1e8724`, all unique `.pptx` across `tika-parsers` & `tika-bundles`; 3 byte-identical duplicates of `apache-poi` deduplicated) | Apache-2.0 | 27 | Charts, SmartArt diagram data, embedded PDF/MP3/ZIP/OLE workbooks, comments, master footers/text, WordArt, OCR, signed & OLE-encrypted decks |
| `python-pptx/` | `https://github.com/scanny/python-pptx` (`features/steps/test_files/`, `tests/test_files/`) | MIT | 65 | ECMA-376 unit & acceptance fixtures covering DrawingML fills, lines, effects, charts, tables, placeholders, hyperlinks, OLE objects, notes, themes |
| `PPTX2HTML/` | `https://github.com/g21589/PPTX2HTML` (`samples/`) | MIT | 5 | Multi-slide feature decks (`animation.pptx`, `drawing.pptx`, `objects.pptx`, `sample.pptx`, `text.pptx`) |
| `pptx-renderer/` | `https://github.com/aiden0z/pptx-renderer` (`docs/example/`) | Apache-2.0 | 4 | Embedded `.fntdata` fonts, stale table frames, image crops, complex charts |
| `PPTXjs/` | `https://github.com/meshesha/PPTXjs` (`test/fixtures/`) | MIT | 1 | Multimedia presentation (`Sample_12.pptx`) |
| `pptxtojson_ghpages/` | `https://github.com/pipipi-pikachu/pptxtojson` (`gh-pages`) | MIT | 1 | 19-slide presentation (`test.pptx`) |

**Policy on legacy binary `.ppt`:** `pptx5` is a pure-Rust ECMA-376 OpenXML (`.pptx`) presentation engine. Legacy binary OLE2/PPT97-2003 (`.ppt`) files are intentionally out of scope (rejected Fail-Closed with structured error diagnostics). All 208 unique `.pptx` fixtures above are SHA-256 verified in `tests/fixtures/upstream_samples/MANIFEST.sha256.tsv`.

## Bundled Reference Fonts (`assets/fonts/`)

| Files | Upstream Font Family | License | Notice |
| :--- | :--- | :--- | :--- |
| `Carlito-Regular.ttf`, `Carlito-Bold.ttf`, `Carlito-Italic.ttf`, `Carlito-BoldItalic.ttf` | Carlito (Crosextra metric-compatible sans-serif family) | SIL Open Font License 1.1 (`OFL-1.1`) | Full license text bundled at `assets/fonts/OFL-Carlito.txt` |

All original copyrights and license terms of the upstream fixture and font authors remain intact under their respective MIT, Apache-2.0, and SIL OFL 1.1 licenses.
