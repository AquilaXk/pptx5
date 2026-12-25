/**
 * Host Office Shell Sandbox `<iframe>` + `MessagePort` Embed Contract for `pptx5` (19/19 RPCs).
 *
 * Implements the complete bidirectional RPC & event contract:
 *   1. `pptx5-connect` handshake (`version: 1`, `sessionId`, `capabilities`, `isUsableParentOrigin`)
 *   2. `ready` (event + RPC)
 *   3. `loadFile` (<= 64 MiB transferable `ArrayBuffer` + Fail-Closed)
 *   4. `createBlankDocument`
 *   5. `exportPptx` / `exportPdf` / `exportHtml` / `exportOdp` (transferable binary + text)
 *   6. `verifyBytes`
 *   7. `getDocumentState` (`dirty`/`revision`)
 *   8. `notifySaved`
 *   9. `getPrintPages` (slide-by-slide SVG)
 *  10. `chrome.set`
 *  11. `automation.execute`
 *  12. `setShellContext`
 *  13. `setDragOver`
 *  14. `getCaretRect`
 *  15. `readParagraphRange` & `applyCopilotEdits` (backed by real Rust WASM exports)
 *  16. `host-fonts-v1` (`enableHostFonts` + `hostFontsReply` + `shell_fonts` list/read)
 *  17. `shell_shortcut` (bidirectional RPC + event)
 *  18. `shell_command` (bidirectional RPC + event)
 *  19. `document-change-events-v1`
 */

import {
  Pptx5WasmBridge,
  type Pptx5CopilotEdit,
  type Pptx5WasmExports,
  type RenderBackendTarget,
  type SessionHandle,
} from "../pptx5-bridge";
import {
  createShellFontBridge,
  HOST_FONTS_CAPABILITY,
  syncHostFontsIntoWasm,
  type MessagePortLike,
  type ShellFontBridge,
  type ShellFontsRequest,
} from "./host-fonts";

export const PPTX5_EMBED_PROTOCOL_VERSION = 1 as const;
export const PPTX5_MAX_LOAD_BYTES = 64 * 1024 * 1024;
export const PPTX5_EMBED_CAPABILITIES = [
  "transferable-array-buffer",
  HOST_FONTS_CAPABILITY,
  "document-change-events-v1",
  "copilot-v1",
  "caret-rect-v1",
  "export-pptx",
  "export-pdf",
  "export-html",
  "export-odp",
  "print-pages-svg",
] as const;

const USABLE_PARENT_PROTOCOLS: ReadonlySet<string> = new Set(["http:", "https:", "tauri:"]);

export function isUsableParentOrigin(origin: string): boolean {
  if (!origin || origin === "null") {
    return false;
  }
  try {
    return USABLE_PARENT_PROTOCOLS.has(new URL(origin).protocol);
  } catch {
    return false;
  }
}

export interface Pptx5ConnectHandshake {
  readonly type: "pptx5-connect";
  readonly version: 1;
  readonly sessionId: string;
  readonly capabilities?: readonly string[];
}

export interface Pptx5RpcRequest {
  readonly type: "pptx5-request";
  readonly id: string | number;
  readonly method: string;
  readonly params?: Record<string, unknown>;
}

export interface Pptx5RpcResponse {
  readonly type: "pptx5-response";
  readonly id: string | number;
  readonly ok: boolean;
  readonly result?: unknown;
  readonly error?: string;
}

export interface Pptx5EmbedEvent {
  readonly type: "pptx5-event";
  readonly event:
    | "ready"
    | "shell_fonts"
    | "shell_shortcut"
    | "shell_command"
    | "document-change-events-v1";
  readonly payload: Record<string, unknown>;
}

export interface ChromeVisibilityState {
  toolbar: boolean;
  filmstrip: boolean;
  statusBar: boolean;
  theme: "light" | "dark" | "system";
}

export interface ShellContextState {
  locale: string;
  theme: "light" | "dark" | "system";
  readOnly: boolean;
  hostCapabilities: readonly string[];
}

export interface CaretRectPx {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
  readonly visible: boolean;
}

