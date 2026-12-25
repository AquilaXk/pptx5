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
  Pptx5InteractiveEditor,
  createPptx5ReactBinding,
  createPptx5ReactCanvasComponent,
  createPptx5VueController,
  createSlideRenderer,
  definePptx5VueCanvasComponent,
  instantiatePptx5Wasm,
  isUsableParentOrigin,
  isValidConnectHandshake,
} from "../dist/index.js";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const WEB_DIR = path.resolve(__dirname, "..");
const ROOT_DIR = path.resolve(WEB_DIR, "..");
const WASM_PATH = path.join(WEB_DIR, "dist", "pptx5_wasm.wasm");

function createMockCanvas({ withWebGpu = false } = {}) {
  const blits = [];
  const gpuWrites = [];
  let gpuConfigured = null;
  let nonWhitePixels = 0;
  const canvas = {
    width: 0,
    height: 0,
    getContext(kind) {
      if (kind === "webgpu" && withWebGpu) {
        return {
          configure(cfg) {
            gpuConfigured = cfg;
          },
          getCurrentTexture() {
            return { id: "gpu-swapchain-tex" };
          },
        };
      }
      if (kind !== "2d") return null;
      return {
        putImageData(img, dx, dy, dirtyX, dirtyY, dirtyW, dirtyH) {
          let nonWhite = 0;
          const data = img.data;
          for (let i = 0; i + 3 < data.length; i += 4) {
            if (data[i] !== 255 || data[i + 1] !== 255 || data[i + 2] !== 255) {
              nonWhite += 1;
            }
          }
          nonWhitePixels += nonWhite;
          blits.push({
            w: img.width,
            h: img.height,
            dx,
            dy,
            dirtyX,
            dirtyY,
            dirtyW,
            dirtyH,
            nonWhite,
          });
        },
      };
    },
  };
  return {
    canvas,
    blits,
    gpuWrites,
    get gpuConfigured() {
      return gpuConfigured;
    },
    get nonWhitePixels() {
      return nonWhitePixels;
    },
  };
}

