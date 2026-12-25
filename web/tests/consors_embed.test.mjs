import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  BrowserWebGpuSink,
  HtmlCanvas2dSink,
  PPTX5_EMBED_CAPABILITIES,
  Pptx5CustomElementController,
  Pptx5EmbedRuntime,
  createPptx5ReactBinding,
  createPptx5ReactCanvasComponent,
  createPptx5VueController,
  definePptx5VueCanvasComponent,
  instantiatePptx5Wasm,
} from "../dist/index.js";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const WEB_DIR = path.resolve(__dirname, "..");
const ROOT_DIR = path.resolve(WEB_DIR, "..");
const WASM_PATH = path.join(WEB_DIR, "dist", "pptx5_wasm.wasm");

function createRpcClient(port) {
  let nextId = 1;
  const events = [];
  const pending = new Map();
  let fontResponder = null;

  port.addEventListener("message", (ev) => {
    const data = ev.data;
    if (!data || typeof data !== "object") return;
    if (data.reason === "shell_fonts" && fontResponder) {
      fontResponder(data);
      return;
    }
    if (data.type === "pptx5-event") {
      events.push(data);
      return;
    }
    if (data.type === "pptx5-response" && pending.has(data.id)) {
      const p = pending.get(data.id);
      pending.delete(data.id);
      if (data.ok) p.resolve(data.result);
      else p.reject(new Error(data.error ?? "RPC error"));
    }
  });
  port.start();

  return {
    events,
    setFontResponder(fn) {
      fontResponder = fn;
    },
    call(method, params = {}, transfer = []) {
      const id = `req-${nextId++}`;
      return new Promise((resolve, reject) => {
        pending.set(id, { resolve, reject });
        port.postMessage({ type: "pptx5-request", id, method, params }, transfer);
      });
    },
  };
}

function findSystemFontBytes() {
  for (const p of [
    "/System/Library/Fonts/Supplemental/Arial.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/crosextra/Carlito-Regular.ttf",
  ]) {
    if (fs.existsSync(p)) {
      return fs.readFileSync(p);
    }
  }
  return null;
}

