/**
 * Zero-Copy WebAssembly (`wasm32-unknown-unknown`) Host Bridge for `pptx5`.
 * Exposes direct `WebAssembly.Memory` views for HTML5 `Canvas2D` (`ImageData` dirty-rect blits)
 * and `WebGPU` (`bgra8unorm` partial texture writes and NDC `Float32`/`Uint32` triangle batches).
 */

export type SessionHandle = number & { readonly __brand: "SessionHandle" };
export type ShapeId = number & { readonly __brand: "ShapeId" };

export function isSessionHandle(value: number): value is SessionHandle {
  return Number.isInteger(value) && value > 0 && value <= 0xFFFF_FFFE;
}

export function isShapeId(value: number): value is ShapeId {
  return Number.isInteger(value) && value > 0 && value <= 0xFFFF_FFFE;
}

export type BridgeResult<T> =
  | { readonly ok: true; readonly value: T }
  | { readonly ok: false; readonly reason: string };

export interface DirtyRectPx {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

export interface FrameDeltaTelemetry {
  readonly correlationId: string;
  readonly dirtyBitboardHex: string;
  readonly dirtyTiles: number;
  readonly dirtyPixels: number;
  readonly rects: readonly DirtyRectPx[];
  readonly durationMs: number;
}

export type TelemetrySink = (event: FrameDeltaTelemetry) => void;

export type Pptx5EditOp =
  | {
      readonly kind: "moveShape";
      readonly shapeId: ShapeId;
      readonly xEmu: bigint;
      readonly yEmu: bigint;
    }
  | {
      readonly kind: "resizeShape";
      readonly shapeId: ShapeId;
      readonly cxEmu: bigint;
      readonly cyEmu: bigint;
    }
  | {
      readonly kind: "fillRgb";
      readonly shapeId: ShapeId;
      readonly rgbHex24: number;
    }
  | {
      readonly kind: "setText";
      readonly shapeId: ShapeId;
      readonly text: string;
    }
  | {
      readonly kind: "patchChartValue";
      readonly chartShapeId: ShapeId;
      readonly seriesIndex: number;
      readonly pointIndex: number;
      readonly newValue: number;
    };

export interface Canvas2dImageSink {
  createImageDataView(rgbaView: Uint8ClampedArray, width: number, height: number): ImageDataLike;
  putImageData(
    imageData: ImageDataLike,
    dx: number,
    dy: number,
    dirtyX: number,
    dirtyY: number,
    dirtyWidth: number,
    dirtyHeight: number,
  ): void;
}

export interface ImageDataLike {
  readonly width: number;
  readonly height: number;
  readonly data: Uint8ClampedArray;
}

export interface WebGpuTextureQueueSink {
  writeDirtyBgraTile(params: {
    readonly bgraWords: Uint32Array;
    readonly strideWidthPx: number;
    readonly rect: DirtyRectPx;
  }): void;
}

export interface WebGpuVectorBatchView {
  readonly wgslSource: string;
  readonly verticesF32: Float32Array;
  readonly indicesU32: Uint32Array;
  readonly drawCmdsU32: Uint32Array;
  readonly drawCallCount: number;
}

export type RenderBackendTarget =
  | { readonly kind: "canvas2d"; readonly sink: Canvas2dImageSink }
  | { readonly kind: "webgpuBgraTexture"; readonly sink: WebGpuTextureQueueSink };

export interface Pptx5ParagraphRecord {
  readonly index: number;
  readonly slideIndex: number;
  readonly shapeId: number;
  readonly shapeName: string;
  readonly paragraphIndex: number;
  readonly text: string;
}

export interface Pptx5CopilotEdit {
  readonly slideIndex: number;
  readonly shapeId: number;
  readonly text: string;
}

export interface Pptx5WasmExports {
  readonly memory: WebAssembly.Memory;
  pptx5_staging_alloc(byteLen: number): number;
  pptx5_staging_len(): number;
  pptx5_session_open_staged(): number;
  pptx5_session_close(handle: number): number;
  pptx5_slide_count(handle: number): number;
  pptx5_slide_width_emu(handle: number): bigint;
  pptx5_slide_height_emu(handle: number): bigint;
  pptx5_register_font_staged(handle: number, faceIndex: number, bold: number, italic: number): number;
  pptx5_editor_mount_slide(handle: number, slideIndex: number, dpi: number): number;
  pptx5_fb_width(handle: number): number;
  pptx5_fb_height(handle: number): number;
  pptx5_fb_rgba_ptr(handle: number): number;
  pptx5_fb_rgba_len(handle: number): number;
  pptx5_fb_bgra_ptr(handle: number): number;
  pptx5_fb_bgra_word_len(handle: number): number;
  pptx5_dirty_bitboard(handle: number): bigint;
  pptx5_dirty_tiles(handle: number): number;
  pptx5_dirty_pixels(handle: number): number;
  pptx5_dirty_rect_count(handle: number): number;
  pptx5_dirty_rects_ptr(handle: number): number;
  pptx5_hit_test_px(handle: number, xPx: number, yPx: number): number;
  pptx5_edit_move_shape(handle: number, shapeId: number, xEmu: bigint, yEmu: bigint): number;
  pptx5_edit_resize_shape(handle: number, shapeId: number, cxEmu: bigint, cyEmu: bigint): number;
  pptx5_edit_fill_rgb(handle: number, shapeId: number, rgbHex24: number): number;
  pptx5_edit_text_staged(handle: number, shapeId: number): number;
  pptx5_edit_chart_value(
    handle: number,
    chartShapeId: number,
    seriesIndex: number,
    pointIndex: number,
    newValue: number,
  ): number;
  pptx5_edit_undo(handle: number): number;
  pptx5_edit_redo(handle: number): number;
  pptx5_webgpu_compile(handle: number): number;
  pptx5_webgpu_vertices_ptr(handle: number): number;
  pptx5_webgpu_vertices_len(handle: number): number;
  pptx5_webgpu_indices_ptr(handle: number): number;
  pptx5_webgpu_indices_len(handle: number): number;
  pptx5_webgpu_draws_ptr(handle: number): number;
  pptx5_webgpu_draws_len(handle: number): number;
  pptx5_webgpu_wgsl_ptr(): number;
  pptx5_webgpu_wgsl_len(): number;
  pptx5_export_pptx(handle: number): number;
  pptx5_export_svg(handle: number, slideIndex: number): number;
  pptx5_export_ptr(handle: number): number;
  pptx5_session_new_blank(widthEmu: bigint, heightEmu: bigint): number;
  pptx5_session_create_sample(): number;
  pptx5_slide_add(handle: number, layoutIndex: number): number;
  pptx5_slide_delete(handle: number, slideIndex: number): number;
  pptx5_anim_step_count(handle: number, slideIndex: number): number;
  pptx5_anim_seek_rgba(
    handle: number,
    slideIndex: number,
    clickStep: number,
    elapsedMs: number,
    dpi: number,
  ): number;
  pptx5_transition_preview_rgba(
    handle: number,
    fromSlide: number,
    toSlide: number,
    progress: number,
    dpi: number,
  ): number;
  pptx5_preview_rgba_ptr(handle: number): number;
  pptx5_preview_rgba_len(handle: number): number;
  pptx5_preview_width(handle: number): number;
  pptx5_preview_height(handle: number): number;
  pptx5_export_html_player(handle: number): number;
  pptx5_export_odp(handle: number): number;
  pptx5_export_pdf(handle: number): number;
  pptx5_verify_bytes_staged(): number;
  pptx5_wasm_inspect_json(handle: number): number;
  pptx5_wasm_validate(handle: number): number;
  pptx5_wasm_explain_cost_plan(handle: number, slideIdx: number, profileCode: number): number;
  pptx5_wasm_export_markdown(handle: number): number;
  pptx5_wasm_export_storyboard_json(handle: number, wpm: number): number;
  pptx5_wasm_audit_accessibility(handle: number): number;
  pptx5_wasm_bm25_search_staged(handle: number, topK: number): number;
  pptx5_wasm_read_paragraphs_json(handle: number, start: number, count: number): number;
  pptx5_wasm_apply_copilot_edits_staged(handle: number): number;
}

const REQUIRED_FN_NAMES = [
  "pptx5_staging_alloc",
  "pptx5_staging_len",
  "pptx5_session_open_staged",
  "pptx5_session_close",
  "pptx5_slide_count",
  "pptx5_slide_width_emu",
  "pptx5_slide_height_emu",
  "pptx5_register_font_staged",
  "pptx5_editor_mount_slide",
  "pptx5_fb_width",
  "pptx5_fb_height",
  "pptx5_fb_rgba_ptr",
  "pptx5_fb_rgba_len",
  "pptx5_fb_bgra_ptr",
  "pptx5_fb_bgra_word_len",
  "pptx5_dirty_bitboard",
  "pptx5_dirty_tiles",
  "pptx5_dirty_pixels",
  "pptx5_dirty_rect_count",
  "pptx5_dirty_rects_ptr",
  "pptx5_hit_test_px",
  "pptx5_edit_move_shape",
  "pptx5_edit_resize_shape",
  "pptx5_edit_fill_rgb",
  "pptx5_edit_text_staged",
  "pptx5_edit_chart_value",
  "pptx5_edit_undo",
  "pptx5_edit_redo",
  "pptx5_webgpu_compile",
  "pptx5_webgpu_vertices_ptr",
  "pptx5_webgpu_vertices_len",
  "pptx5_webgpu_indices_ptr",
  "pptx5_webgpu_indices_len",
  "pptx5_webgpu_draws_ptr",
  "pptx5_webgpu_draws_len",
  "pptx5_webgpu_wgsl_ptr",
  "pptx5_webgpu_wgsl_len",
  "pptx5_export_pptx",
  "pptx5_export_svg",
  "pptx5_export_ptr",
  "pptx5_session_new_blank",
  "pptx5_session_create_sample",
  "pptx5_slide_add",
  "pptx5_slide_delete",
  "pptx5_anim_step_count",
  "pptx5_anim_seek_rgba",
  "pptx5_transition_preview_rgba",
  "pptx5_preview_rgba_ptr",
  "pptx5_preview_rgba_len",
  "pptx5_preview_width",
  "pptx5_preview_height",
  "pptx5_export_html_player",
  "pptx5_export_odp",
  "pptx5_export_pdf",
  "pptx5_verify_bytes_staged",
  "pptx5_wasm_inspect_json",
  "pptx5_wasm_validate",
  "pptx5_wasm_explain_cost_plan",
  "pptx5_wasm_export_markdown",
  "pptx5_wasm_export_storyboard_json",
  "pptx5_wasm_audit_accessibility",
  "pptx5_wasm_bm25_search_staged",
  "pptx5_wasm_read_paragraphs_json",
  "pptx5_wasm_apply_copilot_edits_staged",
] as const;

export function isPptx5WasmExports(candidate: unknown): candidate is Pptx5WasmExports {
  if (typeof candidate !== "object" || candidate === null) {
    return false;
  }
  if (!("memory" in candidate) || !(candidate.memory instanceof WebAssembly.Memory)) {
    return false;
  }
  const rec: Record<string, unknown> = Object.assign({}, candidate);
  for (const fnName of REQUIRED_FN_NAMES) {
    if (typeof rec[fnName] !== "function") {
      return false;
    }
  }
  return true;
}

export class Pptx5WasmBridge {
  private readonly wasm: Pptx5WasmExports;
  private readonly encoder: TextEncoder;
  private readonly decoder: TextDecoder;
  private readonly telemetry?: TelemetrySink;

