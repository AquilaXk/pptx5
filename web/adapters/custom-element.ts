import {
  Pptx5InteractiveEditor,
  type EditorViewSnapshot,
  type PointerEventInput,
} from "../pptx5-editor";
import type { RenderBackendTarget } from "../pptx5-bridge";
import { HtmlCanvas2dSink, type HtmlCanvasLike } from "../renderers";
import type { Pptx5SdkExtendedWasm, SdkResult } from "../pptx5-sdk";

export interface CustomElementDomHost {
  setAttribute(name: string, value: string): void;
  dispatchCustomEvent(eventName: string, detail: EditorViewSnapshot): void;
}

export interface Pptx5ElementMountConfig {
  readonly wasm: Pptx5SdkExtendedWasm;
  readonly pptxBytes: Uint8Array;
  readonly host: CustomElementDomHost;
  readonly initialSlide?: number;
  readonly dpi?: number;
  readonly canvas?: HtmlCanvasLike;
  readonly renderTarget?: RenderBackendTarget;
}

export class Pptx5CustomElementController {
  public static readonly tagName = "pptx5-slide-surface";
  public static readonly observedAttributes: readonly string[] = [
    "slide",
    "dpi",
    "search",
    "readonly",
  ];

  private readonly editor: Pptx5InteractiveEditor;
  private readonly host: CustomElementDomHost;
  private readonly unsubscribe: () => void;
  private readOnly = false;

  private constructor(editor: Pptx5InteractiveEditor, host: CustomElementDomHost) {
    this.editor = editor;
    this.host = host;
    this.unsubscribe = this.editor.subscribe((snap) => {
      this.host.setAttribute("data-active-slide", String(snap.activeSlideIndex));
      this.host.setAttribute("data-total-slides", String(snap.totalSlides));
      this.host.dispatchCustomEvent("pptx5-state-change", snap);
    });
  }

  public static connect(
    config: Pptx5ElementMountConfig,
  ): SdkResult<Pptx5CustomElementController> {
    const resolvedTarget =
      config.renderTarget ??
      (config.canvas ? new HtmlCanvas2dSink(config.canvas).asRenderTarget() : undefined);
    const mounted = Pptx5InteractiveEditor.mountFromBytes({
      wasm: config.wasm,
      pptxBytes: config.pptxBytes,
      initialSlide: config.initialSlide,
      dpi: config.dpi,
      renderTarget: resolvedTarget,
    });
    if (!mounted.ok) {
      return mounted;
    }
    return {
      ok: true,
      value: new Pptx5CustomElementController(mounted.value, config.host),
    };
  }

  public attachCanvas(canvas: HtmlCanvasLike | null): void {
    this.editor.attachRenderTarget(
      canvas ? new HtmlCanvas2dSink(canvas).asRenderTarget() : undefined,
    );
  }

  public attachRenderTarget(target: RenderBackendTarget | undefined): void {
    this.editor.attachRenderTarget(target);
  }

  public onAttributeChanged(
    name: string,
    oldValue: string | null,
    newValue: string | null,
  ): void {
    if (oldValue === newValue) {
      return;
    }
    switch (name) {
      case "slide": {
        const parsed = Number.parseInt(newValue ?? "0", 10);
        if (Number.isFinite(parsed) && parsed >= 0) {
          this.editor.selectSlide(parsed);
        }
        break;
      }
      case "dpi": {
        const parsedDpi = Number.parseFloat(newValue ?? "96");
        if (Number.isFinite(parsedDpi) && parsedDpi >= 24) {
          this.editor.setZoomDpi(parsedDpi);
        }
        break;
      }
      case "search": {
        this.editor.setSearchQuery(newValue ?? "");
        break;
      }
      case "readonly": {
        this.readOnly = newValue !== null && newValue !== "false" && newValue !== "0";
        break;
      }
      default:
        break;
    }
  }

  public handlePointerDown(input: PointerEventInput): EditorViewSnapshot {
    if (this.readOnly) {
      return this.editor.snapshot();
    }
    return this.editor.onPointerDown(input);
  }

  public handlePointerMove(input: PointerEventInput): EditorViewSnapshot {
    if (this.readOnly) {
      return this.editor.snapshot();
    }
    return this.editor.onPointerMove(input);
  }

  public handlePointerUp(): EditorViewSnapshot {
    if (this.readOnly) {
      return this.editor.snapshot();
    }
    return this.editor.onPointerUp();
  }

  public handleDoubleClick(input: PointerEventInput): EditorViewSnapshot {
    if (this.readOnly) {
      return this.editor.snapshot();
    }
    return this.editor.onDoubleClick(input);
  }

  public commitInlineText(draft: string): EditorViewSnapshot {
    if (this.readOnly) {
      return this.editor.snapshot();
    }
    this.editor.updateInlineDraftText(draft);
    return this.editor.commitInlineTextEdit();
  }

  public snapshot(): EditorViewSnapshot {
    return this.editor.snapshot();
  }

  public exportPptx(): Uint8Array {
    return this.editor.exportPptxBytes();
  }

  public disconnect(): void {
    this.unsubscribe();
    this.editor.dispose();
  }
}

/**
 * Registers a real browser Custom Element (`<pptx5-slide-surface>`) extending `HTMLElement`
 * with an attached shadow Canvas2D viewport wired to `Pptx5CustomElementController` via `HtmlCanvas2dSink`.
 */
export function definePptx5CustomElement(tagName = Pptx5CustomElementController.tagName): boolean {
  if (typeof customElements === "undefined" || typeof HTMLElement === "undefined") {
    return false;
  }
  if (customElements.get(tagName) !== undefined) {
    return true;
  }
  class Pptx5SlideSurfaceElement extends HTMLElement {
    public static get observedAttributes(): readonly string[] {
      return Pptx5CustomElementController.observedAttributes;
    }
    private controller: Pptx5CustomElementController | null = null;
    private readonly canvas: HTMLCanvasElement;

    public constructor() {
      super();
      const shadow = this.attachShadow({ mode: "open" });
      this.canvas = document.createElement("canvas");
      this.canvas.setAttribute("part", "canvas");
      shadow.appendChild(this.canvas);
    }

    public mountDeck(wasm: Pptx5SdkExtendedWasm, pptxBytes: Uint8Array, dpi = 96): boolean {
      this.controller?.disconnect();
      const sink = new HtmlCanvas2dSink(this.canvas as unknown as HtmlCanvasLike);
      const res = Pptx5CustomElementController.connect({
        wasm,
        pptxBytes,
        dpi,
        renderTarget: sink.asRenderTarget(),
        host: {
          setAttribute: (k, v) => this.setAttribute(k, v),
          dispatchCustomEvent: (name, detail) => {
            this.dispatchEvent(new CustomEvent(name, { detail, bubbles: true }));
          },
        },
      });
      if (!res.ok) return false;
      this.controller = res.value;
      return true;
    }

    public attributeChangedCallback(name: string, oldVal: string | null, newVal: string | null): void {
      this.controller?.onAttributeChanged(name, oldVal, newVal);
    }

    public disconnectedCallback(): void {
      this.controller?.disconnect();
      this.controller = null;
    }
  }
  customElements.define(tagName, Pptx5SlideSurfaceElement);
  return true;
}