export interface Pptx5DocumentState {
  readonly open: boolean;
  readonly dirty: boolean;
  readonly revision: number;
  readonly savedRevision: number;
  readonly slideCount: number;
  readonly activeSlideIndex: number;
  readonly dpi: number;
}

export interface Pptx5ShellShortcutPayload {
  readonly reason: "shell_shortcut";
  readonly shortcut: string;
  readonly key?: string;
  readonly ctrlKey?: boolean;
  readonly metaKey?: boolean;
  readonly shiftKey?: boolean;
  readonly altKey?: boolean;
}

export interface Pptx5ShellCommandPayload {
  readonly reason: "shell_command";
  readonly command: string;
  readonly args?: Record<string, unknown>;
}

export interface Pptx5EmbedHooks {
  readonly onShellShortcut?: (payload: Pptx5ShellShortcutPayload) => void;
  readonly onShellCommand?: (payload: Pptx5ShellCommandPayload) => void;
}

export function isValidConnectHandshake(value: unknown): value is Pptx5ConnectHandshake {
  if (typeof value !== "object" || value === null) {
    return false;
  }
  const rec = value as Record<string, unknown>;
  if (
    rec["type"] !== "pptx5-connect" ||
    rec["version"] !== PPTX5_EMBED_PROTOCOL_VERSION ||
    typeof rec["sessionId"] !== "string" ||
    (rec["sessionId"] as string).length === 0
  ) {
    return false;
  }
  if (rec["capabilities"] !== undefined) {
    if (!Array.isArray(rec["capabilities"])) {
      return false;
    }
    if (
      rec["capabilities"].length > 0 &&
      !rec["capabilities"].includes("transferable-array-buffer")
    ) {
      return false;
    }
  }
  return true;
}

export class Pptx5EmbedRuntime {
  private readonly bridge: Pptx5WasmBridge;
  private readonly port: MessagePortLike;
  private readonly fontBridge: ShellFontBridge;
  private readonly loadedFontCache = new Set<string>();
  private readonly sessionId: string;
  private readonly renderTarget?: RenderBackendTarget;
  private readonly hooks: Pptx5EmbedHooks;
  private readonly onMessageBound: (ev: { readonly data: unknown }) => void;
  private readonly unsubFontRelay: () => void;

  private handle: SessionHandle | null = null;
  private activeSlideIndex = 0;
  private dpi = 96;
  private revision = 0;
  private savedRevision = 0;
  private dragOver = false;
  private caretRect: CaretRectPx = { x: 0, y: 0, width: 0, height: 0, visible: false };
  private caretRectProvider?: () => CaretRectPx;
  private chrome: ChromeVisibilityState = {
    toolbar: true,
    filmstrip: true,
    statusBar: true,
    theme: "system",
  };
  private shellContext: ShellContextState = {
    locale: "en-US",
    theme: "system",
    readOnly: false,
    hostCapabilities: [],
  };
  private readonly chromeListeners = new Set<(c: ChromeVisibilityState) => void>();
  private readonly dragListeners = new Set<(active: boolean) => void>();

  public constructor(options: {
    readonly wasm: Pptx5WasmExports;
    readonly port: MessagePortLike;
    readonly sessionId: string;
    readonly renderTarget?: RenderBackendTarget;
    readonly hooks?: Pptx5EmbedHooks;
    readonly caretRectProvider?: () => CaretRectPx;
    readonly fontTimeoutMs?: number;
  }) {
    const created = Pptx5WasmBridge.create(options.wasm);
    if (!created.ok) {
      throw new Error(`Pptx5EmbedRuntime: invalid WASM exports: ${created.reason}`);
    }
    this.bridge = created.value;
    this.port = options.port;
    this.sessionId = options.sessionId;
    this.renderTarget = options.renderTarget;
    this.hooks = options.hooks ?? {};
    this.caretRectProvider = options.caretRectProvider;
    this.fontBridge = createShellFontBridge(options.fontTimeoutMs);
    this.unsubFontRelay = this.fontBridge.relay.add((request: ShellFontsRequest) => {
      this.emitEvent("shell_fonts", request as unknown as Record<string, unknown>);
    });

    this.onMessageBound = (ev) => {
      void this.handleMessage(ev.data);
    };
    if (typeof this.port.addEventListener === "function") {
      this.port.addEventListener("message", this.onMessageBound);
    }
    if (typeof this.port.start === "function") {
      this.port.start();
    }
    this.emitEvent("ready", {
      version: PPTX5_EMBED_PROTOCOL_VERSION,
      sessionId: this.sessionId,
      capabilities: [...PPTX5_EMBED_CAPABILITIES],
      maxLoadBytes: PPTX5_MAX_LOAD_BYTES,
    });
  }

