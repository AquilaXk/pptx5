//! Comprehensive behavioral integration tests for `pptx5-engine` DX builders,
//! incremental editing, undo/redo, dirty-tile localization, semantic diffing,
//! cost-plan explanation, accessibility auditing, BM25 full-text search,
//! Markdown/Storyboard/PDF/ODP/HTML exporters, and slide management.

use pptx5_engine::{
    audit_presentation_accessibility, build_presentation_storyboard, diff_presentations,
    explain_slide_cost_plan, export_presentation_markdown_outline, inspect_presentation,
    validate_presentation, ChartBuilder, ChartKindSpec, ChartSeriesSpec, ChartValuePatchBuilder,
    Emu, IncrementalSlideEditor, OptimizationProfile, PresentationBuilder, PresentationSession,
    Projection, RgbColor, ShapePatchBuilder, SlideBm25Index, TableBuilder, TableCellPatchBuilder,
};
use pptx5_geom::PresetId;
use pptx5_model::{DashPreset, LegendPos, MathNode, TextAnchor};
use pptx5_opc::ArchiveLimits;

fn rgb(r: u8, g: u8, b: u8) -> RgbColor {
    RgbColor { r, g, b }
}

fn math_run(text: &str) -> MathNode {
    MathNode::Run {
        text: text.to_string(),
        plain_upright: false,
        bold: false,
        color: None,
        size_hundredths_pt: None,
    }
}

#[test]
fn fluent_presentation_builder_with_shapes_table_and_chart_roundtrips_cleanly() {
    let table = TableBuilder::on_slide(0, 501, 2, 2)
        .name("KpiTable")
        .at_px(60.0, 140.0)
        .col_widths_emu(&[2_286_000, 2_286_000])
        .row_heights_emu(&[500_000, 500_000])
        .cell_text(0, 0, "Metric")
        .cell_text(0, 1, "Q4")
        .cell_text(1, 0, "ARR")
        .cell_text(1, 1, "$12.4M")
        .cell_fill_hex(0, 0, "1F4E79")
        .cell_anchor(1, 1, TextAnchor::Middle);

    let chart = ChartBuilder::on_slide(1, 601, ChartKindSpec::ClusteredColumn)
        .name("GrowthChart")
        .at_px(80.0, 120.0)
        .size_px(640.0, 380.0)
        .title("Quarterly Growth")
        .legend(LegendPos::Bottom)
        .categories(["Q1", "Q2", "Q3", "Q4"])
        .add_series(
            ChartSeriesSpec::new("Revenue", vec![10.0, 14.0, 19.0, 25.0])
                .color_hex("4472C4")
                .data_labels(true),
        );

    let bytes = PresentationBuilder::new_widescreen()
        .expect("builder")
        .slide(|s| {
            s.title("Executive Overview")?;
            s.shape_inches(
                PresetId::RECT,
                [6.0, 2.0, 3.0, 1.5],
                Some(rgb(30, 110, 200)),
                Some("Highlight Card"),
            )?;
            s.apply_table(table)?;
            Ok(())
        })
        .expect("slide 0")
        .slide(|s| {
            s.title("Financial Trajectory")?;
            s.apply_chart(chart)?;
            Ok(())
        })
        .expect("slide 1")
        .to_pptx_bytes()
        .expect("export bytes");

    let session = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("reopen");
    assert_eq!(session.slide_count(), 2);

    let inspect = inspect_presentation(&session).expect("inspect");
    assert_eq!(inspect.slide_count, 2);
    assert!(inspect.total_tables >= 1);
    assert!(inspect.total_charts >= 1);
    assert!(inspect.total_shapes >= 4);

    let validation = validate_presentation(&session).expect("validate");
    assert!(validation.valid, "built deck must pass validation");
}

