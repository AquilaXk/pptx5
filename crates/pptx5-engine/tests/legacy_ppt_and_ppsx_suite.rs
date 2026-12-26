//! Round-trip, interoperability, and Fail-Closed adversarial tests for `.ppsx` open/save
//! and legacy binary `.ppt` (MS-PPT + MS-CFB v3) read/write.

use pptx5_engine::{
    is_legacy_ppt_bytes, ArchiveLimits, CfbContainer, Emu, PresentationBuilder,
    PresentationSession, PresetId, RgbColor, SlideTransition52Spec, TransitionDir,
    TransitionPreset52,
};

#[test]
fn ppsx_save_and_open_roundtrip_preserves_slideshow_content_type() {
    let bytes = PresentationBuilder::new_widescreen()
        .expect("widescreen")
        .slide(|s| {
            s.title("Show Mode Slide")?;
            Ok(())
        })
        .expect("slide")
        .to_pptx_bytes()
        .expect("pptx");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open pptx");
    assert!(!sess.is_slideshow_package());

    let ppsx_bytes = sess.export_ppsx().expect("export_ppsx");
    let show = PresentationSession::open(&ppsx_bytes, ArchiveLimits::default()).expect("open ppsx");
    assert!(show.is_slideshow_package());
    assert_eq!(show.slide_count(), 1);
    let resolved = show.resolve_slide(0).expect("resolve");
    let all_text: String = resolved
        .nodes
        .iter()
        .filter_map(|n| n.text_layout.as_ref())
        .flat_map(|tl| tl.svg_spans.iter())
        .map(|s| s.text.as_str())
        .collect();
    assert!(all_text.contains("Show Mode Slide"), "got {all_text:?}");

    // Original session package must stay untouched as normal .pptx.
    assert!(!sess.is_slideshow_package());
}

