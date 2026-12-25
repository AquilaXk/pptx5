import {
  Pptx5InteractiveEditor,
                          
                         
                     
} from "../pptx5-editor.js";
                                                           
                                                                    

                                             
                                                                
                                     
                                           
 

                                    
                                                                              
                                                                      
                                                                        
                                                                        
                                                 
                                                                        
                                                                   
                                                      
                                                                                 
                                                                           
                                                               
                               
                               
                                                                 
                                             
                               
 

                                    
                                                         
                                      
 

export function createPptx5ReactBinding(options   
                                      
                                 
                                 
                        
                                              
 )                               {
  const mounted = Pptx5InteractiveEditor.mountFromBytes(options);
  if (!mounted.ok) {
    return mounted;
  }
  const editor = mounted.value;
  let cachedSnapshot                     = editor.snapshot();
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
      unsubInternal();
      subscribers.clear();
      editor.dispose();
    },
  };

  return { ok: true, value: { store, actions } };
}

                                   
                                                                                                      
                                        
                                                                                
                          
                                              
                         
                                
       
 

/**
 * Factory returning a mountable React `<canvas>` component without bundling React as a dependency.
 */
export function createPptx5ReactCanvasComponent(react                  ) {
  return function Pptx5Canvas(props   
                                        
                                
                                                             
   )          {
    const snap = react.useSyncExternalStore(
      props.binding.store.subscribe,
      props.binding.store.getSnapshot,
      props.binding.store.getServerSnapshot,
    );
    const canvasRef = react.useRef         (null);
    react.useEffect(() => {
      if (props.onSnapshot) {
        props.onSnapshot(snap);
      }
    }, [snap]);
    return react.createElement("canvas", {
      ref: canvasRef,
      className: props.className ?? "pptx5-slide-canvas",
      "data-active-slide": snap.activeSlideIndex,
      "data-total-slides": snap.totalSlides,
      onPointerDown: (ev                   ) => props.binding.actions.onPointerDown(ev),
      onPointerMove: (ev                   ) => props.binding.actions.onPointerMove(ev),
      onPointerUp: () => props.binding.actions.onPointerUp(),
    });
  };
}