#[test]
fn incremental_editor_shape_patches_undo_redo_and_dirty_tile_localization() {
    let bytes = PresentationBuilder::new_widescreen()
        .expect("builder")
        .slide(|s| {
            s.title("Editable Slide")?;
            s.shape_inches(
                PresetId::RECT,
                [1.0, 2.0, 3.0, 1.5],
                Some(rgb(50, 90, 180)),
                Some("Original Text"),
            )?;
            Ok(())
        })
        .expect("slide 0")
        .to_pptx_bytes()
        .expect("bytes");

    let mut session = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let initial_nodes = session.query(0).full_render().run().expect("query 0").nodes;
    let target_id = initial_nodes
        .iter()
        .find(|n| {
            n.paragraphs
                .iter()
                .any(|p| p.runs.iter().any(|r| r.text.contains("Original Text")))
        })
        .expect("find target shape")
        .id;

    let mut editor = IncrementalSlideEditor::new(&session, 0, 96.0).expect("editor");
    let patch_cmds = ShapePatchBuilder::on_slide(0, target_id)
        .move_px(240.0, 220.0)
        .resize_px(320.0, 140.0)
        .fill_hex("D9534F")
        .stroke_pt("222222", 2.0, DashPreset::Dash)
        .text("Updated Headline")
        .into_commands();
    assert!(!patch_cmds.is_empty());

    let stats = editor
        .apply_incremental(&mut session, &patch_cmds)
        .expect("apply patch batch");
    assert!(
        stats.dirty_tiles > 0,
        "shape mutations must mark dirty tiles"
    );

    // Undo back to original state
    let undo_stats = editor.undo_incremental(&mut session).expect("undo");
    assert!(undo_stats.is_some());

    // Redo forward
    let redo_stats = editor.redo_incremental(&mut session).expect("redo");
    assert!(redo_stats.is_some());

    let after = session
        .query(0)
        .full_render()
        .run()
        .expect("query after")
        .nodes;
    let updated = after.iter().find(|n| n.id == target_id).expect("shape");
    let combined: String = updated
        .paragraphs
        .iter()
        .flat_map(|p| p.runs.iter().map(|r| r.text.as_str()))
        .collect();
    assert!(combined.contains("Updated Headline"));
}

#[test]
fn table_cell_patch_and_chart_value_patch_and_math_formula_apply_cleanly() {
    let tbl = TableBuilder::on_slide(0, 701, 2, 2)
        .at_px(50.0, 100.0)
        .cell_text(0, 0, "A")
        .cell_text(0, 1, "B")
        .cell_text(1, 0, "10")
        .cell_text(1, 1, "20");
    let ch = ChartBuilder::on_slide(0, 702, ChartKindSpec::Line { smooth: false })
        .at_px(500.0, 100.0)
        .size_px(400.0, 300.0)
        .categories(["X", "Y"])
        .add_series(ChartSeriesSpec::new("S1", vec![5.0, 15.0]));

    let bytes = PresentationBuilder::new_widescreen()
        .expect("ws")
        .slide(|s| {
            s.title("Patches & Math")?;
            s.apply_table(tbl)?;
            s.apply_chart(ch)?;
            Ok(())
        })
        .expect("s0")
        .to_pptx_bytes()
        .expect("bytes");

    let mut session = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let title_id = session.query(0).bounds_only().run().expect("q").nodes[0].id;

    let math_nodes = vec![MathNode::Fraction {
        num: vec![math_run("a"), math_run("+"), math_run("b")],
        den: vec![MathNode::Radical {
            degree: None,
            radicand: vec![math_run("x")],
        }],
        no_bar: false,
    }];

    let mut editor = IncrementalSlideEditor::new(&session, 0, 96.0).expect("editor");
    let cell_cmd = TableCellPatchBuilder::on_slide(0, 701, 1, 1)
        .text("99")
        .fill_hex("EEF5FF")
        .anchor(TextAnchor::Middle)
        .margins_emu(45_720, 45_720, 45_720, 45_720)
        .into_command();
    editor
        .apply_incremental(&mut session, &[cell_cmd])
        .expect("table cell patch");

    let val_cmd = ChartValuePatchBuilder::on_slide(0, 702, 0, 1, 42.5).into_command();
    editor
        .apply_incremental(&mut session, &[val_cmd])
        .expect("chart value patch");

    let math_cmds = ShapePatchBuilder::on_slide(0, title_id)
        .math_formula(math_nodes, 20.0, Some(RgbColor::BLACK))
        .into_commands();
    editor
        .apply_incremental(&mut session, &math_cmds)
        .expect("math patch");

    let out_bytes = session.export_pptx().expect("export");
    let reopened = PresentationSession::open(&out_bytes, ArchiveLimits::default()).expect("reopen");
    assert!(validate_presentation(&reopened).expect("val").valid);
}

