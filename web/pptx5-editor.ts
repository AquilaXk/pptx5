import {
  isSessionHandle,
  isShapeId,
  type DirtyRectPx,
  type FrameDeltaTelemetry,
  type RenderBackendTarget,
  type SessionHandle,
  type ShapeId,
} from "./pptx5-bridge";
import {
  parseRgbHex24,
  type Pptx5SdkExtendedWasm,
  type SdkResult,
  type SdkTextSearchHit,
} from "./pptx5-sdk";

export type ResizeHandleCorner = "nw" | "n" | "ne" | "e" | "se" | "s" | "sw" | "w";

export type ZOrderCommand = "bringForward" | "sendBackward" | "bringToFront" | "sendToBack";

export interface ShapeBoundsEmu {
  readonly xEmu: bigint;
  readonly yEmu: bigint;
  readonly cxEmu: bigint;
  readonly cyEmu: bigint;
}

export interface ShapeBoundsPx {
  readonly xPx: number;
  readonly yPx: number;
  readonly widthPx: number;
  readonly heightPx: number;
}

export interface EditorCaretRectPx {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
  readonly visible: boolean;
}

export interface HandleHitBoxPx {
  readonly handle: ResizeHandleCorner;
  readonly centerX: number;
  readonly centerY: number;
  readonly halfSizePx: number;
}

export type EditorInteractionState =
  | { readonly mode: "idle"; readonly selectedShapeId: ShapeId | null }
  | {
      readonly mode: "draggingShape";
      readonly selectedShapeId: ShapeId;
      readonly pointerStartX: number;
      readonly pointerStartY: number;
      readonly initialBoundsEmu: ShapeBoundsEmu;
    }
  | {
      readonly mode: "resizingHandle";
      readonly selectedShapeId: ShapeId;
      readonly handle: ResizeHandleCorner;
      readonly pointerStartX: number;
      readonly pointerStartY: number;
      readonly initialBoundsEmu: ShapeBoundsEmu;
    }
  | {
      readonly mode: "editingInlineText";
      readonly selectedShapeId: ShapeId;
      readonly draftText: string;
      readonly overlayBoxPx: ShapeBoundsPx;
    };

export interface EditorViewSnapshot {
  readonly activeSlideIndex: number;
  readonly totalSlides: number;
  readonly dpi: number;
  readonly canvasWidthPx: number;
  readonly canvasHeightPx: number;
  readonly interaction: EditorInteractionState;
  readonly selectedBoundsPx: ShapeBoundsPx | null;
  readonly resizeHandlesPx: readonly HandleHitBoxPx[];
  readonly searchQuery: string;
  readonly searchHitsOnSlide: readonly ShapeBoundsPx[];
  readonly lastFrameTelemetry: FrameDeltaTelemetry | null;
}

export type EditorStateListener = (snapshot: EditorViewSnapshot) => void;

export interface PointerEventInput {
  readonly canvasX: number;
  readonly canvasY: number;
  readonly shiftKey: boolean;
}

const RESIZE_HANDLE_ORDER: readonly ResizeHandleCorner[] = [
  "nw",
  "n",
  "ne",
  "e",
  "se",
  "s",
  "sw",
  "w",
];

function isPlainRecord(val: unknown): val is Record<string, unknown> {
  return typeof val === "object" && val !== null && !Array.isArray(val);
}

function emuPerPixelAtDpi(dpi: number): number {
  return 914_400 / Math.max(12, dpi);
}

function emuToPx(emu: bigint, dpi: number): number {
  return Number(emu) / emuPerPixelAtDpi(dpi);
}

function pxDeltaToEmu(deltaPx: number, dpi: number): bigint {
  return BigInt(Math.round(deltaPx * emuPerPixelAtDpi(dpi)));
}