test("ConsorsOffice MessagePort embed protocol supports full RPC, transferable 64MiB loadFile, exports, chrome, and host-fonts-v1", async () => {
  const wasm = await instantiatePptx5Wasm(fs.readFileSync(WASM_PATH));
  const channel = new MessageChannel();
  let runtime = null;
  try {

  const blits = [];
  const mockCanvas = {
    width: 0,
    height: 0,
    getContext() {
      return {
        putImageData(img, dx, dy, dirtyX, dirtyY, dirtyW, dirtyH) {
          blits.push({ w: img.width, h: img.height, dx, dy, dirtyX, dirtyY, dirtyW, dirtyH });
        },
      };
    },
  };
  const canvasSink = new HtmlCanvas2dSink(mockCanvas);

  const client = createRpcClient(channel.port1);
  runtime = new Pptx5EmbedRuntime({
    wasm,
    port: channel.port2,
    sessionId: "consor-session-42",
    renderTarget: canvasSink.asRenderTarget(),
  });

  // 1. ready RPC + capabilities
  const readyInfo = await client.call("ready");
  assert.equal(readyInfo.version, 1);
  assert.equal(readyInfo.sessionId, "consor-session-42");
  for (const cap of PPTX5_EMBED_CAPABILITIES) {
    assert.ok(readyInfo.capabilities.includes(cap), `missing capability ${cap}`);
  }

  // 2. createBlankDocument + chrome.set + setShellContext + setDragOver + getCaretRect
  const blankState = await client.call("createBlankDocument");
  assert.equal(blankState.open, true);
  assert.equal(blankState.slideCount, 1);
  assert.equal(blankState.dirty, false);

  const chrome = await client.call("chrome.set", { toolbar: false, theme: "dark" });
  assert.equal(chrome.toolbar, false);
  assert.equal(chrome.theme, "dark");

  const ctx = await client.call("setShellContext", {
    locale: "ko-KR",
    theme: "dark",
    readOnly: false,
    hostCapabilities: ["host-fonts-v1"],
  });
  assert.equal(ctx.locale, "ko-KR");

  const drag = await client.call("setDragOver", { active: true });
  assert.equal(drag.dragOver, true);
  assert.equal(runtime.isDragOver(), true);

  runtime.setCaretRect({ x: 120, y: 240, width: 2, height: 24, visible: true });
  const caret = await client.call("getCaretRect");
  assert.deepEqual(caret, { x: 120, y: 240, width: 2, height: 24, visible: true });

  // 3. loadFile with transferable ArrayBuffer (real upstream corpus deck) + >64 MiB Fail-Closed check
  const sampleBytes = fs.readFileSync(
    path.join(ROOT_DIR, "tests/fixtures/upstream_samples/PPTX2HTML/text.pptx"),
  );
  const ab = sampleBytes.buffer.slice(
    sampleBytes.byteOffset,
    sampleBytes.byteOffset + sampleBytes.byteLength,
  );
  const loadedState = await client.call("loadFile", { buffer: ab, dpi: 96 }, [ab]);
  assert.equal(ab.byteLength, 0, "ArrayBuffer must be transferred zero-copy");
  assert.equal(loadedState.slideCount, 8);
  assert.equal(loadedState.dirty, false);

  await assert.rejects(
    () => client.call("loadFile", { buffer: new ArrayBuffer(64 * 1024 * 1024 + 1) }),
    /64 MiB Fail-Closed/,
  );

  // 4. verifyBytes
  const vOk = await client.call("verifyBytes", { bytes: sampleBytes });
  assert.equal(vOk.valid, true);
  const vBad = await client.call("verifyBytes", { bytes: new Uint8Array([0, 1, 2, 3]) });
  assert.equal(vBad.valid, false);

  // 5. automation.execute + dirty/notifySaved lifecycle + document-change-events-v1
  const inspected = await client.call("automation.execute", { action: "inspect" });
  assert.equal(inspected.slides, 8);
  const afterAdd = await client.call("automation.execute", { action: "addSlide", layoutIndex: 0 });
  assert.equal(afterAdd.slideCount, 9);
  assert.equal(afterAdd.dirty, true);
  const afterSave = await client.call("notifySaved");
  assert.equal(afterSave.dirty, false);

  // 6. All 4 export formats + getPrintPages
  const expPptx = await client.call("exportPptx");
  assert.ok(expPptx.buffer instanceof ArrayBuffer && expPptx.byteLength > 10_000);
  const expPdf = await client.call("exportPdf");
  assert.ok(expPdf.buffer instanceof ArrayBuffer && expPdf.byteLength > 1000);
  assert.equal(new TextDecoder().decode(new Uint8Array(expPdf.buffer, 0, 7)), "%PDF-1.");
  const expHtml = await client.call("exportHtml");
  assert.ok(typeof expHtml.html === "string" && expHtml.html.length > 5000);
  const expOdp = await client.call("exportOdp");
  assert.ok(expOdp.buffer instanceof ArrayBuffer && expOdp.byteLength > 2000);

  const printPages = await client.call("getPrintPages");
  assert.equal(printPages.pageCount, 9);
  assert.ok(printPages.pages[0].svg.startsWith("<svg "));

  // 7. host-fonts-v1 (shell_fonts list + read transferable ArrayBuffer -> WASM registration)
  const fontBuf = findSystemFontBytes();
  if (fontBuf) {
    client.setFontResponder((req) => {
      if (req.op === "list") {
        channel.port1.postMessage({
          reason: "shell_fonts_response",
          requestId: req.requestId,
          ok: true,
          revision: 7,
          fonts: [
            { family: "Calibri", face: "Calibri-Regular", faceIndex: 0, bold: false, italic: false, revision: 7 },
          ],
        });
      } else if (req.op === "read") {
        const copy = fontBuf.buffer.slice(fontBuf.byteOffset, fontBuf.byteOffset + fontBuf.byteLength);
        channel.port1.postMessage(
          {
            reason: "shell_fonts_response",
            requestId: req.requestId,
            ok: true,
            family: "Calibri",
            face: "Calibri-Regular",
            faceIndex: 0,
            bold: false,
            italic: false,
            buffer: copy,
          },
          [copy],
        );
      }
    });
    const syncRes = await client.call("automation.execute", {
      action: "syncHostFonts",
      faces: ["Calibri"],
    });
    assert.equal(syncRes.registered, 1);
  }

  // 8. shell_shortcut + shell_command + document-change-events-v1 events received
  runtime.emitShellShortcut("Mod+S");
  runtime.emitShellCommand("file.save");
  await new Promise((r) => setTimeout(r, 20));
  const eventNames = client.events.map((e) => e.event);
  assert.ok(eventNames.includes("ready"));
  assert.ok(eventNames.includes("document-change-events-v1"));
  assert.ok(eventNames.includes("shell_shortcut"));
  assert.ok(eventNames.includes("shell_command"));

  } finally {
    runtime?.dispose();
    channel.port1.close();
    channel.port2.close();
  }
});

