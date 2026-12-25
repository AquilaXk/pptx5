#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

export PPTX5_FONT_DIR="${PPTX5_FONT_DIR:-$ROOT/assets/fonts}"

echo "[1/6] Running hygiene, formatting, strict clippy, and rustdoc..."
python3 scripts/hygiene_audit.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked

echo "[2/6] Running workspace tests and executable doctests..."
cargo test --workspace --all-targets --locked
cargo test --workspace --doc --locked

echo "[3/6] Building native release CLI (pptx5_cli)..."
cargo build --release -p pptx5-cli --bin pptx5_cli --locked

echo "[4/6] Running self-contained visual & determinism gate..."
GATE_DIR="$(mktemp -d)"
trap 'rm -rf "$GATE_DIR"' EXIT
./target/release/pptx5_cli init-sample -o "$GATE_DIR/sample.pptx"
./target/release/pptx5_cli validate "$GATE_DIR/sample.pptx"
./target/release/pptx5_cli roundtrip "$GATE_DIR/sample.pptx" "$GATE_DIR/sample_rt.pptx" "$GATE_DIR/rt.svg"
./target/release/pptx5_cli render "$GATE_DIR/sample.pptx" 0 "$GATE_DIR/a.png" "$GATE_DIR/a.svg" 96
./target/release/pptx5_cli render "$GATE_DIR/sample_rt.pptx" 0 "$GATE_DIR/b.png" "$GATE_DIR/b.svg" 96
./target/release/pptx5_cli render-diff "$GATE_DIR/a.png" "$GATE_DIR/b.png" --threshold 2.0
./target/release/pptx5_cli export-pdf "$GATE_DIR/sample.pptx" "$GATE_DIR/a.pdf"
./target/release/pptx5_cli export-pdf "$GATE_DIR/sample.pptx" "$GATE_DIR/b.pdf"
cmp -s "$GATE_DIR/a.pdf" "$GATE_DIR/b.pdf"

echo "[5/6] Building deterministic wasm32-unknown-unknown binary & npm ESM bundle..."
RUSTFLAGS="--remap-path-prefix=${ROOT}=/pptx5 --remap-path-prefix=${HOME}=/home" \
  cargo build --release -p pptx5-wasm --target wasm32-unknown-unknown --locked
node web/build.mjs
npm run verify:provenance

echo "[6/6] Running npm E2E, tarball pack check, dev-server check, and WASM runtime verification..."
npm test
npm run pack:check
node web/dev-server.mjs --check
PPTX5_WASM_PATH="$ROOT/target/wasm32-unknown-unknown/release/pptx5_wasm.wasm" \
  node scripts/verify_wasm_runtime.mjs

echo "ALL_BUILDS_AND_TESTS_PASSED"