function computeEightHandlesPx(box: ShapeBoundsPx, halfSizePx: number): readonly HandleHitBoxPx[] {
  const left = box.xPx;
  const midX = box.xPx + box.widthPx * 0.5;
  const right = box.xPx + box.widthPx;
  const top = box.yPx;
  const midY = box.yPx + box.heightPx * 0.5;
  const bottom = box.yPx + box.heightPx;

  return RESIZE_HANDLE_ORDER.map((handle): HandleHitBoxPx => {
    switch (handle) {
      case "nw":
        return { handle, centerX: left, centerY: top, halfSizePx };
      case "n":
        return { handle, centerX: midX, centerY: top, halfSizePx };
      case "ne":
        return { handle, centerX: right, centerY: top, halfSizePx };
      case "e":
        return { handle, centerX: right, centerY: midY, halfSizePx };
      case "se":
        return { handle, centerX: right, centerY: bottom, halfSizePx };
      case "s":
        return { handle, centerX: midX, centerY: bottom, halfSizePx };
      case "sw":
        return { handle, centerX: left, centerY: bottom, halfSizePx };
      case "w":
        return { handle, centerX: left, centerY: midY, halfSizePx };
      default: {
        const exhaustive: never = handle;
        return exhaustive;
      }
    }
  });
}

function computeResizedBoundsEmu(
  initial: ShapeBoundsEmu,
  handle: ResizeHandleCorner,
  dxEmu: bigint,
  dyEmu: bigint,
  lockAspect: boolean,
): ShapeBoundsEmu {
  const minExtent = 45_720n;
  let x0 = initial.xEmu;
  let y0 = initial.yEmu;
  let x1 = initial.xEmu + initial.cxEmu;
  let y1 = initial.yEmu + initial.cyEmu;

  if (handle === "nw" || handle === "w" || handle === "sw") {
    x0 = x0 + dxEmu;
    if (x1 - x0 < minExtent) {
      x0 = x1 - minExtent;
    }
  }
  if (handle === "ne" || handle === "e" || handle === "se") {
    x1 = x1 + dxEmu;
    if (x1 - x0 < minExtent) {
      x1 = x0 + minExtent;
    }
  }
  if (handle === "nw" || handle === "n" || handle === "ne") {
    y0 = y0 + dyEmu;
    if (y1 - y0 < minExtent) {
      y0 = y1 - minExtent;
    }
  }
  if (handle === "sw" || handle === "s" || handle === "se") {
    y1 = y1 + dyEmu;
    if (y1 - y0 < minExtent) {
      y1 = y0 + minExtent;
    }
  }

  let newCx = x1 - x0;
  let newCy = y1 - y0;

  if (lockAspect && initial.cxEmu > 0n && initial.cyEmu > 0n) {
    const initRatio = Number(initial.cxEmu) / Number(initial.cyEmu);
    if (handle === "n" || handle === "s") {
      newCx = BigInt(Math.max(Number(minExtent), Math.round(Number(newCy) * initRatio)));
    } else {
      newCy = BigInt(Math.max(Number(minExtent), Math.round(Number(newCx) / initRatio)));
    }
    if (handle === "nw" || handle === "w" || handle === "sw") {
      x0 = x1 - newCx;
    }
    if (handle === "nw" || handle === "n" || handle === "ne") {
      y0 = y1 - newCy;
    }
  }

  return {
    xEmu: x0,
    yEmu: y0,
    cxEmu: newCx,
    cyEmu: newCy,
  };
}

export class Pptx5InteractiveEditor {
  private readonly wasm: Pptx5SdkExtendedWasm;
  private readonly handle: SessionHandle;
  private renderTarget: RenderBackendTarget | undefined;
  private readonly listeners = new Set<EditorStateListener>();
  private readonly encoder = new TextEncoder();
  private readonly decoder = new TextDecoder();

  private activeSlide = 0;
  private dpi: number;
  private interaction: EditorInteractionState = { mode: "idle", selectedShapeId: null };
  private searchQuery = "";
  private allSearchHits: readonly SdkTextSearchHit[] = [];
  private lastTelemetry: FrameDeltaTelemetry | null = null;
  private frameSeq = 0;
  private handleHalfSizePx = 5;