#[test]
fn exporters_markdown_storyboard_accessibility_bm25_pdf_odp_html_and_diff() {
    let bytes_a = PresentationBuilder::new_widescreen()
        .expect("ws")
        .slide(|s| {
            s.title("Quarterly Strategy Review")?;
            s.shape_inches(
                PresetId::RECT,
                [0.8, 1.8, 8.0, 1.8],
                Some(rgb(240, 244, 250)),
                Some("Cloud revenue accelerated across enterprise accounts."),
            )?;
            Ok(())
        })
        .expect("s0")
        .slide(|s| {
            s.title("Engineering Roadmap")?;
            s.shape_inches(
                PresetId::RECT,
                [0.8, 1.8, 8.0, 1.8],
                Some(rgb(235, 248, 240)),
                Some("Zero-dependency Rust engine delivers deterministic rendering."),
            )?;
            Ok(())
        })
        .expect("s1")
        .to_pptx_bytes()
        .expect("bytes a");

    let bytes_b = PresentationBuilder::new_widescreen()
        .expect("ws")
        .slide(|s| {
            s.title("Quarterly Strategy Review (Updated)")?;
            Ok(())
        })
        .expect("s0")
        .to_pptx_bytes()
        .expect("bytes b");

    let sa = PresentationSession::open(&bytes_a, ArchiveLimits::default()).expect("open a");
    let sb = PresentationSession::open(&bytes_b, ArchiveLimits::default()).expect("open b");

    assert!(diff_presentations(&sa, &sa)
        .expect("self diff")
        .is_semantically_identical());
    let diff = diff_presentations(&sa, &sb).expect("diff ab");
    assert!(!diff.is_semantically_identical());
    assert_eq!((diff.slide_count_a, diff.slide_count_b), (2, 1));

    let md = export_presentation_markdown_outline(&sa).expect("markdown");
    assert!(md.contains("Quarterly Strategy Review"));
    assert!(md.contains("Engineering Roadmap"));

    let sb_model = build_presentation_storyboard(&sa, 140.0).expect("storyboard");
    assert_eq!(sb_model.slides.len(), 2);

    let a11y = audit_presentation_accessibility(&sa).expect("a11y");
    assert_eq!(a11y.slides_audited, 2);

    let bm25 = SlideBm25Index::build(&sa).expect("bm25");
    let hits = bm25.search("deterministic Rust engine", 5);
    assert!(!hits.is_empty());
    assert_eq!(hits[0].slide_index, 1);

    let plan = explain_slide_cost_plan(
        &sa,
        0,
        OptimizationProfile::Balanced,
        None,
        Projection::FULL_RENDER,
    )
    .expect("plan");
    assert!(plan.format_detailed().contains("CostBasedQueryPlan"));

    let pdf = sa.export_vector_pdf().expect("pdf");
    assert!(pdf.starts_with(b"%PDF-"));
    let odp = sa.export_odp_bytes().expect("odp");
    assert_eq!(&odp[0..2], b"PK");
    let html = sa.export_standalone_html_player().expect("html");
    assert!(html.contains("<svg"));

    assert!(!sa
        .query(0)
        .wireframe()
        .run()
        .expect("wire")
        .nodes
        .is_empty());
    assert!(!sa
        .query(0)
        .hit_test_mode()
        .run()
        .expect("hit")
        .nodes
        .is_empty());
    assert!(!sa
        .query(0)
        .shapes_without_text()
        .run()
        .expect("notext")
        .nodes
        .is_empty());
    assert!(sa
        .query(0)
        .in_rect_px(0.0, 0.0, 1280.0, 720.0)
        .explain()
        .is_ok());

    let mut sa_mut = PresentationSession::open(&bytes_a, ArchiveLimits::default()).expect("mut");
    sa_mut.duplicate_slide(0).expect("duplicate slide");
    assert_eq!(sa_mut.slide_count(), 3);
    let _ = Emu(914_400);
}

