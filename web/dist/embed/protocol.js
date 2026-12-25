/**
 * ConsorsOffice Sandbox `<iframe>` + `MessagePort` Embed Contract for `pptx5`.
 *
 * Implements the full bidirectional RPC & event contract:
 *   - Handshake: `pptx5-connect` (`version: 1`, `sessionId`, `capabilities`, transferred `MessagePort`)
 *   - RPC methods: `ready`, `loadFile` (<= 64 MiB transferable `ArrayBuffer`), `createBlankDocument`,
 *     `exportPptx`, `exportHtml`, `exportOdp`, `exportPdf`, `verifyBytes`, `getDocumentState`,
 *     `notifySaved`, `getPrintPages`, `chrome.set`, `automation.execute`, `setShellContext`,
 *     `setDragOver`, `getCaretRect`
 *   - Capabilities: `host-fonts-v1`, `document-change-events-v1`, `transferable-array-buffer`
 *   - Outbound shell events: `ready`, `shell_shortcut`, `shell_command`, `document-change-events-v1`
 */

import {
  Pptx5WasmBridge,
                        
                           
                     
} from "../pptx5-bridge.js";
import { HostFontBridgeClient, HOST_FONTS_CAPABILITY,                      } from "./host-fonts.js";

export const PPTX5_EMBED_PROTOCOL_VERSION = 1         ;
export const PPTX5_MAX_LOAD_BYTES = 64 * 1024 * 1024;
export const PPTX5_EMBED_CAPABILITIES = [
  "transferable-array-buffer",
  HOST_FONTS_CAPABILITY,
  "document-change-events-v1",
  "export-pptx",
  "export-pdf",
  "export-html",
  "export-odp",
  "print-pages-svg",
]         ;

                                        
                                 
                      
                             
                                            
 

                                  
                                 
                      
                          
                                            
 

                                   
                                  
                      
                       
                            
                          
 

                                  
                               
                 
             
                      
                     
                                  
                                            
 

                                        
                   
                     
                     
                                     
 

                                    
                 
                                     
                    
                                      
 

                              
                     
                     
                         
                          
                            
 

                                     
                         
                          
                            
                                 
                              
                                    
                       
 

export class Pptx5EmbedRuntime {
                   bridge                 ;
                   port                 ;
                   hostFonts                      ;
                   sessionId        ;
                   renderTarget                      ;
                   onMessageBound                                          ;

          handle                       = null;
          activeSlideIndex = 0;
          dpi = 96;
          revision = 0;
          savedRevision = 0;
          dragOver = false;
          caretRect              = { x: 0, y: 0, width: 0, height: 0, visible: false };
          chrome                        = {
    toolbar: true,
    filmstrip: true,
    statusBar: true,
    theme: "system",
  };
          shellContext                    = {
    locale: "en-US",
    theme: "system",
    readOnly: false,
    hostCapabilities: [],
  };
                   chromeListeners = new Set                                    ();
                   dragListeners = new Set                           ();