  public getFontBridge(): ShellFontBridge {
    return this.fontBridge;
  }

  public getChromeState(): ChromeVisibilityState {
    return { ...this.chrome };
  }

  public getShellContext(): ShellContextState {
    return { ...this.shellContext };
  }

  public isDragOver(): boolean {
    return this.dragOver;
  }

  public setCaretRect(rect: CaretRectPx): void {
    this.caretRect = { ...rect };
  }

  public setCaretRectProvider(provider: (() => CaretRectPx) | undefined): void {
    this.caretRectProvider = provider;
  }

  public onChromeChange(listener: (c: ChromeVisibilityState) => void): () => void {
    this.chromeListeners.add(listener);
    return () => this.chromeListeners.delete(listener);
  }

  public onDragOverChange(listener: (active: boolean) => void): () => void {
    this.dragListeners.add(listener);
    return () => this.dragListeners.delete(listener);
  }

  public emitShellShortcut(shortcut: string, meta?: Record<string, unknown>): void {
    this.emitEvent("shell_shortcut", { reason: "shell_shortcut", shortcut, ...(meta ?? {}) });
  }

  public emitShellCommand(command: string, args?: Record<string, unknown>): void {
    this.emitEvent("shell_command", { reason: "shell_command", command, args: args ?? {} });
  }

  public getDocumentState(): Pptx5DocumentState {
    return {
      open: this.handle !== null,
      dirty: this.revision !== this.savedRevision,
      revision: this.revision,
      savedRevision: this.savedRevision,
      slideCount: this.handle !== null ? this.bridge.slideCount(this.handle) : 0,
      activeSlideIndex: this.activeSlideIndex,
      dpi: this.dpi,
    };
  }

  public async handleMessage(data: unknown): Promise<void> {
    if (typeof data !== "object" || data === null) {
      return;
    }
    const rec = data as Record<string, unknown>;
    const validId = typeof rec["id"] === "string" || Number.isSafeInteger(rec["id"]);
    if (rec["type"] !== "pptx5-request" || !validId || typeof rec["method"] !== "string") {
      return;
    }
    const req = rec as unknown as Pptx5RpcRequest;
    try {
      const { result, transfer } = await this.dispatchMethod(req.method, req.params ?? {});
      const resp: Pptx5RpcResponse = {
        type: "pptx5-response",
        id: req.id,
        ok: true,
        result,
      };
      this.port.postMessage(resp, transfer);
    } catch (err) {
      const resp: Pptx5RpcResponse = {
        type: "pptx5-response",
        id: req.id,
        ok: false,
        error: err instanceof Error ? err.message : String(err),
      };
      this.port.postMessage(resp);
    }
  }

  public dispose(): void {
    if (typeof this.port.removeEventListener === "function") {
      this.port.removeEventListener("message", this.onMessageBound);
    }
    this.unsubFontRelay();
    this.fontBridge.dispose();
    this.loadedFontCache.clear();
    if (this.handle !== null) {
      this.bridge.closeSession(this.handle);
      this.handle = null;
    }
  }

