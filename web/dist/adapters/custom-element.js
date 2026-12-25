import {
  Pptx5InteractiveEditor,
                          
                         
} from "../pptx5-editor.js";
                                                           
import { HtmlCanvas2dSink,                     } from "../renderers.js";
                                                                    

                                       
                                                  
                                                                           
 

                                          
                                      
                                 
                                      
                                 
                        
                                   
                                              
 

export class Pptx5CustomElementController {
         static          tagName = "pptx5-slide-surface";
         static          observedAttributes                    = [
    "slide",
    "dpi",
    "search",
    "readonly",
  ];

                   editor                        ;
                   host                      ;
                   unsubscribe            ;
          readOnly = false;

          constructor(editor                        , host                      ) {
    this.editor = editor;
    this.host = host;
    this.unsubscribe = this.editor.subscribe((snap) => {
      this.host.setAttribute("data-active-slide", String(snap.activeSlideIndex));
      this.host.setAttribute("data-total-slides", String(snap.totalSlides));
      this.host.dispatchCustomEvent("pptx5-state-change", snap);
    });
  }

         static connect(
    config                         ,
  )                                          {
    const resolvedTarget =
      config.renderTarget ??
      (config.canvas ? new HtmlCanvas2dSink(config.canvas).asRenderTarget() : undefined);
    const mounted = Pptx5InteractiveEditor.mountFromBytes({
      wasm: config.wasm,
      pptxBytes: config.pptxBytes,
      initialSlide: config.initialSlide,
      dpi: config.dpi,
      renderTarget: resolvedTarget,
    });
    if (!mounted.ok) {
      return mounted;
    }
    return {
      ok: true,
      value: new Pptx5CustomElementController(mounted.value, config.host),
    };
  }

         attachCanvas(canvas                       )       {
    this.editor.attachRenderTarget(
      canvas ? new HtmlCanvas2dSink(canvas).asRenderTarget() : undefined,
    );
  }

         attachRenderTarget(target                                 )       {
    this.editor.attachRenderTarget(target);
  }

         onAttributeChanged(
    name        ,
    oldValue               ,
    newValue               ,
  )       {
    if (oldValue === newValue) {
      return;
    }
    switch (name) {
      case "slide": {
        const parsed = Number.parseInt(newValue ?? "0", 10);
        if (Number.isFinite(parsed) && parsed >= 0) {
          this.editor.selectSlide(parsed);
        }
        break;
      }
      case "dpi": {
        const parsedDpi = Number.parseFloat(newValue ?? "96");
        if (Number.isFinite(parsedDpi) && parsedDpi >= 24) {
          this.editor.setZoomDpi(parsedDpi);
        }
        break;
      }
      case "search": {
        this.editor.setSearchQuery(newValue ?? "");
        break;
      }
      case "readonly": {
        this.readOnly = newValue !== null && newValue !== "false" && newValue !== "0";
        break;
      }
      default:
        break;
    }
  }

         handlePointerDown(input                   )                     {
    if (this.readOnly) {
      return this.editor.snapshot();
    }
    return this.editor.onPointerDown(input);
  }

         handlePointerMove(input                   )                     {
    if (this.readOnly) {
      return this.editor.snapshot();
    }
    return this.editor.onPointerMove(input);
  }

         handlePointerUp()                     {
    if (this.readOnly) {
      return this.editor.snapshot();
    }
    return this.editor.onPointerUp();
  }

         handleDoubleClick(input                   )                     {
    if (this.readOnly) {
      return this.editor.snapshot();
    }
    return this.editor.onDoubleClick(input);
  }

         commitInlineText(draft        )                     {
    if (this.readOnly) {
      return this.editor.snapshot();
    }
    this.editor.updateInlineDraftText(draft);
    return this.editor.commitInlineTextEdit();
  }

         snapshot()                     {
    return this.editor.snapshot();
  }

         exportPptx()             {
    return this.editor.exportPptxBytes();
  }

         disconnect()       {
    this.unsubscribe();
    this.editor.dispose();
  }
}

/**
 * Registers a real browser Custom Element (`<pptx5-slide-surface>`) extending `HTMLElement`
 * with an attached shadow Canvas2D viewport wired to `Pptx5CustomElementController` via `HtmlCanvas2dSink`.
 */
export function definePptx5CustomElement(tagName = Pptx5CustomElementController.tagName)          {
  if (typeof customElements === "undefined" || typeof HTMLElement === "undefined") {
    return false;
  }
  if (customElements.get(tagName) !== undefined) {
    return true;
  }
  class Pptx5SlideSurfaceElement extends HTMLElement {
           static get observedAttributes()                    {
      return Pptx5CustomElementController.observedAttributes;
    }
            controller                                      = null;
                     canvas                   ;

           constructor() {
      super();
      const shadow = this.attachShadow({ mode: "open" });
      this.canvas = document.createElement("canvas");
      this.canvas.setAttribute("part", "canvas");
      shadow.appendChild(this.canvas);
    }

           mountDeck(wasm                      , pptxBytes            , dpi = 96)          {
      this.controller?.disconnect();
      const sink = new HtmlCanvas2dSink(this.canvas                             );
      const res = Pptx5CustomElementController.connect({
        wasm,
        pptxBytes,
        dpi,
        renderTarget: sink.asRenderTarget(),
        host: {
          setAttribute: (k, v) => this.setAttribute(k, v),
          dispatchCustomEvent: (name, detail) => {
            this.dispatchEvent(new CustomEvent(name, { detail, bubbles: true }));
          },
        },
      });
      if (!res.ok) return false;
      this.controller = res.value;
      return true;
    }

           attributeChangedCallback(name        , oldVal               , newVal               )       {
      this.controller?.onAttributeChanged(name, oldVal, newVal);
    }

           disconnectedCallback()       {
      this.controller?.disconnect();
      this.controller = null;
    }
  }
  customElements.define(tagName, Pptx5SlideSurfaceElement);
  return true;
}
