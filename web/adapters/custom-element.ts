import {
  Pptx5InteractiveEditor,
  type EditorViewSnapshot,
  type PointerEventInput,
} from "../pptx5-editor";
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
    const mounted = Pptx5InteractiveEditor.mountFromBytes({
      wasm: config.wasm,
      pptxBytes: config.pptxBytes,
      initialSlide: config.initialSlide,
      dpi: config.dpi,
    });
    if (!mounted.ok) {
      return mounted;
    }
    return {
      ok: true,
      value: new Pptx5CustomElementController(mounted.value, config.host),
    };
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
