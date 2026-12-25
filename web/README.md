# `@consorsoffice/pptx5-wasm`

Pure-Rust ECMA-376 PowerPoint (`.pptx`) WebAssembly runtime, concrete Canvas2D & WebGPU render sinks, React / Vue / Custom-Element adapters, and full ConsorsOffice sandbox `<iframe>` + `MessagePort` embed protocol (`pptx5-connect`, `host-fonts-v1`, `document-change-events-v1`, 64 MiB transferable `ArrayBuffer` `loadFile`).

## Commands

```bash
npm run build              # Emit dist/*.js, dist/*.d.ts, dist/pptx5_wasm.wasm, PROVENANCE.json
npm run build:wasm         # Recompile crates/pptx5-wasm for wasm32-unknown-unknown + build dist/
npm run verify:provenance  # Fail-Closed SHA-256 verification of all artifacts in PROVENANCE.json
npm test                   # Run Node test suite (WASM DX, ConsorsOffice RPC, 0-LSB native==WASM parity)
npm run dev                # Start zero-dependency CSP-safe Studio dev server (http://127.0.0.1:4175)
npm run pack:check         # Verify publishable npm tarball contents via npm pack --dry-run
```