  private async dispatchMethod(
    method: string,
    params: Record<string, unknown>,
  ): Promise<{ readonly result: unknown; readonly transfer?: Transferable[] }> {
    switch (method) {
      case "ready":
        return {
          result: {
            version: PPTX5_EMBED_PROTOCOL_VERSION,
            sessionId: this.sessionId,
            capabilities: [...PPTX5_EMBED_CAPABILITIES],
            state: this.getDocumentState(),
          },
        };

      case "loadFile": {
        const raw = params["buffer"] ?? params["bytes"];
        let bytes: Uint8Array;
        if (raw instanceof ArrayBuffer) {
          bytes = new Uint8Array(raw);
        } else if (raw instanceof Uint8Array) {
          bytes = raw;
        } else {
          throw new Error("loadFile requires an ArrayBuffer or Uint8Array");
        }
        if (bytes.byteLength === 0 || bytes.byteLength > PPTX5_MAX_LOAD_BYTES) {
          throw new Error(
            `loadFile byteLength ${bytes.byteLength} exceeds 64 MiB Fail-Closed limit`,
          );
        }
        this.closeCurrent();
        const opened = this.bridge.openSession(bytes);
        if (!opened.ok) {
          throw new Error(`loadFile failed: ${opened.reason}`);
        }
        this.handle = opened.value;
        this.activeSlideIndex = 0;
        this.dpi = typeof params["dpi"] === "number" ? params["dpi"] : 96;
        this.revision = 1;
        this.savedRevision = 1;
        if (this.bridge.slideCount(this.handle) > 0) {
          this.mountActiveSlide();
        }
        this.emitDocumentChange("load");
        return { result: this.getDocumentState() };
      }

      case "createBlankDocument": {
        const widthEmu = BigInt(typeof params["widthEmu"] === "number" ? params["widthEmu"] : 12_192_000);
        const heightEmu = BigInt(typeof params["heightEmu"] === "number" ? params["heightEmu"] : 6_858_000);
        this.closeCurrent();
        const created = this.bridge.newBlankSession({ widthEmu, heightEmu });
        if (!created.ok) {
          throw new Error(`createBlankDocument failed: ${created.reason}`);
        }
        this.handle = created.value;
        this.activeSlideIndex = 0;
        this.revision = 1;
        this.savedRevision = 1;
        this.mountActiveSlide();
        this.emitDocumentChange("create");
        return { result: this.getDocumentState() };
      }

      case "exportPptx": {
        const h = this.requireHandle();
        const bytes = this.bridge.exportPptx({ handle: h });
        const buf = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
        return { result: { buffer: buf, byteLength: buf.byteLength }, transfer: [buf] };
      }

      case "exportHtml": {
        const h = this.requireHandle();
        const html = this.bridge.exportStandaloneHtmlPlayer({ handle: h });
        return { result: { html, byteLength: html.length } };
      }

      case "exportOdp": {
        const h = this.requireHandle();
        const bytes = this.bridge.exportOdp({ handle: h });
        const buf = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
        return { result: { buffer: buf, byteLength: buf.byteLength }, transfer: [buf] };
      }

      case "exportPdf": {
        const h = this.requireHandle();
        const bytes = this.bridge.exportPdf({ handle: h });
        const buf = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
        return { result: { buffer: buf, byteLength: buf.byteLength }, transfer: [buf] };
      }

      case "verifyBytes": {
        const raw = params["buffer"] ?? params["bytes"];
        const bytes =
          raw instanceof ArrayBuffer
            ? new Uint8Array(raw)
            : raw instanceof Uint8Array
              ? raw
              : null;
        if (bytes === null) {
          return { result: { valid: false, reason: "missing bytes" } };
        }
        return { result: { valid: this.bridge.verifyBytes(bytes), byteLength: bytes.byteLength } };
      }

      case "getDocumentState":
        return { result: this.getDocumentState() };

      case "notifySaved": {
        this.savedRevision = this.revision;
        this.emitDocumentChange("saved");
        return { result: this.getDocumentState() };
      }

      case "getPrintPages": {
        const h = this.requireHandle();
        const count = this.bridge.slideCount(h);
        const pages: { readonly slideIndex: number; readonly svg: string }[] = [];
        for (let i = 0; i < count; i += 1) {
          pages.push({
            slideIndex: i,
            svg: this.bridge.exportSlideSvg({ handle: h, slideIndex: i }),
          });
        }
        return { result: { pageCount: pages.length, pages } };
      }

      case "chrome.set": {
        if (typeof params["toolbar"] === "boolean") this.chrome.toolbar = params["toolbar"];
        if (typeof params["filmstrip"] === "boolean") this.chrome.filmstrip = params["filmstrip"];
        if (typeof params["statusBar"] === "boolean") this.chrome.statusBar = params["statusBar"];
        if (params["theme"] === "light" || params["theme"] === "dark" || params["theme"] === "system") {
          this.chrome.theme = params["theme"];
        }
        for (const fn of this.chromeListeners) fn(this.getChromeState());
        return { result: this.getChromeState() };
      }

      case "setShellContext": {
        if (typeof params["locale"] === "string") this.shellContext.locale = params["locale"];
        if (params["theme"] === "light" || params["theme"] === "dark" || params["theme"] === "system") {
          this.shellContext.theme = params["theme"];
        }
        if (typeof params["readOnly"] === "boolean") this.shellContext.readOnly = params["readOnly"];
        if (Array.isArray(params["hostCapabilities"])) {
          this.shellContext.hostCapabilities = params["hostCapabilities"].filter(
            (x): x is string => typeof x === "string",
          );
        }
        return { result: this.getShellContext() };
      }

      case "setDragOver": {
        this.dragOver = Boolean(params["active"]);
        for (const fn of this.dragListeners) fn(this.dragOver);
        return { result: { dragOver: this.dragOver } };
      }

      case "getCaretRect":
        return {
          result: this.caretRectProvider ? { ...this.caretRectProvider() } : { ...this.caretRect },
        };

      case "readParagraphRange": {
        const h = this.requireHandle();
        const start =
          typeof params["start"] === "number" &&
          Number.isSafeInteger(params["start"]) &&
          (params["start"] as number) >= 0
            ? (params["start"] as number)
            : 0;
        const count =
          typeof params["count"] === "number" &&
          Number.isSafeInteger(params["count"]) &&
          (params["count"] as number) >= 0
            ? (params["count"] as number)
            : 50;
        const paragraphs = this.bridge.readParagraphRange({ handle: h, start, count });
        return { result: { start, count, paragraphs } };
      }

      case "applyCopilotEdits": {
        const h = this.requireHandle();
        const rawEdits = params["edits"];
        if (!Array.isArray(rawEdits)) {
          throw new Error("applyCopilotEdits requires { edits: [...] }");
        }
        const edits: Pptx5CopilotEdit[] = [];
        for (const item of rawEdits) {
          if (typeof item !== "object" || item === null) {
            throw new Error("Each copilot edit must be an object");
          }
          const rec = item as Record<string, unknown>;
          const slideIndex = Number(rec["slideIndex"] ?? this.activeSlideIndex);
          const shapeId = Number(rec["shapeId"]);
          const text = rec["text"];
          if (
            !Number.isInteger(slideIndex) ||
            slideIndex < 0 ||
            !Number.isInteger(shapeId) ||
            shapeId <= 0 ||
            typeof text !== "string"
          ) {
            throw new Error("Invalid copilot edit record (requires slideIndex, shapeId > 0, text)");
          }
          edits.push({ slideIndex, shapeId, text });
        }
        const appliedCount = this.bridge.applyCopilotEdits({ handle: h, edits });
        if (appliedCount > 0) {
          this.revision += 1;
          this.mountActiveSlide();
          this.emitDocumentChange("applyCopilotEdits");
        }
        return { result: { appliedCount, revision: this.revision, state: this.getDocumentState() } };
      }

      case "enableHostFonts": {
        const h = this.requireHandle();
        const faces = Array.isArray(params["faces"])
          ? params["faces"].filter((x): x is string => typeof x === "string")
          : undefined;
        const syncResult = await syncHostFontsIntoWasm({
          bridge: this.bridge,
          handle: h,
          provider: this.fontBridge.provider,
          faces,
          registerBrowserFontFace: params["registerBrowserFontFace"] === true,
          loadedCache: this.loadedFontCache,
        });
        return { result: syncResult };
      }

      case "hostFontsReply": {
        return { result: this.fontBridge.reply(params) };
      }

      case "shell_shortcut": {
        const shortcut =
          typeof params["shortcut"] === "string"
            ? params["shortcut"]
            : typeof params["key"] === "string"
              ? params["key"]
              : "";
        if (!shortcut) {
          throw new Error("shell_shortcut requires { shortcut: string } or { key: string }");
        }
        const payload: Pptx5ShellShortcutPayload = {
          reason: "shell_shortcut",
          shortcut,
          key: typeof params["key"] === "string" ? params["key"] : shortcut,
          ctrlKey: Boolean(params["ctrlKey"]),
          metaKey: Boolean(params["metaKey"]),
          shiftKey: Boolean(params["shiftKey"]),
          altKey: Boolean(params["altKey"]),
        };
        this.hooks.onShellShortcut?.(payload);
        this.emitEvent("shell_shortcut", payload as unknown as Record<string, unknown>);
        return { result: { handled: true, shortcut } };
      }

      case "shell_command": {
        const command = typeof params["command"] === "string" ? params["command"] : "";
        if (!command) {
          throw new Error("shell_command requires { command: string }");
        }
        const args =
          typeof params["args"] === "object" && params["args"] !== null
            ? (params["args"] as Record<string, unknown>)
            : undefined;
        const payload: Pptx5ShellCommandPayload = {
          reason: "shell_command",
          command,
          args,
        };
        this.hooks.onShellCommand?.(payload);
        this.emitEvent("shell_command", payload as unknown as Record<string, unknown>);
        return { result: { handled: true, command } };
      }

      case "automation.execute":
        return { result: await this.executeAutomation(params) };

      default:
        throw new Error(`Unsupported host office shell RPC method: ${method}`);
    }
  }