  private constructor(options: {
    readonly wasm: Pptx5SdkExtendedWasm;
    readonly handle: SessionHandle;
    readonly dpi: number;
    readonly renderTarget?: RenderBackendTarget;
  }) {
    this.wasm = options.wasm;
    this.handle = options.handle;
    this.dpi = Math.max(24, options.dpi);
    this.renderTarget = options.renderTarget;
  }

  public static mountFromBytes(options: {
    readonly wasm: Pptx5SdkExtendedWasm;
    readonly pptxBytes: Uint8Array;
    readonly initialSlide?: number;
    readonly dpi?: number;
    readonly renderTarget?: RenderBackendTarget;
  }): SdkResult<Pptx5InteractiveEditor> {
    const ptr = options.wasm.pptx5_staging_alloc(options.pptxBytes.byteLength);
    new Uint8Array(options.wasm.memory.buffer, ptr, options.pptxBytes.byteLength).set(
      options.pptxBytes,
    );
    const rawHandle = options.wasm.pptx5_session_open_staged();
    if (!isSessionHandle(rawHandle)) {
      return { ok: false, error: "Failed to open presentation archive for interactive editor" };
    }
    const dpi = options.dpi ?? 96;
    const editor = new Pptx5InteractiveEditor({
      wasm: options.wasm,
      handle: rawHandle,
      dpi,
      renderTarget: options.renderTarget,
    });
    const mountRes = editor.selectSlide(options.initialSlide ?? 0);
    if (!mountRes.ok) {
      options.wasm.pptx5_session_close(rawHandle);
      return mountRes;
    }
    return { ok: true, value: editor };
  }

  public static mountExistingSession(options: {
    readonly wasm: Pptx5SdkExtendedWasm;
    readonly handle: SessionHandle;
    readonly initialSlide?: number;
    readonly dpi?: number;
    readonly renderTarget?: RenderBackendTarget;
  }): SdkResult<Pptx5InteractiveEditor> {
    const editor = new Pptx5InteractiveEditor({
      wasm: options.wasm,
      handle: options.handle,
      dpi: options.dpi ?? 96,
      renderTarget: options.renderTarget,
    });
    const mountRes = editor.selectSlide(options.initialSlide ?? 0);
    if (!mountRes.ok) {
      return mountRes;
    }
    return { ok: true, value: editor };
  }

  public subscribe(listener: EditorStateListener): () => void {
    this.listeners.add(listener);
    listener(this.snapshot());
    return () => {
      this.listeners.delete(listener);
    };
  }

  public snapshot(): EditorViewSnapshot {
    const totalSlides = this.wasm.pptx5_slide_count(this.handle);
    const canvasWidthPx = this.wasm.pptx5_fb_width(this.handle);
    const canvasHeightPx = this.wasm.pptx5_fb_height(this.handle);
    const selectedId = this.interaction.selectedShapeId;
    const selectedEmu = selectedId !== null ? this.readShapeBoundsEmu(selectedId) : null;
    const selectedBoundsPx: ShapeBoundsPx | null =
      selectedEmu !== null
        ? {
            xPx: emuToPx(selectedEmu.xEmu, this.dpi),
            yPx: emuToPx(selectedEmu.yEmu, this.dpi),
            widthPx: emuToPx(selectedEmu.cxEmu, this.dpi),
            heightPx: emuToPx(selectedEmu.cyEmu, this.dpi),
          }
        : null;
    const resizeHandlesPx =
      selectedBoundsPx !== null
        ? computeEightHandlesPx(selectedBoundsPx, this.handleHalfSizePx)
        : [];

    const searchHitsOnSlide: ShapeBoundsPx[] = [];
    for (const hit of this.allSearchHits) {
      if (hit.slide === this.activeSlide) {
        const minX = emuToPx(BigInt(Math.round(hit.boxEmu[0])), this.dpi);
        const minY = emuToPx(BigInt(Math.round(hit.boxEmu[1])), this.dpi);
        const maxX = emuToPx(BigInt(Math.round(hit.boxEmu[2])), this.dpi);
        const maxY = emuToPx(BigInt(Math.round(hit.boxEmu[3])), this.dpi);
        searchHitsOnSlide.push({
          xPx: minX,
          yPx: minY,
          widthPx: Math.max(4, maxX - minX),
          heightPx: Math.max(4, maxY - minY),
        });
      }
    }

    return {
      activeSlideIndex: this.activeSlide,
      totalSlides,
      dpi: this.dpi,
      canvasWidthPx,
      canvasHeightPx,
      interaction: this.interaction,
      selectedBoundsPx,
      resizeHandlesPx,
      searchQuery: this.searchQuery,
      searchHitsOnSlide,
      lastFrameTelemetry: this.lastTelemetry,
    };
  }

