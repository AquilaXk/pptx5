import {
import {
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
export declare class Pptx5InteractiveEditor {
  public static mountFromBytes(options:;
  public static mountExistingSession(options:;
  public subscribe(listener: EditorStateListener): () => void;
  public snapshot(): EditorViewSnapshot;
  public selectSlide(slideIndex: number): SdkResult<EditorViewSnapshot>;
  public setZoomDpi(newDpi: number): SdkResult<EditorViewSnapshot>;
  public onPointerDown(ev: PointerEventInput): EditorViewSnapshot;
  public onPointerMove(ev: PointerEventInput): EditorViewSnapshot;
  public onPointerUp(): EditorViewSnapshot;
  public onDoubleClick(ev: PointerEventInput): EditorViewSnapshot;
  public updateInlineDraftText(draftText: string): EditorViewSnapshot;
  public getCaretRect(caretCharOffset?: number): EditorCaretRectPx;
  public commitInlineTextEdit(): EditorViewSnapshot;
  public setSelectedFillHex(hexColor: string | number): SdkResult<EditorViewSnapshot>;
  public reorderSelectedZ(command: ZOrderCommand): SdkResult<EditorViewSnapshot>;
  public deleteSelectedShape(): SdkResult<EditorViewSnapshot>;
  public undo(): boolean;
  public redo(): boolean;
  public addBlankSlide(): SdkResult<EditorViewSnapshot>;
  public duplicateActiveSlide(): SdkResult<EditorViewSnapshot>;
  public deleteActiveSlide(): SdkResult<EditorViewSnapshot>;
  public setSearchQuery(query: string): EditorViewSnapshot;
  public exportPptxBytes(): Uint8Array;
  public attachRenderTarget(target: RenderBackendTarget | undefined): void;
  public dispose(): void;
}
