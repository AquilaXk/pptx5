use pptx5_engine::{
    DrawingGuide, Emu, GuideOrientation, PresentationSession, PresetId, RgbColor,
    ShapeTransformOrient, SharedFontDb,
};
use pptx5_layout::{
    can_break_between_with_korean, classify_char_break, shape_arabic_contextual_chars,
    KoreanWordBreak,
};
use pptx5_opc::{ArchiveLimits, OpcPackage};
use pptx5_raster::decode_image_rgba;
use pptx5_xml::parse_xml;
use std::sync::Arc;
use std::thread;

struct DummySharedFonts;
impl SharedFontDb for DummySharedFonts {
    fn query_font(&self, _family: &str, _bold: bool, _italic: bool) -> Option<(Arc<[u8]>, usize)> {
        None
    }
}

#[test]
fn p0_xml_blocks_doctype_entity_control_chars_and_deep_recursion() {
    let xxe = "<!DOCTYPE foo [<!ENTITY xxe SYSTEM \"file:///etc/passwd\">]><a:p>&xxe;</a:p>";
    assert!(parse_xml(xxe).is_err(), "DOCTYPE/ENTITY must fail-closed");
    assert!(
        parse_xml("<a:p>&#x0007;</a:p>").is_err(),
        "XML 1.0 control char ref must fail"
    );
    assert!(
        parse_xml("<a:p>\u{0001}</a:p>").is_err(),
        "raw control char must fail"
    );

    let mut deep = String::new();
    for _ in 0..300 {
        deep.push_str("<g>");
    }
    for _ in 0..300 {
        deep.push_str("</g>");
    }
    assert!(parse_xml(&deep).is_err(), "unbounded XML nesting must fail");
}

#[test]
fn p0_opc_blocks_path_traversal_stored_budget_bypass_and_forged_zero_bomb() {
    // 1. Forged Stored entry exceeding max_entry_uncompressed_bytes
    let mut pkg = OpcPackage::new_empty();
    pkg.set_part_stored(
        "mimetype",
        b"application/vnd.oasis.opendocument.presentation".to_vec(),
    );
    pkg.set_part("ppt/presentation.xml", vec![b'A'; 4096]);
    let zip_bytes = pkg.to_bytes().expect("zip serialize");

    let tiny_limits = ArchiveLimits {
        max_entries: 16,
        max_single_entry_bytes: 32,
        max_total_uncompressed_bytes: 64,
    };
    assert!(
        OpcPackage::from_bytes(&zip_bytes, tiny_limits).is_err(),
        "Stored and Deflated entries must both enforce entry/total byte budgets"
    );

    // 2. Forged path traversal in ZIP Central Directory & LFH
    let mut forged = zip_bytes.clone();
    if let Some(pos) = forged.windows(8).position(|w| w == b"mimetype") {
        forged[pos..pos + 8].copy_from_slice(b"../evilx");
    }
    assert!(
        OpcPackage::from_bytes(&forged, ArchiveLimits::default()).is_err(),
        "path traversal ../ must be rejected"
    );
}

#[test]
fn p0_image_codecs_block_50m_pixel_bomb_and_bmp_clr_used_overflow() {
    // Forged PNG IHDR claiming 10000 x 10000 (100M px > 50M cap)
    let mut bad_png = vec![137, 80, 78, 71, 13, 10, 26, 10];
    bad_png.extend_from_slice(&13u32.to_be_bytes());
    bad_png.extend_from_slice(b"IHDR");
    bad_png.extend_from_slice(&10_000u32.to_be_bytes());
    bad_png.extend_from_slice(&10_000u32.to_be_bytes());
    bad_png.extend_from_slice(&[8, 6, 0, 0, 0]);
    bad_png.extend_from_slice(&0u32.to_be_bytes());
    assert!(decode_image_rgba(&bad_png).is_none());

    // Forged 8-bpp BMP with clr_used = 1024 (> 256)
    let mut bad_bmp = vec![0u8; 64];
    bad_bmp[0..2].copy_from_slice(b"BM");
    bad_bmp[2..6].copy_from_slice(&64u32.to_le_bytes());
    bad_bmp[10..14].copy_from_slice(&54u32.to_le_bytes());
    bad_bmp[14..18].copy_from_slice(&40u32.to_le_bytes());
    bad_bmp[18..22].copy_from_slice(&4i32.to_le_bytes());
    bad_bmp[22..26].copy_from_slice(&4i32.to_le_bytes());
    bad_bmp[26..28].copy_from_slice(&1u16.to_le_bytes());
    bad_bmp[28..30].copy_from_slice(&8u16.to_le_bytes());
    bad_bmp[46..50].copy_from_slice(&1024u32.to_le_bytes());
    assert!(decode_image_rgba(&bad_bmp).is_none());
}

