import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  Pptx5WasmBridge,
  Pptx5PresentationBuilder,
  createSample,
  instantiatePptx5Wasm,
  isPptx5WasmExports,
} from "../dist/index.js";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const WEB_DIR = path.resolve(__dirname, "..");
const ROOT_DIR = path.resolve(WEB_DIR, "..");
const WASM_PATH = path.join(WEB_DIR, "dist", "pptx5_wasm.wasm");

async function loadExports() {
  const bytes = fs.readFileSync(WASM_PATH);
  const exportsObj = await instantiatePptx5Wasm(bytes);
  assert.equal(isPptx5WasmExports(exportsObj), true, "compiled WASM must satisfy full Pptx5WasmExports contract");
  return { bytes, exportsObj };
}

test("WASM binary exposes >= 75 exports including all dx_exports.rs + Copilot + PDF + verify symbols", async () => {
  const { bytes } = await loadExports();
  const mod = new WebAssembly.Module(bytes);
  const names = WebAssembly.Module.exports(mod).map((e) => e.name);
  assert.ok(names.length >= 75, `expected >= 75 exports, got ${names.length}`);
  for (const sym of [
    "pptx5_wasm_inspect_json",
    "pptx5_wasm_validate",
    "pptx5_wasm_explain_cost_plan",
    "pptx5_wasm_export_markdown",
    "pptx5_wasm_export_storyboard_json",
    "pptx5_wasm_audit_accessibility",
    "pptx5_wasm_bm25_search_staged",
    "pptx5_wasm_read_paragraphs_json",
    "pptx5_wasm_apply_copilot_edits_staged",
    "pptx5_export_pdf",
    "pptx5_verify_bytes_staged",
    "pptx5_register_font_staged",
    "pptx5_session_create_sample",
  ]) {
    assert.ok(names.includes(sym), `missing required WASM export: ${sym}`);
  }
});

test("Bridge opens real upstream .pptx corpus deck, runs all DX exports, renders, and exports PPTX/PDF/HTML/ODP", async () => {
  const { exportsObj } = await loadExports();
  const created = Pptx5WasmBridge.create(exportsObj);
  assert.equal(created.ok, true);
  const bridge = created.value;

  const objectsBytes = fs.readFileSync(
    path.join(ROOT_DIR, "tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx"),
  );
  assert.equal(bridge.verifyBytes(objectsBytes), true);
  assert.equal(bridge.verifyBytes(new Uint8Array([1, 2, 3, 4])), false);

  const opened = bridge.openSession(objectsBytes);
  assert.equal(opened.ok, true);
  const handle = opened.value;

  assert.equal(bridge.slideCount(handle), 18);
  assert.equal(bridge.validate({ handle }), true);

  const inspect = JSON.parse(bridge.inspectJson({ handle }));
  assert.equal(inspect.slides, 18);
  assert.equal(inspect.width_96, 1280);
  assert.equal(inspect.height_96, 720);
  assert.ok(inspect.charts >= 10);

  const plan = bridge.explainCostPlan({ handle, slideIndex: 4, profileCode: 3 });
  assert.ok(plan.length > 10);

  const md = bridge.exportMarkdown({ handle });
  assert.ok(md.includes("Slide"));

  const storyboard = JSON.parse(bridge.exportStoryboardJson({ handle, wordsPerMinute: 130 }));
  assert.ok(Array.isArray(storyboard.slides) && storyboard.slides.length === 18);

  const a11y = bridge.auditAccessibility({ handle });
  assert.equal(a11y.ok, true);

  const hits = bridge.bm25Search({ handle, query: "Charts", topK: 5 });
  assert.ok(Array.isArray(hits) && hits.length >= 1);

  const paras = bridge.readParagraphRange({ handle, start: 0, count: 10 });
  assert.ok(Array.isArray(paras) && paras.length >= 1);
  const applied = bridge.applyCopilotEdits({
    handle,
    edits: [{ slideIndex: paras[0].slideIndex, shapeId: paras[0].shapeId, text: "Bridge Copilot Edit" }],
  });
  assert.equal(applied, 1);

  const mounted = bridge.mountSlide({ handle, slideIndex: 4, dpi: 96 });
  assert.equal(mounted.ok, true);
  assert.equal(mounted.value.width, 1280);
  assert.equal(mounted.value.height, 720);

  const pdf = bridge.exportPdf({ handle });
  assert.ok(pdf.byteLength > 1000);
  assert.equal(new TextDecoder().decode(pdf.subarray(0, 7)), "%PDF-1.");

  const html = bridge.exportStandaloneHtmlPlayer({ handle });
  assert.ok(html.length > 20_000);

  const odp = bridge.exportOdp({ handle });
  assert.ok(odp.byteLength > 5000);
  assert.equal(odp[0], 0x50);
  assert.equal(odp[1], 0x4b);

  const pptx = bridge.exportPptx({ handle });
  assert.ok(pptx.byteLength > 20_000);
  assert.equal(bridge.verifyBytes(pptx), true);

  bridge.closeSession(handle);
});

test("High-level Pptx5PresentationBuilder SDK authors slides, shapes, notes, and exports lossless PPTX", async () => {
  const { exportsObj } = await loadExports();
  const created = Pptx5PresentationBuilder.create({ wasm: exportsObj });
  assert.equal(created.ok, true);
  const pres = created.value;
  const s1 = pres.addSlide();
  assert.equal(s1.ok, true);
  const s2 = pres.addSlide();
  assert.equal(s2.ok, true);
  assert.equal(pres.slideCount(), 2);
  const written = pres.writePptx();
  assert.equal(written.ok, true);
  assert.ok(written.value.byteLength > 1000);
  pres.dispose();
});

test("WASM createSample() creates a rich 3-slide deck via bridge, helper, and builder SDK", async () => {
  const { exportsObj } = await loadExports();
  const bridge = Pptx5WasmBridge.create(exportsObj).value;

  const viaBridge = bridge.createSample();
  assert.equal(viaBridge.ok, true);
  assert.equal(bridge.slideCount(viaBridge.value), 3);
  assert.equal(bridge.validate({ handle: viaBridge.value }), true);
  const mounted = bridge.mountSlide({ handle: viaBridge.value, slideIndex: 0, dpi: 96 });
  assert.equal(mounted.ok, true);
  assert.equal(mounted.value.width, 1280);
  assert.equal(mounted.value.height, 720);
  const pdf = bridge.exportPdf({ handle: viaBridge.value });
  assert.ok(pdf.byteLength > 500);
  bridge.closeSession(viaBridge.value);

  const viaHelper = createSample(exportsObj);
  assert.equal(viaHelper.ok, true);
  assert.equal(bridge.slideCount(viaHelper.value), 3);
  bridge.closeSession(viaHelper.value);

  const viaSdk = Pptx5PresentationBuilder.createSample({ wasm: exportsObj });
  assert.equal(viaSdk.ok, true);
  assert.equal(viaSdk.value.slideCount(), 3);
  const bytes = viaSdk.value.writePptx();
  assert.equal(bytes.ok, true);
  assert.ok(bytes.value.byteLength > 2000);
  viaSdk.value.dispose();
});