#[test]
fn lossless_xml_slide_edit_preserves_comments_pis_cdata_and_custom_namespaces() {
    let base_bytes = PresentationBuilder::new_widescreen()
        .expect("ws")
        .slide(|s| {
            s.title("Original Title")?;
            Ok(())
        })
        .expect("slide")
        .to_pptx_bytes()
        .expect("bytes");

    let mut pkg =
        pptx5_opc::OpcPackage::from_bytes(&base_bytes, ArchiveLimits::default()).expect("open pkg");
    let orig_slide = pkg
        .get_part_str("ppt/slides/slide1.xml")
        .expect("slide1")
        .to_string();
    let annotated = orig_slide
        .replace(
            "<p:sld ",
            "<!-- slide-prolog-comment --><?editor-pi mode=\"keep\"?><p:sld ",
        )
        .replace("<p:cSld>", "<!-- before-csld --><p:cSld>")
        .replace(
            "<a:t>Original Title</a:t>",
            "<!-- title-run --><a:t><![CDATA[Original <Title> & Co]]></a:t>",
        )
        .replace("</p:sld>", "</p:sld><!-- slide-epilog-comment -->");
    pkg.set_part("ppt/slides/slide1.xml", annotated.into_bytes());

    // Also rewrite ppt/presentation.xml to use custom prefixes (`pres:` + `rel:`) bound to the
    // standard ECMA-376 namespace URIs, proving namespace-URI-aware resolution end-to-end.
    let orig_pres = pkg
        .get_part_str("ppt/presentation.xml")
        .expect("pres")
        .to_string();
    let custom_ns_pres = orig_pres
        .replace("xmlns:p=", "xmlns:pres=")
        .replace("xmlns:r=", "xmlns:rel=")
        .replace("<p:", "<pres:")
        .replace("</p:", "</pres:")
        .replace(" r:id=", " rel:id=");
    pkg.set_part("ppt/presentation.xml", custom_ns_pres.into_bytes());
    let modified_bytes = pkg.to_bytes().expect("repack");

    let mut session =
        PresentationSession::open(&modified_bytes, ArchiveLimits::default()).expect("open custom");
    assert_eq!(session.slide_count(), 1);
    let resolved = session.resolve_slide(0).expect("resolve");
    assert!(!resolved.nodes.is_empty());
    let target_id = resolved.nodes[0].id;

    // Move shape (mutating slide1.xml via live DOM and re-serializing) without destroying trivia.
    session
        .apply(pptx5_engine::EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(400_000),
        })
        .expect("move shape");

    let saved = session.export_pptx().expect("save");
    let saved_pkg =
        pptx5_opc::OpcPackage::from_bytes(&saved, ArchiveLimits::default()).expect("reopen pkg");
    let saved_slide = saved_pkg
        .get_part_str("ppt/slides/slide1.xml")
        .expect("saved slide1");
    assert!(saved_slide.contains("<!-- slide-prolog-comment -->"));
    assert!(saved_slide.contains("<?editor-pi mode=\"keep\"?>"));
    assert!(saved_slide.contains("<!-- before-csld -->"));
    assert!(saved_slide.contains("<!-- title-run -->"));
    assert!(saved_slide.contains("<![CDATA[Original <Title> & Co]]>"));
    assert!(saved_slide.contains("<!-- slide-epilog-comment -->"));
}

#[test]
fn uncached_smartart_corpus_decks_compile_and_render_after_stripping_cached_drawings() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/upstream_samples");
    let target_decks = [
        root.join("apache-poi/SmartArt.pptx"),
        root.join("PPTX2HTML/objects.pptx"),
    ];

    let limits = ArchiveLimits {
        max_entries: 4096,
        max_single_entry_bytes: 32 * 1024 * 1024,
        max_total_uncompressed_bytes: 128 * 1024 * 1024,
    };

    for deck_path in &target_decks {
        let raw = std::fs::read(deck_path).expect("read diagram corpus deck");
        let mut pkg = pptx5_opc::OpcPackage::from_bytes(&raw, limits).expect("open pkg");

        // Strip every cached ppt/diagrams/drawing*.xml part so production path MUST invoke
        // the live 11-family SmartArt solver from dgm:dataModel + dgm:layoutDef + dgm:colorsDef.
        let drawing_parts: Vec<String> = pkg
            .part_names()
            .iter()
            .filter(|n| n.contains("diagrams/drawing"))
            .cloned()
            .collect();
        assert!(
            !drawing_parts.is_empty(),
            "expected cached diagram drawing parts in {:?}",
            deck_path
        );
        for dp in &drawing_parts {
            pkg.remove_part(dp);
        }
        let stripped_bytes = pkg.to_bytes().expect("repack stripped");

        let stripped_session =
            PresentationSession::open(&stripped_bytes, limits).expect("open stripped deck");
        let slide_idx = if deck_path.ends_with("objects.pptx") {
            16
        } else {
            0
        };
        let resolved = stripped_session
            .resolve_slide(slide_idx)
            .expect("resolve uncached smartart slide");
        assert!(
            resolved.nodes.len() >= 2,
            "expected uncached SmartArt shapes on {:?}#{}",
            deck_path,
            slide_idx
        );
        let surf = stripped_session
            .render_slide_raster(slide_idx, 48.0)
            .expect("render uncached smartart");
        let non_white = surf
            .pixels
            .iter()
            .filter(|p| p.r() < 245 || p.g() < 245 || p.b() < 245)
            .count();
        assert!(
            non_white > 200,
            "uncached SmartArt rendered blank on {:?}#{} (non_white={})",
            deck_path,
            slide_idx,
            non_white
        );

        // Also verify PresentationSession::rebuild_smartart_layouts() strips cached drawings live.
        let mut live_session = PresentationSession::open(&raw, limits).expect("open original deck");
        let removed = live_session
            .rebuild_smartart_layouts(slide_idx)
            .expect("rebuild smartart layouts");
        assert!(
            removed >= 1,
            "expected rebuild_smartart_layouts to invalidate >=1 cached drawing on {:?}#{}",
            deck_path,
            slide_idx
        );
        let rebuilt_surf = live_session
            .render_slide_raster(slide_idx, 48.0)
            .expect("render rebuilt smartart");
        let rebuilt_non_white = rebuilt_surf
            .pixels
            .iter()
            .filter(|p| p.r() < 245 || p.g() < 245 || p.b() < 245)
            .count();
        assert!(rebuilt_non_white > 200);
    }
}

