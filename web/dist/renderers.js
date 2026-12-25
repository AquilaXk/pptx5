/**
 * Concrete Browser Canvas2D and WebGPU Render Sinks for `pptx5`.
 *
 * Bridges zero-copy `WebAssembly.Memory` views (`Uint8ClampedArray` RGBA8 and
 * `Uint32Array` BGRA8 + NDC triangle buffers) onto real DOM `HTMLCanvasElement`
 * (`CanvasRenderingContext2D`) and `GPUDevice` / `GPUCanvasContext` queues.
 */

             
                    
              
                
                      
                         
                        
                        

                                      
               
                             
               
               
                    
                    
                        
                         
          
 

                                 
                
                 
                                                          
                                                               
                                         
 

/**
 * Concrete browser HTML5 Canvas2D sink performing zero-copy `ImageData` dirty-rect blits.
 */
export class HtmlCanvas2dSink                              {
                   canvas                ;
                   ctx                     ;

         constructor(canvas                ) {
    const ctx = canvas.getContext("2d");
    if (ctx === null) {
      throw new Error("HtmlCanvas2dSink: failed to acquire 2d rendering context");
    }
    this.canvas = canvas;
    this.ctx = ctx;
  }

         createImageDataView(
    rgbaView                   ,
    width        ,
    height        ,
  )                {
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
          ? (rgbaView                                  )
          : new Uint8ClampedArray(rgbaView);
      return new ImageData(safeView, width, height);
    }
    return { width, height, data: rgbaView };
  }

         putImageData(
    imageData               ,
    dx        ,
    dy        ,
    dirtyX        ,
    dirtyY        ,
    dirtyWidth        ,
    dirtyHeight        ,
  )       {
    this.ctx.putImageData(imageData, dx, dy, dirtyX, dirtyY, dirtyWidth, dirtyHeight);
  }

         presentFullFrame(rgbaView                   , width        , height        )       {
    const img = this.createImageDataView(rgbaView, width, height);
    this.ctx.putImageData(img, 0, 0, 0, 0, width, height);
  }

         asRenderTarget()                      {
    return { kind: "canvas2d", sink: this };
  }
}

                               
               
                  
                                
                                                                                      
      
                          
                 
                              
                                   
                                    
      
                                                                                                   
          
                                                                                   
 

                                
                               
                                                                
 

                                       
                               
                      
                                   
                            
                            
                                
           
 

                                 
                                                 
 

                                   
                                                   
                                      
 

                                       
                                  
                                  
                                                  
 

                                
                                       
                                       
                                         
                            
                                         
                                     
                           
                            
           
 

/**
 * Concrete browser WebGPU sink streaming dirty BGRA8 tiles directly via `device.queue.writeTexture`
 * and exposing shader module compilation for flat NDC triangle batches.
 */
export class BrowserWebGpuSink                                   {
                   device               ;
                   context                      ;
          cachedShader          = null;

         constructor(device               , context                      ) {
    this.device = device;
    this.context = context;
  }

         writeDirtyBgraTile(params   
                                    
                                   
                               
   )       {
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

         ensureVectorShaderModule(batch                       )          {
    if (this.cachedShader === null && typeof this.device.createShaderModule === "function") {
      this.cachedShader = this.device.createShaderModule({ code: batch.wgslSource });
    }
    return this.cachedShader;
  }

         asRenderTarget()                      {
    return { kind: "webgpuBgraTexture", sink: this };
  }
}

/**
 * Creates a slide renderer that prefers WebGPU (`BrowserWebGpuSink`) and automatically
 * falls back to HTML5 Canvas2D (`HtmlCanvas2dSink`) when WebGPU is unavailable or fails
 * adapter/device/context initialization.
 */
export async function createSlideRenderer(options                      )                         {
  const { canvas, preferWebGpu = true } = options;
  let fallbackReason                = null;

  if (preferWebGpu) {
    const navObj =
      options.navigatorGpu !== undefined
        ? options.navigatorGpu
        : (globalThis                                                                ).navigator
            ?.gpu ?? null;

    if (navObj && typeof navObj.requestAdapter === "function") {
      try {
        const adapter = await navObj.requestAdapter();
        if (!adapter) {
          fallbackReason = "WebGPU adapter unavailable";
        } else {
          const device = await adapter.requestDevice();
          if (!device) {
            fallbackReason = "WebGPU device request returned null";
          } else {
            const gpuCtx = canvas.getContext("webgpu")                               ;
            if (!gpuCtx || typeof gpuCtx.getCurrentTexture !== "function") {
              fallbackReason = "WebGPU canvas context unavailable";
            } else {
              const format =
                typeof navObj.getPreferredCanvasFormat === "function"
                  ? navObj.getPreferredCanvasFormat()
                  : "bgra8unorm";
              if (typeof gpuCtx.configure === "function") {
                const copyDst =
                  (globalThis                                                                                                      )
                    .GPUTextureUsage;
                gpuCtx.configure({
                  device,
                  format,
                  usage: (copyDst?.COPY_DST ?? 0x08) | (copyDst?.RENDER_ATTACHMENT ?? 0x10),
                  alphaMode: "opaque",
                });
              }
              const gpuSink = new BrowserWebGpuSink(device, gpuCtx);
              return {
                kind: "webgpu",
                target: gpuSink.asRenderTarget(),
                fallbackReason: null,
                presentFullFrame({ bgraWords, rgbaView, width, height }) {
                  if (canvas.width !== width) canvas.width = width;
                  if (canvas.height !== height) canvas.height = height;
                  const words =
                    bgraWords ??
                    new Uint32Array(
                      rgbaView.buffer,
                      rgbaView.byteOffset,
                      Math.floor(rgbaView.byteLength / 4),
                    );
                  gpuSink.writeDirtyBgraTile({
                    bgraWords: words,
                    strideWidthPx: width,
                    rect: { x: 0, y: 0, width, height },
                  });
                },
              };
            }
          }
        }
      } catch (err) {
        fallbackReason = err instanceof Error ? err.message : String(err);
      }
    } else {
      fallbackReason = "navigator.gpu unavailable";
    }
  } else {
    fallbackReason = "WebGPU disabled by caller";
  }

  const canvasSink = new HtmlCanvas2dSink(canvas);
  return {
    kind: "canvas2d",
    target: canvasSink.asRenderTarget(),
    fallbackReason,
    presentFullFrame({ rgbaView, width, height }) {
      canvasSink.presentFullFrame(rgbaView, width, height);
    },
  };
}

/**
 * Loads and instantiates a compiled `pptx5_wasm.wasm` binary from bytes, `ArrayBuffer`, or `URL`.
 */
export async function instantiatePptx5Wasm(
  source                                         ,
)                               {
  let bytes             ;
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
