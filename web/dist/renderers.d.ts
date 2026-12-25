import type {
export interface Canvas2dContextLike {
  putImageData(
    imageData: ImageDataLike,
    dx: number,
    dy: number,
    dirtyX?: number,
    dirtyY?: number,
    dirtyWidth?: number,
    dirtyHeight?: number,
  ): void;
}
export interface HtmlCanvasLike {
  width: number;
  height: number;
  getContext(contextId: "2d"): Canvas2dContextLike | null;
  getContext(contextId: "webgpu"): GpuCanvasContextLike | null;
  getContext(contextId: string): unknown;
}
export declare class HtmlCanvas2dSink implements Canvas2dImageSink {
  public constructor(canvas: HtmlCanvasLike);
  public createImageDataView(
    rgbaView: Uint8ClampedArray,
    width: number,
    height: number,
  ): ImageDataLike;
  public putImageData(
    imageData: ImageDataLike,
    dx: number,
    dy: number,
    dirtyX: number,
    dirtyY: number,
    dirtyWidth: number,
    dirtyHeight: number,
  ): void;
  public presentFullFrame(rgbaView: Uint8ClampedArray, width: number, height: number): void;
  public asRenderTarget(): RenderBackendTarget;
}
export interface GpuQueueLike {
  writeTexture(
    destination: {
      readonly texture: unknown;
      readonly origin: { readonly x: number; readonly y: number; readonly z: number };
    },
    data: ArrayBufferView,
    dataLayout: {
      readonly offset: number;
      readonly bytesPerRow: number;
      readonly rowsPerImage: number;
    },
    size: { readonly width: number; readonly height: number; readonly depthOrArrayLayers: number },
  ): void;
  writeBuffer?(buffer: unknown, bufferOffset: number, data: ArrayBufferView): void;
}
export interface GpuDeviceLike {
  readonly queue: GpuQueueLike;
  createShaderModule?(desc: { readonly code: string }): unknown;
}
export interface GpuCanvasContextLike {
  getCurrentTexture(): unknown;
  configure?(config: {
    readonly device: GpuDeviceLike;
    readonly format: string;
    readonly usage?: number;
    readonly alphaMode?: string;
  }): void;
}
export interface GpuAdapterLike {
  requestDevice(): Promise<GpuDeviceLike | null>;
}
export interface GpuNavigatorLike {
  requestAdapter(): Promise<GpuAdapterLike | null>;
  getPreferredCanvasFormat?(): string;
}
export interface SlideRendererOptions {
  readonly canvas: HtmlCanvasLike;
  readonly preferWebGpu?: boolean;
  readonly navigatorGpu?: GpuNavigatorLike | null;
}
export interface SlideRenderer {
  readonly kind: "webgpu" | "canvas2d";
  readonly target: RenderBackendTarget;
  readonly fallbackReason: string | null;
  presentFullFrame(params: {
    readonly rgbaView: Uint8ClampedArray;
    readonly bgraWords?: Uint32Array;
    readonly width: number;
    readonly height: number;
  }): void;
}
export declare class BrowserWebGpuSink implements WebGpuTextureQueueSink {
  public constructor(device: GpuDeviceLike, context: GpuCanvasContextLike);
  public writeDirtyBgraTile(params:;
  public ensureVectorShaderModule(batch: WebGpuVectorBatchView): unknown;
  public asRenderTarget(): RenderBackendTarget;
}
export declare function createSlideRenderer(options: SlideRendererOptions): Promise<SlideRenderer>;
export declare function instantiatePptx5Wasm(
  source: Uint8Array | ArrayBuffer | URL | string,
): Promise<WebAssembly.Exports>;
