import {
  Pptx5InteractiveEditor,
                          
                         
                     
} from "../pptx5-editor.js";
                                                           
                                                                    

                                             
                
 

                                                                                                  
                               
                                                          
                                                              
                                                                            
                                                                      
                                                                      
                                               
                                                                      
                                                            
                                                                                 
                                                                         
                                                               
                                                         
                               
                               
                                         
                               
 

export function createPptx5VueController 
                                                              
 (options   
                                      
                                 
                                                                    
                                 
                        
                                              
 )                                              {
  const mounted = Pptx5InteractiveEditor.mountFromBytes({
    wasm: options.wasm,
    pptxBytes: options.pptxBytes,
    initialSlide: options.initialSlide,
    dpi: options.dpi,
    renderTarget: options.renderTarget,
  });
  if (!mounted.ok) {
    return mounted;
  }
  const editor = mounted.value;
  const stateRef = options.createRef(editor.snapshot());
  const stopWatch = editor.subscribe((next) => {
    stateRef.value = next;
  });

  const controller                                   = {
    state: stateRef,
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
      stopWatch();
      editor.dispose();
    },
  };

  return { ok: true, value: controller };
}

                                 
                                                                                       
                                          
                                        
 

/**
 * Factory returning a mountable Vue 3 component descriptor without bundling Vue as a dependency.
 */
export function definePptx5VueCanvasComponent(vue                ) {
  return {
    name: "Pptx5SlideCanvas",
    props: {
      wasm: { required: true },
      pptxBytes: { required: true },
      initialSlide: { default: 0 },
      dpi: { default: 96 },
    },
    setup(props   
                                          
                                     
                                     
                            
     ) {
      const created = createPptx5VueController({
        wasm: props.wasm,
        pptxBytes: props.pptxBytes,
        createRef: (initial) => vue.ref(initial),
        initialSlide: props.initialSlide,
        dpi: props.dpi,
      });
      if (!created.ok) {
        throw new Error(created.reason);
      }
      const ctrl = created.value;
      vue.onBeforeUnmount(() => ctrl.unmount());
      return () =>
        vue.h("canvas", {
          class: "pptx5-slide-canvas",
          "data-active-slide": ctrl.state.value.activeSlideIndex,
          "data-total-slides": ctrl.state.value.totalSlides,
          onPointerdown: (ev                   ) => ctrl.pointerDown(ev),
          onPointermove: (ev                   ) => ctrl.pointerMove(ev),
          onPointerup: () => ctrl.pointerUp(),
        });
    },
  };
}
