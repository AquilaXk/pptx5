//! Tests for `.thmx` theme package reading, writing, application to `PresentationSession`,
//! undo/redo, real corpus theme extraction, and Fail-Closed adversarial bounds.

use pptx5_engine::{
    read_thmx_bytes, write_thmx_bytes, ArchiveLimits, CustomThemePaletteSpec, EngineError,
    OpcError, OpcPackage, PresentationSession, RgbColor, MAX_THMX_BYTES,
};

fn build_custom_thmx(accent1_hex: &str, name: &str) -> Vec<u8> {
    let mut sess = PresentationSession::new_widescreen_16x9().expect("deck");
    let r = u8::from_str_radix(&accent1_hex[0..2], 16).expect("r");
    let g = u8::from_str_radix(&accent1_hex[2..4], 16).expect("g");
    let b = u8::from_str_radix(&accent1_hex[4..6], 16).expect("b");
    let mut spec = CustomThemePaletteSpec {
        name: name.to_string(),
        ..CustomThemePaletteSpec::default()
    };
    spec.accent1 = RgbColor { r, g, b };
    spec.major_latin_font = "Georgia".to_string();
    spec.minor_latin_font = "Verdana".to_string();
    sess.set_master_theme_palette(0, &spec)
        .expect("set_master_theme_palette");
    sess.export_thmx_bytes(0).expect("export_thmx_bytes")
}

#[test]
fn thmx_roundtrip_and_apply_with_undo_redo() {
    let thmx_bytes = build_custom_thmx("CC2244", "CrimsonBrand");
    let parsed = read_thmx_bytes(&thmx_bytes).expect("read_thmx_bytes");
    assert_eq!(parsed.name, "CrimsonBrand");
    assert_eq!(
        parsed.colors_12[4],
        RgbColor {
            r: 0xCC,
            g: 0x22,
            b: 0x44
        }
    );
    assert_eq!(parsed.major_latin_font, "Georgia");
    assert_eq!(parsed.minor_latin_font, "Verdana");

    // Re-serialize and re-parse deterministically.
    let rewritten = write_thmx_bytes(&parsed).expect("write_thmx_bytes");
    let parsed2 = read_thmx_bytes(&rewritten).expect("read rewritten");
    assert_eq!(parsed2.colors_12, parsed.colors_12);
    assert_eq!(parsed2.name, parsed.name);

    // Apply to a fresh presentation and verify persistence, renderability, and undo/redo.
    let mut sess = PresentationSession::new_widescreen_16x9().expect("deck");
    let before_thmx = read_thmx_bytes(&sess.export_thmx_bytes(0).expect("before")).expect("parse");
    assert_ne!(before_thmx.colors_12[4], parsed.colors_12[4]);

    let applied = sess.apply_thmx_bytes(0, &thmx_bytes).expect("apply_thmx");
    assert_eq!(applied.name, "CrimsonBrand");

    let saved = sess.export_pptx().expect("save");
    let reopened = PresentationSession::open(&saved, ArchiveLimits::default()).expect("reopen");
    let reopened_theme =
        read_thmx_bytes(&reopened.export_thmx_bytes(0).expect("export theme")).expect("parse");
    assert_eq!(reopened_theme.colors_12[4], parsed.colors_12[4]);
    assert_eq!(reopened_theme.major_latin_font, "Georgia");

    assert!(sess.undo());
    let undone_theme =
        read_thmx_bytes(&sess.export_thmx_bytes(0).expect("undone")).expect("parse undone");
    assert_eq!(undone_theme.colors_12[4], before_thmx.colors_12[4]);

    assert!(sess.redo());
    let redone_theme =
        read_thmx_bytes(&sess.export_thmx_bytes(0).expect("redone")).expect("parse redone");
    assert_eq!(redone_theme.colors_12[4], parsed.colors_12[4]);
}

#[test]
fn thmx_extract_and_apply_from_real_corpus_deck() {
    let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/upstream_samples/python-pptx/shp-shapes.pptx");
    let bytes = std::fs::read(&fixture).expect("read corpus fixture");
    let src = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open fixture");
    let thmx = src.export_thmx_bytes(0).expect("export corpus theme");
    let parsed = read_thmx_bytes(&thmx).expect("read corpus theme");
    assert!(!parsed.major_latin_font.is_empty());

    let mut dst = PresentationSession::new_widescreen_16x9().expect("dst");
    dst.apply_thmx_bytes(0, &thmx).expect("apply corpus theme");
    let png = dst.render_slide_png(0, 72.0).expect("render after theme");
    assert!(png.starts_with(b"\x89PNG"));
}

#[test]
fn thmx_adversarial_inputs_fail_closed() {
    // 1. Empty payload
    assert!(read_thmx_bytes(&[]).is_err());

    // 2. Oversized container (> MAX_THMX_BYTES)
    let huge = vec![0u8; MAX_THMX_BYTES + 1];
    assert!(matches!(
        read_thmx_bytes(&huge),
        Err(EngineError::Opc(OpcError::LimitExceeded(_)))
    ));

    // 3. DTD / XXE inside theme1.xml
    let mut pkg = OpcPackage::new_empty();
    pkg.set_part(
        "theme/theme/theme1.xml",
        b"<?xml version=\"1.0\"?><!DOCTYPE a [<!ENTITY x \"boom\">]><a:theme/>".to_vec(),
    );
    let dtd_zip = pkg.to_bytes().expect("zip");
    assert!(read_thmx_bytes(&dtd_zip).is_err());

    // 4. Incomplete color scheme (missing required slots)
    let mut incomplete = OpcPackage::new_empty();
    incomplete.set_part(
        "theme/theme/theme1.xml",
        br#"<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="Bad">
          <a:themeElements><a:clrScheme name="Bad"><a:dk1><a:srgbClr val="000000"/></a:dk1></a:clrScheme></a:themeElements>
        </a:theme>"#.to_vec(),
    );
    assert!(read_thmx_bytes(&incomplete.to_bytes().expect("zip")).is_err());

    // 5. External UNC relationship inside .thmx must be rejected
    let mut evil = OpcPackage::new_empty();
    evil.set_part(
        "_rels/.rels",
        br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
          <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="\\attacker\share\t.xml" TargetMode="External"/>
        </Relationships>"#.to_vec(),
    );
    evil.set_part("theme/theme/theme1.xml", b"<a:theme/>".to_vec());
    assert!(matches!(
        read_thmx_bytes(&evil.to_bytes().expect("zip")),
        Err(EngineError::Opc(OpcError::UnsafeExternalRelationship(_)))
    ));
}
