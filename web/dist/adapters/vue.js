import {
  Pptx5InteractiveEditor,
                          
                         
                     
} from "../pptx5-editor.js";
                                                           
import { HtmlCanvas2dSink,                     } from "../renderers.js";
                                                                    

                                             
                
 

                                                                                                  
                               
                                                                 
                                                                                 
                                                          
                                                              
                                                                            
                                                                      
                                                                      
                                               
                                                                      
                                                            
                                                                                 
                                                                         
                                                               
                                                         
                               
                               
                                         
                               
 

function isCanvasLike(value         )                          {
  return (
    typeof value === "object" &&
    value !== null &&
    typeof (value                            ).getContext === "function"
  );
}

export function createPptx5VueController 
                                                              
 (options   
                                      
                                 
                                                                    
                                 
                        
                                              
                                   
 )                                              {
  const initialTarget =
    options.renderTarget ??
    (options.canvas ? new HtmlCanvas2dSink(options.canvas).asRenderTarget() : undefined);
  const mounted = Pptx5InteractiveEditor.mountFromBytes({
    wasm: options.wasm,
    pptxBytes: options.pptxBytes,
    initialSlide: options.initialSlide,
    dpi: options.dpi,
    renderTarget: initialTarget,
  });
  if (!mounted.ok) {
    return mounted;
  }
  const editor = mounted.value;
  let boundCanvas                        = options.canvas ?? null;
  const stateRef = options.createRef(editor.snapshot());
  const stopWatch = editor.subscribe((next) => {
    stateRef.value = next;
  });

  const controller                                   = {
    state: stateRef,
    attachCanvas: (canvas) => {
      if (canvas === null) {
        boundCanvas = null;
        editor.attachRenderTarget(undefined);
        return;
      }
      if (boundCanvas === canvas) {
        return;
      }
      boundCanvas = canvas;
      editor.attachRenderTarget(new HtmlCanvas2dSink(canvas).asRenderTarget());
    },
    attachRenderTarget: (target) => {
      boundCanvas = null;
      editor.attachRenderTarget(target);
    },
    nextSlide: () => editor.selectSlide(stateRef.value.activeSlideIndex + 1),
    previousSlide: () => editor.selectSlide(stateRef.value.activeSlideIndex - 1),
    goToSlide: (idx) => editor.selectSlide(idx),
    pointerDown: (ev) => editor.onPointerDown(ev),
    pointerMove: (ev) => editor.onPointerMove(ev),
    pointerUp: () => editor.onPointerUp(),
    doubleClick: (ev) => editor.onDoubleClick(ev),
    commitText: (txt) => {
      editor.updateInlineDraftText(txt);
      return editor.commitInlineTextEdit();
    },
    fillSelected: (hex) => editor.setSelectedFillHex(hex),
    zOrder: (cmd) => editor.reorderSelectedZ(cmd),
    removeSelected: () => editor.deleteSelectedShape(),
    search: (q) => editor.setSearchQuery(q),
    undo: () => editor.undo(),
    redo: () => editor.redo(),
    toPptxBytes: () => editor.exportPptxBytes(),
    unmount: () => {
      boundCanvas = null;
      stopWatch();
      editor.dispose();
    },
  };

  return { ok: true, value: controller };
}

                                 
                                                                                       
                                          
                                        
 

/**
 * Factory returning a mountable Vue 3 component descriptor without bundling Vue as a dependency.
 * Automatically binds `HtmlCanvas2dSink` via the template `ref` callback and renders live slide pixels.
 */
export function definePptx5VueCanvasComponent(vue                ) {
  return {
    name: "Pptx5SlideCanvas",
    props: {
      wasm: { required: true },
      pptxBytes: { required: true },
      initialSlide: { default: 0 },
      dpi: { default: 96 },
      canvas: { default: undefined },
      renderTarget: { default: undefined },
    },
    setup(props   
                                          
                                     
                                     
                            
                                       
                                                  
     ) {
      const created = createPptx5VueController({
        wasm: props.wasm,
        pptxBytes: props.pptxBytes,
        createRef: (initial) => vue.ref(initial),
        initialSlide: props.initialSlide,
        dpi: props.dpi,
        canvas: props.canvas,
        renderTarget: props.renderTarget,
      });
      if (!created.ok) {
        throw new Error(created.error);
      }
      const ctrl = created.value;
      const canvasRef = vue.ref                       (props.canvas ?? null);
      const bindCanvasRef = (el         )       => {
        if (isCanvasLike(el)) {
          canvasRef.value = el;
          ctrl.attachCanvas(el);
        } else if (el === null) {
          canvasRef.value = null;
        }
      };
      vue.onBeforeUnmount(() => ctrl.unmount());
      return () =>
        vue.h("canvas", {
          ref: bindCanvasRef,
          width: ctrl.state.value.canvasWidthPx || 1280,
          height: ctrl.state.value.canvasHeightPx || 720,
          class: "pptx5-slide-canvas",
          "data-active-slide": ctrl.state.value.activeSlideIndex,
          "data-total-slides": ctrl.state.value.totalSlides,
          onPointerdown: (ev                   ) => ctrl.pointerDown(ev),
          onPointermove: (ev                   ) => ctrl.pointerMove(ev),
          onPointerup: () => ctrl.pointerUp(),
          onDblclick: (ev                   ) => ctrl.doubleClick(ev),
        });
    },
  };
}
