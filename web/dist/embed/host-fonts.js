/**
 * Host Office Shell `host-fonts-v1` (PD-128) Host Font Bridge for `pptx5`.
 *
 * Implements the exact host office shell wire format:
 *   - Outbound `shell_fonts` requests:
 *       `{ schemaVersion: 1, reason: "shell_fonts", requestId: <safe int>, op: "list" }`
 *       `{ schemaVersion: 1, reason: "shell_fonts", requestId: <safe int>, op: "read", face, revision }`
 *   - Inbound `hostFontsReply` RPC payloads:
 *       `{ requestId, list?: { revision, faces }, data?: { bytes: ArrayBuffer, faceIndex }, error?: string }`
 *   - Validates the 64 MiB Fail-Closed byte limit and registers font bytes directly into
 *     `pptx5_register_font_staged` (and optionally browser `FontFace` / `document.fonts`).
 */

                                                                      

export const HOST_FONTS_CAPABILITY = "host-fonts-v1"         ;
export const SHELL_FONTS_REASON = "shell_fonts"         ;
export const MAX_HOST_FONT_BYTES = 64 * 1024 * 1024;
export const FONT_REQUEST_TIMEOUT_MS = 20_000;

const REPLY_KEYS                    = ["requestId", "list", "data", "error"];

                                   
                      
                          
                           
                                                   
                              
 

                                   
                            
                                              
 

                               
                              
                             
 

                               
     
                                
                                                 
                                 
                          
     
     
                                
                                                 
                                 
                          
                            
                                
      

                                                                  

                                   
                                                               
                                                                                        
                                              
 

                                  
                                      
                   
                                          
    
                                                         
                         
                  
 

                                  
                                                                 
                                                                                               
                                                                                                  
                 
 

                         
                                                             
                                        
                               
 