  private constructor(options: { readonly wasm: Pptx5WasmExports; readonly telemetry?: TelemetrySink }) {
    this.wasm = options.wasm;
    this.telemetry = options.telemetry;
    this.encoder = new TextEncoder();
    this.decoder = new TextDecoder();
  }

  public static create(
    rawExports: unknown,
    telemetry?: TelemetrySink,
  ): BridgeResult<Pptx5WasmBridge> {
    if (!isPptx5WasmExports(rawExports)) {
      return {
        ok: false,
        reason: "WebAssembly module exports failed Pptx5WasmExports boundary validation",
      };
    }
    return {
      ok: true,
      value: new Pptx5WasmBridge({ wasm: rawExports, telemetry }),
    };
  }

  public static async instantiate(options: {
    readonly wasmBytes: BufferSource;
    readonly telemetry?: TelemetrySink;
  }): Promise<BridgeResult<Pptx5WasmBridge>> {
    const instantiated = await WebAssembly.instantiate(options.wasmBytes, {});
    const instance = "instance" in instantiated ? instantiated.instance : instantiated;
    return Pptx5WasmBridge.create(instance.exports, options.telemetry);
  }

  public openSession(pptxBytes: Uint8Array): BridgeResult<SessionHandle> {
    return this.openPresentation({ pptxBytes });
  }

