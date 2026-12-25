use pptx5_engine::{
    AnimPresetClass, ArchiveLimits, Emu, PackedRgba, PresentationSession, PresetId, RgbColor,
    TransitionKind,
};
use pptx5_xml::{parse_xml, serialize_xml};

#[test]
fn pr7_swar_dual_pixel_span_blend_is_bit_identical_to_scalar() {
    let src = PackedRgba::new(59, 130, 246, 137);
    let initial: Vec<PackedRgba> = (0..37)
        .map(|i| {
            let a = if i % 7 == 0 { 180 } else { 255 };
            PackedRgba::new(
                ((i * 43) & 0xFF) as u8,
                ((i * 97 + 19) & 0xFF) as u8,
                ((i * 151 + 7) & 0xFF) as u8,
                a,
            )
        })
        .collect();
    let expected: Vec<PackedRgba> = initial
        .iter()
        .map(|&d| PackedRgba::blend_over(src, d))
        .collect();
    let mut actual = initial;
    PackedRgba::blend_over_solid_span_swar(src, &mut actual);
    assert_eq!(actual, expected);
}

#[test]
fn pr7_smil_timing_seek_and_transitions_on_upstream_animation_deck() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx")
        .expect("read animation.pptx");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    assert_eq!(sess.slide_count(), 54);

    let tl0 = sess.parse_slide_timing(0).expect("timing slide 0");
    assert!(tl0.total_clicks >= 1);
    assert!(tl0
        .effects
        .iter()
        .any(|e| e.class == AnimPresetClass::Entrance));

    let f_pre = sess
        .seek_animation_raster(0, 0, 0, 48.0)
        .expect("seek step 0");
    let f_done = sess
        .seek_animation_raster(0, tl0.total_clicks, 5_000, 48.0)
        .expect("seek final");
    assert_ne!(f_pre.pixels, f_done.pixels);

    let mut non_none_transitions = 0usize;
    for idx in 0..sess.slide_count() {
        let tr = sess.parse_slide_transition(idx).expect("parse transition");
        if tr.kind != TransitionKind::None {
            non_none_transitions += 1;
        }
    }
    assert!(non_none_transitions >= 45);

    let mid_push = sess
        .preview_transition_raster(5, 6, 0.5, 48.0)
        .expect("preview push transition");
    assert_eq!(mid_push.width, 640);
    assert_eq!(mid_push.height, 360);
}

#[test]
fn pr7_morph_transition_interpolates_bang_bang_matched_shape_to_midpoint() {
    let mut sess = PresentationSession::new_widescreen_16x9().expect("new 16x9");
    let s1 = sess.add_slide(0).expect("add slide 2");
    assert_eq!(s1, 1);

    let id0 = sess
        .add_preset_shape(
            0,
            PresetId::RECT,
            Emu(609_600),
            Emu(2_438_400),
            Emu(1_828_800),
            Emu(1_828_800),
            Some(RgbColor {
                r: 220,
                g: 38,
                b: 38,
            }),
            None,
        )
        .expect("shape on slide 0");
    let id1 = sess
        .add_preset_shape(
            1,
            PresetId::RECT,
            Emu(9_753_600),
            Emu(2_438_400),
            Emu(1_828_800),
            Emu(1_828_800),
            Some(RgbColor {
                r: 37,
                g: 99,
                b: 235,
            }),
            None,
        )
        .expect("shape on slide 1");
    let _ = (id0, id1);

    let mut raw_bytes = sess.export_pptx().expect("export");
    let mut pkg = pptx5_engine::OpcPackage::from_bytes(&raw_bytes, ArchiveLimits::default())
        .expect("open pkg");
    for spath in &["ppt/slides/slide1.xml", "ppt/slides/slide2.xml"] {
        let mut doc = parse_xml(pkg.get_part_str(spath).unwrap()).unwrap();
        if let Some(sp) = doc
            .root
            .find_child_mut("cSld")
            .and_then(|c| c.find_child_mut("spTree"))
            .and_then(|st| st.find_child_mut("sp"))
        {
            if let Some(cnv) = sp
                .find_child_mut("nvSpPr")
                .and_then(|nv| nv.find_child_mut("cNvPr"))
            {
                cnv.set_attr("name", "!!MorphHero");
            }
        }
        if *spath == "ppt/slides/slide2.xml" {
            let mc = parse_xml(
                r#"<mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:p159="http://schemas.microsoft.com/office/powerpoint/2015/09/main"><mc:Choice Requires="p159"><p:transition spd="med"><p159:morph option="byObject"/></p:transition></mc:Choice><mc:Fallback><p:transition spd="med"><p:fade/></p:transition></mc:Fallback></mc:AlternateContent>"#,
            )
            .unwrap()
            .root;
            doc.root.children.push(pptx5_xml::XmlNode::Element(mc));
        }
        pkg.set_part(spath, serialize_xml(&doc).into_bytes());
    }
    raw_bytes = pkg.to_bytes().unwrap();

    let morph_sess = PresentationSession::open(&raw_bytes, ArchiveLimits::default()).unwrap();
    let tr = morph_sess.parse_slide_transition(1).unwrap();
    assert_eq!(tr.kind, TransitionKind::Morph);

    let mid = morph_sess
        .preview_transition_raster(0, 1, 0.5, 48.0)
        .expect("morph midpoint");
    let center_px = mid.pixels[(180 * mid.width + 320) as usize];
    assert!(center_px.r() > 90 && center_px.b() > 90);
    let left_origin_px = mid.pixels[(180 * mid.width + 60) as usize];
    assert_eq!(left_origin_px.r(), 255);
    assert_eq!(left_origin_px.g(), 255);
    assert_eq!(left_origin_px.b(), 255);
}

