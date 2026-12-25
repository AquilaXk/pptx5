import {
  isSessionHandle,
  isShapeId,
                        
                     
               
} from "./pptx5-bridge.js";

                                                                 
                                                                 

                          
                                            
                                                   

                            
                                                    
                                                       
                                                       
                                                   
                                                      

export function toEmuValue(input                         )           {
  let rawEmu        ;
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
        const exhaustive        = input;
        return exhaustive;
      }
    }
  }
  return rawEmu            ;
}

export function parseRgbHex24(hex                 )                      {
  if (typeof hex === "number") {
    if (!Number.isInteger(hex) || hex < 0 || hex > 0xff_ff_ff) {
      return { ok: false, error: `RGB integer out of 24-bit range: ${String(hex)}` };
    }
    return { ok: true, value: hex             };
  }
  const cleaned = hex.trim().replace(/^#/, "");
  if (!/^[0-9a-fA-F]{6}$/.test(cleaned)) {
    return { ok: false, error: `Invalid 6-digit hex color: ${hex}` };
  }
  const parsed = Number.parseInt(cleaned, 16);
  return { ok: true, value: parsed             };
}

                             
                                       
                                    
                                        
                                    
     
                              
                                              
                                               
      

                          
                     
                   
                      
                           
                      
                          
                         
                  
                
                        
          
                 
                
          
                 
                
         
                 
               
              
              
              
           
                 
              

const CHART_KIND_XL_CODES                                         = {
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

                                    
                                      
                                      
                                      
                                      
 

                                                           
                                     
 

                                                            
                          
                                     
                         
 

                                                            
                            
                                                                                              
 

                                      
                        
                                     
                                     
 

                                                            
                                   
                          
                                                  
 

                                    
                        
                            
                            
                              
                          
                            
                                               
                            
                             
 

                                  
                                      
                                      
                                      
                                                    
                                                                      
 

                                             
                        
                                  
                         
                                        
                                        
                                        
                                        
                             
                                
    
 

                                   
                         
                           
                           
                                                             
 

                                                                
                                
                   
                       
                 
                 
                  
                  
                    
                     
            
                           
                   
                       
                 
                 
                  
                  
            
                                                                                  
                                                                                                       
                                                                                      
                                                                     
                                                                     
                                                              
                                 
                   
                         
                 
                 
                     
                         
            
                            
                   
                       
                        
                 
                 
                  
                  
            
                           
                   
                          
                      
                         
            
                                           
 

function escapeHtmlText(raw        )         {
  return raw
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function serializeRowsToHtmlTable(rows                                                      )         {
  const parts           = ["<table>"];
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
      const attrs           = [];
      if (cell.colspan !== undefined && cell.colspan > 1) {
        attrs.push(`colspan="${String(Math.floor(cell.colspan))}"`);
      }
      if (cell.rowspan !== undefined && cell.rowspan > 1) {
        attrs.push(`rowspan="${String(Math.floor(cell.rowspan))}"`);
      }
      if (cell.align !== undefined) {
        attrs.push(`align="${cell.align}"`);
      }
      const styles           = [];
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

function isRecordObject(val         )                                 {
  return typeof val === "object" && val !== null && !Array.isArray(val);
}

function validateSearchHitsJson(parsed         )                                         {
  if (!Array.isArray(parsed)) {
    return { ok: false, error: "Search payload is not an array" };
  }
  const validated                     = [];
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
                   wasm                      ;
                   handle               ;
                  slideIndex        ;
                   encoder = new TextEncoder();
                   decoder = new TextDecoder();

         constructor(options   
                                        
                                   
                                
   ) {
    this.wasm = options.wasm;
    this.handle = options.handle;
    this.slideIndex = options.slideIndex;
  }

         addText(text        , options                )                     {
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

         addShape(options                 )                     {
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

         addImage(options                 )                     {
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

         addChart(options                 )                     {
    if (options.series.length === 0) {
      return { ok: false, error: "Chart requires at least one series" };
    }
    const first = options.series[0];
    const labels = first !== undefined ? first.labels : [];
    const lines           = [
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

         addNotes(notesText        )                  {
    const bytes = this.encoder.encode(notesText);
    const ptr = this.wasm.pptx5_staging_alloc(bytes.byteLength);
    new Uint8Array(this.wasm.memory.buffer, ptr, bytes.byteLength).set(bytes);
    const rc = this.wasm.pptx5_set_notes_staged(this.handle, this.slideIndex);
    if (rc !== 1) {
      return { ok: false, error: "Failed to set speaker notes" };
    }
    return { ok: true, value: true };
  }

         readNotes()         {
    const byteLen = this.wasm.pptx5_get_notes(this.handle, this.slideIndex);
    if (byteLen === 0) {
      return "";
    }
    const ptr = this.wasm.pptx5_export_ptr(this.handle);
    return this.decoder.decode(new Uint8Array(this.wasm.memory.buffer, ptr, byteLen));
  }
}

export class Pptx5PresentationBuilder {
                   wasm                      ;
                   handle               ;
                   masters = new Map                                    ();
                   encoder = new TextEncoder();
                   decoder = new TextDecoder();
          disposed = false;
          initialBlankConsumed = false;

          constructor(wasm                      , handle               ) {
    this.wasm = wasm;
    this.handle = handle;
  }

         static create(options   
                                        
                                      
   )                                      {
    const preset = options.layout ?? { kind: "widescreen16x9" };
    let wEmu          ;
    let hEmu          ;
    switch (preset.kind) {
      case "widescreen16x9":
        wEmu = 12_192_000n            ;
        hEmu = 6_858_000n            ;
        break;
      case "standard4x3":
        wEmu = 9_144_000n            ;
        hEmu = 6_858_000n            ;
        break;
      case "widescreen16x10":
        wEmu = 9_144_000n            ;
        hEmu = 5_715_000n            ;
        break;
      case "a4Landscape":
        wEmu = 10_692_000n            ;
        hEmu = 7_560_000n            ;
        break;
      case "custom":
        wEmu = toEmuValue(preset.width);
        hEmu = toEmuValue(preset.height);
        break;
      default: {
        const exhaustive        = preset;
        return exhaustive;
      }
    }
    const rawHandle = options.wasm.pptx5_session_new_blank(wEmu, hEmu);
    if (!isSessionHandle(rawHandle)) {
      return { ok: false, error: "Failed to initialize blank presentation session in WASM" };
    }
    return { ok: true, value: new Pptx5PresentationBuilder(options.wasm, rawHandle) };
  }

         static createSample(options   
                                        
   )                                      {
    const rawHandle = options.wasm.pptx5_session_create_sample();
    if (!isSessionHandle(rawHandle)) {
      return { ok: false, error: "Failed to create sample presentation session in WASM" };
    }
    const inst = new Pptx5PresentationBuilder(options.wasm, rawHandle);
    inst.initialBlankConsumed = true;
    return { ok: true, value: inst };
  }

         static openBytes(options   
                                        
                                   
   )                                      {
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

         sessionHandle()                {
    return this.handle;
  }

         slideCount()         {
    return this.wasm.pptx5_slide_count(this.handle);
  }

         defineSlideMaster(definition                            )       {
    this.masters.set(definition.name, definition);
  }

         addSlide(masterName         )                              {
    if (this.disposed) {
      return { ok: false, error: "Presentation session is already disposed" };
    }
    let idx        ;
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

         getSlide(slideIndex        )                              {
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

         tableToSlides(options                 )                    {
    const html = serializeRowsToHtmlTable(options.rows);
    return this.htmlTableToSlides({
      html,
      x: options.x,
      y: options.y,
      w: options.w,
      maxSlideHeight: options.maxSlideHeight,
    });
  }

         htmlTableToSlides(options   
                          
                                        
                                        
                                        
                                                      
   )                    {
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

         searchText(options   
                           
                                     
                                 
                                    
   )                                         {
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
    let rawParsed         ;
    try {
      rawParsed = JSON.parse(jsonText);
    } catch {
      return { ok: false, error: "Invalid JSON returned from search engine" };
    }
    return validateSearchHitsJson(rawParsed);
  }

         writePptx()                        {
    const len = this.wasm.pptx5_export_pptx(this.handle);
    if (len === 0) {
      return { ok: false, error: "Failed to serialize .pptx package" };
    }
    const ptr = this.wasm.pptx5_export_ptr(this.handle);
    return { ok: true, value: new Uint8Array(this.wasm.memory.buffer, ptr, len).slice() };
  }

         writeOdp()                        {
    const len = this.wasm.pptx5_export_odp(this.handle);
    if (len === 0) {
      return { ok: false, error: "Failed to serialize .odp package" };
    }
    const ptr = this.wasm.pptx5_export_ptr(this.handle);
    return { ok: true, value: new Uint8Array(this.wasm.memory.buffer, ptr, len).slice() };
  }

         writeHtmlPlayer()                    {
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

         writeSlideSvg(slideIndex        )                    {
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

         dispose()       {
    if (!this.disposed) {
      this.wasm.pptx5_session_close(this.handle);
      this.disposed = true;
    }
  }
}
