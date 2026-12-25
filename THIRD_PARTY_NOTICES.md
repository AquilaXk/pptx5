# Third-Party Notices

`pptx5` has **zero external Rust runtime or build crate dependencies** (`Cargo.lock` contains only the 9 internal workspace crates).

This repository vendors black-box `.pptx` test fixtures under `tests/fixtures/upstream_samples/` strictly for automated parsing, layout, rendering, round-trip, and regression testing. Every vendored fixture is sourced from permissive open-source repositories (MIT or Apache-2.0 only) and tracked by SHA-256 in `tests/fixtures/upstream_samples/MANIFEST.sha256.tsv`.

## Vendored Test Fixture Sources

| Directory | Upstream Repository | License | Fixtures | Scope |
| :--- | :--- | :--- | ---: | :--- |
| `apache-poi/` | `https://github.com/apache/poi` (`test-data/slideshow/`) | Apache-2.0 | 84 | Real-world XSLF slideshows, SmartArt, cropped bitmaps, artistic effects, embedded audio/video, comments, headers/footers, masters, OLE, tables, charts |
| `python-pptx/` | `https://github.com/scanny/python-pptx` (`features/steps/test_files/`, `tests/test_files/`) | MIT | 65 | ECMA-376 unit & acceptance fixtures covering DrawingML fills, lines, effects, charts, tables, placeholders, hyperlinks, OLE objects, notes, themes |
| `PPTX2HTML/` | `https://github.com/g21589/PPTX2HTML` (`samples/`) | MIT | 5 | Multi-slide feature decks (`animation.pptx`, `drawing.pptx`, `objects.pptx`, `sample.pptx`, `text.pptx`) |
| `pptx-renderer/` | `https://github.com/aiden0z/pptx-renderer` (`docs/example/`) | Apache-2.0 | 4 | Embedded `.fntdata` fonts, stale table frames, image crops, complex charts |
| `PPTXjs/` | `https://github.com/meshesha/PPTXjs` (`test/fixtures/`) | MIT | 1 | Multimedia presentation (`Sample_12.pptx`) |
| `pptxtojson_ghpages/` | `https://github.com/pipipi-pikachu/pptxtojson` (`gh-pages`) | MIT | 1 | 19-slide presentation (`test.pptx`) |

All original copyrights and license terms of the upstream fixture authors remain intact under their respective MIT and Apache-2.0 licenses.