#[test]
fn pr7_standalone_html_player_and_odp_exporter_parity() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx")
        .expect("read objects.pptx");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    assert_eq!(sess.slide_count(), 18);

    let hidden_count = (0..sess.slide_count())
        .filter(|&i| sess.is_slide_hidden(i))
        .count();
    assert_eq!(hidden_count, 1);

    let html = sess
        .export_standalone_html_player()
        .expect("export html player");
    assert!(html.contains("<!DOCTYPE html>"));
    assert_eq!(html.matches("data-slide-index=\"").count(), 17);
    assert!(html.contains("media-play-badge"));

    let odp_bytes = sess.export_odp_bytes().expect("export odp");
    std::fs::write("/tmp/pr7_objects_export.odp", &odp_bytes).expect("write odp");
    let odp_pkg =
        pptx5_engine::OpcPackage::from_bytes(&odp_bytes, ArchiveLimits::default()).unwrap();
    assert_eq!(
        odp_pkg.get_part_str("mimetype").unwrap(),
        "application/vnd.oasis.opendocument.presentation"
    );
    assert!(odp_pkg
        .get_part_str("content.xml")
        .unwrap()
        .contains("<office:presentation>"));
    assert!(odp_pkg.get_part("META-INF/manifest.xml").is_some());
}

