//! End-to-end integration tests exercising the unified `pptx5` top-level facade crate
//! across authoring, querying, rasterization, incremental editing, semantic diffing,
//! search/accessibility auditing, and multi-format export (PPTX/PNG/SVG/PDF/ODP/HTML).

use pptx5::engine::{
    audit_presentation_accessibility, build_presentation_storyboard, diff_presentations,
    explain_slide_cost_plan, export_presentation_markdown_outline, inspect_presentation,
    validate_presentation, ChartBuilder, ChartKindSpec, ChartSeriesSpec, IncrementalSlideEditor,
    OptimizationProfile, PresentationBuilder, PresentationSession, Projection, ShapePatchBuilder,
    SlideBm25Index, TableBuilder,
};
use pptx5::geom::{compile_preset_into_arena, PathArena, PresetId};
use pptx5::model::{Emu, LegendPos, RgbColor, TextAnchor};
use pptx5::opc::{audit_opc_package, ArchiveLimits, OpcPackage};
use pptx5::query::{SpatialSlideIndex, TextSearchIndex, TextSearchOptions};
use pptx5::raster::{compare_raster_surfaces, decode_png_rgba, RasterSurface};

fn rgb(r: u8, g: u8, b: u8) -> RgbColor {
    RgbColor { r, g, b }
}

fn build_rich_three_slide_deck() -> Vec<u8> {
    let table = TableBuilder::on_slide(1, 200, 3, 2)
        .name("PricingTable")
        .at_px(60.0, 140.0)
        .col_widths_emu(&[2_500_000, 2_500_000])
        .row_heights_emu(&[450_000, 450_000, 450_000])
        .cell_text(0, 0, "Tier")
        .cell_text(0, 1, "SLA")
        .cell_text(1, 0, "Pro")
        .cell_text(1, 1, "99.9%")
        .cell_text(2, 0, "Enterprise")
        .cell_text(2, 1, "99.99%")
        .cell_fill_hex(0, 0, "1B365D")
        .cell_anchor(1, 1, TextAnchor::Middle);

    let chart = ChartBuilder::on_slide(2, 300, ChartKindSpec::ClusteredColumn)
        .name("LatencyChart")
        .at_px(80.0, 130.0)
        .size_px(640.0, 360.0)
        .title("P99 Render Latency (ms)")
        .legend(LegendPos::Right)
        .categories(["Slide 1", "Slide 2", "Slide 3"])
        .add_series(
            ChartSeriesSpec::new("Rust Pure", vec![1.4, 1.8, 1.2])
                .color_hex("2E75B6")
                .data_labels(true),
        );

    PresentationBuilder::new_widescreen()
        .expect("widescreen")
        .slide(|s| {
            s.title("Clean-Room Presentation Engine")?;
            s.shape_inches(
                PresetId::RECT,
                [0.8, 1.8, 5.0, 1.6],
                Some(rgb(34, 92, 174)),
                Some("Deterministic 4x4 MSAA Rasterizer"),
            )?;
            s.shape_inches(
                PresetId::from_name("ellipse").expect("ellipse"),
                [6.4, 1.8, 3.0, 2.0],
                Some(rgb(214, 96, 44)),
                Some("Zero 3P Crates"),
            )?;
            Ok(())
        })
        .expect("s0")
        .slide(|s| {
            s.title("Service Tiers")?;
            s.apply_table(table)?;
            Ok(())
        })
        .expect("s1")
        .slide(|s| {
            s.title("Performance Benchmarks")?;
            s.apply_chart(chart)?;
            Ok(())
        })
        .expect("s2")
        .to_pptx_bytes()
        .expect("build deck")
}

#[test]
fn facade_end_to_end_opc_audit_and_presentation_validation() {
    let bytes = build_rich_three_slide_deck();
    let pkg = OpcPackage::from_bytes(&bytes, ArchiveLimits::default()).expect("opc");
    let opc_audit = audit_opc_package(&pkg, ArchiveLimits::default());
    assert!(opc_audit.valid);
    assert_eq!(opc_audit.dangling_targets, 0);

    let session = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let val = validate_presentation(&session).expect("validate");
    assert!(val.valid);
    assert_eq!(val.slide_count, 3);

    let rep = inspect_presentation(&session).expect("inspect");
    assert_eq!(rep.slide_count, 3);
    assert!(rep.total_tables >= 1);
    assert!(rep.total_charts >= 1);
}

#[test]
fn facade_raster_png_is_deterministic_bit_for_bit_across_runs() {
    let bytes = build_rich_three_slide_deck();
    let session = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");

    for slide_idx in 0..3 {
        let png_a = session.render_slide_png(slide_idx, 72.0).expect("png a");
        let png_b = session.render_slide_png(slide_idx, 72.0).expect("png b");
        assert_eq!(
            png_a, png_b,
            "slide {} PNG output must be bit-for-bit deterministic",
            slide_idx
        );
        let img = decode_png_rgba(&png_a).expect("decode png");
        assert!(img.width > 100 && img.height > 100);
        let surf_a = RasterSurface {
            width: img.width,
            height: img.height,
            pixels: img.pixels.clone(),
            scissor: pptx5::model::PixelScissor::full(img.width, img.height),
        };
        let surf_b = RasterSurface {
            width: img.width,
            height: img.height,
            pixels: img.pixels,
            scissor: pptx5::model::PixelScissor::full(img.width, img.height),
        };
        let parity = compare_raster_surfaces(&surf_a, &surf_b);
        assert!((parity.exact_0lsb_pct - 100.0).abs() < 1e-6);
    }
}

