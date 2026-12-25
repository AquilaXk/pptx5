import {
  Pptx5InteractiveEditor,
  type EditorViewSnapshot,
  type PointerEventInput,
  type ZOrderCommand,
} from "../pptx5-editor";
import type { RenderBackendTarget } from "../pptx5-bridge";
import { HtmlCanvas2dSink, type HtmlCanvasLike } from "../renderers";
import type { Pptx5SdkExtendedWasm, SdkResult } from "../pptx5-sdk";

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

function isCanvasLike(value: unknown): value is HtmlCanvasLike {
  return (
    typeof value === "object" &&
    value !== null &&
    typeof (value as { getContext?: unknown }).getContext === "function"
  );
}

export function createPptx5ReactBinding(options: {
  readonly wasm: Pptx5SdkExtendedWasm;
  readonly pptxBytes: Uint8Array;
  readonly initialSlide?: number;
  readonly dpi?: number;
  readonly renderTarget?: RenderBackendTarget;
  readonly canvas?: HtmlCanvasLike;
}): SdkResult<Pptx5ReactBinding> {
  const initialTarget =
    options.renderTarget ??
    (options.canvas ? new HtmlCanvas2dSink(options.canvas).asRenderTarget() : undefined);
  const mounted = Pptx5InteractiveEditor.mountFromBytes({
    wasm: options.wasm,
    pptxBytes: options.pptxBytes,
    initialSlide: options.initialSlide,
    dpi: options.dpi,
    renderTarget: initialTarget,
  });
  if (!mounted.ok) {
    return mounted;
  }
  const editor = mounted.value;
  let cachedSnapshot: EditorViewSnapshot = editor.snapshot();
  let boundCanvas: HtmlCanvasLike | null = options.canvas ?? null;
  const subscribers = new Set<() => void>();

  const unsubInternal = editor.subscribe((nextSnap) => {
    cachedSnapshot = nextSnap;
    for (const notify of subscribers) {
      notify();
    }
  });

  const store: ReactExternalStore<EditorViewSnapshot> = {
    subscribe(onStoreChange: () => void): () => void {
      subscribers.add(onStoreChange);
      return () => {
        subscribers.delete(onStoreChange);
      };
    },
    getSnapshot(): EditorViewSnapshot {
      return cachedSnapshot;
    },
    getServerSnapshot(): EditorViewSnapshot {
      return cachedSnapshot;
    },
  };

  const actions: Pptx5ReactActions = {
    attachCanvas: (canvas) => {
      if (canvas === null) {
        boundCanvas = null;
        editor.attachRenderTarget(undefined);
        return;
      }
      if (boundCanvas === canvas) {
        return;
      }
      boundCanvas = canvas;
      editor.attachRenderTarget(new HtmlCanvas2dSink(canvas).asRenderTarget());
    },
    attachRenderTarget: (target) => {
      boundCanvas = null;
      editor.attachRenderTarget(target);
    },
    selectSlide: (idx) => editor.selectSlide(idx),
    setZoomDpi: (dpi) => editor.setZoomDpi(dpi),
    onPointerDown: (ev) => editor.onPointerDown(ev),
    onPointerMove: (ev) => editor.onPointerMove(ev),
    onPointerUp: () => editor.onPointerUp(),
    onDoubleClick: (ev) => editor.onDoubleClick(ev),
    updateInlineText: (draft) => editor.updateInlineDraftText(draft),
    commitInlineText: () => editor.commitInlineTextEdit(),
    setFillColor: (hex) => editor.setSelectedFillHex(hex),
    reorderZ: (cmd) => editor.reorderSelectedZ(cmd),
    deleteSelected: () => editor.deleteSelectedShape(),
    undo: () => editor.undo(),
    redo: () => editor.redo(),
    setSearchQuery: (q) => editor.setSearchQuery(q),
    exportPptxBytes: () => editor.exportPptxBytes(),
    dispose: () => {
      boundCanvas = null;
      unsubInternal();
      subscribers.clear();
      editor.dispose();
    },
  };

  return { ok: true, value: { store, actions } };
}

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

/**
 * Factory returning a mountable React `<canvas>` component without bundling React as a dependency.
 * Automatically binds an `HtmlCanvas2dSink` to the mounted `<canvas>` element and renders live pixels.
 */
export function createPptx5ReactCanvasComponent(react: ReactRuntimeLike) {
  return function Pptx5Canvas(props: {
    readonly binding: Pptx5ReactBinding;
    readonly className?: string;
    readonly onSnapshot?: (snap: EditorViewSnapshot) => void;
  }): unknown {
    const snap = react.useSyncExternalStore(
      props.binding.store.subscribe,
      props.binding.store.getSnapshot,
      props.binding.store.getServerSnapshot,
    );
    const canvasRef = react.useRef<HtmlCanvasLike | null>(null);
    const attachRef = (el: unknown): void => {
      if (isCanvasLike(el)) {
        canvasRef.current = el;
        props.binding.actions.attachCanvas(el);
      } else if (el === null) {
        canvasRef.current = null;
      }
    };
    react.useEffect(() => {
      if (isCanvasLike(canvasRef.current)) {
        props.binding.actions.attachCanvas(canvasRef.current);
      }
      if (props.onSnapshot) {
        props.onSnapshot(snap);
      }
    }, [snap]);
    return react.createElement("canvas", {
      ref: attachRef,
      width: snap.canvasWidthPx || 1280,
      height: snap.canvasHeightPx || 720,
      className: props.className ?? "pptx5-slide-canvas",
      "data-active-slide": snap.activeSlideIndex,
      "data-total-slides": snap.totalSlides,
      onPointerDown: (ev: PointerEventInput) => props.binding.actions.onPointerDown(ev),
      onPointerMove: (ev: PointerEventInput) => props.binding.actions.onPointerMove(ev),
      onPointerUp: () => props.binding.actions.onPointerUp(),
      onDoubleClick: (ev: PointerEventInput) => props.binding.actions.onDoubleClick(ev),
    });
  };
}
