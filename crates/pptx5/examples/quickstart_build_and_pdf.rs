#![forbid(unsafe_code)]
//! Quickstart example: fluently author a widescreen `.pptx`, validate it,
//! export a deterministic PDF 1.7 with searchable Unicode text, and verify extraction.

use pptx5::geom::PresetId;
use pptx5::{
    extract_pdf_searchable_text, inspect_presentation, validate_presentation, ArchiveLimits,
    PresentationBuilder, PresentationSession, RgbColor,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = PresentationBuilder::new_widescreen()?
        .slide(|s| {
            s.title("pptx5 Quickstart Deck")?;
            s.shape_inches(
                PresetId::RECT,
                [0.8, 1.8, 8.4, 1.6],
                Some(RgbColor {
                    r: 232,
                    g: 242,
                    b: 254,
                }),
                Some("Pure-Rust PresentationML engine with searchable PDF 1.7 export."),
            )?;
            Ok(())
        })?
        .to_pptx_bytes()?;

    let session = PresentationSession::open(&bytes, ArchiveLimits::default())?;
    let report = inspect_presentation(&session)?;
    let validation = validate_presentation(&session)?;
    assert!(validation.valid, "authored presentation must be valid");

    let pdf = session.export_vector_pdf()?;
    let extracted = extract_pdf_searchable_text(&pdf);
    assert!(extracted.contains("pptx5 Quickstart Deck"));
    assert!(extracted.contains("searchable PDF 1.7"));

    println!(
        "quickstart_ok slides={} shapes={} pdf_bytes={} extracted_chars={}",
        report.slide_count,
        report.total_shapes,
        pdf.len(),
        extracted.chars().count()
    );
    Ok(())
}