#[test]
fn p0_session_is_send_sync_and_slide_lifecycle_undo_redo_rebuilds_paths() {
    let mut session = PresentationSession::new_widescreen_16x9().expect("new 16:9");
    session.set_shared_font_db(Arc::new(DummySharedFonts));
    let s1 = session.add_slide(1).expect("add slide 1");
    assert_eq!(session.slide_count(), 2);

    let shp = session
        .add_preset_shape(
            s1,
            PresetId::RECT,
            Emu(914_400),
            Emu(914_400),
            Emu(1_828_800),
            Emu(914_400),
            Some(RgbColor {
                r: 0x22,
                g: 0x66,
                b: 0xCC,
            }),
            Some("Slide 2 Box"),
        )
        .expect("add shape");

    session
        .set_shape_rotation_flip(
            s1,
            shp,
            ShapeTransformOrient::from_degrees(45.0, true, false),
        )
        .expect("rotate flip");
    let orient = session
        .get_shape_rotation_flip(s1, shp)
        .expect("read orient");
    assert_eq!(orient.rotation_60k, 2_700_000);
    assert!(orient.flip_h);

    session.reorder_slides(&[1, 0]).expect("reorder slides");
    assert!(session.undo(), "undo reorder");
    assert!(session.redo(), "redo reorder");
    assert!(session.undo(), "undo reorder back");

    session.delete_slide(1).expect("delete slide 1");
    assert_eq!(session.slide_count(), 1);
    assert!(session.undo(), "undo delete_slide must restore slide_paths");
    assert_eq!(session.slide_count(), 2);
    // Rendering slide 1 after undo must NOT hit PartNotFound!
    let surf = session
        .render_slide_raster(1, 48.0)
        .expect("render restored slide 1");
    assert!(surf.width > 0 && surf.height > 0);

    // Multi-thread Send + Sync concurrent read/render verification
    let shared = Arc::new(session);
    let mut handles = Vec::new();
    for tid in 0..4usize {
        let cloned = Arc::clone(&shared);
        handles.push(thread::spawn(move || {
            let png = cloned
                .render_slide_png(tid % 2, 36.0)
                .expect("threaded png");
            assert!(png.starts_with(&[137, 80, 78, 71]));
        }));
    }
    for h in handles {
        h.join().expect("thread join");
    }
}

