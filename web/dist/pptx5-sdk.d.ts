import {
export type EmuValue = bigint & { readonly __brand: "EmuValue" };
export type RgbHex24 = number & { readonly __brand: "RgbHex24" };
export type SdkResult<T> =
  | { readonly ok: true; readonly value: T }
  | { readonly ok: false; readonly error: string };
export type CoordUnitInput =
  | { readonly unit: "emu"; readonly value: bigint }
  | { readonly unit: "inches"; readonly value: number }
  | { readonly unit: "points"; readonly value: number }
  | { readonly unit: "cm"; readonly value: number }
  | { readonly unit: "px96"; readonly value: number };
export declare function toEmuValue(input: CoordUnitInput | number): EmuValue;
export declare function parseRgbHex24(hex: string | number): SdkResult<RgbHex24>;
export type SlideSizePreset =
  | { readonly kind: "widescreen16x9" }
  | { readonly kind: "standard4x3" }
  | { readonly kind: "widescreen16x10" }
  | { readonly kind: "a4Landscape" }
  | {
      readonly kind: "custom";
      readonly width: CoordUnitInput | number;
      readonly height: CoordUnitInput | number;
    };
export type SdkChartKind =
  | "columnClustered"
  | "columnStacked"
  | "columnStacked100"
  | "threeDColumnClustered"
  | "coneColClustered"
  | "cylinderColClustered"
  | "pyramidColClustered"
  | "barClustered"
  | "barStacked"
  | "threeDBarClustered"
  | "line"
  | "lineMarkers"
  | "threeDLine"
  | "area"
  | "areaStacked"
  | "threeDArea"
  | "pie"
  | "pieExploded"
  | "threeDPie"
  | "pieOfPie"
  | "barOfPie"
  | "doughnut"
  | "radar"
  | "radarFilled"
  | "surface";
export interface SdkBoxBoundsInput {
  readonly x: CoordUnitInput | number;
  readonly y: CoordUnitInput | number;
  readonly w: CoordUnitInput | number;
  readonly h: CoordUnitInput | number;
}
export interface AddTextOptions extends SdkBoxBoundsInput {
  readonly fillHex?: string | number;
}
export interface AddShapeOptions extends SdkBoxBoundsInput {
  readonly preset: string;
  readonly fillHex?: string | number;
  readonly text?: string;
}
export interface AddImageOptions extends SdkBoxBoundsInput {
  readonly data: Uint8Array;
  readonly extension: "png" | "jpg" | "jpeg" | "gif" | "bmp" | "svg" | "webp" | "emf" | "wmf";
}
export interface SdkChartSeriesInput {
  readonly name: string;
  readonly labels: readonly string[];
  readonly values: readonly number[];
}
export interface AddChartOptions extends SdkBoxBoundsInput {
  readonly chartKind: SdkChartKind;
  readonly title?: string;
  readonly series: readonly SdkChartSeriesInput[];
}
export interface SdkTableCellInput {
  readonly text: string;
  readonly colspan?: number;
  readonly rowspan?: number;
  readonly isHeader?: boolean;
  readonly bold?: boolean;
  readonly italic?: boolean;
  readonly align?: "left" | "center" | "right";
  readonly fillHex?: string;
  readonly colorHex?: string;
}
export interface AddTableOptions {
  readonly x: CoordUnitInput | number;
  readonly y: CoordUnitInput | number;
  readonly w: CoordUnitInput | number;
  readonly maxSlideHeight?: CoordUnitInput | number;
  readonly rows: readonly (readonly (string | SdkTableCellInput)[])[];
}
export interface SlideMasterThemeDefinition {
  readonly name: string;
  readonly backgroundHex?: string;
  readonly bannerRect?: {
    readonly x: CoordUnitInput | number;
    readonly y: CoordUnitInput | number;
    readonly w: CoordUnitInput | number;
    readonly h: CoordUnitInput | number;
    readonly fillHex: string;
    readonly titleText?: string;
  };
}
export interface SdkTextSearchHit {
  readonly slide: number;
  readonly shapeId: number;
  readonly matched: string;
  readonly boxEmu: readonly [number, number, number, number];
}
export interface Pptx5SdkExtendedWasm extends Pptx5WasmExports {
  pptx5_add_preset_shape_staged(
    handle: number,
    slideIndex: number,
    xEmu: bigint,
    yEmu: bigint,
    cxEmu: bigint,
    cyEmu: bigint,
    hasFill: number,
    rgbHex24: number,
  ): number;
  pptx5_add_picture_staged(
    handle: number,
    slideIndex: number,
    xEmu: bigint,
    yEmu: bigint,
    cxEmu: bigint,
    cyEmu: bigint,
  ): number;
  pptx5_delete_shape(handle: number, slideIndex: number, shapeId: number): number;
  pptx5_reorder_shape_z(handle: number, slideIndex: number, shapeId: number, modeCode: number): number;
  pptx5_shape_bounds_emu(handle: number, slideIndex: number, shapeId: number): number;
  pptx5_slide_duplicate(handle: number, sourceIndex: number): number;
  pptx5_set_notes_staged(handle: number, slideIndex: number): number;
  pptx5_get_notes(handle: number, slideIndex: number): number;
  pptx5_import_html_table_staged(
    handle: number,
    layoutNumber: number,
    xEmu: bigint,
    yEmu: bigint,
    widthEmu: bigint,
    maxHeightEmu: bigint,
  ): number;
  pptx5_add_chart_73_staged(
    handle: number,
    slideIndex: number,
    xlChartCode: number,
    xEmu: bigint,
    yEmu: bigint,
    cxEmu: bigint,
    cyEmu: bigint,
  ): number;
  pptx5_search_text_staged(
    handle: number,
    caseSensitive: number,
    wholeWord: number,
    includeNotes: number,
  ): number;
  pptx5_export_odp(handle: number): number;
}
export declare class Pptx5SlideAuthor {
  public readonly slideIndex: number;
  public constructor(options:;
  public addText(text: string, options: AddTextOptions): SdkResult<ShapeId>;
  public addShape(options: AddShapeOptions): SdkResult<ShapeId>;
  public addImage(options: AddImageOptions): SdkResult<ShapeId>;
  public addChart(options: AddChartOptions): SdkResult<ShapeId>;
  public addNotes(notesText: string): SdkResult<true>;
  public readNotes(): string;
}
export declare class Pptx5PresentationBuilder {
  public static create(options:;
  public static createSample(options:;
  public static openBytes(options:;
  public sessionHandle(): SessionHandle;
  public slideCount(): number;
  public defineSlideMaster(definition: SlideMasterThemeDefinition): void;
  public addSlide(masterName?: string): SdkResult<Pptx5SlideAuthor>;
  public getSlide(slideIndex: number): SdkResult<Pptx5SlideAuthor>;
  public tableToSlides(options: AddTableOptions): SdkResult<number>;
  public htmlTableToSlides(options:;
  public searchText(options:;
  public writePptx(): SdkResult<Uint8Array>;
  public writeOdp(): SdkResult<Uint8Array>;
  public writeHtmlPlayer(): SdkResult<string>;
  public writeSlideSvg(slideIndex: number): SdkResult<string>;
  public dispose(): void;
}