  public selectSlide(slideIndex: number): SdkResult<EditorViewSnapshot> {
    const count = this.wasm.pptx5_slide_count(this.handle);
    if (slideIndex < 0 || slideIndex >= count) {
      return { ok: false, error: `Slide index ${String(slideIndex)} out of range 0..${String(count)}` };
    }
    const rc = this.wasm.pptx5_editor_mount_slide(this.handle, slideIndex, this.dpi);
    if (rc !== 1) {
      return { ok: false, error: "WASM failed to mount slide framebuffer" };
    }
    this.activeSlide = slideIndex;
    this.interaction = { mode: "idle", selectedShapeId: null };
    this.presentFullSurface();
    return { ok: true, value: this.emitState() };
  }

  public setZoomDpi(newDpi: number): SdkResult<EditorViewSnapshot> {
    this.dpi = Math.max(24, Math.min(384, newDpi));
    return this.selectSlide(this.activeSlide);
  }

  public onPointerDown(ev: PointerEventInput): EditorViewSnapshot {
    if (this.interaction.mode === "editingInlineText") {
      this.commitInlineTextEdit();
    }

    const curSelected = this.interaction.selectedShapeId;
    if (curSelected !== null) {
      const boundsEmu = this.readShapeBoundsEmu(curSelected);
      if (boundsEmu !== null) {
        const boxPx: ShapeBoundsPx = {
          xPx: emuToPx(boundsEmu.xEmu, this.dpi),
          yPx: emuToPx(boundsEmu.yEmu, this.dpi),
          widthPx: emuToPx(boundsEmu.cxEmu, this.dpi),
          heightPx: emuToPx(boundsEmu.cyEmu, this.dpi),
        };
        const handles = computeEightHandlesPx(boxPx, this.handleHalfSizePx + 2);
        for (const h of handles) {
          if (
            Math.abs(ev.canvasX - h.centerX) <= h.halfSizePx &&
            Math.abs(ev.canvasY - h.centerY) <= h.halfSizePx
          ) {
            this.interaction = {
              mode: "resizingHandle",
              selectedShapeId: curSelected,
              handle: h.handle,
              pointerStartX: ev.canvasX,
              pointerStartY: ev.canvasY,
              initialBoundsEmu: boundsEmu,
            };
            return this.emitState();
          }
        }
      }
    }

    const rawHit = this.wasm.pptx5_hit_test_px(this.handle, ev.canvasX, ev.canvasY);
    if (isShapeId(rawHit)) {
      const boundsEmu = this.readShapeBoundsEmu(rawHit);
      if (boundsEmu !== null) {
        this.interaction = {
          mode: "draggingShape",
          selectedShapeId: rawHit,
          pointerStartX: ev.canvasX,
          pointerStartY: ev.canvasY,
          initialBoundsEmu: boundsEmu,
        };
        return this.emitState();
      }
    }

    this.interaction = { mode: "idle", selectedShapeId: null };
    return this.emitState();
  }