#[test]
fn p1_p2_odp_stored_mimetype_vector_pdf_modern_comments_guides_and_gsub_korean() {
    let mut session = PresentationSession::new_standard_4x3().expect("new 4:3");
    let s0 = session.add_slide(1).expect("add slide");
    session
        .set_slide_background_linear_gradient(
            s0,
            90.0,
            &[
                (
                    0,
                    RgbColor {
                        r: 240,
                        g: 246,
                        b: 255,
                    },
                ),
                (
                    100_000,
                    RgbColor {
                        r: 200,
                        g: 220,
                        b: 250,
                    },
                ),
            ],
        )
        .expect("gradient bg");
    let _ = session
        .add_preset_shape(
            s0,
            PresetId::from_name("roundRect").unwrap_or(PresetId::RECT),
            Emu(457_200),
            Emu(457_200),
            Emu(3_657_600),
            Emu(1_371_600),
            Some(RgbColor {
                r: 30,
                g: 120,
                b: 210,
            }),
            Some("한국어 어절 줄바꿈 및 السلام عليكم"),
        )
        .expect("shape");

    // Modern threaded comments (p188:cmLst) & reply
    session
        .add_modern_slide_comment(
            s0,
            "{11111111-2222-4333-8444-555555555555}",
            "Host Shell Reviewer",
            "{AAAAAAAA-BBBB-4CCC-8DDD-EEEEEEEEEEEE}",
            "2026-12-23T12:00:00Z",
            Emu(914_400),
            Emu(914_400),
            "P0-P2 integration audit verified",
        )
        .expect("modern comment");
    session
        .reply_modern_slide_comment(
            s0,
            "{AAAAAAAA-BBBB-4CCC-8DDD-EEEEEEEEEEEE}",
            "{99999999-8888-4777-8666-555555555555}",
            "{11111111-2222-4333-8444-555555555555}",
            "2026-12-23T12:05:00Z",
            "Confirmed zero-FFI and 1:1 parity",
        )
        .expect("modern reply");
    let threads = session
        .slide_modern_comments(s0)
        .expect("read modern comments");
    assert_eq!(threads.len(), 1);
    assert_eq!(threads[0].replies.len(), 1);

    // Drawing guides (p:guideLst)
    session
        .set_presentation_guides(&[
            DrawingGuide::from_emu(GuideOrientation::Horizontal, Emu(3_429_000)),
            DrawingGuide::from_emu(GuideOrientation::Vertical, Emu(4_572_000)),
        ])
        .expect("set guides");
    assert_eq!(session.presentation_guides().len(), 2);

    // OASIS ODF 1.2 §3.3: ODP first ZIP entry MUST be Stored (method == 0) "mimetype" at offset 30
    let odp = session.export_odp_bytes().expect("export odp");
    assert_eq!(&odp[0..4], b"PK\x03\x04");
    let method = u16::from_le_bytes([odp[8], odp[9]]);
    assert_eq!(
        method, 0,
        "OASIS ODF 1.2 requires uncompressed Stored mimetype"
    );
    assert_eq!(&odp[30..38], b"mimetype");
    assert_eq!(
        &odp[38..85],
        b"application/vnd.oasis.opendocument.presentation"
    );

    // Pure-Rust Unified Vector PDF 1.7 export
    let pdf = session.export_vector_pdf().expect("export vector pdf");
    assert!(pdf.starts_with(b"%PDF-1.7\n"));
    assert!(pdf.ends_with(b"%%EOF\n"));

    // Arabic contextual shaping (Lam-Alef ligature + connected forms) & Korean KeepAll vs BreakAll
    let shaped = shape_arabic_contextual_chars("لا سلام");
    assert_eq!(
        shaped[0].0, '\u{FEFB}',
        "Lam + Alef must form mandatory ligature U+FEFB"
    );
    let ga = classify_char_break('가');
    let na = classify_char_break('나');
    let sp = classify_char_break(' ');
    assert!(can_break_between_with_korean(
        ga,
        na,
        KoreanWordBreak::BreakAll
    ));
    assert!(!can_break_between_with_korean(
        ga,
        na,
        KoreanWordBreak::KeepAll
    ));
    assert!(can_break_between_with_korean(
        sp,
        na,
        KoreanWordBreak::KeepAll
    ));
}

#[test]
fn p0_eot_mtx_truncated_stream_returns_none_without_hang_or_oom() {
    // Truncated EOT header with MicroType Express (0x00000004) magic flag and truncated LZ/RLE bitstream
    let mut fake_eot = vec![0u8; 120];
    fake_eot[0..4].copy_from_slice(&120u32.to_le_bytes());
    fake_eot[4..8].copy_from_slice(&32u32.to_le_bytes());
    fake_eot[8..12].copy_from_slice(&0x0002_0002u32.to_le_bytes());
    fake_eot[12..16].copy_from_slice(&0x0000_0004u32.to_le_bytes()); // TTEMBED_TTCOMPRESSED (MTX)
    fake_eot[34..36].copy_from_slice(&[0x4C, 0x50]); // "LP" EOT magic
    fake_eot[88..].fill(0xFF);
    let res = pptx5_layout::eot_mtx::decode_embedded_font_bytes(&fake_eot, "ppt/fonts/font1.eot");
    assert!(
        res.is_none(),
        "truncated EOT/MTX stream must terminate cleanly without hanging"
    );
}

#[test]
fn p0_opc_forged_zero_uncompressed_size_deflate_bomb_is_blocked() {
    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", vec![b'X'; 32_768]);
    let mut zip_bytes = pkg.to_bytes().expect("serialize zip");

    // Forge uncomp_size = 0 in both LFH (offset 22..26) and CD while payload actually inflates to 32 KiB
    assert_eq!(&zip_bytes[0..4], b"PK\x03\x04");
    zip_bytes[22..26].copy_from_slice(&0u32.to_le_bytes());
    if let Some(cd_pos) = zip_bytes.windows(4).position(|w| w == b"PK\x01\x02") {
        zip_bytes[cd_pos + 24..cd_pos + 28].copy_from_slice(&0u32.to_le_bytes());
    }
    let res = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default());
    assert!(
        res.is_err(),
        "forged uncomp_size = 0 on non-empty DEFLATE stream must fail-closed"
    );
}