  private async executeAutomation(params: Record<string, unknown>): Promise<unknown> {
    const h = this.requireHandle();
    const action = String(params["action"] ?? "");
    switch (action) {
      case "selectSlide": {
        const idx = Number(params["slideIndex"] ?? 0);
        const count = this.bridge.slideCount(h);
        if (!Number.isInteger(idx) || idx < 0 || idx >= count) {
          throw new Error(`slideIndex ${idx} out of range (0..${count})`);
        }
        this.activeSlideIndex = idx;
        this.mountActiveSlide();
        return this.getDocumentState();
      }
      case "addSlide": {
        const layoutIndex = Number(params["layoutIndex"] ?? 0);
        const added = this.bridge.addSlide({ handle: h, layoutIndex });
        if (!added.ok) throw new Error(added.reason);
        this.revision += 1;
        this.emitDocumentChange("edit");
        return this.getDocumentState();
      }
      case "inspect":
        return JSON.parse(this.bridge.inspectJson({ handle: h }));
      case "validate":
        return { valid: this.bridge.validate({ handle: h }) };
      case "exportMarkdown":
        return { markdown: this.bridge.exportMarkdown({ handle: h }) };
      case "storyboard":
        return JSON.parse(
          this.bridge.exportStoryboardJson({
            handle: h,
            wordsPerMinute: typeof params["wpm"] === "number" ? params["wpm"] : 130,
          }),
        );
      case "auditAccessibility":
        return this.bridge.auditAccessibility({ handle: h });
      case "bm25Search":
        return this.bridge.bm25Search({
          handle: h,
          query: String(params["query"] ?? ""),
          topK: typeof params["topK"] === "number" ? params["topK"] : 10,
        });
      case "syncHostFonts": {
        const faces = Array.isArray(params["faces"])
          ? params["faces"].filter((x): x is string => typeof x === "string")
          : undefined;
        return syncHostFontsIntoWasm({
          bridge: this.bridge,
          handle: h,
          provider: this.fontBridge.provider,
          faces,
          loadedCache: this.loadedFontCache,
        });
      }
      case "undo": {
        const res = this.bridge.undo({ handle: h, target: this.renderTarget });
        if (res.ok) {
          this.revision += 1;
          this.emitDocumentChange("undo");
        }
        return { undone: res.ok, state: this.getDocumentState() };
      }
      case "redo": {
        const res = this.bridge.redo({ handle: h, target: this.renderTarget });
        if (res.ok) {
          this.revision += 1;
          this.emitDocumentChange("redo");
        }
        return { redone: res.ok, state: this.getDocumentState() };
      }
      default:
        throw new Error(`Unsupported automation action: ${action}`);
    }
  }