function createRpcClient(port) {
  let nextId = 1;
  const events = [];
  const pending = new Map();
  let fontResponder = null;

  port.addEventListener("message", (ev) => {
    const data = ev.data;
    if (!data || typeof data !== "object") return;
    if (data.type === "pptx5-event") {
      events.push(data);
      if (data.event === "shell_fonts" && fontResponder) {
        fontResponder(data.payload);
      }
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

test("Origin and handshake validators enforce host office shell Fail-Closed security rules", () => {
  assert.equal(isUsableParentOrigin("https://app.host-shell.local"), true);
  assert.equal(isUsableParentOrigin("http://127.0.0.1:4173"), true);
  assert.equal(isUsableParentOrigin("tauri://localhost"), true);
  assert.equal(isUsableParentOrigin("null"), false);
  assert.equal(isUsableParentOrigin(""), false);
  assert.equal(isUsableParentOrigin("file:///etc/passwd"), false);
  assert.equal(isUsableParentOrigin("javascript:alert(1)"), false);

  assert.equal(
    isValidConnectHandshake({
      type: "pptx5-connect",
      version: 1,
      sessionId: "sess-1",
    }),
    true,
  );
  assert.equal(
    isValidConnectHandshake({
      type: "pptx5-connect",
      version: 2,
      sessionId: "sess-1",
    }),
    false,
  );
  assert.equal(
    isValidConnectHandshake({
      type: "pptx5-connect",
      version: 1,
      sessionId: "",
    }),
    false,
  );
});

test("createSlideRenderer uses WebGPU when available and automatically falls back to Canvas2D", async () => {
  // 1. WebGPU path
  const gpuWrites = [];
  const gpuMock = createMockCanvas({ withWebGpu: true });
  const gpuRenderer = await createSlideRenderer({
    canvas: gpuMock.canvas,
    navigatorGpu: {
      getPreferredCanvasFormat: () => "bgra8unorm",
      async requestAdapter() {
        return {
          async requestDevice() {
            return {
              queue: {
                writeTexture(dest, data, layout, size) {
                  gpuWrites.push({ dest, bytes: data.byteLength, layout, size });
                },
              },
            };
          },
        };
      },
    },
  });
  assert.equal(gpuRenderer.kind, "webgpu");
  assert.equal(gpuRenderer.fallbackReason, null);
  assert.equal(gpuRenderer.target.kind, "webgpuBgraTexture");
  assert.equal(gpuMock.gpuConfigured?.format, "bgra8unorm");
  gpuRenderer.presentFullFrame({
    rgbaView: new Uint8ClampedArray(64 * 32 * 4),
    bgraWords: new Uint32Array(64 * 32),
    width: 64,
    height: 32,
  });
  assert.equal(gpuWrites.length, 1);
  assert.deepEqual(gpuWrites[0].size, { width: 64, height: 32, depthOrArrayLayers: 1 });

  // 2. Auto-fallback when WebGPU adapter fails
  const fallbackMock = createMockCanvas({ withWebGpu: false });
  const fallbackRenderer = await createSlideRenderer({
    canvas: fallbackMock.canvas,
    navigatorGpu: {
      async requestAdapter() {
        throw new Error("GPU adapter lost");
      },
    },
  });
  assert.equal(fallbackRenderer.kind, "canvas2d");
  assert.equal(fallbackRenderer.target.kind, "canvas2d");
  assert.match(fallbackRenderer.fallbackReason ?? "", /GPU adapter lost/);
  fallbackRenderer.presentFullFrame({
    rgbaView: new Uint8ClampedArray(32 * 16 * 4),
    width: 32,
    height: 16,
  });
  assert.equal(fallbackMock.blits.length, 1);
});

test("Host office shell MessagePort embed protocol supports all 19/19 RPCs, real getCaretRect, Copilot edits, and host-fonts-v1", async () => {
  const wasm = await instantiatePptx5Wasm(fs.readFileSync(WASM_PATH));
  const channel = new MessageChannel();
  let runtime = null;
  try {
    const mock = createMockCanvas();
    const canvasSink = new HtmlCanvas2dSink(mock.canvas);

    const client = createRpcClient(channel.port1);
    runtime = new Pptx5EmbedRuntime({
      wasm,
      port: channel.port2,
      sessionId: "host-session-42",
      renderTarget: canvasSink.asRenderTarget(),
    });

    // 1. ready RPC + capabilities
    const readyInfo = await client.call("ready");
    assert.equal(readyInfo.version, 1);
    assert.equal(readyInfo.sessionId, "host-session-42");
    for (const cap of PPTX5_EMBED_CAPABILITIES) {
      assert.ok(readyInfo.capabilities.includes(cap), `missing capability ${cap}`);
    }

    // 2. createBlankDocument + getDocumentState + chrome.set + setShellContext + setDragOver + getCaretRect
    const blankState = await client.call("createBlankDocument");
    assert.equal(blankState.open, true);
    assert.equal(blankState.slideCount, 1);
    assert.equal(blankState.dirty, false);

    const docState = await client.call("getDocumentState");
    assert.equal(docState.open, true);
    assert.equal(docState.slideCount, 1);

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

    // Live caretRectProvider override (used during active inline text editing)
    let liveCaret = { x: 152, y: 264, width: 2, height: 20, visible: true };
    runtime.setCaretRectProvider(() => liveCaret);
    const liveCaretRes = await client.call("getCaretRect");
    assert.deepEqual(liveCaretRes, liveCaret);
    runtime.setCaretRectProvider(undefined);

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
    assert.ok(mock.blits.length > 0 && mock.nonWhitePixels > 500, "loadFile must blit live pixels");

    await assert.rejects(
      () => client.call("loadFile", { buffer: new ArrayBuffer(64 * 1024 * 1024 + 1) }),
      /64 MiB Fail-Closed/,
    );

    // Verify Pptx5InteractiveEditor.getCaretRect computes live coordinates during inline text editing
    const edRes = Pptx5InteractiveEditor.mountFromBytes({ wasm, pptxBytes: sampleBytes, dpi: 96 });
    assert.equal(edRes.ok, true);
    const editor = edRes.value;
    assert.equal(editor.getCaretRect().visible, false);
    // Double-click over text shape on slide 0
    let enteredEdit = false;
    for (let y = 80; y <= 500 && !enteredEdit; y += 30) {
      for (let x = 100; x <= 900 && !enteredEdit; x += 60) {
        const snap = editor.onDoubleClick({ canvasX: x, canvasY: y });
        if (snap.interaction.mode === "editingInlineText") {
          enteredEdit = true;
        }
      }
    }
    assert.equal(enteredEdit, true, "double-clicking a text shape must enter inline text editing");
    editor.updateInlineDraftText("Hello\nWorld");
    const cLine1 = editor.getCaretRect(3);
    const cLine2 = editor.getCaretRect(11);
    assert.equal(cLine1.visible, true);
    assert.equal(cLine2.visible, true);
    assert.ok(cLine2.y > cLine1.y, "second-line caret must advance vertically");
    editor.dispose();

    // 4. verifyBytes
    const vOk = await client.call("verifyBytes", { bytes: sampleBytes });
    assert.equal(vOk.valid, true);
    const vBad = await client.call("verifyBytes", { bytes: new Uint8Array([0, 1, 2, 3]) });
    assert.equal(vBad.valid, false);

    // 5. readParagraphRange + applyCopilotEdits (backed by real Rust WASM exports)
    const paraRange = await client.call("readParagraphRange", {
      slideIndex: 0,
      start: 0,
      limit: 20,
    });
    assert.ok(Array.isArray(paraRange.paragraphs) && paraRange.paragraphs.length >= 1);
    const firstPara = paraRange.paragraphs[0];
    assert.equal(typeof firstPara.shapeId, "number");
    assert.equal(typeof firstPara.text, "string");

    const copilotRes = await client.call("applyCopilotEdits", {
      edits: [
        {
          slideIndex: firstPara.slideIndex,
          shapeId: firstPara.shapeId,
          text: "Copilot Rewritten Headline",
        },
      ],
    });
    assert.equal(copilotRes.appliedCount, 1);
    const afterCopilot = await client.call("readParagraphRange", {
      start: 0,
      count: 20,
    });
    assert.ok(
      afterCopilot.paragraphs.some((p) => p.text.includes("Copilot Rewritten Headline")),
      "applyCopilotEdits must persist mutated paragraph text",
    );

    // 6. automation.execute + dirty/notifySaved lifecycle + document-change-events-v1
    const inspected = await client.call("automation.execute", { action: "inspect" });
    assert.equal(inspected.slides, 8);
    const afterAdd = await client.call("automation.execute", { action: "addSlide", layoutIndex: 0 });
    assert.equal(afterAdd.slideCount, 9);
    assert.equal(afterAdd.dirty, true);
    const afterSave = await client.call("notifySaved");
    assert.equal(afterSave.dirty, false);

    // 7. All 4 export formats + getPrintPages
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

    // 8. Exact host-fonts-v1 (enableHostFonts + shell_fonts list/read + hostFontsReply PD-128 wire format)
    await assert.rejects(
      () => client.call("hostFontsReply", { requestId: 999, unexpectedKey: true }),
      /unknown field/,
    );

    const fontBuf = findSystemFontBytes();
    if (fontBuf) {
      const seenRequests = [];
      client.setFontResponder((req) => {
        seenRequests.push(req);
        assert.equal(req.schemaVersion, 1);
        assert.equal(req.reason, "shell_fonts");
        if (req.op === "list") {
          channel.port1.postMessage({
            type: "pptx5-request",
            id: `hf-reply-list-${req.requestId}`,
            method: "hostFontsReply",
            params: {
              requestId: req.requestId,
              list: {
                revision: "rev-7",
                faces: [
                  {
                    id: "calibri-regular",
                    family: "Calibri",
                    weight: 400,
                    style: "normal",
                    faceIndex: 0,
                  },
                ],
              },
            },
          });
        } else if (req.op === "read") {
          assert.equal(req.face, "calibri-regular");
          assert.equal(req.revision, "rev-7");
          const copy = fontBuf.buffer.slice(
            fontBuf.byteOffset,
            fontBuf.byteOffset + fontBuf.byteLength,
          );
          channel.port1.postMessage(
            {
              type: "pptx5-request",
              id: `hf-reply-read-${req.requestId}`,
              method: "hostFontsReply",
              params: {
                requestId: req.requestId,
                data: {
                  bytes: copy,
                  faceIndex: 0,
                },
              },
            },
            [copy],
          );
        }
      });
      const enableFontsRes = await client.call("enableHostFonts", { faces: ["Calibri"] });
      assert.equal(enableFontsRes.registered, 1);
      assert.ok(seenRequests.some((r) => r.op === "list"));
      assert.ok(seenRequests.some((r) => r.op === "read"));
    }

    // 9. Bidirectional shell_shortcut + shell_command RPCs & events
    const scRes = await client.call("shell_shortcut", { shortcut: "Mod+Z" });
    assert.equal(scRes.handled, true);
    const cmdRes = await client.call("shell_command", { command: "edit.redo" });
    assert.equal(cmdRes.handled, true);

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

test("React, Vue, and CustomElement adapters genuinely bind HtmlCanvas2dSink and render live non-white slide pixels", async () => {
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

  // 1. React adapter: canvas ref callback binds HtmlCanvas2dSink and renders real slide pixels
  const reactCanvas = createMockCanvas();
  const reactBind = createPptx5ReactBinding({ wasm, pptxBytes: textBytes });
  assert.equal(reactBind.ok, true);
  const ReactCanvas = createPptx5ReactCanvasComponent({
    createElement: (type, props) => ({ type, props }),
    useRef: (v) => ({ current: v }),
    useEffect: (fn) => {
      fn();
    },
    useSyncExternalStore: (_sub, getSnap) => getSnap(),
  });
  const renderedReact = ReactCanvas({ binding: reactBind.value });
  assert.equal(renderedReact.type, "canvas");
  assert.equal(renderedReact.props["data-total-slides"], 8);
  assert.equal(typeof renderedReact.props.ref, "function");
  renderedReact.props.ref(reactCanvas.canvas);
  assert.ok(
    reactCanvas.blits.length >= 1 && reactCanvas.nonWhitePixels > 500,
    `React adapter must render live non-white pixels (blits=${reactCanvas.blits.length}, nonWhite=${reactCanvas.nonWhitePixels})`,
  );
  reactBind.value.actions.dispose();

  // 2. Vue adapter: canvas ref callback & controller attachCanvas render live slide pixels
  const vueCanvas = createMockCanvas();
  const vueComp = definePptx5VueCanvasComponent({
    h: (type, props) => ({ type, props }),
    ref: (value) => ({ value }),
    onBeforeUnmount: () => {},
  });
  const renderVue = vueComp.setup({ wasm, pptxBytes: textBytes });
  const renderedVue = renderVue();
  assert.equal(renderedVue.type, "canvas");
  assert.equal(renderedVue.props["data-total-slides"], 8);
  assert.equal(typeof renderedVue.props.ref, "function");
  renderedVue.props.ref(vueCanvas.canvas);
  assert.ok(
    vueCanvas.blits.length >= 1 && vueCanvas.nonWhitePixels > 500,
    `Vue adapter must render live non-white pixels (blits=${vueCanvas.blits.length}, nonWhite=${vueCanvas.nonWhitePixels})`,
  );

  const vueDirectCanvas = createMockCanvas();
  const vueCtrl = createPptx5VueController({
    wasm,
    pptxBytes: textBytes,
    createRef: (initial) => ({ value: initial }),
    canvas: vueDirectCanvas.canvas,
  });
  assert.equal(vueCtrl.ok, true);
  assert.ok(vueDirectCanvas.blits.length >= 1 && vueDirectCanvas.nonWhitePixels > 500);
  vueCtrl.value.unmount();

  // 3. CustomElement adapter: connect with canvas renders live slide pixels AND re-renders on slide change
  const ceCanvas = createMockCanvas();
  const attrs = new Map();
  const ce = Pptx5CustomElementController.connect({
    wasm,
    pptxBytes: textBytes,
    canvas: ceCanvas.canvas,
    host: {
      setAttribute: (k, v) => attrs.set(k, v),
      dispatchCustomEvent: () => {},
    },
  });
  assert.equal(ce.ok, true);
  assert.ok(
    ceCanvas.blits.length >= 1 && ceCanvas.nonWhitePixels > 500,
    `CustomElement adapter must render live non-white pixels on connect (blits=${ceCanvas.blits.length}, nonWhite=${ceCanvas.nonWhitePixels})`,
  );
  const blitsBefore = ceCanvas.blits.length;
  ce.value.onAttributeChanged("slide", "0", "2");
  assert.equal(ce.value.snapshot().activeSlideIndex, 2);
  assert.ok(
    ceCanvas.blits.length > blitsBefore,
    "CustomElement attribute change slide=2 must trigger live canvas repaint",
  );
  ce.value.disconnect();
});
