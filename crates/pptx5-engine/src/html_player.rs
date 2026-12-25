use crate::{EngineError, PresentationSession, SceneQuery, ShapeFlags, SmilBehaviorOp};
use pptx5_query::{SearchSourceKind, TextSearchIndex, TextSearchMatch, TextSearchOptions};

/// Configuration options for standalone offline HTML5 slide player export.
#[non_exhaustive]
#[derive(Debug, Clone, Copy)]
pub struct HtmlPlayerExportOptions {
    pub include_hidden_slides: bool,
    pub enable_search_bar: bool,
    pub enable_grid_overview: bool,
    pub enable_notes_drawer: bool,
    pub default_auto_advance_ms: Option<u32>,
}

impl Default for HtmlPlayerExportOptions {
    fn default() -> Self {
        Self {
            include_hidden_slides: false,
            enable_search_bar: true,
            enable_grid_overview: true,
            enable_notes_drawer: true,
            default_auto_advance_ms: None,
        }
    }
}

impl HtmlPlayerExportOptions {
    /// Controls whether slides marked hidden are exported into the player.
    pub fn with_include_hidden_slides(mut self, yes: bool) -> Self {
        self.include_hidden_slides = yes;
        self
    }

    /// Controls whether the interactive text search bar is rendered.
    pub fn with_search_bar(mut self, yes: bool) -> Self {
        self.enable_search_bar = yes;
        self
    }

    /// Controls whether the slide grid overview mode is enabled.
    pub fn with_grid_overview(mut self, yes: bool) -> Self {
        self.enable_grid_overview = yes;
        self
    }

    /// Controls whether the speaker notes drawer is included.
    pub fn with_notes_drawer(mut self, yes: bool) -> Self {
        self.enable_notes_drawer = yes;
        self
    }

    /// Sets an optional automatic slide-advance interval in milliseconds.
    pub fn with_default_auto_advance_ms(mut self, ms: Option<u32>) -> Self {
        self.default_auto_advance_ms = ms;
        self
    }
}

fn html_esc(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn json_str_esc(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 4);
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            _ => out.push(ch),
        }
    }
    out
}

impl PresentationSession {
    pub fn build_text_search_index(&self) -> Result<TextSearchIndex, EngineError> {
        let mut index = TextSearchIndex::new();
        let (sw, sh) = self.slide_dimensions();
        for s_idx in 0..self.slide_count() {
            let out = self.execute_render_query(s_idx, &SceneQuery::full_render())?;
            let notes = self.notes_slide_text(s_idx);
            index.index_compiled_slide(s_idx, &out.nodes, notes.as_deref(), sw.0, sh.0);
        }
        Ok(index)
    }

    pub fn search_presentation_text(
        &self,
        query: &str,
        opts: TextSearchOptions,
    ) -> Result<Vec<TextSearchMatch>, EngineError> {
        let idx = self.build_text_search_index()?;
        Ok(idx.search(query, opts))
    }

    pub fn export_standalone_html_player(&self) -> Result<String, EngineError> {
        self.export_html_player_with_options(HtmlPlayerExportOptions::default())
    }

