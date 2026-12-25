## Summary

<!-- Briefly describe what this change does and why. -->

## Related Issue

Fixes #<!-- issue number if applicable -->

## Verification Checklist

- [ ] `python3 scripts/hygiene_audit.py` passes (`violations=0`, `ext_deps=0`, `11/11` `#![forbid(unsafe_code)]`)
- [ ] `python3 scripts/public_api_snapshot.py --check` passes
- [ ] `cargo fmt --all -- --check` passes
- [ ] `CARGO_BUILD_JOBS=2 cargo clippy --workspace --all-targets --locked -- -D warnings` passes
- [ ] `CARGO_BUILD_JOBS=2 RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` passes
- [ ] `CARGO_BUILD_JOBS=2 cargo test --workspace --locked` passes
- [ ] If `web/` or `pptx5-wasm` changed: deterministic `.wasm` rebuilt, `npm run verify:provenance`, `npm test`, and `node web/dev-server.mjs --check` pass
- [ ] No external Cargo or web runtime dependencies, `unsafe` blocks, or hardcoded secrets introduced