  public newBlankSession(options?: {
    readonly widthEmu?: bigint;
    readonly heightEmu?: bigint;
  }): BridgeResult<SessionHandle> {
    return this.createBlankPresentation(options);
  }

  public closeSession(handle: SessionHandle): boolean {
    return this.closePresentation({ handle });
  }

  public slideCount(handle: SessionHandle): number {
    return this.wasm.pptx5_slide_count(handle);
  }

  public undo(options: {
    readonly handle: SessionHandle;
    readonly target?: RenderBackendTarget;
  }): BridgeResult<FrameDeltaTelemetry> {
    return this.undoAndPresent(options);
  }

  public redo(options: {
    readonly handle: SessionHandle;
    readonly target?: RenderBackendTarget;
  }): BridgeResult<FrameDeltaTelemetry> {
    return this.redoAndPresent(options);
  }

  private stageBytes(payload: Uint8Array): number {
    const ptr = this.wasm.pptx5_staging_alloc(payload.byteLength);
    const dst = new Uint8Array(this.wasm.memory.buffer, ptr, payload.byteLength);
    dst.set(payload);
    return ptr;
  }

  public openPresentation(options: { readonly pptxBytes: Uint8Array }): BridgeResult<SessionHandle> {
    this.stageBytes(options.pptxBytes);
    const rawHandle = this.wasm.pptx5_session_open_staged();
    if (!isSessionHandle(rawHandle)) {
      return { ok: false, reason: "Failed to parse OPC presentation bytes in pptx5_session_open_staged" };
    }
    return { ok: true, value: rawHandle };
  }

