/**
 * ConsorsOffice `host-fonts-v1` (PD-128) Host Font Bridge for `pptx5`.
 *
 * Opaque-origin sandboxed iframes (`Origin: null`) cannot read local OS font files.
 * This client requests host-verified font lists and font bytes over the `MessagePort`
 * using `{ reason: "shell_fonts", requestId, op: "list" | "read", face, revision }`,
 * validates the 64 MiB Fail-Closed limit, and injects the bytes directly into the
 * WASM engine (`pptx5_register_font_staged`) and optionally into `document.fonts`.
 */

                                                                      

export const HOST_FONTS_CAPABILITY = "host-fonts-v1"         ;
export const MAX_HOST_FONT_BYTES = 64 * 1024 * 1024;

                                     
                          
                        
                             
                         
                           
                            
 

                                      
                                 
                             
                      
                             
 

                                      
                                 
                             
                      
                        
                            
 

                                                                        

                                   
                                          
                             
                       
                          
                             
                                                 
                         
                              
                           
                          
                            
                                
 

                                  
                                                                 
                                                                                               
                                                                                                  
                 
 

                           
                                                     
                                        
                                                
 

export class HostFontBridgeClient {
                   port                 ;
                   pending = new Map                         ();
                   loadedCache = new Set        ();
          nextReq = 1;
          currentRevision = 0;

         constructor(port                 ) {
    this.port = port;
  }

         handleIncomingMessage(data         )          {
    if (typeof data !== "object" || data === null) {
      return false;
    }
    const rec = data                           ;
    if (rec["reason"] !== "shell_fonts_response" || typeof rec["requestId"] !== "string") {
      return false;
    }
    const entry = this.pending.get(rec["requestId"]);
    if (!entry) {
      return true;
    }
    clearTimeout(entry.timer);
    this.pending.delete(rec["requestId"]);
    entry.resolve(rec                               );
    return true;
  }

         async listFonts(timeoutMs = 5000)                                         {
    const requestId = `hf-${this.nextReq++}`;
    const req                      = {
      reason: "shell_fonts",
      requestId,
      op: "list",
      revision: this.currentRevision,
    };
    const resp = await this.sendRequest(req, timeoutMs);
    if (!resp.ok || !Array.isArray(resp.fonts)) {
      throw new Error(resp.error ?? "host-fonts-v1 list failed");
    }
    if (typeof resp.revision === "number") {
      this.currentRevision = resp.revision;
    }
    return resp.fonts;
  }

         async readFont(
    face        ,
    revision = this.currentRevision,
    timeoutMs = 10_000,
  )           
                            
                               
                           
                             
                               
     {
    const requestId = `hf-${this.nextReq++}`;
    const req                      = {
      reason: "shell_fonts",
      requestId,
      op: "read",
      face,
      revision,
    };
    const resp = await this.sendRequest(req, timeoutMs);
    if (!resp.ok || !(resp.buffer instanceof ArrayBuffer)) {
      throw new Error(resp.error ?? `host-fonts-v1 read failed for '${face}'`);
    }
    if (resp.buffer.byteLength === 0 || resp.buffer.byteLength > MAX_HOST_FONT_BYTES) {
      throw new Error(
        `host-fonts-v1 rejected font '${face}' size ${resp.buffer.byteLength} (limit ${MAX_HOST_FONT_BYTES})`,
      );
    }
    return {
      family: resp.family ?? face,
      faceIndex: resp.faceIndex ?? 0,
      bold: Boolean(resp.bold),
      italic: Boolean(resp.italic),
      bytes: new Uint8Array(resp.buffer),
    };
  }

         async syncFacesIntoWasm(options   
                                     
                                   
                                       
   )                                                                     {
    const catalog = await this.listFonts();
    const wanted = options.faces ? new Set(options.faces.map((f) => f.toLowerCase())) : null;
    let registered = 0;
    let skipped = 0;

    for (const desc of catalog) {
      if (wanted !== null && !wanted.has(desc.family.toLowerCase()) && !wanted.has(desc.face.toLowerCase())) {
        continue;
      }
      const cacheKey = `${options.handle}:${desc.face}:${desc.revision}`;
      if (this.loadedCache.has(cacheKey)) {
        skipped += 1;
        continue;
      }
      const payload = await this.readFont(desc.face, desc.revision);
      const ok = options.bridge.registerFont({
        handle: options.handle,
        familyHint: payload.family || desc.family,
        fontBytes: payload.bytes,
        faceIndex: payload.faceIndex ?? desc.faceIndex,
        bold: payload.bold || desc.bold,
        italic: payload.italic || desc.italic,
      });
      if (ok) {
        this.loadedCache.add(cacheKey);
        registered += 1;
      } else {
        skipped += 1;
      }
    }
    return { registered, skipped };
  }

         dispose()       {
    for (const [, entry] of this.pending) {
      clearTimeout(entry.timer);
      entry.reject(new Error("HostFontBridgeClient disposed"));
    }
    this.pending.clear();
    this.loadedCache.clear();
  }

          sendRequest(req                 , timeoutMs        )                            {
    return new Promise                  ((resolve, reject) => {
      const timer = setTimeout(() => {
        this.pending.delete(req.requestId);
        reject(new Error(`host-fonts-v1 request ${req.requestId} timed out after ${timeoutMs}ms`));
      }, timeoutMs);
      this.pending.set(req.requestId, { resolve, reject, timer });
      this.port.postMessage(req);
    });
  }
}
