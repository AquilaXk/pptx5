import {
  Pptx5WasmBridge,
  attachHostShellWindowHost,
  createSlideRenderer,
  instantiatePptx5Wasm,
} from "./dist/index.js";

const statusEl = document.getElementById("status-text");
const filmstripEl = document.getElementById("filmstrip");
const canvasEl = document.getElementById("slide-canvas");
const fileInput = document.getElementById("file-input");
const inlineEditBar = document.getElementById("inline-edit-bar");
const inlineTextInput = document.getElementById("inline-text-input");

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

function canvasCoordsFromPointer(ev, canvas) {
  const rect = canvas.getBoundingClientRect();
  const scaleX = canvas.width / Math.max(1, rect.width);
  const scaleY = canvas.height / Math.max(1, rect.height);
  return {
    x: (ev.clientX - rect.left) * scaleX,
    y: (ev.clientY - rect.top) * scaleY,
  };
}

function computeTextareaCaretRect(inputEl, fallbackAnchor) {
  if (!inputEl || (inlineEditBar && inlineEditBar.hidden)) {
    return { x: 0, y: 0, width: 0, height: 0, visible: false };
  }
  const rect = inputEl.getBoundingClientRect();
  const style =
    typeof globalThis.getComputedStyle === "function" ? globalThis.getComputedStyle(inputEl) : null;
  const fontSize = style ? Number.parseFloat(style.fontSize) || 14 : 14;
  const lineHeight = style
    ? Number.parseFloat(style.lineHeight) || Math.round(fontSize * 1.4)
    : Math.round(fontSize * 1.4);
  const padLeft = style ? Number.parseFloat(style.paddingLeft) || 8 : 8;
  const padTop = style ? Number.parseFloat(style.paddingTop) || 6 : 6;
  const charWidth = Math.max(6, fontSize * 0.6);

  const selectionPos =
    typeof inputEl.selectionStart === "number" ? inputEl.selectionStart : inputEl.value.length;
  const prefix = inputEl.value.slice(0, selectionPos);
  const lines = prefix.split("\n");
  const lineIdx = Math.max(0, lines.length - 1);
  const colIdx = lines[lineIdx]?.length ?? 0;

  const baseX = rect.width > 0 ? rect.left + padLeft : fallbackAnchor.x;
  const baseY = rect.height > 0 ? rect.top + padTop : fallbackAnchor.y;
  const maxX = rect.width > 0 ? rect.right - 4 : baseX + 480;
  const maxY = rect.height > 0 ? Math.max(baseY, rect.bottom - lineHeight) : baseY + 120;

  return {
    x: Math.round(Math.min(maxX, baseX + colIdx * charWidth - (inputEl.scrollLeft || 0))),
    y: Math.round(Math.min(maxY, baseY + lineIdx * lineHeight - (inputEl.scrollTop || 0))),
    width: 2,
    height: Math.max(14, Math.round(lineHeight)),
    visible: true,
  };
}