  public onPointerMove(ev: PointerEventInput): EditorViewSnapshot {
    switch (this.interaction.mode) {
      case "idle":
      case "editingInlineText":
        return this.snapshot();
      case "draggingShape": {
        let dxPx = ev.canvasX - this.interaction.pointerStartX;
        let dyPx = ev.canvasY - this.interaction.pointerStartY;
        if (ev.shiftKey) {
          if (Math.abs(dxPx) >= Math.abs(dyPx)) {
            dyPx = 0;
          } else {
            dxPx = 0;
          }
        }
        const targetX = this.interaction.initialBoundsEmu.xEmu + pxDeltaToEmu(dxPx, this.dpi);
        const targetY = this.interaction.initialBoundsEmu.yEmu + pxDeltaToEmu(dyPx, this.dpi);
        const t0 = performance.now();
        this.wasm.pptx5_edit_move_shape(
          this.handle,
          this.interaction.selectedShapeId,
          targetX,
          targetY,
        );
        this.presentDirtyDelta("drag-move", performance.now() - t0);
        return this.emitState();
      }
      case "resizingHandle": {
        const dxEmu = pxDeltaToEmu(ev.canvasX - this.interaction.pointerStartX, this.dpi);
        const dyEmu = pxDeltaToEmu(ev.canvasY - this.interaction.pointerStartY, this.dpi);
        const next = computeResizedBoundsEmu(
          this.interaction.initialBoundsEmu,
          this.interaction.handle,
          dxEmu,
          dyEmu,
          ev.shiftKey,
        );
        const t0 = performance.now();
        if (
          next.xEmu !== this.interaction.initialBoundsEmu.xEmu ||
          next.yEmu !== this.interaction.initialBoundsEmu.yEmu
        ) {
          this.wasm.pptx5_edit_move_shape(
            this.handle,
            this.interaction.selectedShapeId,
            next.xEmu,
            next.yEmu,
          );
        }
        this.wasm.pptx5_edit_resize_shape(
          this.handle,
          this.interaction.selectedShapeId,
          next.cxEmu,
          next.cyEmu,
        );
        this.presentDirtyDelta("resize-handle", performance.now() - t0);
        return this.emitState();
      }
      default: {
        const exhaustive: never = this.interaction;
        return exhaustive;
      }
    }
  }

  public onPointerUp(): EditorViewSnapshot {
    if (
      this.interaction.mode === "draggingShape" ||
      this.interaction.mode === "resizingHandle"
    ) {
      this.interaction = {
        mode: "idle",
        selectedShapeId: this.interaction.selectedShapeId,
      };
      return this.emitState();
    }
    return this.snapshot();
  }

  public onDoubleClick(ev: PointerEventInput): EditorViewSnapshot {
    const rawHit = this.wasm.pptx5_hit_test_px(this.handle, ev.canvasX, ev.canvasY);
    if (!isShapeId(rawHit)) {
      return this.snapshot();
    }
    const boundsEmu = this.readShapeBoundsEmu(rawHit);
    if (boundsEmu === null) {
      return this.snapshot();
    }
    this.interaction = {
      mode: "editingInlineText",
      selectedShapeId: rawHit,
      draftText: "",
      overlayBoxPx: {
        xPx: emuToPx(boundsEmu.xEmu, this.dpi),
        yPx: emuToPx(boundsEmu.yEmu, this.dpi),
        widthPx: emuToPx(boundsEmu.cxEmu, this.dpi),
        heightPx: emuToPx(boundsEmu.cyEmu, this.dpi),
      },
    };
    return this.emitState();
  }

  public updateInlineDraftText(draftText: string): EditorViewSnapshot {
    if (this.interaction.mode !== "editingInlineText") {
      return this.snapshot();
    }
    this.interaction = {
      ...this.interaction,
      draftText,
    };
    return this.emitState();
  }

