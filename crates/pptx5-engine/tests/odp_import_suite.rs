//! Round-trip, rich ODF 1.2 feature, and Fail-Closed adversarial tests for `.odp` import.

use pptx5_engine::{
    build_sample_presentation, encode_png_rgba, is_odp_bytes, ArchiveLimits, EngineError, OpcError,
    OpcPackage, PackedRgba, PresentationSession, TransitionPreset52,
};

fn build_rich_odp_bytes() -> Vec<u8> {
    let mut pkg = OpcPackage::new_empty();
    pkg.set_part_stored(
        "mimetype",
        b"application/vnd.oasis.opendocument.presentation".to_vec(),
    );
    let png = encode_png_rgba(4, 4, &[PackedRgba::new(16, 185, 129, 255); 16]).expect("png");
    pkg.set_part("Pictures/logo.png", png);

    let meta = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-meta xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0" office:version="1.2">
  <office:meta><dc:title>ODP Rich Deck</dc:title><dc:creator>QA</dc:creator></office:meta>
</office:document-meta>"#;
    pkg.set_part("meta.xml", meta.as_bytes().to_vec());

    let styles = r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document-styles xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" office:version="1.2">
  <office:styles>
    <draw:gradient draw:name="SkyGrad" draw:style="linear" draw:start-color="#1E3A8A" draw:end-color="#3B82F6" draw:angle="900"/>
    <style:style style:name="BaseText" style:family="text">
      <style:text-properties fo:font-size="18pt" fo:color="#111827"/>
    </style:style>
  </office:styles>
  <office:automatic-styles>
    <style:page-layout style:name="PM1">
      <style:page-layout-properties fo:page-width="33.8667cm" fo:page-height="19.05cm"/>
    </style:page-layout>
    <style:style style:name="MasterBg" style:family="drawing-page">
      <style:drawing-page-properties draw:fill="solid" draw:fill-color="#F8FAFC"/>
    </style:style>
  </office:automatic-styles>
  <office:master-styles>
    <style:master-page style:name="Default" style:page-layout-name="PM1" draw:style-name="MasterBg"/>
  </office:master-styles>
</office:document-styles>"##;
    pkg.set_part("styles.xml", styles.as_bytes().to_vec());

    let content = r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document-content
  xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
  xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
  xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
  xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
  xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"
  xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0"
  xmlns:smil="urn:oasis:names:tc:opendocument:xmlns:smil-compatible:1.0"
  xmlns:anim="urn:oasis:names:tc:opendocument:xmlns:animation:1.0"
  xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0"
  xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
  xmlns:xlink="http://www.w3.org/1999/xlink"
  office:version="1.2">
  <office:automatic-styles>
    <style:style style:name="dp1" style:family="drawing-page">
      <style:drawing-page-properties draw:fill="gradient" draw:fill-gradient-name="SkyGrad" smil:type="pushWipe" smil:subtype="fromRight" presentation:transition-speed="fast"/>
    </style:style>
    <style:style style:name="grCard" style:family="graphic">
      <style:graphic-properties draw:fill="solid" draw:fill-color="#FFFFFF" draw:stroke="solid" svg:stroke-color="#2563EB" svg:stroke-width="0.05cm"/>
    </style:style>
    <style:style style:name="BoldAccent" style:family="text" style:parent-style-name="BaseText">
      <style:text-properties fo:font-weight="bold" fo:color="#DC2626"/>
    </style:style>
    <style:style style:name="CenterP" style:family="paragraph">
      <style:paragraph-properties fo:text-align="center"/>
    </style:style>
    <style:style style:name="tcHdr" style:family="table-cell">
      <style:table-cell-properties fo:background-color="#DBEAFE"/>
    </style:style>
  </office:automatic-styles>
  <office:body>
    <office:presentation>
      <draw:page draw:name="Intro" draw:style-name="dp1" draw:master-page-name="Default">
        <draw:frame draw:id="idTitle" draw:name="TitleBox" draw:style-name="grCard" svg:x="2cm" svg:y="1cm" svg:width="20cm" svg:height="3cm">
          <draw:text-box>
            <text:p text:style-name="CenterP"><text:span text:style-name="BoldAccent">Hello ODP World</text:span></text:p>
            <text:list><text:list-item><text:p>Bullet item one</text:p></text:list-item></text:list>
          </draw:text-box>
        </draw:frame>
        <draw:g draw:transform="translate(1cm, 0.5cm)">
          <draw:custom-shape draw:name="PresetStar" draw:style-name="grCard" svg:x="2cm" svg:y="5cm" svg:width="4cm" svg:height="4cm">
            <text:p>Star5</text:p>
            <draw:enhanced-geometry draw:type="star5" svg:viewBox="0 0 21600 21600"/>
          </draw:custom-shape>
          <draw:custom-shape draw:name="CustomEqShape" draw:style-name="grCard" svg:x="8cm" svg:y="5cm" svg:width="5cm" svg:height="4cm">
            <text:p>EnhancedGeom</text:p>
            <draw:enhanced-geometry draw:type="non-primitive" svg:viewBox="0 0 21600 21600" draw:modifiers="5400" draw:enhanced-path="M ?f0 0 L 21600 0 L 21600 21600 L 0 21600 Z">
              <draw:equation draw:name="f0" draw:formula="$0"/>
            </draw:enhanced-geometry>
          </draw:custom-shape>
        </draw:g>
        <draw:frame draw:name="LogoImg" svg:x="24cm" svg:y="1cm" svg:width="4cm" svg:height="4cm">
          <draw:image xlink:href="Pictures/logo.png"/>
        </draw:frame>
        <draw:frame draw:name="MetricsTbl" svg:x="2cm" svg:y="10.5cm" svg:width="16cm" svg:height="5cm">
          <table:table table:name="Tbl1">
            <table:table-column/>
            <table:table-column/>
            <table:table-row>
              <table:table-cell table:style-name="tcHdr" table:number-columns-spanned="2"><text:p>Merged Header</text:p></table:table-cell>
              <table:covered-table-cell/>
            </table:table-row>
            <table:table-row>
              <table:table-cell><text:p>Alpha</text:p></table:table-cell>
              <table:table-cell><text:p>99.5</text:p></table:table-cell>
            </table:table-row>
          </table:table>
        </draw:frame>
        <presentation:notes>
          <draw:frame svg:x="2cm" svg:y="14cm" svg:width="16cm" svg:height="8cm">
            <draw:text-box><text:p>ODP presenter notes</text:p></draw:text-box>
          </draw:frame>
        </presentation:notes>
        <anim:par presentation:node-type="timing-root">
          <anim:seq presentation:node-type="main-sequence">
            <anim:set smil:targetElement="idTitle" smil:dur="0.5s" smil:to="visible"/>
          </anim:seq>
        </anim:par>
      </draw:page>
      <draw:page draw:name="Summary" draw:master-page-name="Default">
        <draw:rect draw:name="SummaryRect" draw:style-name="grCard" svg:x="2cm" svg:y="2cm" svg:width="18cm" svg:height="4cm">
          <text:p>Closing Summary</text:p>
        </draw:rect>
      </draw:page>
      <presentation:settings>
        <presentation:show presentation:name="Opening" presentation:pages="Intro"/>
        <presentation:show presentation:name="WrapUp" presentation:pages="Summary"/>
      </presentation:settings>
    </office:presentation>
  </office:body>
</office:document-content>"##;
    pkg.set_part("content.xml", content.as_bytes().to_vec());
    pkg.to_bytes().expect("odp zip")
}