  public closePresentation(options: { readonly handle: SessionHandle }): boolean {
    return this.wasm.pptx5_session_close(options.handle) === 1;
  }

  public registerFont(options: {
    readonly handle: SessionHandle;
    readonly familyHint: string;
    readonly fontBytes: Uint8Array;
    readonly faceIndex?: number;
    readonly bold?: boolean;
    readonly italic?: boolean;
  }): boolean {
    const prefix = this.encoder.encode(options.familyHint);
    const total = prefix.byteLength + 1 + options.fontBytes.byteLength;
    const ptr = this.wasm.pptx5_staging_alloc(total);
    const view = new Uint8Array(this.wasm.memory.buffer, ptr, total);
    view.set(prefix, 0);
    view[prefix.byteLength] = 0;
    view.set(options.fontBytes, prefix.byteLength + 1);
    return (
      this.wasm.pptx5_register_font_staged(
        options.handle,
        options.faceIndex ?? 0,
        options.bold ? 1 : 0,
        options.italic ? 1 : 0,
      ) === 1
    );
  }

  public mountSlide(options: {
    readonly handle: SessionHandle;
    readonly slideIndex: number;
    readonly dpi?: number;
  }): BridgeResult<{ readonly width: number; readonly height: number }> {
    const rc = this.wasm.pptx5_editor_mount_slide(options.handle, options.slideIndex, options.dpi ?? 96.0);
    if (rc !== 1) {
      return { ok: false, reason: "Failed to mount slide for incremental framebuffer" };
    }
    return {
      ok: true,
      value: {
        width: this.wasm.pptx5_fb_width(options.handle),
        height: this.wasm.pptx5_fb_height(options.handle),
      },
    };
  }

  public zeroCopyRgbaView(options: { readonly handle: SessionHandle }): Uint8ClampedArray {
    const ptr = this.wasm.pptx5_fb_rgba_ptr(options.handle);
    const len = this.wasm.pptx5_fb_rgba_len(options.handle);
    return new Uint8ClampedArray(this.wasm.memory.buffer, ptr, len);
  }

  public zeroCopyBgraWordsView(options: { readonly handle: SessionHandle }): Uint32Array {
    const ptr = this.wasm.pptx5_fb_bgra_ptr(options.handle);
    const wordLen = this.wasm.pptx5_fb_bgra_word_len(options.handle);
    return new Uint32Array(this.wasm.memory.buffer, ptr, wordLen);
  }

  public readDirtyRects(options: { readonly handle: SessionHandle }): readonly DirtyRectPx[] {
    const count = this.wasm.pptx5_dirty_rect_count(options.handle);
    if (count === 0) {
      return [];
    }
    const ptr = this.wasm.pptx5_dirty_rects_ptr(options.handle);
    const raw = new Uint32Array(this.wasm.memory.buffer, ptr, count * 4);
    const rects: DirtyRectPx[] = [];
    for (let i = 0; i < count; i += 1) {
      const base = i * 4;
      rects.push({
        x: raw[base] ?? 0,
        y: raw[base + 1] ?? 0,
        width: raw[base + 2] ?? 0,
        height: raw[base + 3] ?? 0,
      });
    }
    return rects;
  }

