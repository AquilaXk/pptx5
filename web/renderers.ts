/**
 * Concrete Browser Canvas2D and WebGPU Render Sinks for `pptx5`.
 *
 * Bridges zero-copy `WebAssembly.Memory` views (`Uint8ClampedArray` RGBA8 and
 * `Uint32Array` BGRA8 + NDC triangle buffers) onto real DOM `HTMLCanvasElement`
 * (`CanvasRenderingContext2D`) and `GPUDevice` / `GPUCanvasContext` queues.
 */

import type {
  Canvas2dImageSink,
  DirtyRectPx,
  ImageDataLike,
  RenderBackendTarget,
  WebGpuTextureQueueSink,
  WebGpuVectorBatchView,
} from "./pptx5-bridge";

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

/**
 * Concrete browser HTML5 Canvas2D sink performing zero-copy `ImageData` dirty-rect blits.
 */
export class HtmlCanvas2dSink implements Canvas2dImageSink {
  private readonly canvas: HtmlCanvasLike;
  private readonly ctx: Canvas2dContextLike;

  public constructor(canvas: HtmlCanvasLike) {
    const ctx = canvas.getContext("2d");
    if (ctx === null) {
      throw new Error("HtmlCanvas2dSink: failed to acquire 2d rendering context");
    }
    this.canvas = canvas;
    this.ctx = ctx;
  }

  public createImageDataView(
    rgbaView: Uint8ClampedArray,
    width: number,
    height: number,
  ): ImageDataLike {
    if (this.canvas.width !== width) {
      this.canvas.width = width;
    }
    if (this.canvas.height !== height) {
      this.canvas.height = height;
    }
    if (typeof ImageData === "function") {
      // Modern browsers accept a clamped view directly; copy only when backed by SharedArrayBuffer
      const safeView =
        rgbaView.buffer instanceof ArrayBuffer
          ? (rgbaView as Uint8ClampedArray<ArrayBuffer>)
          : new Uint8ClampedArray(rgbaView);
      return new ImageData(safeView, width, height);
    }
    return { width, height, data: rgbaView };
  }

  public putImageData(
    imageData: ImageDataLike,
    dx: number,
    dy: number,
    dirtyX: number,
    dirtyY: number,
    dirtyWidth: number,
    dirtyHeight: number,
  ): void {
    this.ctx.putImageData(imageData, dx, dy, dirtyX, dirtyY, dirtyWidth, dirtyHeight);
  }

  public presentFullFrame(rgbaView: Uint8ClampedArray, width: number, height: number): void {
    const img = this.createImageDataView(rgbaView, width, height);
    this.ctx.putImageData(img, 0, 0, 0, 0, width, height);
  }

  public asRenderTarget(): RenderBackendTarget {
    return { kind: "canvas2d", sink: this };
  }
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

/**
 * Concrete browser WebGPU sink streaming dirty BGRA8 tiles directly via `device.queue.writeTexture`
 * and exposing shader module compilation for flat NDC triangle batches.
 */
export class BrowserWebGpuSink implements WebGpuTextureQueueSink {
  private readonly device: GpuDeviceLike;
  private readonly context: GpuCanvasContextLike;
  private cachedShader: unknown = null;

  public constructor(device: GpuDeviceLike, context: GpuCanvasContextLike) {
    this.device = device;
    this.context = context;
  }

  public writeDirtyBgraTile(params: {
    readonly bgraWords: Uint32Array;
    readonly strideWidthPx: number;
    readonly rect: DirtyRectPx;
  }): void {
    const { bgraWords, strideWidthPx, rect } = params;
    if (rect.width <= 0 || rect.height <= 0 || strideWidthPx <= 0) {
      return;
    }
    const texture = this.context.getCurrentTexture();
    const byteOffset = (rect.y * strideWidthPx + rect.x) * 4;
    const bytes = new Uint8Array(
      bgraWords.buffer,
      bgraWords.byteOffset + byteOffset,
      Math.max(0, bgraWords.byteLength - byteOffset),
    );
    this.device.queue.writeTexture(
      {
        texture,
        origin: { x: rect.x, y: rect.y, z: 0 },
      },
      bytes,
      {
        offset: 0,
        bytesPerRow: strideWidthPx * 4,
        rowsPerImage: rect.height,
      },
      {
        width: rect.width,
        height: rect.height,
        depthOrArrayLayers: 1,
      },
    );
  }

  public ensureVectorShaderModule(batch: WebGpuVectorBatchView): unknown {
    if (this.cachedShader === null && typeof this.device.createShaderModule === "function") {
      this.cachedShader = this.device.createShaderModule({ code: batch.wgslSource });
    }
    return this.cachedShader;
  }

  public asRenderTarget(): RenderBackendTarget {
    return { kind: "webgpuBgraTexture", sink: this };
  }
}

/**
 * Loads and instantiates a compiled `pptx5_wasm.wasm` binary from bytes, `ArrayBuffer`, or `URL`.
 */
export async function instantiatePptx5Wasm(
  source: Uint8Array | ArrayBuffer | URL | string,
): Promise<WebAssembly.Exports> {
  let bytes: ArrayBuffer;
  if (source instanceof Uint8Array) {
    bytes =
      source.buffer instanceof ArrayBuffer
        ? source.buffer.slice(source.byteOffset, source.byteOffset + source.byteLength)
        : new Uint8Array(source).buffer;
  } else if (source instanceof ArrayBuffer) {
    bytes = source;
  } else {
    const url = typeof source === "string" ? source : source.href;
    const resp = await fetch(url);
    if (!resp.ok) {
      throw new Error(`Failed to fetch pptx5 WASM from ${url}: HTTP ${resp.status}`);
    }
    bytes = await resp.arrayBuffer();
  }
  const { instance } = await WebAssembly.instantiate(bytes, {});
  return instance.exports;
}