async function boot() {
  const wasmExports = await instantiatePptx5Wasm("./dist/pptx5_wasm.wasm");
  const bridgeRes = Pptx5WasmBridge.create(wasmExports);
  if (!bridgeRes.ok) {
    setStatus(`WASM error: ${bridgeRes.reason}`);
    return;
  }
  const bridge = bridgeRes.value;
  const renderer = await createSlideRenderer({ canvas: canvasEl });
  const target = renderer.target;

  let activeRuntime = null;
  let handle = null;
  let activeSlide = 0;
  let selectedShapeId = null;
  let caretAnchor = { x: 120, y: 120 };
  let lastCaretRect = { x: 0, y: 0, width: 0, height: 0, visible: false };

  function syncCaretRect() {
    if (inlineEditBar && !inlineEditBar.hidden && inlineTextInput) {
      lastCaretRect = computeTextareaCaretRect(inlineTextInput, caretAnchor);
    }
    activeRuntime?.setCaretRect(lastCaretRect);
    return lastCaretRect;
  }

  function presentActiveFramebuffer(width, height) {
    if (handle === null) return;
    const rgbaView = bridge.zeroCopyRgbaView({ handle });
    const bgraWords =
      renderer.kind === "webgpu" ? bridge.zeroCopyBgraWordsView({ handle }) : undefined;
    renderer.presentFullFrame({ rgbaView, bgraWords, width, height });
  }

  // Attach host office shell iframe MessagePort embed contract if embedded
  attachHostShellWindowHost({
    wasm: wasmExports,
    renderTarget: target,
    caretRectProvider: () => syncCaretRect(),
    onConnected: (runtime) => {
      activeRuntime = runtime;
      setStatus(`Connected to host office shell (${renderer.kind})`);
      runtime.onChromeChange((chrome) => {
        const tb = document.getElementById("toolbar");
        if (tb) tb.hidden = !chrome.toolbar;
        if (filmstripEl) filmstripEl.hidden = !chrome.filmstrip;
      });
    },
  });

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

  function closeInlineEditor() {
    if (inlineEditBar) inlineEditBar.hidden = true;
    lastCaretRect = { x: 0, y: 0, width: 0, height: 0, visible: false };
    activeRuntime?.setCaretRect(lastCaretRect);
  }

  function openInlineEditorForShape(shapeId, anchorX = 120, anchorY = 120) {
    if (handle === null || !inlineEditBar || !inlineTextInput) return;
    selectedShapeId = shapeId;
    caretAnchor = { x: Math.round(anchorX), y: Math.round(anchorY) };
    const paras = bridge.readParagraphRange({ handle, start: 0, count: 200 });
    const shapeText = paras
      .filter((p) => p.slideIndex === activeSlide && p.shapeId === shapeId)
      .map((p) => p.text)
      .join("\n");
    inlineTextInput.value = shapeText;
    inlineEditBar.hidden = false;
    inlineTextInput.focus();
    inlineTextInput.setSelectionRange(shapeText.length, shapeText.length);
    syncCaretRect();
    setStatus(`Editing shape #${shapeId} on Slide ${activeSlide + 1} (${renderer.kind})`);
  }

  function commitInlineEdit() {
    if (handle === null || selectedShapeId === null || !inlineTextInput) return;
    const text = inlineTextInput.value;
    const res = bridge.applyEdits({
      handle,
      ops: [{ kind: "setText", shapeId: selectedShapeId, text }],
      target,
    });
    if (res.ok) {
      const w = wasmExports.pptx5_fb_width(handle);
      const h = wasmExports.pptx5_fb_height(handle);
      presentActiveFramebuffer(w, h);
      setStatus(`Updated text on shape #${selectedShapeId}`);
    }
    closeInlineEditor();
  }

  function selectSlide(idx) {
    if (handle === null) return;
    activeSlide = idx;
    selectedShapeId = null;
    closeInlineEditor();
    const res = bridge.mountSlide({ handle, slideIndex: idx, dpi: 96, target });
    if (res.ok) {
      presentActiveFramebuffer(res.value.width, res.value.height);
      setStatus(
        `Slide ${idx + 1}/${bridge.slideCount(handle)} (${res.value.width}x${res.value.height}, ${renderer.kind})`,
      );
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

  // Interactive canvas hit-testing & double-click inline text editing
  canvasEl?.addEventListener("click", (ev) => {
    if (handle === null) return;
    const { x, y } = canvasCoordsFromPointer(ev, canvasEl);
    const hit = bridge.hitTestPx({ handle, xPx: x, yPx: y });
    selectedShapeId = hit;
    if (hit !== null) {
      setStatus(`Selected shape #${hit} on Slide ${activeSlide + 1} (double-click to edit text)`);
      lastCaretRect = { x: Math.round(x), y: Math.round(y), width: 2, height: 22, visible: true };
      activeRuntime?.setCaretRect(lastCaretRect);
    } else {
      closeInlineEditor();
    }
  });

  canvasEl?.addEventListener("dblclick", (ev) => {
    if (handle === null) return;
    const { x, y } = canvasCoordsFromPointer(ev, canvasEl);
    const hit = bridge.hitTestPx({ handle, xPx: x, yPx: y });
    if (hit !== null) {
      openInlineEditorForShape(hit, x, y);
    }
  });

  document.getElementById("btn-add-textbox")?.addEventListener("click", () => {
    if (handle === null) return;
    const enc = new TextEncoder();
    const payload = enc.encode("rect\0New Slide Text");
    const ptr = wasmExports.pptx5_staging_alloc(payload.byteLength);
    new Uint8Array(wasmExports.memory.buffer, ptr, payload.byteLength).set(payload);
    const sid = wasmExports.pptx5_add_preset_shape_staged(
      handle,
      activeSlide,
      914_400n,
      914_400n,
      5_486_400n,
      1_371_600n,
      0,
      0,
    );
    if (sid > 0) {
      selectSlide(activeSlide);
      openInlineEditorForShape(sid, 120, 120);
    }
  });

  document.getElementById("btn-edit-text")?.addEventListener("click", () => {
    if (handle === null) return;
    if (selectedShapeId !== null) {
      openInlineEditorForShape(selectedShapeId);
      return;
    }
    const paras = bridge.readParagraphRange({ handle, start: 0, count: 100 });
    const firstOnSlide = paras.find((p) => p.slideIndex === activeSlide);
    if (firstOnSlide) {
      openInlineEditorForShape(firstOnSlide.shapeId);
    } else {
      setStatus("No editable text shape on current slide (use + Textbox)");
    }
  });

  document.getElementById("btn-commit-text")?.addEventListener("click", commitInlineEdit);
  document.getElementById("btn-cancel-text")?.addEventListener("click", closeInlineEditor);
  for (const evName of ["input", "keyup", "click", "select", "focus"]) {
    inlineTextInput?.addEventListener(evName, () => {
      syncCaretRect();
    });
  }
  inlineTextInput?.addEventListener("keydown", (ev) => {
    if (ev.key === "Enter" && (ev.metaKey || ev.ctrlKey)) {
      ev.preventDefault();
      commitInlineEdit();
    } else if (ev.key === "Escape") {
      ev.preventDefault();
      closeInlineEditor();
    }
  });

  // Forward host office shell keyboard shortcuts
  window.addEventListener("keydown", (ev) => {
    const mod = ev.metaKey || ev.ctrlKey;
    if (!mod) return;
    const key = ev.key.toLowerCase();
    if (key === "s") {
      ev.preventDefault();
      activeRuntime?.emitShellShortcut("Mod+S", { key: "s", ctrlKey: ev.ctrlKey, metaKey: ev.metaKey });
      activeRuntime?.emitShellCommand("file.save");
    } else if (key === "z" && !ev.shiftKey) {
      ev.preventDefault();
      if (handle !== null) bridge.undo({ handle, target });
      activeRuntime?.emitShellShortcut("Mod+Z", { key: "z", ctrlKey: ev.ctrlKey, metaKey: ev.metaKey });
    } else if ((key === "z" && ev.shiftKey) || key === "y") {
      ev.preventDefault();
      if (handle !== null) bridge.redo({ handle, target });
      activeRuntime?.emitShellShortcut("Mod+Shift+Z", { key, ctrlKey: ev.ctrlKey, metaKey: ev.metaKey, shiftKey: ev.shiftKey });
    }
  });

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