  public hitTestPx(options: {
    readonly handle: SessionHandle;
    readonly xPx: number;
    readonly yPx: number;
  }): ShapeId | undefined {
    const rawId = this.wasm.pptx5_hit_test_px(options.handle, options.xPx, options.yPx);
    return isShapeId(rawId) ? rawId : undefined;
  }

  public applyEditAndPresent(options: {
    readonly handle: SessionHandle;
    readonly op: Pptx5EditOp;
    readonly target?: RenderBackendTarget;
    readonly correlationId: string;
  }): BridgeResult<FrameDeltaTelemetry> {
    const t0 = performance.now();
    const rc = this.dispatchEditOp(options.handle, options.op);
    if (rc === 0xFFFF_FFFF) {
      return { ok: false, reason: "Incremental edit command rejected by engine" };
    }
    const delta = this.collectAndPresentDelta(options.handle, options.correlationId, performance.now() - t0, options.target);
    return { ok: true, value: delta };
  }

  public undoAndPresent(options: {
    readonly handle: SessionHandle;
    readonly target?: RenderBackendTarget;
    readonly correlationId: string;
  }): BridgeResult<FrameDeltaTelemetry> {
    const t0 = performance.now();
    if (this.wasm.pptx5_edit_undo(options.handle) !== 1) {
      return { ok: false, reason: "Undo stack is empty" };
    }
    return {
      ok: true,
      value: this.collectAndPresentDelta(options.handle, options.correlationId, performance.now() - t0, options.target),
    };
  }

  public redoAndPresent(options: {
    readonly handle: SessionHandle;
    readonly target?: RenderBackendTarget;
    readonly correlationId: string;
  }): BridgeResult<FrameDeltaTelemetry> {
    const t0 = performance.now();
    if (this.wasm.pptx5_edit_redo(options.handle) !== 1) {
      return { ok: false, reason: "Redo stack is empty" };
    }
    return {
      ok: true,
      value: this.collectAndPresentDelta(options.handle, options.correlationId, performance.now() - t0, options.target),
    };
  }

  public compileWebGpuVectorBatch(options: { readonly handle: SessionHandle }): WebGpuVectorBatchView {
    const drawCallCount = this.wasm.pptx5_webgpu_compile(options.handle);
    const wgslBytes = new Uint8Array(
      this.wasm.memory.buffer,
      this.wasm.pptx5_webgpu_wgsl_ptr(),
      this.wasm.pptx5_webgpu_wgsl_len(),
    );
    const verticesF32 = new Float32Array(
      this.wasm.memory.buffer,
      this.wasm.pptx5_webgpu_vertices_ptr(options.handle),
      this.wasm.pptx5_webgpu_vertices_len(options.handle),
    );
    const indicesU32 = new Uint32Array(
      this.wasm.memory.buffer,
      this.wasm.pptx5_webgpu_indices_ptr(options.handle),
      this.wasm.pptx5_webgpu_indices_len(options.handle),
    );
    const drawCmdsU32 = new Uint32Array(
      this.wasm.memory.buffer,
      this.wasm.pptx5_webgpu_draws_ptr(options.handle),
      this.wasm.pptx5_webgpu_draws_len(options.handle),
    );
    return {
      wgslSource: this.decoder.decode(wgslBytes),
      verticesF32,
      indicesU32,
      drawCmdsU32,
      drawCallCount,
    };
  }

  public exportPptx(options: { readonly handle: SessionHandle }): Uint8Array {
    const len = this.wasm.pptx5_export_pptx(options.handle);
    const ptr = this.wasm.pptx5_export_ptr(options.handle);
    return new Uint8Array(this.wasm.memory.buffer, ptr, len).slice();
  }

  public exportSlideSvg(options: { readonly handle: SessionHandle; readonly slideIndex: number }): string {
    const len = this.wasm.pptx5_export_svg(options.handle, options.slideIndex);
    const ptr = this.wasm.pptx5_export_ptr(options.handle);
    return this.decoder.decode(new Uint8Array(this.wasm.memory.buffer, ptr, len));
  }