    pub fn export_html_player_with_options(
        &self,
        opts: HtmlPlayerExportOptions,
    ) -> Result<String, EngineError> {
        let props = self.core_properties();
        let title = if props.title.trim().is_empty() {
            "pptx5 Presentation".to_string()
        } else {
            props.title
        };
        let (sw, sh) = self.slide_dimensions();
        let sw_f = sw.0.max(1) as f64;
        let sh_f = sh.0.max(1) as f64;
        let aspect = sw_f / sh_f;

        let sections = self.list_sections().unwrap_or_default();
        let mut section_by_slide = std::collections::BTreeMap::new();
        for sec in &sections {
            for &si in &sec.slide_indices {
                section_by_slide.insert(si, sec.name.clone());
            }
        }

        let mut slides_markup = String::new();
        let mut search_json_entries = Vec::new();
        let mut visible_idx = 0usize;

        for idx in 0..self.slide_count() {
            let is_hidden = self.is_slide_hidden(idx);
            if is_hidden && !opts.include_hidden_slides {
                continue;
            }
            let svg = self.render_slide_svg(idx)?;
            let tr = self.slide_transition_52(idx).unwrap_or_default();
            let smil_prog = self.compile_slide_smil_program(idx).unwrap_or_default();
            let notes = self.notes_slide_text(idx).unwrap_or_default();
            let out = self.execute_render_query(idx, &SceneQuery::full_render())?;

            let mut slide_idx_search = TextSearchIndex::new();
            slide_idx_search.index_compiled_slide(idx, &out.nodes, Some(&notes), sw.0, sh.0);
            for node in &out.nodes {
                if node.flags.has(ShapeFlags::IS_TEMPLATE_BG) {
                    continue;
                }
                let mut text_acc = String::new();
                if let Some(ref tl) = node.text_layout {
                    for sp in &tl.svg_spans {
                        if !sp.text.trim().is_empty() {
                            if !text_acc.is_empty() {
                                text_acc.push(' ');
                            }
                            text_acc.push_str(sp.text.trim());
                        }
                    }
                }
                if let Some(ref tbl) = node.table {
                    for c in &tbl.cells {
                        if let Some(ref ctl) = c.text_layout {
                            for sp in &ctl.svg_spans {
                                if !sp.text.trim().is_empty() {
                                    if !text_acc.is_empty() {
                                        text_acc.push(' ');
                                    }
                                    text_acc.push_str(sp.text.trim());
                                }
                            }
                        }
                    }
                }
                if !text_acc.is_empty() {
                    let x_pct = ((node.world_aabb.min_x as f64) / sw_f * 100.0).clamp(0.0, 100.0);
                    let y_pct = ((node.world_aabb.min_y as f64) / sh_f * 100.0).clamp(0.0, 100.0);
                    let w_pct = (((node.world_aabb.max_x - node.world_aabb.min_x) as f64) / sw_f
                        * 100.0)
                        .clamp(1.0, 100.0);
                    let h_pct = (((node.world_aabb.max_y - node.world_aabb.min_y) as f64) / sh_f
                        * 100.0)
                        .clamp(1.0, 100.0);
                    search_json_entries.push(format!(
                        "{{\"vSlide\":{},\"shapeId\":{},\"text\":\"{}\",\"box\":[{:.2},{:.2},{:.2},{:.2}]}}",
                        visible_idx,
                        node.id,
                        json_str_esc(&text_acc),
                        x_pct,
                        y_pct,
                        w_pct,
                        h_pct
                    ));
                }
            }
            let _ = SearchSourceKind::ShapeBody;

            let mut smil_steps_json = Vec::new();
            for ch in &smil_prog.main_channels {
                let kind_tag = match ch.behavior {
                    SmilBehaviorOp::SetVisibility { visible: true } => "appear",
                    SmilBehaviorOp::SetVisibility { visible: false } => "disappear",
                    SmilBehaviorOp::MotionPath(_) => "motion",
                    SmilBehaviorOp::Scale { .. } => "scale",
                    SmilBehaviorOp::Rotation { .. } => "rotate",
                    SmilBehaviorOp::ColorFade { .. } => "color",
                    SmilBehaviorOp::PropertyTrack { .. } => "prop",
                    SmilBehaviorOp::EffectFilter { is_exit, .. } => {
                        if is_exit {
                            "exit"
                        } else {
                            "entr"
                        }
                    }
                    SmilBehaviorOp::MediaCommand { .. } => "media",
                };
                smil_steps_json.push(format!(
                    "{{\"spid\":{},\"step\":{},\"dur\":{},\"op\":\"{}\"}}",
                    ch.shape_id, ch.click_step, ch.duration_ms, kind_tag
                ));
            }

            let media_posters: Vec<(f64, f64)> = out
                .nodes
                .iter()
                .filter(|n| n.flags.has(ShapeFlags::IS_MEDIA_POSTER))
                .map(|n| {
                    let cx_pct =
                        (0.5 * ((n.world_aabb.min_x + n.world_aabb.max_x) as f64) / sw_f) * 100.0;
                    let cy_pct =
                        (0.5 * ((n.world_aabb.min_y + n.world_aabb.max_y) as f64) / sh_f) * 100.0;
                    (cx_pct.clamp(4.0, 96.0), cy_pct.clamp(4.0, 96.0))
                })
                .collect();

            let auto_adv = tr
                .advance_after_ms
                .or(opts.default_auto_advance_ms)
                .unwrap_or(0);
            let sec_title = section_by_slide.get(&idx).cloned().unwrap_or_default();
            let active_cls = if visible_idx == 0 {
                "slide-frame active"
            } else {
                "slide-frame"
            };

            slides_markup.push_str(&format!(
                "<section class=\"{cls} {tr_cls}\" id=\"slide-{num}\" data-slide-index=\"{v_idx}\" data-orig-slide=\"{orig}\" data-hidden=\"{hid}\" data-transition=\"{tr_cls}\" data-duration-ms=\"{dur}\" data-auto-advance-ms=\"{adv}\" data-anim-steps=\"{steps}\" data-section=\"{sec}\" data-notes=\"{notes}\" data-smil=\"[{smil}]\">",
                cls = active_cls,
                tr_cls = tr.preset.css_animation_class(),
                num = visible_idx + 1,
                v_idx = visible_idx,
                orig = idx,
                hid = if is_hidden { "1" } else { "0" },
                dur = tr.duration_ms,
                adv = auto_adv,
                steps = smil_prog.main_click_steps,
                sec = html_esc(&sec_title),
                notes = html_esc(&notes),
                smil = html_esc(&smil_steps_json.join(",")),
            ));
            slides_markup.push_str(&svg);
            slides_markup.push_str("<div class=\"search-highlights-layer\"></div>");
            for (mx, my) in media_posters {
                slides_markup.push_str(&format!(
                    "<div class=\"media-play-badge\" style=\"left:{:.2}%;top:{:.2}%\" aria-label=\"Media Poster\">&#9654;</div>",
                    mx, my
                ));
            }
            slides_markup.push_str(&format!(
                "<div class=\"grid-card-badge\">#{} {}</div></section>\n",
                visible_idx + 1,
                html_esc(&sec_title)
            ));
            visible_idx += 1;
        }

        let total_visible = visible_idx.max(1);
        let search_index_json = format!("[{}]", search_json_entries.join(","));

        let html = format!(
            r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title}</title>
<style>
*{{box-sizing:border-box;margin:0;padding:0}}
body{{background:#0b1120;color:#f8fafc;font-family:system-ui,-apple-system,sans-serif;min-height:100vh;display:flex;flex-direction:column;align-items:center;justify-content:center;padding:14px}}
.stage-wrap{{width:min(96vw,calc(82vh * {aspect:.5}));aspect-ratio:{sw} / {sh};position:relative;background:#fff;border-radius:8px;overflow:hidden;box-shadow:0 24px 56px rgba(0,0,0,.5);perspective:1200px}}
body.grid-mode{{justify-content:flex-start;padding-top:24px}}
body.grid-mode .stage-wrap{{width:96vw;aspect-ratio:auto;background:transparent;box-shadow:none;overflow:visible;display:grid;grid-template-columns:repeat(auto-fill,minmax(280px,1fr));gap:18px}}
.slide-frame{{position:absolute;inset:0;opacity:0;pointer-events:none;transform-origin:center center;transition:opacity 380ms ease,transform 380ms ease,clip-path 380ms ease}}
.slide-frame.active{{opacity:1;pointer-events:auto;transform:none;clip-path:none}}
.slide-frame.tr-push:not(.active){{transform:translateX(100%)}}
.slide-frame.tr-wipe:not(.active){{clip-path:inset(0 100% 0 0)}}
.slide-frame.tr-split:not(.active){{clip-path:inset(0 50% 0 50%)}}
.slide-frame.tr-circle:not(.active),.slide-frame.tr-zoom:not(.active){{transform:scale(.82)}}
.slide-frame.tr-flip3d:not(.active),.slide-frame.tr-cube3d:not(.active),.slide-frame.tr-box3d:not(.active){{transform:rotateY(-88deg)}}
.slide-frame.tr-doors3d:not(.active),.slide-frame.tr-curtains:not(.active){{transform:scaleX(.08)}}
.slide-frame.tr-pagecurl-dbl:not(.active),.slide-frame.tr-pagecurl-sgl:not(.active){{transform:rotate(-4deg) translateX(40%)}}
body.grid-mode .slide-frame{{position:relative;inset:auto;opacity:1;pointer-events:auto;transform:none;clip-path:none;aspect-ratio:{sw} / {sh};background:#fff;border-radius:6px;overflow:hidden;cursor:pointer;border:2px solid #334155}}
body.grid-mode .slide-frame.active{{border-color:#38bdf8;box-shadow:0 0 0 3px rgba(56,189,248,.35)}}
.slide-frame svg{{width:100%;height:100%;display:block}}
.grid-card-badge{{display:none;position:absolute;left:8px;bottom:8px;background:rgba(15,23,42,.82);color:#f8fafc;font-size:12px;padding:3px 8px;border-radius:4px}}
body.grid-mode .grid-card-badge{{display:block}}
.search-highlights-layer{{position:absolute;inset:0;pointer-events:none}}
.search-hit-box{{position:absolute;border:2px solid #f59e0b;background:rgba(245,158,11,.24);border-radius:3px}}
.media-play-badge{{position:absolute;transform:translate(-50%,-50%);width:44px;height:44px;border-radius:999px;background:rgba(15,23,42,.78);color:#fff;display:flex;align-items:center;justify-content:center;font-size:18px;border:2px solid rgba(255,255,255,.88)}}
.toolbar{{margin-top:12px;display:flex;flex-wrap:wrap;gap:8px;align-items:center;font-size:13px}}
.toolbar button,.toolbar input{{background:#1e293b;color:#f8fafc;border:1px solid #334155;border-radius:6px;padding:6px 12px}}
.toolbar button{{cursor:pointer}}
.toolbar input{{min-width:170px}}
.notes-box{{margin-top:10px;width:min(96vw,880px);font-size:13px;color:#cbd5e1;background:#1e293b;border:1px solid #334155;border-radius:6px;padding:10px 14px;white-space:pre-wrap;display:none}}
.notes-box.open{{display:block}}
.blank-curtain{{position:fixed;inset:0;z-index:90;display:none}}
.blank-curtain.black{{display:block;background:#000}}
.blank-curtain.white{{display:block;background:#fff}}
</style>
</head>
<body>
<main class="stage-wrap" id="pptx5-stage">
{slides}
</main>
<nav class="toolbar">
<button type="button" id="btn-prev">Prev</button>
<span id="slide-indicator">1 / {total}</span>
<button type="button" id="btn-next">Next</button>
<button type="button" id="btn-grid" style="display:{grid_disp}">Grid (G)</button>
<button type="button" id="btn-notes" style="display:{notes_disp}">Notes (N)</button>
<input type="search" id="search-input" placeholder="Search slides (/)" style="display:{search_disp}">
<span id="search-count"></span>
</nav>
<aside class="notes-box" id="notes-drawer"></aside>
<div class="blank-curtain" id="blank-curtain"></div>
<script>
(function(){{
  var SEARCH_INDEX={search_json};
  var frames=Array.prototype.slice.call(document.querySelectorAll('.slide-frame'));
  var cur=0,curClickStep=0,autoTimer=null;
  var ind=document.getElementById('slide-indicator');
  var drawer=document.getElementById('notes-drawer');
  var curtain=document.getElementById('blank-curtain');
  var sInput=document.getElementById('search-input');
  var sCount=document.getElementById('search-count');
  var params=new URLSearchParams(window.location.search||'');
  if(params.get('mode')==='list')document.body.classList.add('grid-mode');

  function applySmilStep(frameEl,step){{
    var raw=frameEl.getAttribute('data-smil')||'[]';
    var list=[];
    try{{list=JSON.parse(raw);}}catch(_e){{}}
    list.forEach(function(item){{
      var node=frameEl.querySelector('[data-shape-id="'+item.spid+'"]');
      if(!node)return;
      if(item.op==='appear'){{
        node.style.opacity=(step>=item.step)?'1':'0';
      }}else if(item.op==='disappear'){{
        node.style.opacity=(step>=item.step)?'0':'1';
      }}
    }});
  }}

  function show(i,resetStep){{
    if(!frames.length)return;
    cur=Math.max(0,Math.min(frames.length-1,i));
    var maxSteps=parseInt(frames[cur].getAttribute('data-anim-steps')||'0',10)||0;
    if(resetStep)curClickStep=0;
    frames.forEach(function(el,idx){{
      var dur=el.getAttribute('data-duration-ms')||'380';
      el.style.transitionDuration=dur+'ms';
      if(idx===cur)el.classList.add('active');else el.classList.remove('active');
    }});
    applySmilStep(frames[cur],curClickStep);
    var sec=frames[cur].getAttribute('data-section')||'';
    ind.textContent=(cur+1)+' / '+frames.length+(maxSteps>0?' ['+curClickStep+'/'+maxSteps+']':'')+(sec?' · '+sec:'');
    drawer.textContent=frames[cur].getAttribute('data-notes')||'';
    if(window.history&&window.history.replaceState)window.history.replaceState(null,'','#slide-'+(cur+1));
    if(autoTimer)clearTimeout(autoTimer);
    var adv=parseInt(frames[cur].getAttribute('data-auto-advance-ms')||'0',10)||0;
    if(adv>0&&!document.body.classList.contains('grid-mode')){{
      autoTimer=setTimeout(function(){{advanceForward();}},adv);
    }}
  }}

  function advanceForward(){{
    if(!frames.length)return;
    var maxSteps=parseInt(frames[cur].getAttribute('data-anim-steps')||'0',10)||0;
    if(curClickStep<maxSteps){{
      curClickStep+=1;
      applySmilStep(frames[cur],curClickStep);
      show(cur,false);
    }}else if(cur+1<frames.length){{
      show(cur+1,true);
    }}
  }}

  function stepBackward(){{
    if(curClickStep>0){{
      curClickStep-=1;
      applySmilStep(frames[cur],curClickStep);
      show(cur,false);
    }}else{{
      show(cur-1,true);
    }}
  }}

  function runSearch(q){{
    frames.forEach(function(f){{
      var layer=f.querySelector('.search-highlights-layer');
      if(layer)layer.innerHTML='';
    }});
    var needle=(q||'').trim().toLowerCase();
    if(!needle){{sCount.textContent='';return;}}
    var hits=SEARCH_INDEX.filter(function(e){{return e.text.toLowerCase().indexOf(needle)!==-1;}});
    sCount.textContent=hits.length+' hit(s)';
    hits.forEach(function(h){{
      var f=frames[h.vSlide];
      if(!f)return;
      var layer=f.querySelector('.search-highlights-layer');
      if(!layer)return;
      var div=document.createElement('div');
      div.className='search-hit-box';
      div.style.left=h.box[0]+'%';
      div.style.top=h.box[1]+'%';
      div.style.width=h.box[2]+'%';
      div.style.height=h.box[3]+'%';
      layer.appendChild(div);
    }});
    if(hits.length>0)show(hits[0].vSlide,true);
  }}

  frames.forEach(function(f,idx){{
    f.addEventListener('click',function(){{
      if(document.body.classList.contains('grid-mode')){{
        document.body.classList.remove('grid-mode');
        show(idx,true);
      }}
    }});
  }});

  document.getElementById('btn-prev').addEventListener('click',stepBackward);
  document.getElementById('btn-next').addEventListener('click',advanceForward);
  document.getElementById('btn-grid').addEventListener('click',function(){{document.body.classList.toggle('grid-mode');}});
  document.getElementById('btn-notes').addEventListener('click',function(){{drawer.classList.toggle('open');}});
  sInput.addEventListener('input',function(){{runSearch(sInput.value);}});
  curtain.addEventListener('click',function(){{curtain.className='blank-curtain';}});

  window.addEventListener('keydown',function(e){{
    if(document.activeElement===sInput){{if(e.key==='Escape')sInput.blur();return;}}
    if(e.key==='ArrowRight'||e.key===' '||e.key==='PageDown'){{e.preventDefault();advanceForward();}}
    else if(e.key==='ArrowLeft'||e.key==='PageUp'){{e.preventDefault();stepBackward();}}
    else if(e.key==='Home')show(0,true);
    else if(e.key==='End')show(frames.length-1,true);
    else if(e.key==='g'||e.key==='G')document.body.classList.toggle('grid-mode');
    else if(e.key==='n'||e.key==='N')drawer.classList.toggle('open');
    else if(e.key==='b'||e.key==='B')curtain.className=(curtain.classList.contains('black')?'blank-curtain':'blank-curtain black');
    else if(e.key==='w'||e.key==='W')curtain.className=(curtain.classList.contains('white')?'blank-curtain':'blank-curtain white');
    else if(e.key==='/'){{e.preventDefault();sInput.focus();}}
    else if(e.key==='Escape'){{curtain.className='blank-curtain';document.body.classList.remove('grid-mode');}}
  }});

  var initSlide=0;
  var hashMatch=(window.location.hash||'').match(/^#slide-(\d+)$/);
  if(hashMatch)initSlide=Math.max(0,parseInt(hashMatch[1],10)-1);
  show(initSlide,true);
}})();
</script>
</body>
</html>"#,
            title = html_esc(&title),
            aspect = aspect,
            sw = sw.0.max(1),
            sh = sh.0.max(1),
            slides = slides_markup,
            total = total_visible,
            grid_disp = if opts.enable_grid_overview {
                "inline-block"
            } else {
                "none"
            },
            notes_disp = if opts.enable_notes_drawer {
                "inline-block"
            } else {
                "none"
            },
            search_disp = if opts.enable_search_bar {
                "inline-block"
            } else {
                "none"
            },
            search_json = search_index_json,
        );
        Ok(html)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::odp_exporter::OdpExportOptions;
    use crate::{
        Emu, PresetId, RgbColor, SlideTransition52Spec, TransitionDir, TransitionPreset52,
    };
    use pptx5_opc::{ArchiveLimits, OpcPackage};

    #[test]
    fn odp_vector_table_notes_exporter_html_player_and_presentation_text_search_roundtrip() {
        let mut sess = PresentationSession::new_widescreen_16x9().expect("new session");
        let star_id = sess
            .add_preset_shape(
                0,
                PresetId::from_name_or_rect("star5"),
                Emu(914_400),
                Emu(914_400),
                Emu(2_286_000),
                Emu(1_828_800),
                Some(RgbColor {
                    r: 0x25,
                    g: 0x63,
                    b: 0xEB,
                }),
                Some("HyperScale Engine 2026"),
            )
            .expect("star shape");
        assert!(star_id > 0);
        sess.set_notes_slide_text(0, "Confidential speaker cue: emphasize subpixel precision")
            .expect("notes");
        sess.set_slide_transition_52(
            0,
            &SlideTransition52Spec {
                preset: TransitionPreset52::Flip,
                direction: TransitionDir::Right,
                spokes: 4,
                duration_ms: 650,
                advance_on_click: true,
                advance_after_ms: Some(5000),
                sound: None,
            },
            None,
        )
        .expect("set flip");

        let hits = sess
            .search_presentation_text("HyperScale", TextSearchOptions::default())
            .expect("search body");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].shape_id, star_id);

        let note_hits = sess
            .search_presentation_text("subpixel", TextSearchOptions::default())
            .expect("search notes");
        assert_eq!(note_hits.len(), 1);

        let odp_bytes = sess
            .export_odp_with_options(OdpExportOptions::default())
            .expect("export odp");
        let odp_pkg =
            OpcPackage::from_bytes(&odp_bytes, ArchiveLimits::default()).expect("open odp");
        let content_xml = odp_pkg.get_part_str("content.xml").expect("content.xml");
        assert!(content_xml.contains("<draw:path "));
        assert!(content_xml.contains("HyperScale Engine 2026"));
        assert!(content_xml.contains("<presentation:notes>"));

        let html = sess.export_standalone_html_player().expect("export html");
        assert!(html.contains("tr-flip3d"));
        assert!(html.contains("SEARCH_INDEX="));
        assert!(html.contains("HyperScale Engine 2026"));
        assert!(html.contains("grid-mode"));
    }
}
