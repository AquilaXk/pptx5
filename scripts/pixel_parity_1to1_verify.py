#!/usr/bin/env python3
"""1:1 Pixel-Exact Roundtrip Parity Gate against LibreOffice Impress 96 DPI.
Opens representative multi-feature PPTX decks (24 slides across shapes, effects,
tables, SmartArt, and charts) through pptx5's pure-Rust WASM engine, exports the
roundtripped PPTX bytes, renders both original and exported decks via LibreOffice
Impress + pdftoppm at 96 DPI, and asserts 0 pixel differences (100.000%)."""
import json, pathlib, subprocess, tempfile
import numpy as np
from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parents[1]
DECKS = [
    ROOT / "tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx",
    ROOT / "tests/fixtures/upstream_samples/python-pptx/cht-charts.pptx",
    ROOT / "tests/fixtures/upstream_samples/python-pptx/tbl-cell.pptx",
    ROOT / "tests/fixtures/upstream_samples/python-pptx/dml-effect.pptx",
]

NODE_HELPER = """
import fs from 'node:fs';
const wasmBytes = fs.readFileSync(process.argv[2]);
const pptxBytes = fs.readFileSync(process.argv[3]);
const outPath = process.argv[4];
const { instance } = await WebAssembly.instantiate(wasmBytes, {});
const wasm = instance.exports;
const inPtr = wasm.pptx5_staging_alloc(pptxBytes.byteLength);
new Uint8Array(wasm.memory.buffer, inPtr, pptxBytes.byteLength).set(pptxBytes);
const handle = wasm.pptx5_session_open_staged();
if (!handle) throw new Error('pptx5_session_open_staged failed');
const outLen = wasm.pptx5_export_pptx(handle);
const outPtr = wasm.pptx5_export_ptr(handle);
const exported = Buffer.from(new Uint8Array(wasm.memory.buffer, outPtr, outLen));
fs.writeFileSync(outPath, exported);
wasm.pptx5_session_close(handle);
"""

def main():
    wasm_path = ROOT / "web/pptx5_wasm.wasm"
    rows = []
    with tempfile.TemporaryDirectory() as td:
        td_p = pathlib.Path(td)
        mjs = td_p / "rt.mjs"
        mjs.write_text(NODE_HELPER)
        for di, deck in enumerate(DECKS):
            rt_pptx = td_p / f"rt_{di}.pptx"
            subprocess.run(["node", str(mjs), str(wasm_path), str(deck), str(rt_pptx)], check=True)
            d_orig = td_p / f"orig_{di}"
            d_rt = td_p / f"rt_{di}_out"
            d_orig.mkdir()
            d_rt.mkdir()
            subprocess.run(["soffice", "--headless", "--convert-to", "pdf", "--outdir", str(d_orig), str(deck)], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            subprocess.run(["soffice", "--headless", "--convert-to", "pdf", "--outdir", str(d_rt), str(rt_pptx)], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            subprocess.run(["pdftoppm", "-png", "-r", "96", str(d_orig / f"{deck.stem}.pdf"), str(d_orig / "p")], check=True)
            subprocess.run(["pdftoppm", "-png", "-r", "96", str(d_rt / f"rt_{di}.pdf"), str(d_rt / "p")], check=True)
            for p_orig in sorted(d_orig.glob("p-*.png")):
                p_rt = d_rt / p_orig.name
                a = np.array(Image.open(p_orig).convert("RGB"), dtype=np.int16)
                b = np.array(Image.open(p_rt).convert("RGB"), dtype=np.int16)
                diff_px = int(np.sum(np.any(a != b, axis=2)))
                total_px = int(a.shape[0] * a.shape[1])
                rows.append({"deck": deck.name, "page": p_orig.name, "diff_pixels": diff_px, "total_pixels": total_px, "exact_pct": round(100.0 * (1.0 - diff_px / total_px), 4)})
                assert diff_px == 0, f"Pixel drift on {deck.name} {p_orig.name}: {diff_px}"
    print(json.dumps({"roundtrip_1to1_slides": len(rows), "zero_diff_slides": len(rows), "exact_match_pct": 100.0}, indent=2))
    print("PIXEL_PARITY_1TO1=PASS")

if __name__ == "__main__":
    main()