  public createBlankPresentation(options?: {
    readonly widthEmu?: bigint;
    readonly heightEmu?: bigint;
  }): BridgeResult<SessionHandle> {
    const rawHandle = this.wasm.pptx5_session_new_blank(
      options?.widthEmu ?? 12_192_000n,
      options?.heightEmu ?? 6_858_000n,
    );
    if (!isSessionHandle(rawHandle)) {
      return { ok: false, reason: "Failed to create blank presentation in WASM" };
    }
    return { ok: true, value: rawHandle };
  }

  public createSample(): BridgeResult<SessionHandle> {
    const rawHandle = this.wasm.pptx5_session_create_sample();
    if (!isSessionHandle(rawHandle)) {
      return { ok: false, reason: "Failed to create sample presentation in WASM" };
    }
    return { ok: true, value: rawHandle };
  }

  public addSlide(options: {
    readonly handle: SessionHandle;
    readonly layoutIndex?: number;
  }): BridgeResult<number> {
    const idx = this.wasm.pptx5_slide_add(options.handle, options.layoutIndex ?? 0);
    if (idx === 0xFFFF_FFFF) {
      return { ok: false, reason: "Failed to add slide to presentation" };
    }
    return { ok: true, value: idx };
  }

  public deleteSlide(options: {
    readonly handle: SessionHandle;
    readonly slideIndex: number;
  }): boolean {
    return this.wasm.pptx5_slide_delete(options.handle, options.slideIndex) === 1;
  }

  public animationStepCount(options: {
    readonly handle: SessionHandle;
    readonly slideIndex: number;
  }): number {
    return this.wasm.pptx5_anim_step_count(options.handle, options.slideIndex);
  }

  public seekAnimationFrameView(options: {
    readonly handle: SessionHandle;
    readonly slideIndex: number;
    readonly clickStep: number;
    readonly elapsedMs: number;
    readonly dpi?: number;
  }): BridgeResult<{ readonly width: number; readonly height: number; readonly rgbaView: Uint8ClampedArray }> {
    const byteLen = this.wasm.pptx5_anim_seek_rgba(
      options.handle,
      options.slideIndex,
      options.clickStep,
      options.elapsedMs,
      options.dpi ?? 96.0,
    );
    if (byteLen === 0) {
      return { ok: false, reason: "Failed to seek SMIL animation frame" };
    }
    const ptr = this.wasm.pptx5_preview_rgba_ptr(options.handle);
    return {
      ok: true,
      value: {
        width: this.wasm.pptx5_preview_width(options.handle),
        height: this.wasm.pptx5_preview_height(options.handle),
        rgbaView: new Uint8ClampedArray(this.wasm.memory.buffer, ptr, byteLen),
      },
    };
  }

  public previewTransitionFrameView(options: {
    readonly handle: SessionHandle;
    readonly fromSlide: number;
    readonly toSlide: number;
    readonly progress: number;
    readonly dpi?: number;
  }): BridgeResult<{ readonly width: number; readonly height: number; readonly rgbaView: Uint8ClampedArray }> {
    const byteLen = this.wasm.pptx5_transition_preview_rgba(
      options.handle,
      options.fromSlide,
      options.toSlide,
      options.progress,
      options.dpi ?? 96.0,
    );
    if (byteLen === 0) {
      return { ok: false, reason: "Failed to preview slide transition frame" };
    }
    const ptr = this.wasm.pptx5_preview_rgba_ptr(options.handle);
    return {
      ok: true,
      value: {
        width: this.wasm.pptx5_preview_width(options.handle),
        height: this.wasm.pptx5_preview_height(options.handle),
        rgbaView: new Uint8ClampedArray(this.wasm.memory.buffer, ptr, byteLen),
      },
    };
  }

  public exportStandaloneHtmlPlayer(options: { readonly handle: SessionHandle }): string {
    const len = this.wasm.pptx5_export_html_player(options.handle);
    const ptr = this.wasm.pptx5_export_ptr(options.handle);
    return this.decoder.decode(new Uint8Array(this.wasm.memory.buffer, ptr, len));
  }

  public exportOdp(options: { readonly handle: SessionHandle }): Uint8Array {
    const len = this.wasm.pptx5_export_odp(options.handle);
    const ptr = this.wasm.pptx5_export_ptr(options.handle);
    return new Uint8Array(this.wasm.memory.buffer, ptr, len).slice();
  }