function isRecord(value         )                                   {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isFaceMeta(value         )                            {
  return (
    isRecord(value) &&
    typeof value["id"] === "string" &&
    (value["id"]          ).length > 0 &&
    typeof value["family"] === "string" &&
    (value["family"]          ).length > 0
  );
}

function isSnapshotShape(
  value                         ,
)                                                      {
  return (
    typeof value["revision"] === "string" &&
    (value["revision"]          ).length > 0 &&
    Array.isArray(value["faces"]) &&
    (value["faces"]             ).every(isFaceMeta)
  );
}

export function createShellFontBridge(timeoutMs = FONT_REQUEST_TIMEOUT_MS)                  {
  const sinks = new Set                ();
  const waiting = new Map                       ();
  let lastId = 0;

  function ask(
    buildRequest                                          ,
    signal              ,
  )                                   {
    if (signal?.aborted) {
      return Promise.reject(new Error("Host font request aborted"));
    }
    if (sinks.size === 0) {
      return Promise.reject(new Error("No shell font sink is attached"));
    }
    const requestId = ++lastId;
    return new Promise((resolve, reject) => {
      const timer = setTimeout(
        () => settleError(new Error(`Host font request ${requestId} timed out`)),
        timeoutMs,
      );
      const onAbort = ()       => {
        settleError(new Error("Host font request aborted"));
      };
      const cleanup = ()       => {
        clearTimeout(timer);
        if (signal) {
          signal.removeEventListener("abort", onAbort);
        }
        waiting.delete(requestId);
      };
      const settleError = (err       )       => {
        cleanup();
        reject(err);
      };
      if (signal) {
        signal.addEventListener("abort", onAbort, { once: true });
      }
      waiting.set(requestId, {
        resolve: (reply) => {
          cleanup();
          resolve(reply);
        },
        reject: settleError,
        cleanup,
      });
      const message = buildRequest(requestId);
      for (const sink of sinks) {
        sink(message);
      }
    });
  }

  const provider                   = {
    async getSnapshot(signal              )                            {
      const reply = await ask(
        (requestId) => ({
          schemaVersion: 1,
          reason: SHELL_FONTS_REASON,
          requestId,
          op: "list",
        }),
        signal,
      );
      const listVal = reply["list"];
      if (!isRecord(listVal) || !isSnapshotShape(listVal)) {
        throw new Error("Shell sent an invalid host font list");
      }
      return listVal;
    },

    async readFace(face        , revision        , signal              )                        {
      if (!face || !revision) {
        throw new Error("readFace requires non-empty face id and revision");
      }
      const reply = await ask(
        (requestId) => ({
          schemaVersion: 1,
          reason: SHELL_FONTS_REASON,
          requestId,
          op: "read",
          face,
          revision,
        }),
        signal,
      );
      const data = reply["data"];
      if (
        !isRecord(data) ||
        !(data["bytes"] instanceof ArrayBuffer) ||
        data["bytes"].byteLength === 0 ||
        data["bytes"].byteLength > MAX_HOST_FONT_BYTES ||
        !Number.isSafeInteger(data["faceIndex"]) ||
        (data["faceIndex"]          ) < 0
      ) {
        throw new Error("Shell sent invalid or oversized host font data");
      }
      return {
        bytes: data["bytes"]               ,
        faceIndex: data["faceIndex"]          ,
      };
    },

    subscribe()             {
      return () => {};
    },
  };

  return {
    provider,
    relay: {
      add(sink                )             {
        sinks.add(sink);
        return () => {
          sinks.delete(sink);
        };
      },
    },
    reply(params         )                                 {
      if (!isRecord(params)) {
        throw new Error("hostFontsReply params must be an object");
      }
      for (const key of Object.keys(params)) {
        if (!REPLY_KEYS.includes(key)) {
          throw new Error(`hostFontsReply params contains unknown field: ${key}`);
        }
      }
      const requestId = params["requestId"];
      if (!Number.isSafeInteger(requestId)) {
        throw new Error("hostFontsReply requestId must be a safe integer");
      }
      const waiter = waiting.get(requestId          );
      if (!waiter) {
        return { accepted: false };
      }
      if (typeof params["error"] === "string") {
        waiter.reject(new Error(`Shell refused host font request: ${params["error"]}`));
      } else {
        waiter.resolve(params);
      }
      return { accepted: true };
    },
    pendingCount()         {
      return waiting.size;
    },
    dispose()       {
      for (const [, waiter] of waiting) {
        waiter.cleanup();
        waiter.reject(new Error("ShellFontBridge disposed"));
      }
      waiting.clear();
      sinks.clear();
    },
  };
}

                                     
                            
                              
                           
                                       
 

export async function syncHostFontsIntoWasm(options   
                                   
                                 
                                      
                                     
                                             
                                     
                                
 )                              {
  const snapshot = await options.provider.getSnapshot(options.signal);
  const wanted = options.faces ? new Set(options.faces.map((f) => f.toLowerCase())) : null;
  const families           = [];
  let registered = 0;
  let skipped = 0;

  for (const face of snapshot.faces) {
    if (
      wanted !== null &&
      !wanted.has(face.family.toLowerCase()) &&
      !wanted.has(face.id.toLowerCase())
    ) {
      continue;
    }
    const cacheKey = `${options.handle}:${face.id}:${snapshot.revision}`;
    if (options.loadedCache?.has(cacheKey)) {
      skipped += 1;
      continue;
    }
    const fontData = await options.provider.readFace(face.id, snapshot.revision, options.signal);
    const bytesCopy = new Uint8Array(fontData.bytes);
    const bold = (face.weight ?? 400) >= 600;
    const italic = face.style === "italic" || face.style === "oblique";
    const ok = options.bridge.registerFont({
      handle: options.handle,
      familyHint: face.family,
      fontBytes: bytesCopy,
      faceIndex: fontData.faceIndex,
      bold,
      italic,
    });
    if (ok) {
      options.loadedCache?.add(cacheKey);
      registered += 1;
      families.push(face.family);
      if (
        options.registerBrowserFontFace &&
        typeof FontFace !== "undefined" &&
        typeof document !== "undefined" &&
        document.fonts
      ) {
        try {
          const browserFace = new FontFace(face.family, bytesCopy, {
            weight: face.weight ? String(face.weight) : "400",
            style: face.style ?? "normal",
          });
          const loaded = await browserFace.load();
          document.fonts.add(loaded);
        } catch {
          // Best-effort browser FontFace registration; WASM already received the bytes.
        }
      }
    } else {
      skipped += 1;
    }
  }

  return {
    revision: snapshot.revision,
    registered,
    skipped,
    families,
  };
}
