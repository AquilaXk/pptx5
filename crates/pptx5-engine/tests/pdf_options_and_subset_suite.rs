//! Tests for PDF 1.7 export options: color / grayscale / pure black-and-white modes,
//! notes pages, handouts (1/2/3/4/6/9 per page), and TrueType subset font embedding
//! (`/FontFile2` + `/ToUnicode`) including with isolated host `SharedFontDb`.

use pptx5_engine::{
    encode_png_rgba, extract_pdf_searchable_text, Emu, OpenOptions, PackedRgba, PdfColorMode,
    PdfFontEmbeddingMode, PdfHandoutCount, PdfLayoutMode, PdfVectorExportOptions,
    PresentationBuilder, PresentationSession, PresetId, RgbColor, SharedFontDb,
};
use std::path::PathBuf;
use std::sync::Arc;

struct BundledCarlitoDb(Arc<[u8]>);

impl BundledCarlitoDb {
    fn new() -> Arc<Self> {
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/fonts/Carlito-Regular.ttf");
        let bytes = std::fs::read(&p).expect("Carlito-Regular.ttf");
        Arc::new(Self(Arc::from(bytes.into_boxed_slice())))
    }
}

impl SharedFontDb for BundledCarlitoDb {
    fn query_font(&self, _family: &str, _bold: bool, _italic: bool) -> Option<(Arc<[u8]>, usize)> {
        Some((Arc::clone(&self.0), 0))
    }
}

fn pdf_page_count(pdf: &[u8]) -> usize {
    let s = String::from_utf8_lossy(pdf);
    s.matches("/Type /Page ").count()
}

fn build_multi_slide_deck(n: usize) -> PresentationSession {
    let mut sess = PresentationSession::new_widescreen_16x9().expect("deck");
    let png = encode_png_rgba(4, 4, &[PackedRgba::new(220, 40, 30, 255); 16]).expect("png");
    for i in 0..n {
        let s_idx = if i == 0 {
            0
        } else {
            sess.add_slide(1).expect("slide")
        };
        sess.add_preset_shape(
            s_idx,
            PresetId::RECT,
            Emu(600_000),
            Emu(600_000),
            Emu(9_000_000),
            Emu(1_200_000),
            Some(RgbColor {
                r: 37,
                g: 99,
                b: 235,
            }),
            Some(&format!("Slide Heading {}", i + 1)),
        )
        .expect("shape");
        if i == 0 {
            sess.add_picture(
                s_idx,
                &png,
                "png",
                Emu(600_000),
                Emu(2_200_000),
                Emu(1_200_000),
                Emu(1_200_000),
            )
            .expect("pic");
        }
        sess.set_notes_slide_text(
            s_idx,
            &format!("Speaker note paragraph for slide number {}.", i + 1),
        )
        .expect("notes");
    }
    sess
}

#[test]
fn pdf_color_grayscale_and_pure_bw_modes() {
    let sess = build_multi_slide_deck(1);

    let color_pdf = sess
        .export_vector_pdf_with_options(
            &PdfVectorExportOptions::default()
                .with_compress_streams(false)
                .with_color_mode(PdfColorMode::Color),
        )
        .expect("color pdf");
    let gray_pdf = sess
        .export_vector_pdf_with_options(
            &PdfVectorExportOptions::default()
                .with_compress_streams(false)
                .with_color_mode(PdfColorMode::Grayscale),
        )
        .expect("gray pdf");
    let bw_pdf = sess
        .export_vector_pdf_with_options(
            &PdfVectorExportOptions::default()
                .with_compress_streams(false)
                .with_color_mode(PdfColorMode::PureBlackAndWhite),
        )
        .expect("bw pdf");

    assert_ne!(color_pdf, gray_pdf);
    assert_ne!(gray_pdf, bw_pdf);

    // Verify every `r g b rg` / `r g b RG` vector color in Grayscale has equal channels,
    // and in PureBlackAndWhite has only 0.0000 or 1.0000.
    let check_stream_colors = |pdf: &[u8], bw_only: bool| {
        let s = String::from_utf8_lossy(pdf);
        let mut checked = 0usize;
        for line in s.lines() {
            let toks: Vec<&str> = line.split_ascii_whitespace().collect();
            for w in toks.windows(4) {
                if w[3] == "rg" || w[3] == "RG" {
                    let (Ok(r), Ok(g), Ok(b)) = (
                        w[0].parse::<f64>(),
                        w[1].parse::<f64>(),
                        w[2].parse::<f64>(),
                    ) else {
                        continue;
                    };
                    checked += 1;
                    assert!(
                        (r - g).abs() < 1e-3 && (g - b).abs() < 1e-3,
                        "non-gray: {w:?}"
                    );
                    if bw_only {
                        assert!(
                            r < 1e-3 || (1.0 - r).abs() < 1e-3,
                            "non-bw luma {r} in {w:?}"
                        );
                    }
                }
            }
        }
        assert!(checked > 0, "expected color operators to be verified");
    };
    check_stream_colors(&gray_pdf, false);
    check_stream_colors(&bw_pdf, true);
}

