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
}
export declare class BrowserWebGpuSink implements WebGpuTextureQueueSink {
  public constructor(device: GpuDeviceLike, context: GpuCanvasContextLike);
  public writeDirtyBgraTile(params:;
  public ensureVectorShaderModule(batch: WebGpuVectorBatchView): unknown;
  public asRenderTarget(): RenderBackendTarget;
}
export declare function instantiatePptx5Wasm(
  source: Uint8Array | ArrayBuffer | URL | string,
): Promise<WebAssembly.Exports>;