  private mountActiveSlide(): void {
    if (this.handle === null) return;
    const mounted = this.bridge.mountSlide({
      handle: this.handle,
      slideIndex: this.activeSlideIndex,
      dpi: this.dpi,
    });
    if (!mounted.ok || this.renderTarget === undefined) {
      return;
    }
    const { width, height } = mounted.value;
    if (this.renderTarget.kind === "canvas2d") {
      const rgbaView = this.bridge.zeroCopyRgbaView({ handle: this.handle });
      const imgData = this.renderTarget.sink.createImageDataView(rgbaView, width, height);
      this.renderTarget.sink.putImageData(imgData, 0, 0, 0, 0, width, height);
    } else if (this.renderTarget.kind === "webgpuBgraTexture") {
      const bgraWords = this.bridge.zeroCopyBgraWordsView({ handle: this.handle });
      this.renderTarget.sink.writeDirtyBgraTile({
        bgraWords,
        strideWidthPx: width,
        rect: { x: 0, y: 0, width, height },
      });
    }
  }

  private requireHandle(): SessionHandle {
    if (this.handle === null) {
      throw new Error("No active pptx5 presentation session");
    }
    return this.handle;
  }

  private closeCurrent(): void {
    if (this.handle !== null) {
      this.bridge.closeSession(this.handle);
      this.handle = null;
    }
  }

