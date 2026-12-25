import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { performance } from "node:perf_hooks";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, "..");

function stageBytes(wasm, payload) {
  const ptr = wasm.pptx5_staging_alloc(payload.byteLength);
  new Uint8Array(wasm.memory.buffer, ptr, payload.byteLength).set(payload);
  return ptr;
}

function findSystemLatinTtf() {
  const candidates = [
    "/usr/share/fonts/truetype/crosextra/Carlito-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/System/Library/Fonts/Supplemental/Arial.ttf",
    "/System/Library/Fonts/Supplemental/Times New Roman.ttf",
  ];
  for (const p of candidates) {
    if (fs.existsSync(p)) {
      return p;
    }
  }
  return null;
}

function resolveWasmPath() {
  if (process.env.PPTX5_WASM_PATH && fs.existsSync(process.env.PPTX5_WASM_PATH)) {
    return path.resolve(process.env.PPTX5_WASM_PATH);
  }
  const candidates = [
    path.join(ROOT, "target", "wasm32-unknown-unknown", "release", "pptx5_wasm.wasm"),
    path.join(ROOT, "web", "dist", "pptx5_wasm.wasm"),
    path.join(ROOT, "web", "pptx5_wasm.wasm"),
  ];
  for (const c of candidates) {
    if (fs.existsSync(c)) return c;
  }
  throw new Error("Could not find compiled pptx5_wasm.wasm");
}

