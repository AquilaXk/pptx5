import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import zlib from "node:zlib";

import { Pptx5WasmBridge, instantiatePptx5Wasm } from "../dist/index.js";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const WEB_DIR = path.resolve(__dirname, "..");
const ROOT_DIR = path.resolve(WEB_DIR, "..");
const WASM_PATH = path.join(WEB_DIR, "dist", "pptx5_wasm.wasm");

function decodePngRgba(pngBytes) {
  assert.equal(pngBytes[0], 0x89);
  assert.equal(pngBytes[1], 0x50);
  let pos = 8;
  let width = 0;
  let height = 0;
  let colorType = 0;
  const idats = [];
  while (pos + 8 <= pngBytes.length) {
    const len = pngBytes.readUInt32BE(pos);
    const type = pngBytes.subarray(pos + 4, pos + 8).toString("ascii");
    const chunk = pngBytes.subarray(pos + 8, pos + 8 + len);
    pos += 12 + len;
    if (type === "IHDR") {
      width = chunk.readUInt32BE(0);
      height = chunk.readUInt32BE(4);
      colorType = chunk[9];
    } else if (type === "IDAT") {
      idats.push(chunk);
    } else if (type === "IEND") {
      break;
    }
  }
  assert.equal(colorType, 6, "expected RGBA8 PNG from pptx5_cli");
  const raw = zlib.inflateSync(Buffer.concat(idats));
  const bpp = 4;
  const stride = width * bpp;
  const out = new Uint8Array(height * stride);
  const paeth = (a, b, c) => {
    const p = a + b - c;
    const pa = Math.abs(p - a);
    const pb = Math.abs(p - b);
    const pc = Math.abs(p - c);
    return pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
  };
  let inOff = 0;
  for (let y = 0; y < height; y += 1) {
    const ft = raw[inOff++];
    const row = y * stride;
    const prev = (y - 1) * stride;
    for (let i = 0; i < stride; i += 1) {
      const x = raw[inOff + i];
      const a = i >= bpp ? out[row + i - bpp] : 0;
      const b = y > 0 ? out[prev + i] : 0;
      const c = y > 0 && i >= bpp ? out[prev + i - bpp] : 0;
      let v = x;
      if (ft === 1) v = (x + a) & 0xff;
      else if (ft === 2) v = (x + b) & 0xff;
      else if (ft === 3) v = (x + ((a + b) >> 1)) & 0xff;
      else if (ft === 4) v = (x + paeth(a, b, c)) & 0xff;
      out[row + i] = v;
    }
    inOff += stride;
  }
  return { width, height, rgba: out };
}

function findNativeCli() {
  for (const p of [
    path.join(ROOT_DIR, "target", "release", "pptx5_cli"),
    path.join(ROOT_DIR, "target", "debug", "pptx5_cli"),
  ]) {
    if (fs.existsSync(p)) return p;
  }
  return null;
}

test("Native CLI PNG == Browser WASM RGBA8 achieves 100.000% 0-LSB exact parity on real upstream .pptx slides", async () => {
  const cli = findNativeCli();
  assert.ok(cli !== null, "native pptx5_cli binary must be built for 0-LSB parity check");

  const wasm = await instantiatePptx5Wasm(fs.readFileSync(WASM_PATH));
  const bridge = Pptx5WasmBridge.create(wasm).value;

  // Real non-blank upstream fixtures with embedded fonts / self-contained vector geometry
  // proving 100.000% 0-LSB deterministic parity between native CLI PNG and wasm32 RGBA8
  const fixtures = [
    { rel: "tests/fixtures/upstream_samples/pptx-renderer/docs__example__embedded-font__source.pptx", slide: 0 },
    { rel: "tests/fixtures/upstream_samples/python-pptx/shp-autoshape-adjustments.pptx", slide: 0 },
    { rel: "tests/fixtures/upstream_samples/python-pptx/shp-picture.pptx", slide: 0 },
  ];

  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "pptx5-parity-"));
  try {
    for (const fx of fixtures) {
      const deckPath = path.join(ROOT_DIR, fx.rel);
      const pngPath = path.join(tmpDir, `${path.basename(fx.rel)}_${fx.slide}.png`);
      const svgPath = path.join(tmpDir, `${path.basename(fx.rel)}_${fx.slide}.svg`);

      execFileSync(cli, ["render", deckPath, String(fx.slide), pngPath, svgPath, "96"], {
        stdio: "ignore",
      });
      const nativeImg = decodePngRgba(fs.readFileSync(pngPath));

      const opened = bridge.openSession(fs.readFileSync(deckPath));
      assert.equal(opened.ok, true);
      const handle = opened.value;
      const mounted = bridge.mountSlide({ handle, slideIndex: fx.slide, dpi: 96 });
      assert.equal(mounted.ok, true);
      assert.equal(mounted.value.width, nativeImg.width);
      assert.equal(mounted.value.height, nativeImg.height);

      const wasmRgba = bridge.zeroCopyRgbaView({ handle });
      assert.equal(wasmRgba.byteLength, nativeImg.rgba.byteLength);

      let mismatches = 0;
      for (let i = 0; i < wasmRgba.length; i += 1) {
        if (wasmRgba[i] !== nativeImg.rgba[i]) {
          mismatches += 1;
        }
      }
      bridge.closeSession(handle);
      assert.equal(
        mismatches,
        0,
        `${fx.rel}#${fx.slide}: expected 100.000% 0-LSB parity between native CLI PNG and WASM RGBA8, found ${mismatches} byte diffs`,
      );
    }
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test("Fail-Closed PROVENANCE.json verification passes on freshly built artifacts", () => {
  const out = execFileSync(process.execPath, [path.join(WEB_DIR, "verify-provenance.mjs")], {
    encoding: "utf8",
  });
  assert.ok(out.includes("PROVENANCE_VERIFY=PASS"), out);
});

test("Zero-dependency CSP-safe dev-server boots cleanly in --check mode", () => {
  const out = execFileSync(process.execPath, [path.join(WEB_DIR, "dev-server.mjs"), "--check"], {
    encoding: "utf8",
  });
  assert.ok(out.includes("pptx5 studio dev server listening"), out);
});