#[test]
fn unified_smil_seek_handles_sequences_delays_repeat_autoreverse_and_triggers() {
    let mut sess = PresentationSession::new_widescreen_16x9().expect("new 16x9");
    let shape_a = sess
        .add_preset_shape(
            0,
            PresetId::RECT,
            Emu(1_000_000),
            Emu(1_000_000),
            Emu(1_500_000),
            Emu(1_500_000),
            Some(RgbColor {
                r: 220,
                g: 40,
                b: 40,
            }),
            None,
        )
        .expect("shape a");
    let shape_b = sess
        .add_preset_shape(
            0,
            PresetId::RECT,
            Emu(4_000_000),
            Emu(1_000_000),
            Emu(1_500_000),
            Emu(1_500_000),
            Some(RgbColor {
                r: 40,
                g: 120,
                b: 220,
            }),
            None,
        )
        .expect("shape b");
    let trigger_btn = sess
        .add_preset_shape(
            0,
            PresetId::RECT,
            Emu(7_500_000),
            Emu(1_000_000),
            Emu(1_500_000),
            Emu(1_500_000),
            Some(RgbColor {
                r: 30,
                g: 160,
                b: 80,
            }),
            None,
        )
        .expect("trigger btn");

    // Inject complex SMIL <p:timing> combining:
    // - clickEffect on shape_a (fade in 400ms, delay 100ms)
    // - withEffect concurrent animClr on shape_a (red -> blue over 400ms, autoRev="1")
    // - afterEffect sequential entrance on shape_b (starts after shape_a completes at 500ms!)
    // - interactiveSeq triggered by trigger_btn moving trigger_btn along a motion path with repeatCount="2000"
    let timing_xml = format!(
        r#"<p:timing xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">
  <p:tnLst>
    <p:par>
      <p:cTn id="1" dur="indefinite" restart="never" nodeType="tmRoot">
        <p:childTnLst>
          <p:seq concurrent="1" nextAc="seek">
            <p:cTn id="2" dur="indefinite" nodeType="mainSeq">
              <p:childTnLst>
                <p:par>
                  <p:cTn id="3" fill="hold">
                    <p:childTnLst>
                      <p:par>
                        <p:cTn id="4" fill="hold" nodeType="clickEffect" presetClass="entr">
                          <p:stCondLst><p:cond delay="100"/></p:stCondLst>
                          <p:childTnLst>
                            <p:set>
                              <p:cBhvr>
                                <p:cTn id="5" dur="1" fill="hold"/>
                                <p:tgtEl><p:spTgt spid="{a}"/></p:tgtEl>
                                <p:attrNameLst><p:attrName>style.visibility</p:attrName></p:attrNameLst>
                              </p:cBhvr>
                              <p:to><p:strVal val="visible"/></p:to>
                            </p:set>
                            <p:animEffect transition="in" filter="fade">
                              <p:cBhvr>
                                <p:cTn id="6" dur="400" fill="hold"/>
                                <p:tgtEl><p:spTgt spid="{a}"/></p:tgtEl>
                              </p:cBhvr>
                            </p:animEffect>
                          </p:childTnLst>
                        </p:cTn>
                      </p:par>
                      <p:par>
                        <p:cTn id="7" fill="hold" nodeType="withEffect">
                          <p:stCondLst><p:cond delay="0"/></p:stCondLst>
                          <p:childTnLst>
                            <p:animClr clrSpc="rgb">
                              <p:cBhvr>
                                <p:cTn id="8" dur="400" autoRev="1" fill="hold"/>
                                <p:tgtEl><p:spTgt spid="{a}"/></p:tgtEl>
                                <p:attrNameLst><p:attrName>fillcolor</p:attrName></p:attrNameLst>
                              </p:cBhvr>
                              <p:from><a:srgbClr val="DC2828"/></p:from>
                              <p:to><a:srgbClr val="2828DC"/></p:to>
                            </p:animClr>
                          </p:childTnLst>
                        </p:cTn>
                      </p:par>
                      <p:par>
                        <p:cTn id="9" fill="hold" nodeType="afterEffect" presetClass="entr">
                          <p:stCondLst><p:cond delay="0"/></p:stCondLst>
                          <p:childTnLst>
                            <p:set>
                              <p:cBhvr>
                                <p:cTn id="10" dur="1" fill="hold"/>
                                <p:tgtEl><p:spTgt spid="{b}"/></p:tgtEl>
                                <p:attrNameLst><p:attrName>style.visibility</p:attrName></p:attrNameLst>
                              </p:cBhvr>
                              <p:to><p:strVal val="visible"/></p:to>
                            </p:set>
                            <p:animEffect transition="in" filter="fade">
                              <p:cBhvr>
                                <p:cTn id="11" dur="300" fill="hold"/>
                                <p:tgtEl><p:spTgt spid="{b}"/></p:tgtEl>
                              </p:cBhvr>
                            </p:animEffect>
                          </p:childTnLst>
                        </p:cTn>
                      </p:par>
                    </p:childTnLst>
                  </p:cTn>
                </p:par>
              </p:childTnLst>
            </p:cTn>
          </p:seq>
          <p:seq concurrent="1" nextAc="seek">
            <p:cTn id="20" dur="indefinite" nodeType="interactiveSeq">
              <p:stCondLst>
                <p:cond evt="onClick" delay="0">
                  <p:tgtEl><p:spTgt spid="{t}"/></p:tgtEl>
                </p:cond>
              </p:stCondLst>
              <p:childTnLst>
                <p:par>
                  <p:cTn id="21" fill="hold" nodeType="clickEffect">
                    <p:childTnLst>
                      <p:animMotion path="M 0 0 L 0 0.25">
                        <p:cBhvr>
                          <p:cTn id="22" dur="500" repeatCount="2000" fill="hold"/>
                          <p:tgtEl><p:spTgt spid="{t}"/></p:tgtEl>
                        </p:cBhvr>
                      </p:animMotion>
                    </p:childTnLst>
                  </p:cTn>
                </p:par>
              </p:childTnLst>
            </p:cTn>
          </p:seq>
        </p:childTnLst>
      </p:cTn>
    </p:par>
  </p:tnLst>
</p:timing>"#,
        a = shape_a,
        b = shape_b,
        t = trigger_btn,
    );

    let raw = sess.export_pptx().expect("export");
    let mut pkg =
        pptx5_engine::OpcPackage::from_bytes(&raw, ArchiveLimits::default()).expect("pkg");
    let mut doc = parse_xml(pkg.get_part_str("ppt/slides/slide1.xml").unwrap()).unwrap();
    doc.root.children.push(pptx5_xml::XmlNode::Element(
        parse_xml(&timing_xml).unwrap().root,
    ));
    pkg.set_part("ppt/slides/slide1.xml", serialize_xml(&doc).into_bytes());
    let sess = PresentationSession::open(&pkg.to_bytes().unwrap(), ArchiveLimits::default())
        .expect("reopen");

    assert_eq!(sess.animation_step_count(0).expect("steps"), 1);

    // At click 1, t=50ms (< 100ms delay): both shape_a and shape_b must still be hidden.
    let s_50 = sess
        .evaluate_slide_smil_snapshot(0, 1, 50, None)
        .expect("snap 50");
    assert!(!s_50[&shape_a].visible);
    assert!(!s_50[&shape_b].visible);

    // At click 1, t=300ms: shape_a is mid-fade (opacity ~0.5) & halfway to blue; shape_b still hidden (<500ms).
    let s_300 = sess
        .evaluate_slide_smil_snapshot(0, 1, 300, None)
        .expect("snap 300");
    assert!(s_300[&shape_a].visible);
    assert!((s_300[&shape_a].opacity - 0.5).abs() < 0.05);
    let mid_fill = s_300[&shape_a].fill_color_override.expect("mid color");
    assert!(mid_fill.b > 100 && mid_fill.r > 100);
    assert!(!s_300[&shape_b].visible);

    // At click 1, t=900ms: shape_a finished autoReverse back to red (DC2828); shape_b now visible & fully faded in!
    let s_900 = sess
        .evaluate_slide_smil_snapshot(0, 1, 900, None)
        .expect("snap 900");
    assert!(s_900[&shape_a].visible);
    let end_fill = s_900[&shape_a].fill_color_override.expect("end color");
    assert!(
        end_fill.r > 200 && end_fill.b < 60,
        "autoRev must return to start color: {:?}",
        end_fill
    );
    assert!(s_900[&shape_b].visible);
    assert!((s_900[&shape_b].opacity - 1.0).abs() < 0.01);

    // Raster & SVG seek MUST reflect the unified SMIL runtime evaluation (including interactive trigger!).
    let r_pre = sess
        .seek_animation_raster(0, 1, 50, 48.0)
        .expect("raster 50");
    let r_mid = sess
        .seek_animation_raster(0, 1, 300, 48.0)
        .expect("raster 300");
    let r_end = sess
        .seek_animation_raster(0, 1, 900, 48.0)
        .expect("raster 900");
    assert_ne!(r_pre.pixels, r_mid.pixels);
    assert_ne!(r_mid.pixels, r_end.pixels);

    let svg_pre = sess.seek_animation_svg(0, 1, 50).expect("svg 50");
    let svg_end = sess.seek_animation_svg(0, 1, 900).expect("svg 900");
    assert_ne!(svg_pre, svg_end);

    // Triggered interactiveSeq: at t=250ms (mid 1st cycle) vs t=750ms (mid 2nd cycle of repeatCount=2) vs t=0ms.
    let trig_0 = sess
        .seek_animation_raster_with_trigger(0, 1, 0, Some(trigger_btn), 48.0)
        .expect("trig 0");
    let trig_250 = sess
        .seek_animation_raster_with_trigger(0, 1, 250, Some(trigger_btn), 48.0)
        .expect("trig 250");
    let trig_750 = sess
        .seek_animation_raster_with_trigger(0, 1, 750, Some(trigger_btn), 48.0)
        .expect("trig 750");
    assert_ne!(trig_0.pixels, trig_250.pixels);
    assert_eq!(trig_250.pixels, trig_750.pixels);
}
