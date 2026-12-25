import {
import type { RenderBackendTarget } from "../pptx5-bridge.js";
import { HtmlCanvas2dSink, type HtmlCanvasLike } from "../renderers.js";
import type { Pptx5SdkExtendedWasm, SdkResult } from "../pptx5-sdk.js";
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
export declare class Pptx5CustomElementController {
  public static readonly tagName;
  public static readonly observedAttributes: readonly string[];
  public static connect(
    config: Pptx5ElementMountConfig,
  ): SdkResult<Pptx5CustomElementController>;
  public attachCanvas(canvas: HtmlCanvasLike | null): void;
  public attachRenderTarget(target: RenderBackendTarget | undefined): void;
  public onAttributeChanged(
    name: string,
    oldValue: string | null,
    newValue: string | null,
  ): void;
  public handlePointerDown(input: PointerEventInput): EditorViewSnapshot;
  public handlePointerMove(input: PointerEventInput): EditorViewSnapshot;
  public handlePointerUp(): EditorViewSnapshot;
  public handleDoubleClick(input: PointerEventInput): EditorViewSnapshot;
  public commitInlineText(draft: string): EditorViewSnapshot;
  public snapshot(): EditorViewSnapshot;
  public exportPptx(): Uint8Array;
  public disconnect(): void;
}
export declare function definePptx5CustomElement(tagName = Pptx5CustomElementController.tagName): boolean;
