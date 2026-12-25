## Summary

<!-- Briefly describe what this change does and why. -->

## Verification Checklist

- [ ] `python3 scripts/cleanroom_audit.py` passes (`violations=0`, `ext_deps=0`, `11/11` `#![forbid(unsafe_code)]`)
- [ ] `cargo fmt --all -- --check` passes
- [ ] `CARGO_BUILD_JOBS=2 cargo clippy --workspace --all-targets --locked -- -D warnings` passes
- [ ] `CARGO_BUILD_JOBS=2 RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` passes
- [ ] `CARGO_BUILD_JOBS=2 cargo test --workspace --locked` passes
- [ ] If `web/` or `pptx5-wasm` changed: deterministic `.wasm` rebuilt, `npm run verify:provenance`, `npm test`, `npm run pack:check`, and `node web/dev-server.mjs --check` pass
- [ ] No external Cargo/npm dependencies, `unsafe` blocks, or hardcoded secrets introduced
