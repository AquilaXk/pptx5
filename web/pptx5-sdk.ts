import {
  isSessionHandle,
  isShapeId,
  type Pptx5WasmExports,
  type SessionHandle,
  type ShapeId,
} from "./pptx5-bridge";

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

export function toEmuValue(input: CoordUnitInput | number): EmuValue {
  let rawEmu: bigint;
  if (typeof input === "number") {
    rawEmu = BigInt(Math.round(input * 914_400));
  } else {
    switch (input.unit) {
      case "emu":
        rawEmu = input.value;
        break;
      case "inches":
        rawEmu = BigInt(Math.round(input.value * 914_400));
        break;
      case "points":
        rawEmu = BigInt(Math.round(input.value * 12_700));
        break;
      case "cm":
        rawEmu = BigInt(Math.round(input.value * 360_000));
        break;
      case "px96":
        rawEmu = BigInt(Math.round(input.value * 9_525));
        break;
      default: {
        const exhaustive: never = input;
        return exhaustive;
      }
    }
  }
  return rawEmu as EmuValue;
}

export function parseRgbHex24(hex: string | number): SdkResult<RgbHex24> {
  if (typeof hex === "number") {
    if (!Number.isInteger(hex) || hex < 0 || hex > 0xff_ff_ff) {
      return { ok: false, error: `RGB integer out of 24-bit range: ${String(hex)}` };
    }
    return { ok: true, value: hex as RgbHex24 };
  }
  const cleaned = hex.trim().replace(/^#/, "");
  if (!/^[0-9a-fA-F]{6}$/.test(cleaned)) {
    return { ok: false, error: `Invalid 6-digit hex color: ${hex}` };
  }
  const parsed = Number.parseInt(cleaned, 16);
  return { ok: true, value: parsed as RgbHex24 };
}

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

const CHART_KIND_XL_CODES: Readonly<Record<SdkChartKind, number>> = {
  columnClustered: 51,
  columnStacked: 52,
  columnStacked100: 53,
  threeDColumnClustered: 54,
  coneColClustered: 99,
  cylinderColClustered: 92,
  pyramidColClustered: 106,
  barClustered: 57,
  barStacked: 58,
  threeDBarClustered: 60,
  line: 4,
  lineMarkers: 65,
  threeDLine: -4101,
  area: 1,
  areaStacked: 76,
  threeDArea: -4098,
  pie: 5,
  pieExploded: 69,
  threeDPie: -4102,
  pieOfPie: 68,
  barOfPie: 71,
  doughnut: -4120,
  radar: -4151,
  radarFilled: 82,
  surface: 83,
};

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

function escapeHtmlText(raw: string): string {
  return raw
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function serializeRowsToHtmlTable(rows: readonly (readonly (string | SdkTableCellInput)[])[]): string {
  const parts: string[] = ["<table>"];
  rows.forEach((row, rowIdx) => {
    const allHeader =
      row.length > 0 &&
      row.every((c) => typeof c !== "string" && c.isHeader === true);
    if (rowIdx === 0 && allHeader) {
      parts.push("<thead>");
    }
    parts.push("<tr>");
    for (const cell of row) {
      if (typeof cell === "string") {
        parts.push(`<td>${escapeHtmlText(cell)}</td>`);
        continue;
      }
      const tag = cell.isHeader === true ? "th" : "td";
      const attrs: string[] = [];
      if (cell.colspan !== undefined && cell.colspan > 1) {
        attrs.push(`colspan="${String(Math.floor(cell.colspan))}"`);
      }
      if (cell.rowspan !== undefined && cell.rowspan > 1) {
        attrs.push(`rowspan="${String(Math.floor(cell.rowspan))}"`);
      }
      if (cell.align !== undefined) {
        attrs.push(`align="${cell.align}"`);
      }
      const styles: string[] = [];
      if (cell.fillHex !== undefined) {
        const clean = cell.fillHex.startsWith("#") ? cell.fillHex : `#${cell.fillHex}`;
        styles.push(`background-color:${clean}`);
      }
      if (cell.colorHex !== undefined) {
        const clean = cell.colorHex.startsWith("#") ? cell.colorHex : `#${cell.colorHex}`;
        styles.push(`color:${clean}`);
      }
      if (cell.bold === true) {
        styles.push("font-weight:bold");
      }
      if (cell.italic === true) {
        styles.push("font-style:italic");
      }
      if (styles.length > 0) {
        attrs.push(`style="${styles.join(";")}"`);
      }
      const attrSuffix = attrs.length > 0 ? ` ${attrs.join(" ")}` : "";
      parts.push(`<${tag}${attrSuffix}>${escapeHtmlText(cell.text)}</${tag}>`);
    }
    parts.push("</tr>");
    if (rowIdx === 0 && allHeader) {
      parts.push("</thead><tbody>");
    }
  });
  const firstIsHdr =
    rows.length > 0 &&
    rows[0] !== undefined &&
    rows[0].length > 0 &&
    rows[0].every((c) => typeof c !== "string" && c.isHeader === true);
  if (firstIsHdr) {
    parts.push("</tbody>");
  }
  parts.push("</table>");
  return parts.join("");
}

function isRecordObject(val: unknown): val is Record<string, unknown> {
  return typeof val === "object" && val !== null && !Array.isArray(val);
}

function validateSearchHitsJson(parsed: unknown): SdkResult<readonly SdkTextSearchHit[]> {
  if (!Array.isArray(parsed)) {
    return { ok: false, error: "Search payload is not an array" };
  }
  const validated: SdkTextSearchHit[] = [];
  for (const item of parsed) {
    if (!isRecordObject(item)) {
      return { ok: false, error: "Invalid search item record" };
    }
    const slide = item["slide"];
    const shapeId = item["shapeId"];
    const matched = item["matched"];
    const box = item["box"];
    if (
      typeof slide !== "number" ||
      typeof shapeId !== "number" ||
      typeof matched !== "string" ||
      !Array.isArray(box) ||
      box.length !== 4
    ) {
      return { ok: false, error: "Malformed search hit fields" };
    }
    const b0 = box[0];
    const b1 = box[1];
    const b2 = box[2];
    const b3 = box[3];
    if (
      typeof b0 !== "number" ||
      typeof b1 !== "number" ||
      typeof b2 !== "number" ||
      typeof b3 !== "number"
    ) {
      return { ok: false, error: "Search bounding box coordinates must be numeric" };
    }
    validated.push({
      slide,
      shapeId,
      matched,
      boxEmu: [b0, b1, b2, b3],
    });
  }
  return { ok: true, value: validated };
}

export class Pptx5SlideAuthor {
  private readonly wasm: Pptx5SdkExtendedWasm;
  private readonly handle: SessionHandle;
  public readonly slideIndex: number;
  private readonly encoder = new TextEncoder();
  private readonly decoder = new TextDecoder();

  public constructor(options: {
    readonly wasm: Pptx5SdkExtendedWasm;
    readonly handle: SessionHandle;
    readonly slideIndex: number;
  }) {
    this.wasm = options.wasm;
    this.handle = options.handle;
    this.slideIndex = options.slideIndex;
  }

  public addText(text: string, options: AddTextOptions): SdkResult<ShapeId> {
    return this.addShape({
      preset: "rect",
      x: options.x,
      y: options.y,
      w: options.w,
      h: options.h,
      fillHex: options.fillHex,
      text,
    });
  }

  public addShape(options: AddShapeOptions): SdkResult<ShapeId> {
    let hasFill = 0;
    let rgb24 = 0;
    if (options.fillHex !== undefined) {
      const parsed = parseRgbHex24(options.fillHex);
      if (!parsed.ok) {
        return parsed;
      }
      hasFill = 1;
      rgb24 = parsed.value;
    }

    const presetBytes = this.encoder.encode(options.preset);
    const textBytes = this.encoder.encode(options.text ?? "");
    const totalLen = presetBytes.byteLength + 1 + textBytes.byteLength;
    const ptr = this.wasm.pptx5_staging_alloc(totalLen);
    const view = new Uint8Array(this.wasm.memory.buffer, ptr, totalLen);
    view.set(presetBytes, 0);
    view[presetBytes.byteLength] = 0;
    view.set(textBytes, presetBytes.byteLength + 1);

    const rawId = this.wasm.pptx5_add_preset_shape_staged(
      this.handle,
      this.slideIndex,
      toEmuValue(options.x),
      toEmuValue(options.y),
      toEmuValue(options.w),
      toEmuValue(options.h),
      hasFill,
      rgb24,
    );
    if (!isShapeId(rawId)) {
      return { ok: false, error: "WASM addShape failed to allocate shape id" };
    }
    return { ok: true, value: rawId };
  }

  public addImage(options: AddImageOptions): SdkResult<ShapeId> {
    const extBytes = this.encoder.encode(options.extension);
    const totalLen = extBytes.byteLength + 1 + options.data.byteLength;
    const ptr = this.wasm.pptx5_staging_alloc(totalLen);
    const view = new Uint8Array(this.wasm.memory.buffer, ptr, totalLen);
    view.set(extBytes, 0);
    view[extBytes.byteLength] = 0;
    view.set(options.data, extBytes.byteLength + 1);

    const rawId = this.wasm.pptx5_add_picture_staged(
      this.handle,
      this.slideIndex,
      toEmuValue(options.x),
      toEmuValue(options.y),
      toEmuValue(options.w),
      toEmuValue(options.h),
    );
    if (!isShapeId(rawId)) {
      return { ok: false, error: "WASM addImage failed" };
    }
    return { ok: true, value: rawId };
  }

  public addChart(options: AddChartOptions): SdkResult<ShapeId> {
    if (options.series.length === 0) {
      return { ok: false, error: "Chart requires at least one series" };
    }
    const first = options.series[0];
    const labels = first !== undefined ? first.labels : [];
    const lines: string[] = [
      (options.title ?? "").replace(/[\r\n\t]/g, " "),
      labels.map((l) => l.replace(/[\r\n\t]/g, " ")).join("\t"),
    ];
    for (const s of options.series) {
      const cleanName = s.name.replace(/[\r\n\t]/g, " ");
      const row = [cleanName, ...s.values.map((v) => String(v))].join("\t");
      lines.push(row);
    }
    const encoded = this.encoder.encode(lines.join("\n"));
    const ptr = this.wasm.pptx5_staging_alloc(encoded.byteLength);
    new Uint8Array(this.wasm.memory.buffer, ptr, encoded.byteLength).set(encoded);

    const xlCode = CHART_KIND_XL_CODES[options.chartKind];
    const rawId = this.wasm.pptx5_add_chart_73_staged(
      this.handle,
      this.slideIndex,
      xlCode,
      toEmuValue(options.x),
      toEmuValue(options.y),
      toEmuValue(options.w),
      toEmuValue(options.h),
    );
    if (!isShapeId(rawId)) {
      return { ok: false, error: "WASM addChart failed" };
    }
    return { ok: true, value: rawId };
  }

  public addNotes(notesText: string): SdkResult<true> {
    const bytes = this.encoder.encode(notesText);
    const ptr = this.wasm.pptx5_staging_alloc(bytes.byteLength);
    new Uint8Array(this.wasm.memory.buffer, ptr, bytes.byteLength).set(bytes);
    const rc = this.wasm.pptx5_set_notes_staged(this.handle, this.slideIndex);
    if (rc !== 1) {
      return { ok: false, error: "Failed to set speaker notes" };
    }
    return { ok: true, value: true };
  }

  public readNotes(): string {
    const byteLen = this.wasm.pptx5_get_notes(this.handle, this.slideIndex);
    if (byteLen === 0) {
      return "";
    }
    const ptr = this.wasm.pptx5_export_ptr(this.handle);
    return this.decoder.decode(new Uint8Array(this.wasm.memory.buffer, ptr, byteLen));
  }
}

export class Pptx5PresentationBuilder {
  private readonly wasm: Pptx5SdkExtendedWasm;
  private readonly handle: SessionHandle;
  private readonly masters = new Map<string, SlideMasterThemeDefinition>();
  private readonly encoder = new TextEncoder();
  private readonly decoder = new TextDecoder();
  private disposed = false;
  private initialBlankConsumed = false;

  private constructor(wasm: Pptx5SdkExtendedWasm, handle: SessionHandle) {
    this.wasm = wasm;
    this.handle = handle;
  }

  public static create(options: {
    readonly wasm: Pptx5SdkExtendedWasm;
    readonly layout?: SlideSizePreset;
  }): SdkResult<Pptx5PresentationBuilder> {
    const preset = options.layout ?? { kind: "widescreen16x9" };
    let wEmu: EmuValue;
    let hEmu: EmuValue;
    switch (preset.kind) {
      case "widescreen16x9":
        wEmu = 12_192_000n as EmuValue;
        hEmu = 6_858_000n as EmuValue;
        break;
      case "standard4x3":
        wEmu = 9_144_000n as EmuValue;
        hEmu = 6_858_000n as EmuValue;
        break;
      case "widescreen16x10":
        wEmu = 9_144_000n as EmuValue;
        hEmu = 5_715_000n as EmuValue;
        break;
      case "a4Landscape":
        wEmu = 10_692_000n as EmuValue;
        hEmu = 7_560_000n as EmuValue;
        break;
      case "custom":
        wEmu = toEmuValue(preset.width);
        hEmu = toEmuValue(preset.height);
        break;
      default: {
        const exhaustive: never = preset;
        return exhaustive;
      }
    }
    const rawHandle = options.wasm.pptx5_session_new_blank(wEmu, hEmu);
    if (!isSessionHandle(rawHandle)) {
      return { ok: false, error: "Failed to initialize blank presentation session in WASM" };
    }
    return { ok: true, value: new Pptx5PresentationBuilder(options.wasm, rawHandle) };
  }

  public static createSample(options: {
    readonly wasm: Pptx5SdkExtendedWasm;
  }): SdkResult<Pptx5PresentationBuilder> {
    const rawHandle = options.wasm.pptx5_session_create_sample();
    if (!isSessionHandle(rawHandle)) {
      return { ok: false, error: "Failed to create sample presentation session in WASM" };
    }
    const inst = new Pptx5PresentationBuilder(options.wasm, rawHandle);
    inst.initialBlankConsumed = true;
    return { ok: true, value: inst };
  }

  public static openBytes(options: {
    readonly wasm: Pptx5SdkExtendedWasm;
    readonly pptxBytes: Uint8Array;
  }): SdkResult<Pptx5PresentationBuilder> {
    const ptr = options.wasm.pptx5_staging_alloc(options.pptxBytes.byteLength);
    new Uint8Array(options.wasm.memory.buffer, ptr, options.pptxBytes.byteLength).set(
      options.pptxBytes,
    );
    const rawHandle = options.wasm.pptx5_session_open_staged();
    if (!isSessionHandle(rawHandle)) {
      return { ok: false, error: "Failed to parse .pptx archive bytes in WASM" };
    }
    const inst = new Pptx5PresentationBuilder(options.wasm, rawHandle);
    inst.initialBlankConsumed = true;
    return { ok: true, value: inst };
  }

  public sessionHandle(): SessionHandle {
    return this.handle;
  }

  public slideCount(): number {
    return this.wasm.pptx5_slide_count(this.handle);
  }

  public defineSlideMaster(definition: SlideMasterThemeDefinition): void {
    this.masters.set(definition.name, definition);
  }

  public addSlide(masterName?: string): SdkResult<Pptx5SlideAuthor> {
    if (this.disposed) {
      return { ok: false, error: "Presentation session is already disposed" };
    }
    let idx: number;
    if (!this.initialBlankConsumed && this.slideCount() === 1) {
      this.initialBlankConsumed = true;
      idx = 0;
    } else {
      const added = this.wasm.pptx5_slide_add(this.handle, 1);
      if (added === 0xffff_ffff) {
        return { ok: false, error: "WASM failed to append slide" };
      }
      idx = added;
    }

    const slide = new Pptx5SlideAuthor({
      wasm: this.wasm,
      handle: this.handle,
      slideIndex: idx,
    });

    if (masterName !== undefined) {
      const tpl = this.masters.get(masterName);
      if (tpl !== undefined) {
        if (tpl.backgroundHex !== undefined) {
          const w = this.wasm.pptx5_slide_width_emu(this.handle);
          const h = this.wasm.pptx5_slide_height_emu(this.handle);
          slide.addShape({
            preset: "rect",
            x: { unit: "emu", value: 0n },
            y: { unit: "emu", value: 0n },
            w: { unit: "emu", value: w },
            h: { unit: "emu", value: h },
            fillHex: tpl.backgroundHex,
          });
        }
        if (tpl.bannerRect !== undefined) {
          slide.addShape({
            preset: "rect",
            x: tpl.bannerRect.x,
            y: tpl.bannerRect.y,
            w: tpl.bannerRect.w,
            h: tpl.bannerRect.h,
            fillHex: tpl.bannerRect.fillHex,
            text: tpl.bannerRect.titleText,
          });
        }
      }
    }
    return { ok: true, value: slide };
  }

  public getSlide(slideIndex: number): SdkResult<Pptx5SlideAuthor> {
    if (slideIndex < 0 || slideIndex >= this.slideCount()) {
      return { ok: false, error: `Slide index out of bounds: ${String(slideIndex)}` };
    }
    return {
      ok: true,
      value: new Pptx5SlideAuthor({
        wasm: this.wasm,
        handle: this.handle,
        slideIndex,
      }),
    };
  }

  public tableToSlides(options: AddTableOptions): SdkResult<number> {
    const html = serializeRowsToHtmlTable(options.rows);
    return this.htmlTableToSlides({
      html,
      x: options.x,
      y: options.y,
      w: options.w,
      maxSlideHeight: options.maxSlideHeight,
    });
  }

  public htmlTableToSlides(options: {
    readonly html: string;
    readonly x: CoordUnitInput | number;
    readonly y: CoordUnitInput | number;
    readonly w: CoordUnitInput | number;
    readonly maxSlideHeight?: CoordUnitInput | number;
  }): SdkResult<number> {
    const encoded = this.encoder.encode(options.html);
    const ptr = this.wasm.pptx5_staging_alloc(encoded.byteLength);
    new Uint8Array(this.wasm.memory.buffer, ptr, encoded.byteLength).set(encoded);
    const maxH =
      options.maxSlideHeight !== undefined
        ? toEmuValue(options.maxSlideHeight)
        : toEmuValue(5.5);
    const createdSlides = this.wasm.pptx5_import_html_table_staged(
      this.handle,
      1,
      toEmuValue(options.x),
      toEmuValue(options.y),
      toEmuValue(options.w),
      maxH,
    );
    if (createdSlides === 0) {
      return { ok: false, error: "HTML table import created zero slides" };
    }
    this.initialBlankConsumed = true;
    return { ok: true, value: createdSlides };
  }

  public searchText(options: {
    readonly query: string;
    readonly caseSensitive?: boolean;
    readonly wholeWord?: boolean;
    readonly includeNotes?: boolean;
  }): SdkResult<readonly SdkTextSearchHit[]> {
    const encoded = this.encoder.encode(options.query);
    const ptr = this.wasm.pptx5_staging_alloc(encoded.byteLength);
    new Uint8Array(this.wasm.memory.buffer, ptr, encoded.byteLength).set(encoded);
    const byteLen = this.wasm.pptx5_search_text_staged(
      this.handle,
      options.caseSensitive === true ? 1 : 0,
      options.wholeWord === true ? 1 : 0,
      options.includeNotes === false ? 0 : 1,
    );
    if (byteLen === 0) {
      return { ok: true, value: [] };
    }
    const outPtr = this.wasm.pptx5_export_ptr(this.handle);
    const jsonText = this.decoder.decode(
      new Uint8Array(this.wasm.memory.buffer, outPtr, byteLen),
    );
    let rawParsed: unknown;
    try {
      rawParsed = JSON.parse(jsonText);
    } catch {
      return { ok: false, error: "Invalid JSON returned from search engine" };
    }
    return validateSearchHitsJson(rawParsed);
  }

  public writePptx(): SdkResult<Uint8Array> {
    const len = this.wasm.pptx5_export_pptx(this.handle);
    if (len === 0) {
      return { ok: false, error: "Failed to serialize .pptx package" };
    }
    const ptr = this.wasm.pptx5_export_ptr(this.handle);
    return { ok: true, value: new Uint8Array(this.wasm.memory.buffer, ptr, len).slice() };
  }

  public writeOdp(): SdkResult<Uint8Array> {
    const len = this.wasm.pptx5_export_odp(this.handle);
    if (len === 0) {
      return { ok: false, error: "Failed to serialize .odp package" };
    }
    const ptr = this.wasm.pptx5_export_ptr(this.handle);
    return { ok: true, value: new Uint8Array(this.wasm.memory.buffer, ptr, len).slice() };
  }

  public writeHtmlPlayer(): SdkResult<string> {
    const len = this.wasm.pptx5_export_html_player(this.handle);
    if (len === 0) {
      return { ok: false, error: "Failed to generate standalone HTML5 player" };
    }
    const ptr = this.wasm.pptx5_export_ptr(this.handle);
    return {
      ok: true,
      value: this.decoder.decode(new Uint8Array(this.wasm.memory.buffer, ptr, len)),
    };
  }

  public writeSlideSvg(slideIndex: number): SdkResult<string> {
    const len = this.wasm.pptx5_export_svg(this.handle, slideIndex);
    if (len === 0) {
      return { ok: false, error: `Failed to export SVG for slide ${String(slideIndex)}` };
    }
    const ptr = this.wasm.pptx5_export_ptr(this.handle);
    return {
      ok: true,
      value: this.decoder.decode(new Uint8Array(this.wasm.memory.buffer, ptr, len)),
    };
  }

  public dispose(): void {
    if (!this.disposed) {
      this.wasm.pptx5_session_close(this.handle);
      this.disposed = true;
    }
  }
}