#[test]
fn odp_export_then_import_roundtrips_sample_deck() {
    let sample = build_sample_presentation().expect("sample");
    let odp_bytes = sample.export_odp_bytes().expect("export_odp_bytes");
    assert!(is_odp_bytes(&odp_bytes));

    let imported =
        PresentationSession::open_odp(&odp_bytes, ArchiveLimits::default()).expect("open_odp");
    assert_eq!(imported.slide_count(), sample.slide_count());
    let (w, h) = imported.slide_dimensions();
    assert!((w.0 - 12_192_000).abs() < 10_000, "w={}", w.0);
    assert!((h.0 - 6_858_000).abs() < 10_000, "h={}", h.0);

    let s0_text: String = imported
        .resolve_slide(0)
        .expect("resolve 0")
        .nodes
        .iter()
        .filter_map(|n| n.text_layout.as_ref())
        .flat_map(|tl| tl.svg_spans.iter())
        .map(|s| s.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        s0_text.contains("pptx5 Sample Presentation"),
        "s0_text={s0_text:?}"
    );
    let png = imported
        .render_slide_png(0, 72.0)
        .expect("render imported odp");
    assert!(png.starts_with(b"\x89PNG"));
}

#[test]
fn odp_rich_features_custom_shape_tables_images_notes_transitions_animations_sections() {
    let odp_bytes = build_rich_odp_bytes();
    let sess = PresentationSession::open_odp(&odp_bytes, ArchiveLimits::default()).expect("open");
    assert_eq!(sess.slide_count(), 2);
    assert_eq!(sess.core_properties().title, "ODP Rich Deck");
    assert_eq!(
        sess.notes_slide_text(0).as_deref(),
        Some("ODP presenter notes")
    );

    let tr = sess.slide_transition_52(0).expect("transition");
    assert_eq!(tr.preset, TransitionPreset52::Push);
    assert_eq!(tr.duration_ms, 400);

    let sections = sess.list_sections().expect("sections");
    assert_eq!(sections.len(), 2, "{sections:?}");
    assert_eq!(sections[0].name, "Opening");
    assert_eq!(sections[1].name, "WrapUp");

    let resolved = sess.resolve_slide(0).expect("resolve 0");
    assert!(
        resolved.nodes.iter().any(|n| n.preset_name == "star5"),
        "expected star5 preset"
    );
    assert!(
        resolved
            .nodes
            .iter()
            .any(|n| n.name == "CustomEqShape" && n.path_ref.is_some()),
        "expected compiled enhanced-geometry custom path"
    );
    assert!(
        resolved.nodes.iter().any(|n| n.table.is_some()),
        "expected imported table"
    );

    // Verify animations lowered into <p:timing>.
    let slide1_xml = sess
        .package()
        .get_part_str("ppt/slides/slide1.xml")
        .expect("slide1 xml");
    assert!(
        slide1_xml.contains("timing"),
        "expected <p:timing> in slide1"
    );

    let png = sess.render_slide_png(0, 72.0).expect("render rich odp");
    assert!(png.starts_with(b"\x89PNG"));
}