#[test]
fn unified_pdf_writer_emits_searchable_unicode_text_layer_for_shapes_tables_charts_and_cjk() {
    let table = TableBuilder::on_slide(0, 801, 2, 2)
        .at_px(60.0, 260.0)
        .col_widths_emu(&[2_286_000, 2_286_000])
        .row_heights_emu(&[500_000, 500_000])
        .cell_text(0, 0, "Quarter")
        .cell_text(0, 1, "Revenue")
        .cell_text(1, 0, "Q1-FY26")
        .cell_text(1, 1, "482M");
    let chart = ChartBuilder::on_slide(1, 802, ChartKindSpec::ClusteredColumn)
        .at_px(80.0, 120.0)
        .size_px(640.0, 380.0)
        .title("Regional Growth")
        .legend(LegendPos::Bottom)
        .categories(["APAC", "EMEA", "AMER"])
        .add_series(ChartSeriesSpec::new("Bookings", vec![12.0, 18.0, 25.0]));

    let bytes = PresentationBuilder::new_widescreen()
        .expect("ws")
        .slide(|s| {
            s.title("Unified PDF Searchable Text")?;
            s.shape_inches(
                PresetId::RECT,
                [0.8, 1.5, 8.0, 1.2],
                Some(rgb(242, 246, 252)),
                Some("Hello searchable PDF layer — 한국어 및 日本語 테스트"),
            )?;
            s.apply_table(table)?;
            Ok(())
        })
        .expect("s0")
        .slide(|s| {
            s.title("Chart Metrics Slide")?;
            s.apply_chart(chart)?;
            Ok(())
        })
        .expect("s1")
        .to_pptx_bytes()
        .expect("bytes");

    let session = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let pdf_a = session.export_vector_pdf().expect("pdf a");
    let pdf_b = session.export_vector_pdf().expect("pdf b");
    assert_eq!(pdf_a, pdf_b, "PDF output must be byte-deterministic");
    assert!(pdf_a.starts_with(b"%PDF-1.7"));

    let raw_str = String::from_utf8_lossy(&pdf_a);
    assert!(raw_str.contains("/Subtype /Type0"));
    assert!(raw_str.contains("/Encoding /Identity-H"));
    assert!(raw_str.contains("/ToUnicode "));
    assert!(raw_str.contains("beginbfrange") || raw_str.contains("beginbfchar"));
    assert!(raw_str.contains("/FlateDecode"));

    let extracted = pptx5_engine::extract_pdf_searchable_text(&pdf_a);
    assert!(
        extracted.contains("Unified PDF Searchable Text"),
        "missing title in extracted PDF text: {extracted:?}"
    );
    assert!(
        extracted.contains("한국어"),
        "missing Korean text in extracted PDF text: {extracted:?}"
    );
    assert!(
        extracted.contains("日本語"),
        "missing Japanese text in extracted PDF text: {extracted:?}"
    );
    assert!(
        extracted.contains("Q1-FY26") && extracted.contains("482M"),
        "missing table cell text in extracted PDF text: {extracted:?}"
    );
    assert!(
        extracted.contains("Chart Metrics Slide") && extracted.contains("Regional Growth"),
        "missing slide 2 chart/title text in extracted PDF text: {extracted:?}"
    );

    // Verify uncompressed stream exposes invisible text rendering mode (`3 Tr`) + Tj operators
    // and uses the exact same unified writer via `export_vector_pdf_with_options`.
    let mut custom_opts = pptx5_engine::PdfVectorExportOptions::default()
        .with_title("Custom Title")
        .with_author("pptx5");
    custom_opts.compress_streams = false;
    let custom_pdf = session
        .export_vector_pdf_with_options(&custom_opts)
        .expect("custom pdf");
    let uncompressed_str = String::from_utf8_lossy(&custom_pdf);
    assert!(uncompressed_str.contains(" 3 Tr "));
    let extracted_custom = pptx5_engine::extract_pdf_searchable_text(&custom_pdf);
    assert!(extracted_custom.contains("Unified PDF Searchable Text"));
    assert!(extracted_custom.contains("Q1-FY26"));
}