#[test]
fn facade_svg_pdf_odp_and_html_exporters_emit_well_formed_outputs() {
    let bytes = build_rich_three_slide_deck();
    let session = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");

    for si in 0..3 {
        let svg = session.render_slide_svg(si).expect("svg");
        assert!(svg.starts_with("<svg") || svg.contains("<svg"));
        assert!(svg.contains("</svg>"));
    }

    let pdf = session.export_vector_pdf().expect("pdf");
    assert!(pdf.starts_with(b"%PDF-"));
    assert!(pdf.len() > 1_000);

    let odp = session.export_odp_bytes().expect("odp");
    let odp_pkg = OpcPackage::from_bytes(&odp, ArchiveLimits::default()).expect("odp zip");
    assert!(odp_pkg.get_part("content.xml").is_some());

    let html = session.export_standalone_html_player().expect("html");
    assert!(html.contains("<svg"));
    assert!(html.contains("Clean-Room Presentation Engine"));
}

#[test]
fn facade_spatial_index_and_text_search_index_and_bm25_locate_content_accurately() {
    let bytes = build_rich_three_slide_deck();
    let session = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let dims = session.slide_dimensions();

    let mut search_idx = TextSearchIndex::new();
    for si in 0..session.slide_count() {
        let out = session.query(si).full_render().run().expect("query");
        search_idx.index_compiled_slide(si, &out.nodes, None, dims.0 .0, dims.1 .0);
        let spatial = SpatialSlideIndex::build_from_compiled(dims, &out.nodes);
        if let Some(first) = out.nodes.first() {
            let cx = (first.world_aabb.min_x + first.world_aabb.max_x) / 2;
            let cy = (first.world_aabb.min_y + first.world_aabb.max_y) / 2;
            assert!(
                spatial.hit_test_point_topmost(cx, cy).is_some(),
                "centroid of first shape on slide {} must hit",
                si
            );
        }
    }

    let hits = search_idx.search("MSAA", TextSearchOptions::default());
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].slide_index, 0);

    let bm25 = SlideBm25Index::build(&session).expect("bm25");
    let ranked = bm25.search("Service Tiers", 3);
    assert!(!ranked.is_empty());
    assert_eq!(ranked[0].slide_index, 1);
}

#[test]
fn facade_incremental_edit_matches_fresh_full_render_pixel_for_pixel() {
    let bytes = build_rich_three_slide_deck();
    let mut session = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let nodes = session.query(0).full_render().run().expect("q0").nodes;
    let shape_id = nodes[1].id;

    let mut editor = IncrementalSlideEditor::new(&session, 0, 72.0).expect("editor");
    let cmds = ShapePatchBuilder::on_slide(0, shape_id)
        .move_px(120.0, 200.0)
        .fill_hex("107C10")
        .into_commands();
    let stats = editor
        .apply_incremental(&mut session, &cmds)
        .expect("apply");
    assert!(stats.dirty_tiles > 0);

    let fresh = session.render_slide_raster(0, 72.0).expect("fresh render");
    let parity = compare_raster_surfaces(editor.surface(), &fresh);
    assert!(
        parity.exact_0lsb_pct >= 99.9,
        "incremental repaint diverged from fresh full render: {:.3}%",
        parity.exact_0lsb_pct
    );
}

#[test]
fn facade_diff_cost_plan_markdown_storyboard_accessibility_and_geom_arena() {
    let bytes_a = build_rich_three_slide_deck();
    let mut session_a = PresentationSession::open(&bytes_a, ArchiveLimits::default()).expect("a");
    let session_orig = PresentationSession::open(&bytes_a, ArchiveLimits::default()).expect("orig");

    let md = export_presentation_markdown_outline(&session_orig).expect("md");
    assert!(md.contains("Clean-Room Presentation Engine"));
    assert!(md.contains("Service Tiers"));

    let sb = build_presentation_storyboard(&session_orig, 150.0).expect("sb");
    assert_eq!(sb.slides.len(), 3);

    let a11y = audit_presentation_accessibility(&session_orig).expect("a11y");
    assert_eq!(a11y.slides_audited, 3);

    for prof in [
        OptimizationProfile::Balanced,
        OptimizationProfile::LowLatency,
        OptimizationProfile::LowMemory,
        OptimizationProfile::InteractiveTile,
    ] {
        let plan = explain_slide_cost_plan(&session_orig, 0, prof, None, Projection::FULL_RENDER)
            .expect("cost plan");
        assert!(!plan.format_detailed().is_empty());
    }

    // Mutate slide 0 and confirm semantic diff catches the change
    let sid = session_a.query(0).bounds_only().run().expect("q").nodes[0].id;
    let cmds = ShapePatchBuilder::on_slide(0, sid)
        .text("Modified Deck Title")
        .into_commands();
    session_a.apply_batch(&cmds).expect("apply");
    let diff = diff_presentations(&session_orig, &session_a).expect("diff");
    assert!(!diff.is_semantically_identical());

    // Direct facade geom re-export smoke check
    let mut arena = PathArena::with_capacity(16, 128);
    let r = compile_preset_into_arena(
        PresetId::RECT,
        Emu::from_inches(2.0).0,
        Emu::from_inches(1.0).0,
        &[],
        &mut arena,
    );
    assert!(r.sub_len >= 1);
}