  public exportPdf(options: { readonly handle: SessionHandle }): Uint8Array {
    const len = this.wasm.pptx5_export_pdf(options.handle);
    if (len <= 0) {
      return new Uint8Array(0);
    }
    const ptr = this.wasm.pptx5_export_ptr(options.handle);
    return new Uint8Array(this.wasm.memory.buffer, ptr, len).slice();
  }

  public verifyBytes(bytes: Uint8Array): boolean {
    if (bytes.byteLength === 0 || bytes.byteLength > 64 * 1024 * 1024) {
      return false;
    }
    this.stageBytes(bytes);
    return this.wasm.pptx5_verify_bytes_staged() === 1;
  }

  public inspectJson(options: { readonly handle: SessionHandle }): string {
    const len = this.wasm.pptx5_wasm_inspect_json(options.handle);
    if (len <= 0) {
      return "{}";
    }
    const ptr = this.wasm.pptx5_export_ptr(options.handle);
    return this.decoder.decode(new Uint8Array(this.wasm.memory.buffer, ptr, len));
  }

  public validate(options: { readonly handle: SessionHandle }): boolean {
    return this.wasm.pptx5_wasm_validate(options.handle) === 1;
  }

  public explainCostPlan(options: {
    readonly handle: SessionHandle;
    readonly slideIndex: number;
    readonly profileCode?: 0 | 1 | 2 | 3;
  }): string {
    const len = this.wasm.pptx5_wasm_explain_cost_plan(
      options.handle,
      options.slideIndex,
      options.profileCode ?? 0,
    );
    if (len <= 0) {
      return "";
    }
    const ptr = this.wasm.pptx5_export_ptr(options.handle);
    return this.decoder.decode(new Uint8Array(this.wasm.memory.buffer, ptr, len));
  }

  public exportMarkdown(options: { readonly handle: SessionHandle }): string {
    const len = this.wasm.pptx5_wasm_export_markdown(options.handle);
    if (len <= 0) {
      return "";
    }
    const ptr = this.wasm.pptx5_export_ptr(options.handle);
    return this.decoder.decode(new Uint8Array(this.wasm.memory.buffer, ptr, len));
  }

  public exportStoryboardJson(options: {
    readonly handle: SessionHandle;
    readonly wordsPerMinute?: number;
  }): string {
    const len = this.wasm.pptx5_wasm_export_storyboard_json(
      options.handle,
      Math.max(60, Math.round(options.wordsPerMinute ?? 130)),
    );
    if (len <= 0) {
      return "{}";
    }
    const ptr = this.wasm.pptx5_export_ptr(options.handle);
    return this.decoder.decode(new Uint8Array(this.wasm.memory.buffer, ptr, len));
  }

  public auditAccessibility(options: {
    readonly handle: SessionHandle;
  }): BridgeResult<{ readonly errors: number; readonly warnings: number }> {
    const packed = this.wasm.pptx5_wasm_audit_accessibility(options.handle) >>> 0;
    if (packed === 0xffff_ffff) {
      return { ok: false, reason: "accessibility audit failed for handle" };
    }
    return {
      ok: true,
      value: {
        errors: (packed >>> 16) & 0xffff,
        warnings: packed & 0xffff,
      },
    };
  }

  public bm25Search(options: {
    readonly handle: SessionHandle;
    readonly query: string;
    readonly topK?: number;
  }): readonly { readonly slide: number; readonly score: number; readonly matched_terms: number }[] {
    this.stageBytes(this.encoder.encode(options.query));
    const len = this.wasm.pptx5_wasm_bm25_search_staged(
      options.handle,
      Math.max(1, Math.round(options.topK ?? 10)),
    );
    if (len <= 0) {
      return [];
    }
    const ptr = this.wasm.pptx5_export_ptr(options.handle);
    const json = this.decoder.decode(new Uint8Array(this.wasm.memory.buffer, ptr, len));
    try {
      const parsed: unknown = JSON.parse(json);
      return Array.isArray(parsed) ? parsed : [];
    } catch {
      return [];
    }
  }