  public getCaretRect(caretCharOffset?: number): EditorCaretRectPx {
    if (this.interaction.mode !== "editingInlineText") {
      return { x: 0, y: 0, width: 0, height: 0, visible: false };
    }
    const { overlayBoxPx, draftText } = this.interaction;
    const clampedOffset = Math.max(
      0,
      Math.min(draftText.length, caretCharOffset ?? draftText.length),
    );
    const prefix = draftText.slice(0, clampedOffset);
    const lines = prefix.split("\n");
    const lineIdx = Math.max(0, lines.length - 1);
    const colIdx = lines[lineIdx]?.length ?? 0;
    const lineHeight = Math.max(16, Math.round((this.dpi / 96) * 20));
    const charWidth = Math.max(7, Math.round((this.dpi / 96) * 8.5));
    const padX = 6;
    const padY = 4;
    const maxX = Math.max(overlayBoxPx.xPx + padX, overlayBoxPx.xPx + overlayBoxPx.widthPx - 4);
    const maxY = Math.max(
      overlayBoxPx.yPx + padY,
      overlayBoxPx.yPx + overlayBoxPx.heightPx - lineHeight,
    );
    return {
      x: Math.round(Math.min(maxX, overlayBoxPx.xPx + padX + colIdx * charWidth)),
      y: Math.round(Math.min(maxY, overlayBoxPx.yPx + padY + lineIdx * lineHeight)),
      width: 2,
      height: lineHeight,
      visible: true,
    };
  }

  public commitInlineTextEdit(): EditorViewSnapshot {
    if (this.interaction.mode !== "editingInlineText") {
      return this.snapshot();
    }
    const sid = this.interaction.selectedShapeId;
    const textBytes = this.encoder.encode(this.interaction.draftText);
    const ptr = this.wasm.pptx5_staging_alloc(textBytes.byteLength);
    new Uint8Array(this.wasm.memory.buffer, ptr, textBytes.byteLength).set(textBytes);
    const t0 = performance.now();
    this.wasm.pptx5_edit_text_staged(this.handle, sid);
    this.presentDirtyDelta("inline-text-commit", performance.now() - t0);
    this.interaction = { mode: "idle", selectedShapeId: sid };
    return this.emitState();
  }

  public setSelectedFillHex(hexColor: string | number): SdkResult<EditorViewSnapshot> {
    const sid = this.interaction.selectedShapeId;
    if (sid === null) {
      return { ok: false, error: "No shape is currently selected" };
    }
    const rgb = parseRgbHex24(hexColor);
    if (!rgb.ok) {
      return rgb;
    }
    const t0 = performance.now();
    this.wasm.pptx5_edit_fill_rgb(this.handle, sid, rgb.value);
    this.presentDirtyDelta("fill-rgb", performance.now() - t0);
    return { ok: true, value: this.emitState() };
  }

  public reorderSelectedZ(command: ZOrderCommand): SdkResult<EditorViewSnapshot> {
    const sid = this.interaction.selectedShapeId;
    if (sid === null) {
      return { ok: false, error: "No shape is currently selected" };
    }
    let code: number;
    switch (command) {
      case "bringForward":
        code = 0;
        break;
      case "sendBackward":
        code = 1;
        break;
      case "bringToFront":
        code = 2;
        break;
      case "sendToBack":
        code = 3;
        break;
      default: {
        const exhaustive: never = command;
        return exhaustive;
      }
    }
    const rc = this.wasm.pptx5_reorder_shape_z(this.handle, this.activeSlide, sid, code);
    if (rc !== 1) {
      return { ok: false, error: "Z-order reorder operation failed" };
    }
    this.presentFullSurface();
    return { ok: true, value: this.emitState() };
  }

  public deleteSelectedShape(): SdkResult<EditorViewSnapshot> {
    const sid = this.interaction.selectedShapeId;
    if (sid === null) {
      return { ok: false, error: "No shape is currently selected" };
    }
    const rc = this.wasm.pptx5_delete_shape(this.handle, this.activeSlide, sid);
    if (rc !== 1) {
      return { ok: false, error: "Failed to delete selected shape" };
    }
    this.interaction = { mode: "idle", selectedShapeId: null };
    this.presentFullSurface();
    return { ok: true, value: this.emitState() };
  }

  public undo(): boolean {
    const t0 = performance.now();
    const ok = this.wasm.pptx5_edit_undo(this.handle) === 1;
    if (ok) {
      this.presentDirtyDelta("undo", performance.now() - t0);
      this.emitState();
    }
    return ok;
  }

