# pptx5 Coverage-Guided Fuzzing (`cargo-fuzz` / libFuzzer)

This directory is excluded from the root Cargo workspace (`exclude = ["fuzz"]`) so the root `Cargo.lock` keeps zero external runtime dependencies while enabling coverage-guided libFuzzer testing on every untrusted input boundary.

## Targets

| Target | Boundary Covered |
| :--- | :--- |
| `fuzz_opc_package` | ZIP / OPC reader, fail-closed `ArchiveLimits`, `audit_opc_package`, repack roundtrip |
| `fuzz_xml_parse_roundtrip` | SWAR XML prescan, DOM parse, namespace-URI scope resolution, OOXML canonicalization, lossless re-serialization |
| `fuzz_pptx_decode` | `PresentationSession::open`, validation, inspection, accessibility audit, Markdown outline, BM25 indexing |
| `fuzz_layout_render` | Full slide layout, query compilation, 24 DPI 4x4 MSAA rasterization, SVG export, and unified PDF 1.7 export |

## Running Locally

```bash
rustup toolchain install nightly
cargo install cargo-fuzz
cargo +nightly fuzz run fuzz_opc_package -- -max_total_time=60
cargo +nightly fuzz run fuzz_xml_parse_roundtrip -- -max_total_time=60
cargo +nightly fuzz run fuzz_pptx_decode -- -max_total_time=60
cargo +nightly fuzz run fuzz_layout_render -- -max_total_time=60
```