#[test]
fn odp_adversarial_inputs_fail_closed() {
    // 1. Non-presentation mimetype
    let mut wrong_mt = OpcPackage::new_empty();
    wrong_mt.set_part_stored(
        "mimetype",
        b"application/vnd.oasis.opendocument.text".to_vec(),
    );
    wrong_mt.set_part("content.xml", b"<office:document-content/>".to_vec());
    assert!(PresentationSession::open_odp(
        &wrong_mt.to_bytes().expect("zip"),
        ArchiveLimits::default()
    )
    .is_err());

    // 2. DTD / XXE inside content.xml
    let mut dtd = OpcPackage::new_empty();
    dtd.set_part(
        "content.xml",
        b"<?xml version=\"1.0\"?><!DOCTYPE x [<!ENTITY a \"b\">]><office:document-content/>"
            .to_vec(),
    );
    assert!(
        PresentationSession::open_odp(&dtd.to_bytes().expect("zip"), ArchiveLimits::default())
            .is_err()
    );

    // 3. External file:// image xlink:href rejected Fail-Closed
    let mut ext_img = OpcPackage::new_empty();
    ext_img.set_part(
        "content.xml",
        br#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:xlink="http://www.w3.org/1999/xlink">
          <office:body><office:presentation><draw:page draw:name="P1">
            <draw:frame><draw:image xlink:href="file:///etc/passwd"/></draw:frame>
          </draw:page></office:presentation></office:body>
        </office:document-content>"#.to_vec(),
    );
    assert!(matches!(
        PresentationSession::open_odp(&ext_img.to_bytes().expect("zip"), ArchiveLimits::default()),
        Err(EngineError::Opc(OpcError::UnsafeExternalRelationship(_)))
    ));

    // 4. Deeply nested draw:g exceeding MAX_ODP_GROUP_DEPTH fails closed
    let mut deep_xml = String::from(
        r#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"><office:body><office:presentation><draw:page draw:name="P1">"#,
    );
    for _ in 0..40 {
        deep_xml.push_str("<draw:g>");
    }
    for _ in 0..40 {
        deep_xml.push_str("</draw:g>");
    }
    deep_xml.push_str("</draw:page></office:presentation></office:body></office:document-content>");
    let mut deep = OpcPackage::new_empty();
    deep.set_part("content.xml", deep_xml.into_bytes());
    assert!(matches!(
        PresentationSession::open_odp(&deep.to_bytes().expect("zip"), ArchiveLimits::default()),
        Err(EngineError::Opc(OpcError::LimitExceeded(_)))
    ));
}