  public redo(): boolean {
    const t0 = performance.now();
    const ok = this.wasm.pptx5_edit_redo(this.handle) === 1;
    if (ok) {
      this.presentDirtyDelta("redo", performance.now() - t0);
      this.emitState();
    }
    return ok;
  }

  public addBlankSlide(): SdkResult<EditorViewSnapshot> {
    const idx = this.wasm.pptx5_slide_add(this.handle, 1);
    if (idx === 0xffff_ffff) {
      return { ok: false, error: "Failed to append blank slide" };
    }
    return this.selectSlide(idx);
  }

  public duplicateActiveSlide(): SdkResult<EditorViewSnapshot> {
    const idx = this.wasm.pptx5_slide_duplicate(this.handle, this.activeSlide);
    if (idx === 0xffff_ffff) {
      return { ok: false, error: "Failed to duplicate slide" };
    }
    return this.selectSlide(idx);
  }

  public deleteActiveSlide(): SdkResult<EditorViewSnapshot> {
    if (this.wasm.pptx5_slide_count(this.handle) <= 1) {
      return { ok: false, error: "Cannot delete the sole remaining slide" };
    }
    const rc = this.wasm.pptx5_slide_delete(this.handle, this.activeSlide);
    if (rc !== 1) {
      return { ok: false, error: "Failed to delete slide" };
    }
    const nextIdx = Math.max(0, Math.min(this.activeSlide, this.wasm.pptx5_slide_count(this.handle) - 1));
    return this.selectSlide(nextIdx);
  }

  public setSearchQuery(query: string): EditorViewSnapshot {
    this.searchQuery = query;
    const trimmed = query.trim();
    if (trimmed.length === 0) {
      this.allSearchHits = [];
      return this.emitState();
    }
    const encoded = this.encoder.encode(trimmed);
    const ptr = this.wasm.pptx5_staging_alloc(encoded.byteLength);
    new Uint8Array(this.wasm.memory.buffer, ptr, encoded.byteLength).set(encoded);
    const len = this.wasm.pptx5_search_text_staged(this.handle, 0, 0, 1);
    if (len === 0) {
      this.allSearchHits = [];
      return this.emitState();
    }
    const json = this.decoder.decode(
      new Uint8Array(this.wasm.memory.buffer, this.wasm.pptx5_export_ptr(this.handle), len),
    );
    try {
      const parsed: unknown = JSON.parse(json);
      if (Array.isArray(parsed)) {
        const hits: SdkTextSearchHit[] = [];
        for (const item of parsed) {
          if (isPlainRecord(item)) {
            const rec = item;
            const s = rec["slide"];
            const id = rec["shapeId"];
            const m = rec["matched"];
            const b = rec["box"];
            if (
              typeof s === "number" &&
              typeof id === "number" &&
              typeof m === "string" &&
              Array.isArray(b) &&
              b.length === 4 &&
              typeof b[0] === "number" &&
              typeof b[1] === "number" &&
              typeof b[2] === "number" &&
              typeof b[3] === "number"
            ) {
              hits.push({ slide: s, shapeId: id, matched: m, boxEmu: [b[0], b[1], b[2], b[3]] });
            }
          }
        }
        this.allSearchHits = hits;
      }
    } catch {
      this.allSearchHits = [];
    }
    return this.emitState();
  }

  public exportPptxBytes(): Uint8Array {
    const len = this.wasm.pptx5_export_pptx(this.handle);
    const ptr = this.wasm.pptx5_export_ptr(this.handle);
    return new Uint8Array(this.wasm.memory.buffer, ptr, len).slice();
  }

  public attachRenderTarget(target: RenderBackendTarget | undefined): void {
    this.renderTarget = target;
    if (target !== undefined) {
      this.presentFullSurface();
    }
  }

  public dispose(): void {
    this.listeners.clear();
    this.wasm.pptx5_session_close(this.handle);
  }

