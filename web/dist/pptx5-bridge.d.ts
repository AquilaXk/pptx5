export type SessionHandle = number & { readonly __brand: "SessionHandle" };
export type ShapeId = number & { readonly __brand: "ShapeId" };
export declare function isSessionHandle(value: number): value is SessionHandle;
export declare function isShapeId(value: number): value is ShapeId;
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
export declare function isPptx5WasmExports(candidate: unknown): candidate is Pptx5WasmExports;
export declare class Pptx5WasmBridge {
  public static create(
    rawExports: unknown,
    telemetry?: TelemetrySink,
  ): BridgeResult<Pptx5WasmBridge>;
  public static instantiate(options:;
  public openSession(pptxBytes: Uint8Array): BridgeResult<SessionHandle>;
  public newBlankSession(options?:;
  public closeSession(handle: SessionHandle): boolean;
  public slideCount(handle: SessionHandle): number;
  public undo(options:;
  public redo(options:;
  public openPresentation(options:;
  public closePresentation(options:;
  public registerFont(options:;
  public mountSlide(options:;
  public zeroCopyRgbaView(options:;
  public zeroCopyBgraWordsView(options:;
  public readDirtyRects(options:;
  public hitTestPx(options:;
  public applyEditAndPresent(options:;
  public undoAndPresent(options:;
  public redoAndPresent(options:;
  public compileWebGpuVectorBatch(options:;
  public exportPptx(options:;
  public exportSlideSvg(options:;
  public createBlankPresentation(options?:;
  public createSample(): BridgeResult<SessionHandle>;
  public addSlide(options:;
  public deleteSlide(options:;
  public animationStepCount(options:;
  public seekAnimationFrameView(options:;
  public previewTransitionFrameView(options:;
  public exportStandaloneHtmlPlayer(options:;
  public exportOdp(options:;
  public exportPdf(options:;
  public verifyBytes(bytes: Uint8Array): boolean;
  public inspectJson(options:;
  public validate(options:;
  public explainCostPlan(options:;
  public exportMarkdown(options:;
  public exportStoryboardJson(options:;
  public auditAccessibility(options:;
  public bm25Search(options:;
  public readParagraphRange(options:;
  public applyCopilotEdits(options:;
}
export declare function createSample(wasm: Pptx5WasmExports): BridgeResult<SessionHandle>;