  private emitDocumentChange(cause: string): void {
    this.emitEvent("document-change-events-v1", {
      cause,
      ...this.getDocumentState(),
    });
  }

  private emitEvent(event: Pptx5EmbedEvent["event"], payload: Record<string, unknown>): void {
    const msg: Pptx5EmbedEvent = { type: "pptx5-event", event, payload };
    this.port.postMessage(msg);
  }
}

/**
 * Listens on `window` for a host office shell `pptx5-connect` handshake carrying a transferred
 * `MessagePort`, validates `isUsableParentOrigin(ev.origin)` and handshake capabilities,
 * and mounts a `Pptx5EmbedRuntime` automatically.
 */
export function attachHostShellWindowHost(options: {
  readonly wasm: Pptx5WasmExports;
  readonly renderTarget?: RenderBackendTarget;
  readonly allowedOrigins?: readonly string[];
  readonly hooks?: Pptx5EmbedHooks;
  readonly caretRectProvider?: () => CaretRectPx;
  readonly onConnected?: (runtime: Pptx5EmbedRuntime) => void;
}): () => void {
  if (typeof globalThis.addEventListener !== "function") {
    return () => {};
  }
  const listener = (ev: Event) => {
    const msgEv = ev as MessageEvent;
    if (!isUsableParentOrigin(msgEv.origin)) {
      return;
    }
    if (
      options.allowedOrigins &&
      options.allowedOrigins.length > 0 &&
      !options.allowedOrigins.includes(msgEv.origin)
    ) {
      return;
    }
    if (
      !isValidConnectHandshake(msgEv.data) ||
      !Array.isArray(msgEv.ports) ||
      msgEv.ports.length === 0
    ) {
      return;
    }
    const port = msgEv.ports[0] as unknown as MessagePortLike;
    const runtime = new Pptx5EmbedRuntime({
      wasm: options.wasm,
      port,
      sessionId: msgEv.data.sessionId,
      renderTarget: options.renderTarget,
      hooks: options.hooks,
      caretRectProvider: options.caretRectProvider,
    });
    if (options.onConnected) {
      options.onConnected(runtime);
    }
  };
  globalThis.addEventListener("message", listener);
  return () => globalThis.removeEventListener("message", listener);
}