  private readShapeBoundsEmu(shapeId: ShapeId): ShapeBoundsEmu | null {
    const byteLen = this.wasm.pptx5_shape_bounds_emu(this.handle, this.activeSlide, shapeId);
    if (byteLen < 32) {
      return null;
    }
    const ptr = this.wasm.pptx5_export_ptr(this.handle);
    const dv = new DataView(this.wasm.memory.buffer, ptr, 32);
    return {
      xEmu: dv.getBigInt64(0, true),
      yEmu: dv.getBigInt64(8, true),
      cxEmu: dv.getBigInt64(16, true),
      cyEmu: dv.getBigInt64(24, true),
    };
  }

  private presentFullSurface(): void {
    if (this.renderTarget === undefined) {
      return;
    }
    const w = this.wasm.pptx5_fb_width(this.handle);
    const h = this.wasm.pptx5_fb_height(this.handle);
    if (w === 0 || h === 0) {
      return;
    }
    const fullRect: DirtyRectPx = { x: 0, y: 0, width: w, height: h };
    this.blitRects([fullRect], w, h);
  }

  private presentDirtyDelta(tag: string, durationMs: number): void {
    const count = this.wasm.pptx5_dirty_rect_count(this.handle);
    const ptr = this.wasm.pptx5_dirty_rects_ptr(this.handle);
    const words = new Uint32Array(this.wasm.memory.buffer, ptr, count * 4);
    const rects: DirtyRectPx[] = [];
    for (let i = 0; i < count; i += 1) {
      const base = i * 4;
      rects.push({
        x: words[base] ?? 0,
        y: words[base + 1] ?? 0,
        width: words[base + 2] ?? 0,
        height: words[base + 3] ?? 0,
      });
    }
    const w = this.wasm.pptx5_fb_width(this.handle);
    const h = this.wasm.pptx5_fb_height(this.handle);
    if (rects.length > 0) {
      this.blitRects(rects, w, h);
    }
    this.frameSeq += 1;
    const rawBoard = BigInt.asUintN(64, this.wasm.pptx5_dirty_bitboard(this.handle));
    this.lastTelemetry = {
      correlationId: `${tag}-${String(this.frameSeq)}`,
      dirtyBitboardHex: `0x${rawBoard.toString(16).padStart(16, "0")}`,
      dirtyTiles: this.wasm.pptx5_dirty_tiles(this.handle),
      dirtyPixels: this.wasm.pptx5_dirty_pixels(this.handle),
      rects,
      durationMs,
    };
  }

  private blitRects(rects: readonly DirtyRectPx[], width: number, height: number): void {
    if (this.renderTarget === undefined) {
      return;
    }
    switch (this.renderTarget.kind) {
      case "canvas2d": {
        const ptr = this.wasm.pptx5_fb_rgba_ptr(this.handle);
        const len = this.wasm.pptx5_fb_rgba_len(this.handle);
        const rgba = new Uint8ClampedArray(this.wasm.memory.buffer, ptr, len);
        const img = this.renderTarget.sink.createImageDataView(rgba, width, height);
        for (const r of rects) {
          this.renderTarget.sink.putImageData(img, 0, 0, r.x, r.y, r.width, r.height);
        }
        break;
      }
      case "webgpuBgraTexture": {
        const ptr = this.wasm.pptx5_fb_bgra_ptr(this.handle);
        const wLen = this.wasm.pptx5_fb_bgra_word_len(this.handle);
        const bgraWords = new Uint32Array(this.wasm.memory.buffer, ptr, wLen);
        for (const r of rects) {
          this.renderTarget.sink.writeDirtyBgraTile({
            bgraWords,
            strideWidthPx: width,
            rect: r,
          });
        }
        break;
      }
      default: {
        const exhaustive: never = this.renderTarget;
        void exhaustive;
      }
    }
  }

  private emitState(): EditorViewSnapshot {
    const snap = this.snapshot();
    for (const fn of this.listeners) {
      fn(snap);
    }
    return snap;
  }
}
