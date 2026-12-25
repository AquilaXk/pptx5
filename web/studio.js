import {
  HtmlCanvas2dSink,
  Pptx5WasmBridge,
  attachConsorsOfficeWindowHost,
  instantiatePptx5Wasm,
} from "./dist/index.js";

const statusEl = document.getElementById("status-text");
const filmstripEl = document.getElementById("filmstrip");
const canvasEl = document.getElementById("slide-canvas");
const fileInput = document.getElementById("file-input");

function setStatus(msg) {
  if (statusEl) statusEl.textContent = msg;
}

function downloadBlob(bytes, mime, filename) {
  const blob = new Blob([bytes], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

async function boot() {
  const wasmExports = await instantiatePptx5Wasm("./dist/pptx5_wasm.wasm");
  const bridgeRes = Pptx5WasmBridge.create(wasmExports);
  if (!bridgeRes.ok) {
    setStatus(`WASM error: ${bridgeRes.reason}`);
    return;
  }
  const bridge = bridgeRes.value;
  const sink = new HtmlCanvas2dSink(canvasEl);
  const target = sink.asRenderTarget();

  // Attach ConsorsOffice iframe MessagePort embed contract if embedded
  attachConsorsOfficeWindowHost({
    wasm: wasmExports,
    renderTarget: target,
    onConnected: (runtime) => {
      setStatus("Connected to ConsorsOffice shell");
      runtime.onChromeChange((chrome) => {
        const tb = document.getElementById("toolbar");
        if (tb) tb.hidden = !chrome.toolbar;
        if (filmstripEl) filmstripEl.hidden = !chrome.filmstrip;
      });
    },
  });

  let handle = null;
  let activeSlide = 0;

  function renderFilmstrip() {
    if (!filmstripEl || handle === null) return;
    const count = bridge.slideCount(handle);
    filmstripEl.textContent = "";
    for (let i = 0; i < count; i += 1) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "slide-btn";
      btn.textContent = `Slide ${i + 1}`;
      btn.setAttribute("aria-current", i === activeSlide ? "true" : "false");
      btn.addEventListener("click", () => selectSlide(i));
      filmstripEl.appendChild(btn);
    }
  }

  function selectSlide(idx) {
    if (handle === null) return;
    activeSlide = idx;
    const res = bridge.mountSlide({ handle, slideIndex: idx, dpi: 96, target });
    if (res.ok) {
      const fb = bridge.zeroCopyRgbaView({ handle });
      sink.presentFullFrame(fb, res.value.width, res.value.height);
      setStatus(`Slide ${idx + 1}/${bridge.slideCount(handle)} (${res.value.width}x${res.value.height})`);
    }
    renderFilmstrip();
  }

  function openNewBlank() {
    if (handle !== null) bridge.closeSession(handle);
    const created = bridge.newBlankSession({ widthEmu: 12_192_000n, heightEmu: 6_858_000n });
    if (created.ok) {
      handle = created.value;
      selectSlide(0);
    }
  }

  document.getElementById("btn-new")?.addEventListener("click", openNewBlank);
  document.getElementById("btn-add-slide")?.addEventListener("click", () => {
    if (handle === null) return;
    const res = bridge.addSlide({ handle, layoutIndex: 0 });
    if (res.ok) selectSlide(bridge.slideCount(handle) - 1);
  });
  document.getElementById("btn-undo")?.addEventListener("click", () => {
    if (handle !== null) bridge.undo({ handle, target });
  });
  document.getElementById("btn-redo")?.addEventListener("click", () => {
    if (handle !== null) bridge.redo({ handle, target });
  });
  document.getElementById("btn-export-pptx")?.addEventListener("click", () => {
    if (handle !== null) {
      downloadBlob(
        bridge.exportPptx({ handle }),
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "deck.pptx",
      );
    }
  });
  document.getElementById("btn-export-pdf")?.addEventListener("click", () => {
    if (handle !== null) {
      downloadBlob(bridge.exportPdf({ handle }), "application/pdf", "deck.pdf");
    }
  });
  document.getElementById("btn-export-html")?.addEventListener("click", () => {
    if (handle !== null) {
      downloadBlob(bridge.exportStandaloneHtmlPlayer({ handle }), "text/html", "deck.html");
    }
  });
  document.getElementById("btn-export-odp")?.addEventListener("click", () => {
    if (handle !== null) {
      downloadBlob(
        bridge.exportOdp({ handle }),
        "application/vnd.oasis.opendocument.presentation",
        "deck.odp",
      );
    }
  });
  fileInput?.addEventListener("change", async () => {
    const file = fileInput.files?.[0];
    if (!file) return;
    const bytes = new Uint8Array(await file.arrayBuffer());
    if (handle !== null) bridge.closeSession(handle);
    const opened = bridge.openSession(bytes);
    if (!opened.ok) {
      setStatus(`Open failed: ${opened.reason}`);
      return;
    }
    handle = opened.value;
    selectSlide(0);
  });

  openNewBlank();
}

boot().catch((err) => setStatus(`Boot failed: ${String(err)}`));