         constructor(options   
                                    
                                   
                               
                                                
   ) {
    const created = Pptx5WasmBridge.create(options.wasm);
    if (!created.ok) {
      throw new Error(`Pptx5EmbedRuntime: invalid WASM exports: ${created.reason}`);
    }
    this.bridge = created.value;
    this.port = options.port;
    this.sessionId = options.sessionId;
    this.renderTarget = options.renderTarget;
    this.hostFonts = new HostFontBridgeClient(options.port);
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

         getHostFontClient()                       {
    return this.hostFonts;
  }

         getChromeState()                        {
    return { ...this.chrome };
  }

         getShellContext()                    {
    return { ...this.shellContext };
  }

         isDragOver()          {
    return this.dragOver;
  }

         setCaretRect(rect             )       {
    this.caretRect = { ...rect };
  }

         onChromeChange(listener                                    )             {
    this.chromeListeners.add(listener);
    return () => this.chromeListeners.delete(listener);
  }

         onDragOverChange(listener                           )             {
    this.dragListeners.add(listener);
    return () => this.dragListeners.delete(listener);
  }

         emitShellShortcut(shortcut        , meta                          )       {
    this.emitEvent("shell_shortcut", { shortcut, ...(meta ?? {}) });
  }

         emitShellCommand(command        , args                          )       {
    this.emitEvent("shell_command", { command, args: args ?? {} });
  }

         getDocumentState()                     {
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

         async handleMessage(data         )                {
    if (this.hostFonts.handleIncomingMessage(data)) {
      return;
    }
    if (typeof data !== "object" || data === null) {
      return;
    }
    const rec = data                           ;
    if (rec["type"] !== "pptx5-request" || typeof rec["id"] !== "string" || typeof rec["method"] !== "string") {
      return;
    }
    const req = rec                              ;
    try {
      const { result, transfer } = await this.dispatchMethod(req.method, req.params ?? {});
      const resp                   = {
        type: "pptx5-response",
        id: req.id,
        ok: true,
        result,
      };
      this.port.postMessage(resp, transfer);
    } catch (err) {
      const resp                   = {
        type: "pptx5-response",
        id: req.id,
        ok: false,
        error: err instanceof Error ? err.message : String(err),
      };
      this.port.postMessage(resp);
    }
  }

         dispose()       {
    if (typeof this.port.removeEventListener === "function") {
      this.port.removeEventListener("message", this.onMessageBound);
    }
    this.hostFonts.dispose();
    if (this.handle !== null) {
      this.bridge.closeSession(this.handle);
      this.handle = null;
    }
  }

          async dispatchMethod(
    method        ,
    params                         ,
  )                                                                            {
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
        let bytes            ;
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
        const pages                                                          = [];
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
            (x)              => typeof x === "string",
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
        return { result: { ...this.caretRect } };

      case "automation.execute":
        return { result: await this.executeAutomation(params) };

      default:
        throw new Error(`Unsupported ConsorsOffice RPC method: ${method}`);
    }
  }

          async executeAutomation(params                         )                   {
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
          ? params["faces"].filter((x)              => typeof x === "string")
          : undefined;
        return this.hostFonts.syncFacesIntoWasm({ bridge: this.bridge, handle: h, faces });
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

          mountActiveSlide()       {
    if (this.handle === null) return;
    this.bridge.mountSlide({
      handle: this.handle,
      slideIndex: this.activeSlideIndex,
      dpi: this.dpi,
      target: this.renderTarget,
    });
  }

          requireHandle()                {
    if (this.handle === null) {
      throw new Error("No active pptx5 presentation session");
    }
    return this.handle;
  }

          closeCurrent()       {
    if (this.handle !== null) {
      this.bridge.closeSession(this.handle);
      this.handle = null;
    }
  }

          emitDocumentChange(cause        )       {
    this.emitEvent("document-change-events-v1", {
      cause,
      ...this.getDocumentState(),
    });
  }

          emitEvent(event                          , payload                         )       {
    const msg                  = { type: "pptx5-event", event, payload };
    this.port.postMessage(msg);
  }
}

/**
 * Listens on `window` for a ConsorsOffice `pptx5-connect` handshake carrying a transferred
 * `MessagePort`, and mounts a `Pptx5EmbedRuntime` automatically.
 */
export function attachConsorsOfficeWindowHost(options   
                                  
                                              
                                                              
 )             {
  if (typeof globalThis.addEventListener !== "function") {
    return () => {};
  }
  const listener = (ev       ) => {
    const msgEv = ev                ;
    const data = msgEv.data                                         ;
    if (
      !data ||
      data.type !== "pptx5-connect" ||
      data.version !== 1 ||
      typeof data.sessionId !== "string" ||
      !Array.isArray(msgEv.ports) ||
      msgEv.ports.length === 0
    ) {
      return;
    }
    const port = msgEv.ports[0]                              ;
    const runtime = new Pptx5EmbedRuntime({
      wasm: options.wasm,
      port,
      sessionId: data.sessionId,
      renderTarget: options.renderTarget,
    });
    if (options.onConnected) {
      options.onConnected(runtime);
    }
  };
  globalThis.addEventListener("message", listener);
  return () => globalThis.removeEventListener("message", listener);
}
