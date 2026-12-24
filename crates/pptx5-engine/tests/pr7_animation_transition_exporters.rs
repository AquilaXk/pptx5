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
fn pr7_smil_timing_seek_and_transitions_on_pptx2html_animation_deck() {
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
            doc.root
                .children
                .push(pptx5_xml::XmlNode::Element(mc));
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