test("Concrete BrowserWebGpuSink + React, Vue, and CustomElement adapters mount and run cleanly", async () => {
  const wasm = await instantiatePptx5Wasm(fs.readFileSync(WASM_PATH));
  const textBytes = fs.readFileSync(
    path.join(ROOT_DIR, "tests/fixtures/upstream_samples/PPTX2HTML/text.pptx"),
  );

  // WebGPU sink partial BGRA texture write
  const gpuWrites = [];
  const gpuSink = new BrowserWebGpuSink(
    {
      queue: {
        writeTexture(dest, data, layout, size) {
          gpuWrites.push({ origin: dest.origin, bytes: data.byteLength, layout, size });
        },
      },
      createShaderModule(desc) {
        return { codeLen: desc.code.length };
      },
    },
    { getCurrentTexture: () => ({ id: "tex0" }) },
  );
  gpuSink.writeDirtyBgraTile({
    bgraWords: new Uint32Array(1280 * 720),
    strideWidthPx: 1280,
    rect: { x: 160, y: 90, width: 320, height: 180 },
  });
  assert.equal(gpuWrites.length, 1);
  assert.deepEqual(gpuWrites[0].size, { width: 320, height: 180, depthOrArrayLayers: 1 });

  // React binding + component factory
  const reactBind = createPptx5ReactBinding({ wasm, pptxBytes: textBytes });
  assert.equal(reactBind.ok, true);
  const ReactCanvas = createPptx5ReactCanvasComponent({
    createElement: (type, props) => ({ type, props }),
    useRef: (v) => ({ current: v }),
    useEffect: (fn) => { fn(); },
    useSyncExternalStore: (_sub, getSnap) => getSnap(),
  });
  const renderedReact = ReactCanvas({ binding: reactBind.value });
  assert.equal(renderedReact.type, "canvas");
  assert.equal(renderedReact.props["data-total-slides"], 8);
  reactBind.value.actions.dispose();

  // Vue composable + component factory
  const vueComp = definePptx5VueCanvasComponent({
    h: (type, props) => ({ type, props }),
    ref: (value) => ({ value }),
    onBeforeUnmount: () => {},
  });
  const renderVue = vueComp.setup({ wasm, pptxBytes: textBytes });
  const renderedVue = renderVue();
  assert.equal(renderedVue.type, "canvas");
  assert.equal(renderedVue.props["data-total-slides"], 8);

  // Custom element controller
  const attrs = new Map();
  const ce = Pptx5CustomElementController.connect({
    wasm,
    pptxBytes: textBytes,
    host: {
      setAttribute: (k, v) => attrs.set(k, v),
      dispatchCustomEvent: () => {},
    },
  });
  assert.equal(ce.ok, true);
  ce.value.onAttributeChanged("slide", "0", "2");
  assert.equal(ce.value.snapshot().activeSlideIndex, 2);
  ce.value.disconnect();
});