#[test]
fn pdf_notes_pages_and_handouts_1_2_3_4_6_9() {
    let sess = build_multi_slide_deck(9);

    let notes_pdf = sess
        .export_vector_pdf_with_options(
            &PdfVectorExportOptions::default()
                .with_compress_streams(false)
                .with_layout_mode(PdfLayoutMode::NotesPages),
        )
        .expect("notes pdf");
    assert_eq!(pdf_page_count(&notes_pdf), 9);
    let notes_str = String::from_utf8_lossy(&notes_pdf);
    assert!(notes_str.contains("/MediaBox [0 0 612.000 792.000]"));
    let extracted = extract_pdf_searchable_text(&notes_pdf);
    assert!(
        extracted.contains("Speaker note paragraph for slide number 1."),
        "extracted={extracted:?}"
    );
    assert!(
        extracted.contains("Slide Heading 9"),
        "extracted={extracted:?}"
    );

    let cases = [
        (PdfHandoutCount::One, 9usize),
        (PdfHandoutCount::Two, 5usize),
        (PdfHandoutCount::Three, 3usize),
        (PdfHandoutCount::Four, 3usize),
        (PdfHandoutCount::Six, 2usize),
        (PdfHandoutCount::Nine, 1usize),
    ];
    for (count, expected_pages) in cases {
        assert_eq!(PdfHandoutCount::from_u8(count.as_u8()), Some(count));
        let pdf = sess
            .export_vector_pdf_with_options(
                &PdfVectorExportOptions::default()
                    .with_compress_streams(false)
                    .with_layout_mode(PdfLayoutMode::Handouts {
                        slides_per_page: count,
                        frame_slides: true,
                    }),
            )
            .expect("handout pdf");
        assert_eq!(
            pdf_page_count(&pdf),
            expected_pages,
            "handout {:?} expected {} pages",
            count,
            expected_pages
        );
        let text = extract_pdf_searchable_text(&pdf);
        assert!(
            text.contains("Slide Heading 1"),
            "handout {:?}: {text:?}",
            count
        );
        assert!(
            text.contains("Slide Heading 9"),
            "handout {:?}: {text:?}",
            count
        );
    }
}

#[test]
fn pdf_truetype_subset_embedding_with_isolated_host_font_db() {
    let deck_bytes = PresentationBuilder::new_widescreen()
        .expect("widescreen")
        .slide(|s| {
            s.title("Subset Embedded Typography 2026")?;
            Ok(())
        })
        .expect("slide")
        .to_pptx_bytes()
        .expect("pptx");

    let db = BundledCarlitoDb::new();
    let sess = PresentationSession::open_with_options(
        &deck_bytes,
        &OpenOptions::default()
            .with_isolated_fonts(true)
            .with_shared_font_db(db as Arc<dyn SharedFontDb>),
    )
    .expect("open isolated");

    let outlined_pdf = sess
        .export_vector_pdf_with_options(
            &PdfVectorExportOptions::default()
                .with_font_embedding(PdfFontEmbeddingMode::OutlinedPaths),
        )
        .expect("outlined pdf");
    let subset_opts =
        PdfVectorExportOptions::default().with_font_embedding(PdfFontEmbeddingMode::TrueTypeSubset);
    let subset_pdf_a = sess
        .export_vector_pdf_with_options(&subset_opts)
        .expect("subset pdf a");
    let subset_pdf_b = sess
        .export_vector_pdf_with_options(&subset_opts)
        .expect("subset pdf b");

    // Byte-deterministic output.
    assert_eq!(subset_pdf_a, subset_pdf_b);
    assert!(subset_pdf_a.starts_with(b"%PDF-1.7"));

    // Must embed real TrueType subset streams (`/FontFile2`, `/CIDToGIDMap /Identity`, `/ToUnicode`).
    let raw_str = String::from_utf8_lossy(&subset_pdf_a);
    assert!(raw_str.contains("/FontFile2 "), "expected /FontFile2");
    assert!(raw_str.contains("/CIDToGIDMap /Identity"));
    assert!(raw_str.contains("/ToUnicode "));
    assert!(
        !String::from_utf8_lossy(&outlined_pdf).contains("/FontFile2 "),
        "OutlinedPaths mode should stay backward-compatible without /FontFile2"
    );

    // Searchable text extraction works on the subsetted PDF.
    let extracted = extract_pdf_searchable_text(&subset_pdf_a);
    assert!(
        extracted.contains("Subset Embedded Typography 2026"),
        "extracted={extracted:?}"
    );
}
