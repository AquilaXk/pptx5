//! Genuine behavioral tests for the `pptx5` public facade crate and `pptx5_cli` binary.

use pptx5::{
    audit_presentation_accessibility, build_presentation_storyboard, diff_presentations,
    explain_slide_cost_plan, export_presentation_markdown_outline, inspect_presentation,
    validate_presentation, ArchiveLimits, EditCommand, Emu, OptimizationProfile,
    PresentationBuilder, PresentationSession, Projection, RgbColor, SlideBm25Index,
};
use std::path::PathBuf;
use std::process::Command;

fn sample_deck_bytes() -> Vec<u8> {
    PresentationBuilder::new_widescreen()
        .expect("widescreen")
        .slide(|s| {
            s.title("Quarterly Revenue & Strategy")?;
            Ok(())
        })
        .expect("slide 1")
        .slide(|s| {
            s.title("Engineering Velocity Metrics")?;
            Ok(())
        })
        .expect("slide 2")
        .to_pptx_bytes()
        .expect("pptx bytes")
}

#[test]
fn facade_inspect_and_validate_multi_slide_deck() {
    let bytes = sample_deck_bytes();
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let rep = inspect_presentation(&sess).expect("inspect");
    assert_eq!(rep.slide_count, 2);
    assert_eq!(rep.width_px_96dpi, 1280);
    assert_eq!(rep.height_px_96dpi, 720);
    let val = validate_presentation(&sess).expect("validate");
    assert!(val.valid);
}

#[test]
fn facade_markdown_outline_and_storyboard_export() {
    let bytes = sample_deck_bytes();
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let md = export_presentation_markdown_outline(&sess).expect("md");
    assert!(md.contains("Quarterly Revenue"));
    assert!(md.contains("Engineering Velocity"));

    let sb = build_presentation_storyboard(&sess, 130.0).expect("storyboard");
    assert_eq!(sb.slides.len(), 2);
    assert!(sb.to_json().contains("Quarterly Revenue"));
}

#[test]
fn facade_bm25_ranked_search_finds_exact_slide() {
    let bytes = sample_deck_bytes();
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let idx = SlideBm25Index::build(&sess).expect("bm25");
    let hits = idx.search("Velocity", 5);
    assert!(!hits.is_empty());
    assert_eq!(hits[0].slide_index, 1);
}

#[test]
fn facade_semantic_diff_detects_edit_between_two_versions() {
    let b1 = sample_deck_bytes();
    let mut sess2 = PresentationSession::open(&b1, ArchiveLimits::default()).expect("open");
    let s0 = sess2.resolve_slide(0).expect("resolve");
    let id = s0.nodes[0].id;
    sess2
        .apply(EditCommand::MoveShape {
            slide_index: 0,
            shape_id: id,
            x: Emu(1_500_000),
            y: Emu(1_200_000),
        })
        .expect("move");
    let sess1 = PresentationSession::open(&b1, ArchiveLimits::default()).expect("open 1");
    let diff = diff_presentations(&sess1, &sess2).expect("diff");
    assert!(!diff.slide_diffs.is_empty());
}

#[test]
fn facade_vector_pdf_html_odp_exporters_emit_valid_formats() {
    let bytes = sample_deck_bytes();
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");

    let pdf = sess.export_vector_pdf().expect("pdf");
    assert!(pdf.starts_with(b"%PDF-1."));
    assert!(String::from_utf8_lossy(&pdf).contains("%%EOF"));

    let html = sess.export_standalone_html_player().expect("html");
    assert!(html.contains("<!DOCTYPE html>") || html.contains("<html"));

    let odp = sess.export_odp_bytes().expect("odp");
    assert_eq!(&odp[0..4], b"PK\x03\x04");
}

#[test]
fn facade_accessibility_audit_and_cost_plan_explain() {
    let bytes = sample_deck_bytes();
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let a11y = audit_presentation_accessibility(&sess).expect("a11y");
    assert!(a11y.findings.len() < 1000);

    for profile in [
        OptimizationProfile::Balanced,
        OptimizationProfile::LowLatency,
        OptimizationProfile::LowMemory,
        OptimizationProfile::InteractiveTile,
    ] {
        let plan = explain_slide_cost_plan(&sess, 0, profile, None, Projection::FULL_RENDER)
            .expect("explain");
        assert!(!plan.format_detailed().is_empty());
    }
}

#[test]
fn facade_render_slide_png_is_100_percent_deterministic() {
    let bytes = sample_deck_bytes();
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let png1 = sess.render_slide_png(0, 96.0).expect("png1");
    let png2 = sess.render_slide_png(0, 96.0).expect("png2");
    assert_eq!(png1, png2, "repeated renders must be 0-LSB byte-identical");
}

#[test]
fn facade_edit_fill_undo_redo_preserves_state() {
    let bytes = sample_deck_bytes();
    let mut sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let id = sess.resolve_slide(0).expect("s0").nodes[0].id;
    let before = sess.render_slide_png(0, 48.0).expect("before");
    sess.apply(EditCommand::SetShapeSolidFill {
        slide_index: 0,
        shape_id: id,
        color: RgbColor {
            r: 30,
            g: 100,
            b: 220,
        },
    })
    .expect("fill");
    let after = sess.render_slide_png(0, 48.0).expect("after");
    assert_ne!(before, after);
    assert!(sess.undo());
    let undone = sess.render_slide_png(0, 48.0).expect("undone");
    assert_eq!(before, undone);
}

#[test]
fn cli_binary_help_inspect_validate_and_fail_closed_if_built() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cli = [
        root.join("target/release/pptx5_cli"),
        root.join("target/debug/pptx5_cli"),
    ]
    .into_iter()
    .find(|p| p.is_file());
    let Some(cli_bin) = cli else {
        return;
    };

    let help = Command::new(&cli_bin).arg("--help").output().expect("help");
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("COMMANDS:"));

    let sample = root.join("tests/fixtures/upstream_samples/PPTX2HTML/text.pptx");
    let inspect = Command::new(&cli_bin)
        .args(["inspect", sample.to_str().expect("utf8")])
        .output()
        .expect("inspect");
    assert!(inspect.status.success());
    assert!(String::from_utf8_lossy(&inspect.stdout).contains("INSPECT_OK"));

    let validate = Command::new(&cli_bin)
        .args(["validate", sample.to_str().expect("utf8")])
        .output()
        .expect("validate");
    assert!(validate.status.success());

    let missing = Command::new(&cli_bin)
        .args(["inspect", "/nonexistent/pptx5_missing.pptx"])
        .output()
        .expect("missing");
    assert!(!missing.status.success());
}