async function main() {
  const wasmPath = resolveWasmPath();
  const wasmBytes = fs.readFileSync(wasmPath);
  const wasmMod = new WebAssembly.Module(wasmBytes);
  const exportNames = WebAssembly.Module.exports(wasmMod).map((e) => e.name);
  assert.ok(
    exportNames.length >= 73,
    `expected >= 73 WASM exports (including dx_exports.rs), got ${exportNames.length}`,
  );
  const instance = await WebAssembly.instantiate(wasmMod, {});
  const wasm = instance.exports;
  assert.ok(wasm.memory instanceof WebAssembly.Memory, "WASM memory export missing");

  const objectsPath = path.join(
    ROOT,
    "tests",
    "fixtures",
    "upstream_samples",
    "PPTX2HTML",
    "objects.pptx",
  );
  const objectsBytes = fs.readFileSync(objectsPath);
  stageBytes(wasm, objectsBytes);
  const handle = wasm.pptx5_session_open_staged();
  assert.ok(handle > 0, "pptx5_session_open_staged must succeed via pure-Rust WASM DEFLATE");

  const slideCount = wasm.pptx5_slide_count(handle);
  assert.equal(slideCount, 18, "objects.pptx must report 18 slides in WASM");

  const fontPath = findSystemLatinTtf();
  let fontRegistered = false;
  if (fontPath !== null) {
    const fontBytes = fs.readFileSync(fontPath);
    const enc = new TextEncoder();
    const prefix = enc.encode("Calibri");
    const total = prefix.byteLength + 1 + fontBytes.byteLength;
    const fptr = wasm.pptx5_staging_alloc(total);
    const view = new Uint8Array(wasm.memory.buffer, fptr, total);
    view.set(prefix, 0);
    view[prefix.byteLength] = 0;
    view.set(fontBytes, prefix.byteLength + 1);
    const frc = wasm.pptx5_register_font_staged(handle, 0, 0, 0);
    assert.equal(frc, 1, "SFNT TTF byte registration in WASM must succeed");
    fontRegistered = true;
  }

  assert.equal(wasm.pptx5_editor_mount_slide(handle, 0, 96.0), 1);
  const width = wasm.pptx5_fb_width(handle);
  const height = wasm.pptx5_fb_height(handle);
  assert.equal(width, 1280);
  assert.equal(height, 720);

  const rgbaLen = wasm.pptx5_fb_rgba_len(handle);
  assert.equal(rgbaLen, 1280 * 720 * 4);
  const rgbaView = new Uint8ClampedArray(
    wasm.memory.buffer,
    wasm.pptx5_fb_rgba_ptr(handle),
    rgbaLen,
  );
  assert.equal(rgbaView[3], 255, "alpha channel in zero-copy RGBA8 ImageData buffer must be opaque");

  let hitId = 0;
  for (let y = 80; y < 650 && hitId === 0; y += 30) {
    for (let x = 80; x < 1180 && hitId === 0; x += 40) {
      const id = wasm.pptx5_hit_test_px(handle, x, y);
      if (id > 0) {
        hitId = id;
      }
    }
  }
  assert.ok(hitId > 0, "hit_test_px in WASM must locate a shape on Slide 1");

  const samplesMs = [];
  let lastDirtyTiles = 0;
  let lastDirtyPixels = 0;
  for (let i = 0; i < 30; i += 1) {
    const xEmu = BigInt(914400 + (i % 6) * 38100);
    const yEmu = BigInt(914400 + (i % 4) * 38100);
    const t0 = performance.now();
    lastDirtyTiles = wasm.pptx5_edit_move_shape(handle, hitId, xEmu, yEmu);
    const dt = performance.now() - t0;
    samplesMs.push(dt);
    lastDirtyPixels = wasm.pptx5_dirty_pixels(handle);
  }
  samplesMs.sort((a, b) => a - b);
  const medianWasmDirtyMs = samplesMs[Math.floor(samplesMs.length / 2)];
  assert.ok(lastDirtyTiles > 0 && lastDirtyTiles < 64, "dirty tiles must be a strict subset of 64");
  assert.ok(lastDirtyPixels > 0 && lastDirtyPixels < 1280 * 720);

  const rectCount = wasm.pptx5_dirty_rect_count(handle);
  assert.ok(rectCount >= 1);
  const rectsU32 = new Uint32Array(
    wasm.memory.buffer,
    wasm.pptx5_dirty_rects_ptr(handle),
    rectCount * 4,
  );
  assert.ok(rectsU32[2] > 0 && rectsU32[3] > 0);

  assert.equal(wasm.pptx5_edit_undo(handle), 1);
  assert.equal(wasm.pptx5_edit_redo(handle), 1);

  assert.equal(wasm.pptx5_editor_mount_slide(handle, 4, 96.0), 1);
  const drawCalls = wasm.pptx5_webgpu_compile(handle);
  assert.ok(drawCalls >= 7, "objects.pptx Slide 5 charts must emit >= 7 WebGPU draw calls");
  const vtxLen = wasm.pptx5_webgpu_vertices_len(handle);
  const idxLen = wasm.pptx5_webgpu_indices_len(handle);
  assert.ok(vtxLen >= 600 && vtxLen % 6 === 0);
  assert.ok(idxLen >= 300 && idxLen % 3 === 0);
  const wgslText = new TextDecoder().decode(
    new Uint8Array(wasm.memory.buffer, wasm.pptx5_webgpu_wgsl_ptr(), wasm.pptx5_webgpu_wgsl_len()),
  );
  assert.ok(wgslText.includes("@vertex") && wgslText.includes("@fragment"));

  const svgLen = wasm.pptx5_export_svg(handle, 4);
  assert.ok(svgLen > 5000);
  const exportedPptxLen = wasm.pptx5_export_pptx(handle);
  assert.ok(exportedPptxLen > 20000);
  const exportedCopy = new Uint8Array(
    wasm.memory.buffer,
    wasm.pptx5_export_ptr(handle),
    exportedPptxLen,
  ).slice();

  stageBytes(wasm, exportedCopy);
  const reopenedHandle = wasm.pptx5_session_open_staged();
  assert.ok(reopenedHandle > 0, "pure-Rust WASM deflate output must round-trip cleanly");
  assert.equal(wasm.pptx5_slide_count(reopenedHandle), 18);

  const htmlLen = wasm.pptx5_export_html_player(handle);
  assert.ok(htmlLen > 20000, "WASM standalone HTML5 player export must produce full deck HTML");
  const odpLen = wasm.pptx5_export_odp(handle);
  assert.ok(odpLen > 5000, "WASM ODP export must produce valid OpenDocument ZIP bytes");
  const pdfLen = wasm.pptx5_export_pdf(handle);
  assert.ok(pdfLen > 1000, "WASM vector PDF export must produce valid PDF bytes");
  const pdfHead = new TextDecoder().decode(
    new Uint8Array(wasm.memory.buffer, wasm.pptx5_export_ptr(handle), Math.min(16, pdfLen)),
  );
  assert.ok(pdfHead.startsWith("%PDF-1."), "WASM PDF export must begin with %PDF-1.");

  // Verify all 7 dx_exports.rs symbols + pptx5_verify_bytes_staged
  stageBytes(wasm, objectsBytes);
  assert.equal(wasm.pptx5_verify_bytes_staged(), 1, "pptx5_verify_bytes_staged must accept valid pptx");
  assert.equal(wasm.pptx5_wasm_validate(handle), 1, "pptx5_wasm_validate must pass");
  const inspectLen = wasm.pptx5_wasm_inspect_json(handle);
  assert.ok(inspectLen > 20, "pptx5_wasm_inspect_json must return JSON");
  const inspectObj = JSON.parse(
    new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, wasm.pptx5_export_ptr(handle), inspectLen)),
  );
  assert.equal(inspectObj.slides, 18);
  assert.ok(wasm.pptx5_wasm_explain_cost_plan(handle, 0, 3) > 10);
  assert.ok(wasm.pptx5_wasm_export_markdown(handle) > 10);
  assert.ok(wasm.pptx5_wasm_export_storyboard_json(handle, 130) > 10);
  assert.notEqual(wasm.pptx5_wasm_audit_accessibility(handle) >>> 0, 0xffff_ffff);
  stageBytes(wasm, new TextEncoder().encode("Charts"));
  assert.ok(wasm.pptx5_wasm_bm25_search_staged(handle, 5) > 2);

  const animPath = path.join(
    ROOT,
    "tests",
    "fixtures",
    "upstream_samples",
    "PPTX2HTML",
    "animation.pptx",
  );
  stageBytes(wasm, fs.readFileSync(animPath));
  const animHandle = wasm.pptx5_session_open_staged();
  assert.ok(animHandle > 0);
  const animSteps0 = wasm.pptx5_anim_step_count(animHandle, 0);
  assert.ok(animSteps0 >= 1, "WASM animation step count on animation.pptx slide 0 must be >= 1");
  const seekBytes = wasm.pptx5_anim_seek_rgba(animHandle, 0, 1, 250, 48.0);
  assert.equal(seekBytes, 640 * 360 * 4);
  const transBytes = wasm.pptx5_transition_preview_rgba(animHandle, 5, 6, 0.5, 48.0);
  assert.equal(transBytes, 640 * 360 * 4);
  wasm.pptx5_session_close(animHandle);

  const blankHandle = wasm.pptx5_session_new_blank(12192000n, 6858000n);
  assert.ok(blankHandle > 0);
  assert.equal(wasm.pptx5_slide_add(blankHandle, 0), 1);
  assert.equal(wasm.pptx5_slide_count(blankHandle), 2);
  assert.equal(wasm.pptx5_slide_delete(blankHandle, 0), 1);
  assert.equal(wasm.pptx5_slide_count(blankHandle), 1);
  const enc2 = new TextEncoder();
  const shapePayload = enc2.encode("star5\0HyperScale WASM SDK");
  stageBytes(wasm, shapePayload);
  const starId = wasm.pptx5_add_preset_shape_staged(
    blankHandle,
    0,
    914400n,
    914400n,
    2286000n,
    1371600n,
    1,
    0x2563eb,
  );
  assert.ok(starId > 0, "pptx5_add_preset_shape_staged must return allocated shapeId");
  const boundsBytes = wasm.pptx5_shape_bounds_emu(blankHandle, 0, starId);
  assert.equal(boundsBytes, 32, "pptx5_shape_bounds_emu must write 4x i64 bounds");
  const bView = new DataView(wasm.memory.buffer, wasm.pptx5_export_ptr(blankHandle), 32);
  assert.equal(bView.getBigInt64(0, true), 914400n);
  assert.equal(wasm.pptx5_reorder_shape_z(blankHandle, 0, starId, 2), 1);

  stageBytes(wasm, enc2.encode("Quarterly Mix\nQ1\tQ2\tQ3\nCloud\t42\t58\t74"));
  const chartId = wasm.pptx5_add_chart_73_staged(
    blankHandle,
    0,
    99,
    3657600n,
    914400n,
    4572000n,
    3657600n,
  );
  assert.ok(chartId > starId, "pptx5_add_chart_73_staged must author ConeColClustered chart");

  stageBytes(wasm, enc2.encode("Speaker cue: HyperScale subpixel engine"));
  assert.equal(wasm.pptx5_set_notes_staged(blankHandle, 0), 1);

  stageBytes(wasm, enc2.encode("<table><thead><tr><th>Tier</th><th>ARR</th></tr></thead><tbody><tr><td>Enterprise</td><td>$94M</td></tr></tbody></table>"));
  const htmlSlides = wasm.pptx5_import_html_table_staged(
    blankHandle,
    1,
    457200n,
    914400n,
    7315200n,
    4572000n,
  );
  assert.equal(htmlSlides, 1, "pptx5_import_html_table_staged must paginate HTML table");

  stageBytes(wasm, enc2.encode("HyperScale"));
  const searchLen = wasm.pptx5_search_text_staged(blankHandle, 0, 0, 1);
  assert.ok(searchLen > 10);
  const searchHits = JSON.parse(
    new TextDecoder().decode(
      new Uint8Array(wasm.memory.buffer, wasm.pptx5_export_ptr(blankHandle), searchLen),
    ),
  );
  assert.ok(Array.isArray(searchHits) && searchHits.length >= 2);
  wasm.pptx5_session_close(blankHandle);

  wasm.pptx5_session_close(reopenedHandle);
  wasm.pptx5_session_close(handle);

  process.stdout.write(
    `WASM_RUNTIME_VERIFY=PASS wasm_path=${path.relative(ROOT, wasmPath)} wasm_bytes=${wasmBytes.byteLength} exports=${exportNames.length} font_registered=${fontRegistered} ` +
      `fb=${width}x${height} hit_id=${hitId} dirty_tiles=${lastDirtyTiles}/64 ` +
      `dirty_pixels=${lastDirtyPixels}/${width * height} median_frame_ms=${medianWasmDirtyMs.toFixed(3)} ` +
      `webgpu_draws=${drawCalls} webgpu_tris=${idxLen / 3} roundtrip_bytes=${exportedPptxLen} pdf_bytes=${pdfLen} html_bytes=${htmlLen} odp_bytes=${odpLen} anim_steps=${animSteps0}\n`,
  );
}

main().catch((err) => {
  process.stderr.write(`WASM_RUNTIME_VERIFY=FAIL ${String(err)}\n`);
  process.exit(1);
});
