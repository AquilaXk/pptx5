# Contributing to pptx5

Thank you for your interest in contributing to `pptx5`. This project is a zero-external-dependency pure-Rust ECMA-376 PresentationML (`.pptx`) engine, renderer, query optimizer, and WebAssembly runtime.

## Core Engineering Invariants

Every pull request must preserve the following invariants:

1. **Zero External Dependencies**: `Cargo.lock` must contain workspace crates only, and `web/package.json` must remain zero-dependency.
2. **Safe Rust Everywhere**: All 11 workspace crates enforce `forbid(unsafe_code)` with zero `allow(unsafe_code)` and zero `unsafe` blocks. Do not introduce `unsafe` code.
3. **Production Error Hygiene**: Zero `.unwrap()`, `todo!()`, or `unimplemented!()` in library production code. All untrusted input paths (OPC/ZIP, XML, image/font/vector codecs) must fail closed with explicit size, entry, and recursion limits.
4. **Spec-Compliant Engineering**: Implement against the ECMA-376 specification and standard algorithms without copying identifiers or source code from external implementations. Keep third-party test fixture and font attributions strictly inside `THIRD_PARTY_NOTICES.md`.

## Local Development Workflow

1. Fork the repository and create a short-lived branch (`feat/...`, `fix/...`, `perf/...`, `docs/...`).
2. Keep changes focused and include unit or integration tests covering the behavior change.
3. Run the verification suite before opening a pull request:

```bash
python3 scripts/hygiene_audit.py
cargo fmt --all -- --check
CARGO_BUILD_JOBS=2 cargo clippy --workspace --all-targets --locked -- -D warnings
CARGO_BUILD_JOBS=2 RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
CARGO_BUILD_JOBS=2 cargo test --workspace --locked
```

4. If your change alters any public library API or crate manifest:

```bash
# Verify deterministic public API snapshot (pass --update when changes are intentional)
python3 scripts/public_api_snapshot.py --check

# Inspect or run SemVer compatibility checks across the 9 publishable library crates
./scripts/run_semver_checks.sh --print-plan

# Inspect topological publish order or validate workspace packaging (dry-run only locally)
./scripts/publish_crates.sh --list
./scripts/publish_crates.sh --dry-run
```

5. If your change touches `crates/pptx5-wasm` or `web/`:

```bash
CARGO_BUILD_JOBS=2 RUSTFLAGS="--remap-path-prefix=$PWD=/pptx5 --remap-path-prefix=$HOME=/home" \
  cargo build --release -p pptx5-wasm --target wasm32-unknown-unknown --locked
npm run build
npm run verify:provenance
npm test
node web/dev-server.mjs --check
```

## License Agreement

By contributing to `pptx5`, you agree that your contributions will be dual-licensed under `MIT OR Apache-2.0`, as specified in [LICENSE](LICENSE).
