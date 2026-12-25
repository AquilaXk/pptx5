import {
import type { RenderBackendTarget } from "../pptx5-bridge.js";
import { HtmlCanvas2dSink, type HtmlCanvasLike } from "../renderers.js";
import type { Pptx5SdkExtendedWasm, SdkResult } from "../pptx5-sdk.js";
export interface VueReactiveRefLike<TValue> {
  value: TValue;
}
export interface Pptx5VueComposable<TSnapshotRef extends VueReactiveRefLike<EditorViewSnapshot>> {
  readonly state: TSnapshotRef;
  readonly attachCanvas: (canvas: HtmlCanvasLike | null) => void;
  readonly attachRenderTarget: (target: RenderBackendTarget | undefined) => void;
  readonly nextSlide: () => SdkResult<EditorViewSnapshot>;
  readonly previousSlide: () => SdkResult<EditorViewSnapshot>;
  readonly goToSlide: (slideIndex: number) => SdkResult<EditorViewSnapshot>;
  readonly pointerDown: (ev: PointerEventInput) => EditorViewSnapshot;
  readonly pointerMove: (ev: PointerEventInput) => EditorViewSnapshot;
  readonly pointerUp: () => EditorViewSnapshot;
  readonly doubleClick: (ev: PointerEventInput) => EditorViewSnapshot;
  readonly commitText: (text: string) => EditorViewSnapshot;
  readonly fillSelected: (hex: string | number) => SdkResult<EditorViewSnapshot>;
  readonly zOrder: (cmd: ZOrderCommand) => SdkResult<EditorViewSnapshot>;
  readonly removeSelected: () => SdkResult<EditorViewSnapshot>;
  readonly search: (query: string) => EditorViewSnapshot;
  readonly undo: () => boolean;
  readonly redo: () => boolean;
  readonly toPptxBytes: () => Uint8Array;
  readonly unmount: () => void;
}
export declare function createPptx5VueController<
  TSnapshotRef extends VueReactiveRefLike<EditorViewSnapshot>,
>(options:;
export interface VueRuntimeLike {
  h(type: string, props?: Record<string, unknown> | null, children?: unknown): unknown;
  ref<T>(value: T): VueReactiveRefLike<T>;
  onBeforeUnmount(fn: () => void): void;
}
export declare function definePptx5VueCanvasComponent(vue: VueRuntimeLike);
