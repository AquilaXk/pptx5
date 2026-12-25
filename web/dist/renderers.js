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
