import {
import type { RenderBackendTarget } from "../pptx5-bridge.js";
import { HtmlCanvas2dSink, type HtmlCanvasLike } from "../renderers.js";
import type { Pptx5SdkExtendedWasm, SdkResult } from "../pptx5-sdk.js";
export interface ReactExternalStore<TState> {
  readonly subscribe: (onStoreChange: () => void) => () => void;
  readonly getSnapshot: () => TState;
  readonly getServerSnapshot: () => TState;
}
export interface Pptx5ReactActions {
  readonly attachCanvas: (canvas: HtmlCanvasLike | null) => void;
  readonly attachRenderTarget: (target: RenderBackendTarget | undefined) => void;
  readonly selectSlide: (slideIndex: number) => SdkResult<EditorViewSnapshot>;
  readonly setZoomDpi: (dpi: number) => SdkResult<EditorViewSnapshot>;
  readonly onPointerDown: (ev: PointerEventInput) => EditorViewSnapshot;
  readonly onPointerMove: (ev: PointerEventInput) => EditorViewSnapshot;
  readonly onPointerUp: () => EditorViewSnapshot;
  readonly onDoubleClick: (ev: PointerEventInput) => EditorViewSnapshot;
  readonly updateInlineText: (draft: string) => EditorViewSnapshot;
  readonly commitInlineText: () => EditorViewSnapshot;
  readonly setFillColor: (hex: string | number) => SdkResult<EditorViewSnapshot>;
  readonly reorderZ: (cmd: ZOrderCommand) => SdkResult<EditorViewSnapshot>;
  readonly deleteSelected: () => SdkResult<EditorViewSnapshot>;
  readonly undo: () => boolean;
  readonly redo: () => boolean;
  readonly setSearchQuery: (query: string) => EditorViewSnapshot;
  readonly exportPptxBytes: () => Uint8Array;
  readonly dispose: () => void;
}
export interface Pptx5ReactBinding {
  readonly store: ReactExternalStore<EditorViewSnapshot>;
  readonly actions: Pptx5ReactActions;
}
export declare function createPptx5ReactBinding(options:;
export interface ReactRuntimeLike {
  createElement(type: string, props: Record<string, unknown> | null, ...children: unknown[]): unknown;
  useRef<T>(initial: T): { current: T };
  useEffect(effect: () => void | (() => void), deps?: readonly unknown[]): void;
  useSyncExternalStore<T>(
    subscribe: (cb: () => void) => () => void,
    getSnapshot: () => T,
    getServerSnapshot?: () => T,
  ): T;
}
export declare function createPptx5ReactCanvasComponent(react: ReactRuntimeLike);
