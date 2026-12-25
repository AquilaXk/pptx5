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

export function createPptx5ReactBinding(options   
                                      
                                 
                                 
                        
                                              
                                   
 )                               {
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
  let cachedSnapshot                     = editor.snapshot();
  let boundCanvas                        = options.canvas ?? null;
  const subscribers = new Set            ();

  const unsubInternal = editor.subscribe((nextSnap) => {
    cachedSnapshot = nextSnap;
    for (const notify of subscribers) {
      notify();
    }
  });

  const store                                         = {
    subscribe(onStoreChange            )             {
      subscribers.add(onStoreChange);
      return () => {
        subscribers.delete(onStoreChange);
      };
    },
    getSnapshot()                     {
      return cachedSnapshot;
    },
    getServerSnapshot()                     {
      return cachedSnapshot;
    },
  };

  const actions                    = {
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
    selectSlide: (idx) => editor.selectSlide(idx),
    setZoomDpi: (dpi) => editor.setZoomDpi(dpi),
    onPointerDown: (ev) => editor.onPointerDown(ev),
    onPointerMove: (ev) => editor.onPointerMove(ev),
    onPointerUp: () => editor.onPointerUp(),
    onDoubleClick: (ev) => editor.onDoubleClick(ev),
    updateInlineText: (draft) => editor.updateInlineDraftText(draft),
    commitInlineText: () => editor.commitInlineTextEdit(),
    setFillColor: (hex) => editor.setSelectedFillHex(hex),
    reorderZ: (cmd) => editor.reorderSelectedZ(cmd),
    deleteSelected: () => editor.deleteSelectedShape(),
    undo: () => editor.undo(),
    redo: () => editor.redo(),
    setSearchQuery: (q) => editor.setSearchQuery(q),
    exportPptxBytes: () => editor.exportPptxBytes(),
    dispose: () => {
      boundCanvas = null;
      unsubInternal();
      subscribers.clear();
      editor.dispose();
    },
  };

  return { ok: true, value: { store, actions } };
}

                                   
                                                                                                      
                                        
                                                                                
                          
                                              
                         
                                
       
 

/**
 * Factory returning a mountable React `<canvas>` component without bundling React as a dependency.
 * Automatically binds an `HtmlCanvas2dSink` to the mounted `<canvas>` element and renders live pixels.
 */
export function createPptx5ReactCanvasComponent(react                  ) {
  return function Pptx5Canvas(props   
                                        
                                
                                                             
   )          {
    const snap = react.useSyncExternalStore(
      props.binding.store.subscribe,
      props.binding.store.getSnapshot,
      props.binding.store.getServerSnapshot,
    );
    const canvasRef = react.useRef                       (null);
    const attachRef = (el         )       => {
      if (isCanvasLike(el)) {
        canvasRef.current = el;
        props.binding.actions.attachCanvas(el);
      } else if (el === null) {
        canvasRef.current = null;
      }
    };
    react.useEffect(() => {
      if (isCanvasLike(canvasRef.current)) {
        props.binding.actions.attachCanvas(canvasRef.current);
      }
      if (props.onSnapshot) {
        props.onSnapshot(snap);
      }
    }, [snap]);
    return react.createElement("canvas", {
      ref: attachRef,
      width: snap.canvasWidthPx || 1280,
      height: snap.canvasHeightPx || 720,
      className: props.className ?? "pptx5-slide-canvas",
      "data-active-slide": snap.activeSlideIndex,
      "data-total-slides": snap.totalSlides,
      onPointerDown: (ev                   ) => props.binding.actions.onPointerDown(ev),
      onPointerMove: (ev                   ) => props.binding.actions.onPointerMove(ev),
      onPointerUp: () => props.binding.actions.onPointerUp(),
      onDoubleClick: (ev                   ) => props.binding.actions.onDoubleClick(ev),
    });
  };
}