#[test]
fn legacy_ppt_roundtrip_preserves_slides_unicode_notes_and_transitions() {
    let mut sess = PresentationSession::new_widescreen_16x9().expect("deck");
    sess.add_preset_shape(
        0,
        PresetId::RECT,
        Emu(457_200),
        Emu(457_200),
        Emu(9_000_000),
        Emu(900_000),
        None,
        Some("Quarterly Review — 분기 보고"),
    )
    .expect("title");
    sess.add_preset_shape(
        0,
        PresetId::RECT,
        Emu(457_200),
        Emu(1_800_000),
        Emu(9_000_000),
        Emu(3_000_000),
        None,
        Some("Revenue +24%\nMargin improved"),
    )
    .expect("body");
    sess.set_notes_slide_text(0, "Speaker note for slide 1 — 발표 메모")
        .expect("notes 0");
    let tr = SlideTransition52Spec {
        preset: TransitionPreset52::Push,
        direction: TransitionDir::Right,
        spokes: 4,
        duration_ms: 400,
        advance_on_click: true,
        advance_after_ms: Some(5000),
        sound: None,
    };
    sess.set_slide_transition_52(0, &tr, None).expect("tr 0");

    let s1 = sess.add_slide(1).expect("slide 2");
    sess.add_preset_shape(
        s1,
        PresetId::RECT,
        Emu(457_200),
        Emu(457_200),
        Emu(8_000_000),
        Emu(900_000),
        Some(RgbColor {
            r: 37,
            g: 99,
            b: 235,
        }),
        Some("Second Slide Heading"),
    )
    .expect("slide 2 title");
    sess.set_notes_slide_text(s1, "Second slide notes")
        .expect("notes 1");

    let ppt_bytes = sess.export_ppt().expect("export_ppt");
    assert!(is_legacy_ppt_bytes(&ppt_bytes));

    let reopened = PresentationSession::open_ppt(&ppt_bytes).expect("open_ppt");
    assert_eq!(reopened.slide_count(), 2);

    let (w, h) = reopened.slide_dimensions();
    assert!((w.0 - 12_192_000).abs() < 20_000, "width={}", w.0);
    assert!((h.0 - 6_858_000).abs() < 20_000, "height={}", h.0);

    let slide0_text: String = reopened
        .resolve_slide(0)
        .expect("resolve 0")
        .nodes
        .iter()
        .filter_map(|n| n.text_layout.as_ref())
        .flat_map(|tl| tl.svg_spans.iter())
        .map(|s| s.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(slide0_text.contains("Quarterly Review"), "{slide0_text}");
    assert!(slide0_text.contains("분기 보고"), "{slide0_text}");
    assert!(slide0_text.contains("Revenue +24%"), "{slide0_text}");
    assert!(slide0_text.contains("Margin improved"), "{slide0_text}");
    assert_eq!(
        reopened.notes_slide_text(0).as_deref(),
        Some("Speaker note for slide 1 — 발표 메모")
    );

    let tr0 = reopened.slide_transition_52(0).expect("tr0");
    assert_eq!(tr0.preset, TransitionPreset52::Push);
    assert_eq!(tr0.direction, TransitionDir::Right);
    assert_eq!(tr0.advance_after_ms, Some(5000));

    let slide1_text: String = reopened
        .resolve_slide(1)
        .expect("resolve 1")
        .nodes
        .iter()
        .filter_map(|n| n.text_layout.as_ref())
        .flat_map(|tl| tl.svg_spans.iter())
        .map(|s| s.text.as_str())
        .collect();
    assert!(
        slide1_text.contains("Second Slide Heading"),
        "{slide1_text}"
    );
    assert_eq!(
        reopened.notes_slide_text(1).as_deref(),
        Some("Second slide notes")
    );

    // Must render and export to PPTX cleanly after lowering from .ppt.
    let png = reopened.render_slide_png(0, 72.0).expect("render");
    assert!(png.starts_with(b"\x89PNG"));
    let as_pptx = reopened.export_pptx().expect("to pptx");
    let reopened_pptx =
        PresentationSession::open(&as_pptx, ArchiveLimits::default()).expect("reopen pptx");
    assert_eq!(reopened_pptx.slide_count(), 2);
}

#[test]
fn legacy_ppt_adversarial_inputs_fail_closed() {
    // 1. Empty & garbage
    assert!(PresentationSession::open_ppt(&[]).is_err());
    assert!(PresentationSession::open_ppt(b"not-an-ole2-file").is_err());

    // 2. Encrypted CurrentUserAtom token (0xF3D1C4DF) rejected Fail-Closed
    let mut enc_cu = Vec::new();
    enc_cu.extend_from_slice(&0u16.to_le_bytes());
    enc_cu.extend_from_slice(&0x0FF6u16.to_le_bytes());
    enc_cu.extend_from_slice(&20u32.to_le_bytes());
    enc_cu.extend_from_slice(&20u32.to_le_bytes());
    enc_cu.extend_from_slice(&0xF3D1_C4DFu32.to_le_bytes()); // encrypted magic
    enc_cu.extend_from_slice(&[0u8; 12]);
    let stream_name = ["Power", "Point Document"].concat();
    let enc_cfb = CfbContainer::write_streams(&[
        ("Current User", &enc_cu),
        (stream_name.as_str(), &[0u8; 32]),
    ])
    .expect("cfb");
    assert!(PresentationSession::open_ppt(&enc_cfb).is_err());

    // 3. Truncated MS-PPT record length beyond stream bounds
    let mut bad_rec = Vec::new();
    bad_rec.extend_from_slice(&0x000Fu16.to_le_bytes());
    bad_rec.extend_from_slice(&0x03E8u16.to_le_bytes()); // RT_DOCUMENT
    bad_rec.extend_from_slice(&0x7FFF_FFFFu32.to_le_bytes()); // bogus length
    let trunc_cfb = CfbContainer::write_streams(&[(stream_name.as_str(), &bad_rec)]).expect("cfb");
    assert!(PresentationSession::open_ppt(&trunc_cfb).is_err());

    // 4. Deeply nested container exceeding MAX_PPT_DEPTH fails closed
    let mut nested = Vec::new();
    let depth = 40usize;
    for i in 0..depth {
        let rem_len = ((depth - 1 - i) * 8) as u32;
        nested.extend_from_slice(&0x000Fu16.to_le_bytes());
        nested.extend_from_slice(&0x03EEu16.to_le_bytes()); // RT_SLIDE
        nested.extend_from_slice(&rem_len.to_le_bytes());
    }
    let deep_cfb = CfbContainer::write_streams(&[(stream_name.as_str(), &nested)]).expect("cfb");
    assert!(PresentationSession::open_ppt(&deep_cfb).is_err());
}