  public readParagraphRange(options: {
    readonly handle: SessionHandle;
    readonly start?: number;
    readonly count?: number;
  }): readonly Pptx5ParagraphRecord[] {
    const start = Math.max(0, Math.floor(options.start ?? 0));
    const count = Math.max(0, Math.floor(options.count ?? 50));
    const len = this.wasm.pptx5_wasm_read_paragraphs_json(options.handle, start, count);
    if (len <= 0) {
      return [];
    }
    const ptr = this.wasm.pptx5_export_ptr(options.handle);
    const json = this.decoder.decode(new Uint8Array(this.wasm.memory.buffer, ptr, len));
    try {
      const parsed: unknown = JSON.parse(json);
      return Array.isArray(parsed) ? (parsed as Pptx5ParagraphRecord[]) : [];
    } catch {
      return [];
    }
  }

  public applyCopilotEdits(options: {
    readonly handle: SessionHandle;
    readonly edits: readonly Pptx5CopilotEdit[];
  }): number {
    if (options.edits.length === 0) {
      return 0;
    }
    const lines = options.edits.map((e) => {
      const escaped = e.text
        .replace(/\\/g, "\\\\")
        .replace(/\t/g, "\\t")
        .replace(/\r/g, "\\r")
        .replace(/\n/g, "\\n");
      return `${Math.floor(e.slideIndex)}\t${Math.floor(e.shapeId)}\t${escaped}`;
    });
    this.stageBytes(this.encoder.encode(lines.join("\n")));
    return this.wasm.pptx5_wasm_apply_copilot_edits_staged(options.handle);
  }

  private dispatchEditOp(handle: SessionHandle, op: Pptx5EditOp): number {
    switch (op.kind) {
      case "moveShape":
        return this.wasm.pptx5_edit_move_shape(handle, op.shapeId, op.xEmu, op.yEmu);
      case "resizeShape":
        return this.wasm.pptx5_edit_resize_shape(handle, op.shapeId, op.cxEmu, op.cyEmu);
      case "fillRgb":
        return this.wasm.pptx5_edit_fill_rgb(handle, op.shapeId, op.rgbHex24);
      case "setText": {
        this.stageBytes(this.encoder.encode(op.text));
        return this.wasm.pptx5_edit_text_staged(handle, op.shapeId);
      }
      case "patchChartValue":
        return this.wasm.pptx5_edit_chart_value(
          handle,
          op.chartShapeId,
          op.seriesIndex,
          op.pointIndex,
          op.newValue,
        );
      default: {
        const _exhaustive: never = op;
        return _exhaustive;
      }
    }
  }

  private collectAndPresentDelta(
    handle: SessionHandle,
    correlationId: string,
    durationMs: number,
    target?: RenderBackendTarget,
  ): FrameDeltaTelemetry {
    const rects = this.readDirtyRects({ handle });
    const width = this.wasm.pptx5_fb_width(handle);
    const height = this.wasm.pptx5_fb_height(handle);

    if (target !== undefined && rects.length > 0) {
      switch (target.kind) {
        case "canvas2d": {
          const rgbaView = this.zeroCopyRgbaView({ handle });
          const imgData = target.sink.createImageDataView(rgbaView, width, height);
          for (const r of rects) {
            target.sink.putImageData(imgData, 0, 0, r.x, r.y, r.width, r.height);
          }
          break;
        }
        case "webgpuBgraTexture": {
          const bgraWords = this.zeroCopyBgraWordsView({ handle });
          for (const r of rects) {
            target.sink.writeDirtyBgraTile({ bgraWords, strideWidthPx: width, rect: r });
          }
          break;
        }
        default: {
          const _exhaustive: never = target;
          void _exhaustive;
        }
      }
    }

    const rawBoard = BigInt.asUintN(64, this.wasm.pptx5_dirty_bitboard(handle));
    const event = {
      correlationId,
      dirtyBitboardHex: `0x${rawBoard.toString(16).padStart(16, "0")}`,
      dirtyTiles: this.wasm.pptx5_dirty_tiles(handle),
      dirtyPixels: this.wasm.pptx5_dirty_pixels(handle),
      rects,
      durationMs,
    } satisfies FrameDeltaTelemetry;

    if (this.telemetry !== undefined) {
      this.telemetry(event);
    }
    return event;
  }
}

export function createSample(wasm: Pptx5WasmExports): BridgeResult<SessionHandle> {
  const rawHandle = wasm.pptx5_session_create_sample();
  if (!isSessionHandle(rawHandle)) {
    return { ok: false, reason: "Failed to create sample presentation in WASM" };
  }
  return { ok: true, value: rawHandle };
}
