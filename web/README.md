# `@aquilaxk/pptx5-wasm`

Node.js 24 or newer. Zero external npm dependencies. Ships ESM entrypoints, TypeScript declarations, the deterministic `wasm32-unknown-unknown` PresentationML engine (`75` exports), WebGPU/Canvas2D sinks, React/Vue/CustomElement adapters, and the host office shell `MessagePort` embed runtime.

## Install

```bash
npm install @aquilaxk/pptx5-wasm
```

## Quick example

```ts
import {
  Pptx5PresentationBuilder,
  Pptx5WasmBridge,
  createSlideRenderer,
  instantiatePptx5Wasm,
} from "@aquilaxk/pptx5-wasm";

const wasm = await instantiatePptx5Wasm(new URL("./dist/pptx5_wasm.wasm", import.meta.url));
const created = Pptx5WasmBridge.create(wasm);
if (!created.ok) {
  throw new Error(created.reason);
}

const bridge = created.value;
const opened = bridge.openSession(pptxBytes);
if (!opened.ok) {
  throw new Error(opened.reason);
}

const handle = opened.value;
const mounted = bridge.mountSlide({ handle, slideIndex: 0, dpi: 96 });
if (!mounted.ok) {
  throw new Error(mounted.reason);
}

// Prefers WebGPU and falls back automatically to Canvas2D
const renderer = await createSlideRenderer({ canvas, preferWebGpu: true });
renderer.presentFullFrame({
  rgbaView: bridge.zeroCopyRgbaView({ handle }),
  bgraWords: bridge.zeroCopyBgraWordsView({ handle }),
  width: mounted.value.width,
  height: mounted.value.height,
});

const pdfBytes = bridge.exportPdf({ handle });
bridge.closeSession(handle);

// Fluent deck authoring
const builder = Pptx5PresentationBuilder.create({ wasm });
if (builder.ok) {
  const slide = builder.value.addSlide();
  if (slide.ok) {
    slide.value.addText("Overview", { x: 0.8, y: 0.6, w: 8.4, h: 1.0 });
  }
  const outputPptx = builder.value.writePptx();
  builder.value.dispose();
}
```

## Host embed RPC & font bridge

The embed runtime implements the full 19/19 host office shell sandbox contract over a transferred `MessagePort`, validating parent origins via `isUsableParentOrigin` (`http:`, `https:`, `tauri:`) and enforcing a 64 MiB transferable `ArrayBuffer` limit on `loadFile`.

```ts
import {
  attachHostShellWindowHost,
  createSlideRenderer,
  instantiatePptx5Wasm,
} from "@aquilaxk/pptx5-wasm";

const wasm = await instantiatePptx5Wasm(new URL("./dist/pptx5_wasm.wasm", import.meta.url));
const renderer = await createSlideRenderer({ canvas, preferWebGpu: true });

const detach = attachHostShellWindowHost({
  wasm,
  renderTarget: renderer.target,
  allowedOrigins: ["https://shell.example.com"],
  onConnected(runtime) {
    // Emits `ready`, handles `loadFile`, `createBlankDocument`, `exportPptx`/`exportPdf`/
    // `exportHtml`/`exportOdp`, `verifyBytes`, `getDocumentState`, `notifySaved`, `getPrintPages`,
    // `chrome.set`, `automation.execute`, `setShellContext`, `setDragOver`, `getCaretRect`,
    // `readParagraphRange`, `applyCopilotEdits`, `enableHostFonts`/`hostFontsReply` (`host-fonts-v1`),
    // `shell_shortcut`, `shell_command`, and `document-change-events-v1`.
    runtime.onChromeChange((chrome) => {
      canvas.dataset.theme = chrome.theme;
    });
  },
});
```

### Subpath exports

- `@aquilaxk/pptx5-wasm` — full barrel export
- `@aquilaxk/pptx5-wasm/bridge` — `Pptx5WasmBridge` zero-copy WASM session and telemetry bridge
- `@aquilaxk/pptx5-wasm/sdk` — `Pptx5PresentationBuilder` and `Pptx5SlideAuthor`
- `@aquilaxk/pptx5-wasm/editor` — `Pptx5InteractiveEditor`
- `@aquilaxk/pptx5-wasm/renderers` — `createSlideRenderer`, `HtmlCanvas2dSink`, `BrowserWebGpuSink`, `instantiatePptx5Wasm`
- `@aquilaxk/pptx5-wasm/embed/protocol` — `Pptx5EmbedRuntime`, `attachHostShellWindowHost`, `isUsableParentOrigin`
- `@aquilaxk/pptx5-wasm/embed/host-fonts` — `createShellFontBridge`, `syncHostFontsIntoWasm` (`host-fonts-v1`)
- `@aquilaxk/pptx5-wasm/adapters/react`, `/adapters/vue`, `/adapters/custom-element` — framework and `<pptx5-slide-surface>` bindings
- `@aquilaxk/pptx5-wasm/wasm` & `/provenance` — compiled `pptx5_wasm.wasm` binary and Fail-Closed `PROVENANCE.json`

## Verification

```bash
npm run build              # Emit dist/*.js, dist/*.d.ts, dist/pptx5_wasm.wasm, PROVENANCE.json
npm run build:ci           # Rebuild dist/ without overwriting committed PROVENANCE.json
npm run verify:provenance  # Fail-Closed SHA-256 verification of all artifacts in PROVENANCE.json
npm test                   # Node E2E suite (WASM DX, 19/19 embed RPC, WebGPU fallback, 0-LSB parity)
npm run pack:check         # Verify publishable npm tarball contents via npm pack --dry-run
npm run dev                # Start zero-dependency CSP-safe Studio dev server (http://127.0.0.1:4175)
```
