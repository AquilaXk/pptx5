import {
  Pptx5InteractiveEditor,
  type EditorViewSnapshot,
  type PointerEventInput,
  type ZOrderCommand,
} from "../pptx5-editor";
import type { RenderBackendTarget } from "../pptx5-bridge";
import type { Pptx5SdkExtendedWasm, SdkResult } from "../pptx5-sdk";

export interface VueReactiveRefLike<TValue> {
  value: TValue;
}

export interface Pptx5VueComposable<TSnapshotRef extends VueReactiveRefLike<EditorViewSnapshot>> {
  readonly state: TSnapshotRef;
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

export function createPptx5VueController<
  TSnapshotRef extends VueReactiveRefLike<EditorViewSnapshot>,
>(options: {
  readonly wasm: Pptx5SdkExtendedWasm;
  readonly pptxBytes: Uint8Array;
  readonly createRef: (initial: EditorViewSnapshot) => TSnapshotRef;
  readonly initialSlide?: number;
  readonly dpi?: number;
  readonly renderTarget?: RenderBackendTarget;
}): SdkResult<Pptx5VueComposable<TSnapshotRef>> {
  const mounted = Pptx5InteractiveEditor.mountFromBytes({
    wasm: options.wasm,
    pptxBytes: options.pptxBytes,
    initialSlide: options.initialSlide,
    dpi: options.dpi,
    renderTarget: options.renderTarget,
  });
  if (!mounted.ok) {
    return mounted;
  }
  const editor = mounted.value;
  const stateRef = options.createRef(editor.snapshot());
  const stopWatch = editor.subscribe((next) => {
    stateRef.value = next;
  });

  const controller: Pptx5VueComposable<TSnapshotRef> = {
    state: stateRef,
    nextSlide: () => editor.selectSlide(stateRef.value.activeSlideIndex + 1),
    previousSlide: () => editor.selectSlide(stateRef.value.activeSlideIndex - 1),
    goToSlide: (idx) => editor.selectSlide(idx),
    pointerDown: (ev) => editor.onPointerDown(ev),
    pointerMove: (ev) => editor.onPointerMove(ev),
    pointerUp: () => editor.onPointerUp(),
    doubleClick: (ev) => editor.onDoubleClick(ev),
    commitText: (txt) => {
      editor.updateInlineDraftText(txt);
      return editor.commitInlineTextEdit();
    },
    fillSelected: (hex) => editor.setSelectedFillHex(hex),
    zOrder: (cmd) => editor.reorderSelectedZ(cmd),
    removeSelected: () => editor.deleteSelectedShape(),
    search: (q) => editor.setSearchQuery(q),
    undo: () => editor.undo(),
    redo: () => editor.redo(),
    toPptxBytes: () => editor.exportPptxBytes(),
    unmount: () => {
      stopWatch();
      editor.dispose();
    },
  };

  return { ok: true, value: controller };
}

export interface VueRuntimeLike {
  h(type: string, props?: Record<string, unknown> | null, children?: unknown): unknown;
  ref<T>(value: T): VueReactiveRefLike<T>;
  onBeforeUnmount(fn: () => void): void;
}

/**
 * Factory returning a mountable Vue 3 component descriptor without bundling Vue as a dependency.
 */
export function definePptx5VueCanvasComponent(vue: VueRuntimeLike) {
  return {
    name: "Pptx5SlideCanvas",
    props: {
      wasm: { required: true },
      pptxBytes: { required: true },
      initialSlide: { default: 0 },
      dpi: { default: 96 },
    },
    setup(props: {
      readonly wasm: Pptx5SdkExtendedWasm;
      readonly pptxBytes: Uint8Array;
      readonly initialSlide?: number;
      readonly dpi?: number;
    }) {
      const created = createPptx5VueController({
        wasm: props.wasm,
        pptxBytes: props.pptxBytes,
        createRef: (initial) => vue.ref(initial),
        initialSlide: props.initialSlide,
        dpi: props.dpi,
      });
      if (!created.ok) {
        throw new Error(created.reason);
      }
      const ctrl = created.value;
      vue.onBeforeUnmount(() => ctrl.unmount());
      return () =>
        vue.h("canvas", {
          class: "pptx5-slide-canvas",
          "data-active-slide": ctrl.state.value.activeSlideIndex,
          "data-total-slides": ctrl.state.value.totalSlides,
          onPointerdown: (ev: PointerEventInput) => ctrl.pointerDown(ev),
          onPointermove: (ev: PointerEventInput) => ctrl.pointerMove(ev),
          onPointerup: () => ctrl.pointerUp(),
        });
    },
  };
}
