use pptx5_engine::{
    ChartBuilder, ChartKindSpec, ChartSeriesSpec, ChartValuePatchBuilder, EditCommand, Emu,
    IncrementalSlideEditor, LegendPos, MathFormula, PresentationSession, Projection, RgbColor,
    RichParagraphSpec, RichRunSpec, RichTextBodySpec, ShapePatchBuilder, StrikeKind, TableBuilder,
    TableCellPatchBuilder, TextAlign, TextAnchor, UnderlineKind,
};
use pptx5_opc::{ArchiveLimits, OpcPackage};
use std::fs;
use std::path::{Path, PathBuf};

fn collect_pptx_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|x| x.path())).collect();
    paths.sort();
    for p in paths {
        if p.is_dir() {
            collect_pptx_files(&p, out);
        } else if p
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("pptx"))
        {
            out.push(p);
        }
    }
}

fn corpus_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/upstream_samples")
}

fn corpus_limits() -> ArchiveLimits {
    ArchiveLimits {
        max_entries: 8_192,
        max_single_entry_bytes: 64 * 1024 * 1024,
        max_total_uncompressed_bytes: 160 * 1024 * 1024,
    }
}

#[test]
fn full_200_plus_upstream_sample_corpus_opens_queries_renders_and_roundtrips() {
    let root = corpus_root();
    let mut decks = Vec::new();
    collect_pptx_files(&root, &mut decks);
    assert!(
        decks.len() >= 200,
        "expected >= 200 unique real upstream .pptx sample files in corpus, got {}",
        decks.len()
    );

    let limits = corpus_limits();
    let mut total_slides = 0usize;
    let mut total_shapes = 0usize;
    let mut total_tables = 0usize;
    let mut total_table_cells = 0usize;
    let mut total_charts = 0usize;
    let mut total_chart_points = 0usize;
    let mut total_positioned_glyphs = 0usize;
    let mut total_glyph_cse_hits = 0usize;
    let mut roundtrip_verified_decks = 0usize;
    let mut fail_closed_corrupt_decks = 0usize;

    for deck_path in &decks {
        let raw = fs::read(deck_path).expect("failed to read sample pptx");
        let fname = deck_path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        let is_expected_fail_closed = fname.starts_with("crash-")
            || fname.starts_with("clusterfuzz-")
            || fname == "Divino_Revelado.pptx"
            || fname == "testPPT_protected_passtika.pptx"
            || fname == "testPPT_EmbeddedPDF.pptx";
        if is_expected_fail_closed {
            // Intentional upstream fuzzer/corrupt-ZIP/OLE-encrypted/667x-ratio-EMF fixture
            // must be rejected Fail-Closed under default ZipSecurityPolicy
            assert!(
                PresentationSession::open(&raw, limits).is_err(),
                "expected Fail-Closed rejection on malformed/encrypted/high-ratio fixture {:?}",
                deck_path
            );
            fail_closed_corrupt_decks += 1;
            continue;
        }
        let mut session = PresentationSession::open(&raw, limits)
            .unwrap_or_else(|e| panic!("failed to open {:?}: {}", deck_path, e));
        let sc = session.slide_count();
        total_slides += sc;

        let high_dpi = fname == "text.pptx"
            || fname == "drawing.pptx"
            || fname == "objects.pptx"
            || fname.starts_with("tbl-")
            || fname.starts_with("cht-")
            || fname.starts_with("txt-")
            || fname.starts_with("font-");
        let dpi = if high_dpi {
            if cfg!(debug_assertions) {
                24.0
            } else {
                96.0
            }
        } else if cfg!(debug_assertions) {
            12.0
        } else {
            24.0
        };

        for s_idx in 0..sc {
            let bounds_plan = session
                .query(s_idx)
                .bounds_only()
                .explain()
                .unwrap_or_else(|e| {
                    panic!("bounds query failed on {:?}#{}: {}", deck_path, s_idx, e)
                });
            assert_eq!(bounds_plan.projection, Projection::BOUNDS_ONLY);
            assert_eq!(bounds_plan.glyph_cse_compiles, 0);
            assert_eq!(bounds_plan.table_cells_compiled, 0);
            assert_eq!(bounds_plan.chart_points_compiled, 0);

            let resolved = session
                .resolve_slide(s_idx)
                .unwrap_or_else(|e| panic!("resolve failed on {:?}#{}: {}", deck_path, s_idx, e));
            let slide_charts = resolved.nodes.iter().filter(|n| n.chart.is_some()).count();
            if slide_charts > 0 {
                assert!(bounds_plan.charts_skipped_by_projection >= slide_charts);
            }
            total_shapes += resolved.nodes.len();
            total_tables += resolved.nodes.iter().filter(|n| n.table.is_some()).count();
            total_table_cells += resolved.explain.table_cells_compiled;
            total_charts += slide_charts;
            total_chart_points += resolved.explain.chart_points_compiled;
            total_positioned_glyphs += resolved.explain.positioned_glyphs;
            total_glyph_cse_hits += resolved.explain.glyph_cse_hits;

            let svg = session.render_slide_svg(s_idx).unwrap_or_else(|e| {
                panic!("svg render failed on {:?}#{}: {}", deck_path, s_idx, e)
            });
            assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"));
            for bad in [
                "=\"NaN\"",
                " NaN ",
                " NaN\"",
                "=\"inf\"",
                "=\"-inf\"",
                " inf ",
                " -inf ",
            ] {
                assert!(
                    !svg.contains(bad),
                    "non-finite token {} in {:?}#{}",
                    bad,
                    deck_path,
                    s_idx
                );
            }
            let svg_lower = svg.to_ascii_lowercase();
            assert!(!svg_lower.contains("javascript:"));
            assert!(!svg_lower.contains("vbscript:"));

            let png = session.render_slide_png(s_idx, dpi).unwrap_or_else(|e| {
                panic!("png render failed on {:?}#{}: {}", deck_path, s_idx, e)
            });
            assert!(png.len() > 64);
            assert_eq!(&png[0..8], b"\x89PNG\r\n\x1a\n");
        }

        if sc > 0 {
            let slide0 = session.resolve_slide(0).unwrap();
            if let Some(first_node) = slide0
                .nodes
                .iter()
                .find(|n| n.table.is_none() && n.chart.is_none() && n.preset_name != "smartArt")
            {
                let target_id = first_node.id;
                let edited_slide_part = slide0.part_path.clone();
                let orig_pkg = OpcPackage::from_bytes(&raw, limits).unwrap();

                let rich = RichTextBodySpec {
                    anchor: Some(TextAnchor::Middle),
                    insets_emu: None,
                    autofit_font_scale_100k: Some(90_000),
                    wrap: Some(true),
                    paragraphs: vec![RichParagraphSpec::new()
                        .align(TextAlign::Center)
                        .auto_number("arabicPeriod", 1)
                        .add_run(
                            RichRunSpec::text("Clean-Room Rust ")
                                .size_pt(20.0)
                                .bold(true)
                                .color_hex("1F497D"),
                        )
                        .add_run(
                            RichRunSpec::text("한글 타이포그래피")
                                .size_pt(20.0)
                                .italic(true)
                                .underline(UnderlineKind::Single)
                                .strike(StrikeKind::Single)
                                .color_hex("C0504D"),
                        )],
                };
                if session
                    .apply_patch(ShapePatchBuilder::on_slide(0, target_id).rich_text(rich))
                    .is_ok()
                {
                    let exported = session.export_pptx().unwrap();
                    let re_pkg = OpcPackage::from_bytes(&exported, limits).unwrap();
                    for part_name in orig_pkg.part_names() {
                        if part_name.as_str() != edited_slide_part.as_str() {
                            assert_eq!(
                                orig_pkg.get_part(part_name),
                                re_pkg.get_part(part_name),
                                "untouched OPC part {} mutated in {:?}",
                                part_name,
                                deck_path
                            );
                        }
                    }

                    assert!(session.undo());
                    let restored_bytes = session.export_pptx().unwrap();
                    let restored_pkg = OpcPackage::from_bytes(&restored_bytes, limits).unwrap();
                    assert_eq!(
                        orig_pkg.get_part(&edited_slide_part),
                        restored_pkg.get_part(&edited_slide_part),
                        "undo must restore exact original slide XML bytes"
                    );
                    assert!(session.redo());
                    roundtrip_verified_decks += 1;
                }
            }
        }
    }

    println!(
        "CORPUS_SUMMARY decks={} fail_closed_corrupt={} slides={} shapes={} tables={} table_cells={} charts={} chart_pts={} glyphs={} glyph_cse_hits={}",
        decks.len(),
        fail_closed_corrupt_decks,
        total_slides,
        total_shapes,
        total_tables,
        total_table_cells,
        total_charts,
        total_chart_points,
        total_positioned_glyphs,
        total_glyph_cse_hits
    );
    assert!(fail_closed_corrupt_decks >= 1);
    assert!(
        total_slides >= 800,
        "unexpected slide count {}",
        total_slides
    );
    assert!(total_shapes > 1_500);
    assert!(
        total_tables >= 18,
        "expected >= 18 tables across corpus, got {}",
        total_tables
    );
    assert!(total_table_cells >= 120);
    assert!(
        total_charts >= 100,
        "expected >= 100 compiled ChartML frames across corpus, got {}",
        total_charts
    );
    assert!(
        total_chart_points >= 400,
        "expected >= 400 compiled ChartML data points across corpus, got {}",
        total_chart_points
    );
    assert!(total_positioned_glyphs > 10_000);
    assert!(total_glyph_cse_hits > 5_000);
    assert!(
        roundtrip_verified_decks >= 120,
        "expected >= 120 valid corpus decks to complete lossless OPC round-trip + undo/redo, got {}",
        roundtrip_verified_decks
    );
}

#[test]
fn text_feature_deck_8_slides_typography_bullets_vertical_and_hyperlinks() {
    let mut decks = Vec::new();
    collect_pptx_files(&corpus_root(), &mut decks);
    let text_deck = decks
        .into_iter()
        .find(|p| p.file_name().and_then(|s| s.to_str()) == Some("text.pptx"))
        .expect("text.pptx fixture must exist");

    let raw = fs::read(&text_deck).unwrap();
    let session = PresentationSession::open(&raw, corpus_limits()).unwrap();
    assert_eq!(session.slide_count(), 8);

    let s0 = session.resolve_slide(0).unwrap();
    assert!(s0.explain.positioned_glyphs > 150);
    assert!(s0.explain.glyph_cse_hits > 80);
    let total_quads_s0: usize = s0
        .nodes
        .iter()
        .filter_map(|n| n.text_layout.as_ref())
        .map(|tl| tl.quads.len())
        .sum();
    assert!(
        total_quads_s0 >= 10,
        "Slide 1 must emit highlight, underline, and strikethrough decoration quads"
    );
    let svg0 = session.render_slide_svg(0).unwrap();
    assert!(svg0.contains("한국어"));
    assert!(svg0.contains("αβγδπ"));

    let svg2 = session.render_slide_svg(2).unwrap();
    assert!(svg2.contains("1."));
    assert!(svg2.contains("2."));

    let s4 = session.resolve_slide(4).unwrap();
    let rotated_frames = s4
        .nodes
        .iter()
        .filter_map(|n| n.text_layout.as_ref())
        .filter(|tl| tl.body_affine_emu.m01.abs() > 0.1 || tl.body_affine_emu.m10.abs() > 0.1)
        .count();
    assert!(
        rotated_frames >= 2,
        "Slide 5 vertical text modes must produce rotated body affine matrices"
    );

    let svg5 = session.render_slide_svg(5).unwrap();
    assert!(
        svg5.contains("<a href=\""),
        "Slide 6 hyperlinks must emit sanitized SVG anchor elements"
    );
}

#[test]
fn phase4_upstream_tables_and_smartart_cascade_merges_and_stale_frame() {
    let root = corpus_root();
    let limits = corpus_limits();

    let objects_raw = fs::read(root.join("PPTX2HTML/objects.pptx")).unwrap();
    let obj_session = PresentationSession::open(&objects_raw, limits).unwrap();

    let s4 = obj_session.resolve_slide(3).unwrap();
    let tables: Vec<_> = s4.nodes.iter().filter_map(|n| n.table.as_ref()).collect();
    assert_eq!(
        tables.len(),
        4,
        "objects.pptx Slide 4 must compile 4 DrawingML tables"
    );

    let merge_tbl = tables[3];
    assert_eq!(merge_tbl.rows, 3);
    assert_eq!(merge_tbl.cols, 4);
    assert_eq!(merge_tbl.total_w_emu, 5_715_000);
    assert_eq!(merge_tbl.total_h_emu, 2_000_250);
    assert_eq!(
        merge_tbl.cells.len(),
        10,
        "12 grid slots minus 1 hMerge and 1 vMerge continuation must leave 10 anchor cells"
    );
    assert!(
        merge_tbl.cells.iter().any(|c| c.grid_span == 2),
        "must preserve gridSpan=2 merged cell"
    );
    assert!(
        merge_tbl.cells.iter().any(|c| c.row_span == 2),
        "must preserve rowSpan=2 merged cell"
    );
    assert!(
        merge_tbl.cells.iter().any(|c| c.diag_tl_to_br.is_some()),
        "must preserve diagonal border lnTlToBr"
    );
    let svg_s4 = obj_session.render_slide_svg(3).unwrap();
    assert!(svg_s4.contains("Merged across 2"));
    assert!(svg_s4.contains("Row span 2"));

    let s17 = obj_session.resolve_slide(16).unwrap();
    assert!(
        s17.nodes.len() >= 4,
        "objects.pptx Slide 17 SmartArt must expand dsp:drawing into title + 3 step shapes"
    );
    let svg_s17 = obj_session.render_slide_svg(16).unwrap();
    assert!(svg_s17.contains("Step 1"));
    assert!(svg_s17.contains("Step 2"));
    assert!(svg_s17.contains("Step 3"));

    let stale_raw =
        fs::read(root.join("pptx-renderer/docs__example__table-stale-frame__source.pptx")).unwrap();
    let stale_session = PresentationSession::open(&stale_raw, limits).unwrap();
    let stale_s0 = stale_session.resolve_slide(0).unwrap();
    let stale_tbl_node = stale_s0
        .nodes
        .iter()
        .find(|n| n.table.is_some())
        .expect("table-stale-frame must contain a table");
    let st = stale_tbl_node.table.as_ref().unwrap();
    assert_eq!(
        st.total_w_emu, 5_486_400,
        "stale 914400 cx must expand to sum(gridCol@w) = 5486400 EMU"
    );
    assert_eq!(st.total_h_emu, 1_828_800);

    let tbl_cell_raw = fs::read(root.join("python-pptx/tbl-cell.pptx")).unwrap();
    let tc_session = PresentationSession::open(&tbl_cell_raw, limits).unwrap();
    let tc_s0 = tc_session.resolve_slide(0).unwrap();
    let tc_tbl = tc_s0
        .nodes
        .iter()
        .find_map(|n| n.table.as_ref())
        .expect("tbl-cell.pptx Slide 1 must contain a table");
    assert!(
        tc_tbl.total_h_emu > 731_520,
        "tr h=0 with marT=274320 + marB=457200 must auto-expand past 731520 EMU, got {}",
        tc_tbl.total_h_emu
    );
}

#[test]
fn phase4_dx_table_builder_cell_patch_hit_test_and_lossless_undo_redo() {
    let raw = fs::read(corpus_root().join("python-pptx/tbl-cell.pptx")).unwrap();
    let orig_pkg = OpcPackage::from_bytes(&raw, corpus_limits()).unwrap();
    let mut session = PresentationSession::open(&raw, corpus_limits()).unwrap();
    let slide0_part = session.resolve_slide(0).unwrap().part_path;

    let builder = TableBuilder::on_slide(0, 9001, 4, 3)
        .name("CleanRoomMatrix")
        .at_emu(457_200, 1_828_800)
        .col_widths_emu(&[1_500_000, 1_500_000, 1_500_000])
        .row_heights_emu(&[360_000, 0, 360_000, 360_000])
        .flags(true, true, true, true)
        .cell_text(0, 0, "Engine")
        .cell_text(0, 1, "Throughput")
        .cell_text(1, 0, "pptx5")
        .cell_text(1, 1, "Sub-table O(log R + log C) pushdown")
        .merge_cells(0, 1, 1, 2);

    session.apply_table(builder).unwrap();

    session
        .apply_table_cell_patch(
            TableCellPatchBuilder::on_slide(0, 9001, 2, 1)
                .text("Patched Cell 한글")
                .fill_hex("FFF2CC")
                .anchor(TextAnchor::Middle)
                .margins_emu(91_440, 91_440, 91_440, 91_440),
        )
        .unwrap();

    let resolved = session.resolve_slide(0).unwrap();
    let added = resolved
        .nodes
        .iter()
        .find(|n| n.id == 9001)
        .expect("added table #9001 must resolve");
    let ct = added.table.as_ref().unwrap();
    assert_eq!(ct.total_w_emu, 4_500_000);
    assert!(ct.row_y_offsets[2] - ct.row_y_offsets[1] > 200_000);

    let hit = session
        .hit_test(0, Emu(1_000_000), Emu(2_100_000))
        .unwrap()
        .expect("hit_test inside table grid must hit");
    assert_eq!(hit.shape_id, 9001);
    assert_eq!(hit.preset_name, "table");

    let svg = session.render_slide_svg(0).unwrap();
    assert!(svg.contains("Patched Cell") && svg.contains("한글"));

    assert!(session.undo());
    assert!(session.undo());

    let restored = session.export_pptx().unwrap();
    let restored_pkg = OpcPackage::from_bytes(&restored, corpus_limits()).unwrap();
    assert_eq!(
        orig_pkg.get_part(&slide0_part),
        restored_pkg.get_part(&slide0_part),
        "double undo must restore byte-identical slide1.xml"
    );
    assert!(session.redo());
    assert!(session.redo());
}

#[test]
fn phase5_upstream_charts_12_families_and_mc_alternate_content() {
    let root = corpus_root();
    let limits = corpus_limits();

    let objects_raw = fs::read(root.join("PPTX2HTML/objects.pptx")).unwrap();
    let obj_session = PresentationSession::open(&objects_raw, limits).unwrap();

    let s5 = obj_session.resolve_slide(4).unwrap();
    let charts_s5: Vec<_> = s5.nodes.iter().filter_map(|n| n.chart.as_ref()).collect();
    assert_eq!(
        charts_s5.len(),
        6,
        "objects.pptx Slide 5 must compile all 6 ChartML frames (Col, HorizStackedBar, 100%Col, Line+ErrBars, Area, Pie)"
    );
    assert!(s5.explain.chart_points_compiled >= 36);
    let svg_s5 = obj_session.render_slide_svg(4).unwrap();
    assert!(svg_s5.contains("Clustered column"));
    assert!(svg_s5.contains("Pie with labels"));
    assert!(svg_s5.contains("45%"));

    let s6 = obj_session.resolve_slide(5).unwrap();
    let charts_s6: Vec<_> = s6.nodes.iter().filter_map(|n| n.chart.as_ref()).collect();
    assert_eq!(
        charts_s6.len(),
        6,
        "objects.pptx Slide 6 must compile all 6 ChartML frames (Doughnut, Scatter+OLS, Bubble, Radar, Stock HLC, Combo)"
    );
    assert!(s6.explain.chart_points_compiled >= 32);
    let svg_s6 = obj_session.render_slide_svg(5).unwrap();
    assert!(svg_s6.contains("Linear (pts)"));
    assert!(svg_s6.contains("Stock (HLC)"));
    assert!(svg_s6.contains("180"));

    let svg_s18 = obj_session.render_slide_svg(17).unwrap();
    assert!(
        svg_s18.contains("Fallback used"),
        "unknown mc:Choice namespace must select mc:Fallback"
    );
}

#[test]
fn phase5_dx_chart_builder_value_patch_math_formula_and_multipart_undo_redo() {
    let raw = fs::read(corpus_root().join("PPTX2HTML/text.pptx")).unwrap();
    let orig_pkg = OpcPackage::from_bytes(&raw, corpus_limits()).unwrap();
    let mut session = PresentationSession::open(&raw, corpus_limits()).unwrap();

    let s0_initial = session.resolve_slide(0).unwrap();
    let first_sp_id = s0_initial.nodes[0].id;

    let chart_cmd = ChartBuilder::on_slide(
        0,
        9501,
        ChartKindSpec::Scatter {
            linear_trendline: true,
        },
    )
    .name("TelemetryScatter")
    .at_emu(457_200, 1_828_800)
    .size_emu(4_572_000, 3_200_400)
    .title("Throughput vs Latency")
    .legend(LegendPos::Bottom)
    .add_series(
        ChartSeriesSpec::new("RunA", vec![12.0, 24.0, 35.0, 48.0])
            .with_x_values(vec![1.0, 2.0, 3.0, 4.0])
            .color_hex("1E88E5")
            .data_labels(true),
    );
    session.apply_chart(chart_cmd).unwrap();

    session
        .apply_chart_value_patch(
            ChartValuePatchBuilder::on_slide(0, 9501, 0, 2, 39.5).with_x_value(3.25),
        )
        .unwrap();

    let quad_formula = vec![
        MathFormula::var("x"),
        MathFormula::op("="),
        MathFormula::frac(
            vec![
                MathFormula::op("-"),
                MathFormula::var("b"),
                MathFormula::op("±"),
                MathFormula::sqrt(vec![
                    MathFormula::sup(vec![MathFormula::var("b")], vec![MathFormula::num("2")]),
                    MathFormula::op("-"),
                    MathFormula::num("4"),
                    MathFormula::var("a"),
                    MathFormula::var("c"),
                ]),
            ],
            vec![MathFormula::num("2"), MathFormula::var("a")],
        ),
        MathFormula::op("+"),
        MathFormula::nary(
            '∫',
            Some(vec![MathFormula::num("0")]),
            Some(vec![MathFormula::var("T")]),
            vec![
                MathFormula::var("f"),
                MathFormula::parens(vec![MathFormula::var("t")]),
            ],
            false,
        ),
        MathFormula::brackets(vec![MathFormula::matrix(vec![
            vec![vec![MathFormula::num("1")], vec![MathFormula::num("0")]],
            vec![vec![MathFormula::num("0")], vec![MathFormula::num("1")]],
        ])]),
    ];

    session
        .apply_patch(ShapePatchBuilder::on_slide(0, first_sp_id).math_formula(
            quad_formula,
            24.0,
            RgbColor::from_hex("1A237E"),
        ))
        .unwrap();

    let resolved = session.resolve_slide(0).unwrap();
    let added_chart = resolved
        .nodes
        .iter()
        .find(|n| n.id == 9501)
        .expect("added chart #9501 must resolve");
    assert!(added_chart.chart.is_some());
    assert_eq!(added_chart.chart.as_ref().unwrap().points_compiled, 4);

    let math_shape = resolved.nodes.iter().find(|n| n.id == first_sp_id).unwrap();
    let tl = math_shape.text_layout.as_ref().unwrap();
    assert!(
        !tl.svg_math_paths.is_empty(),
        "Office MathML radical surd and stretchy matrix brackets must emit vector math paths"
    );

    let hit = session
        .hit_test(0, Emu(1_500_000), Emu(2_500_000))
        .unwrap()
        .expect("hit_test inside chart frame must hit");
    assert_eq!(hit.shape_id, 9501);
    assert_eq!(hit.preset_name, "chart");

    let svg = session.render_slide_svg(0).unwrap();
    assert!(svg.contains("Throughput vs Latency"));
    let png = session.render_slide_png(0, 96.0).unwrap();
    assert!(png.len() > 2_000);

    assert!(session.undo());
    assert!(session.undo());
    assert!(session.undo());

    let restored = session.export_pptx().unwrap();
    let restored_pkg = OpcPackage::from_bytes(&restored, corpus_limits()).unwrap();
    assert_eq!(
        orig_pkg.part_names().len(),
        restored_pkg.part_names().len(),
        "undoing AddChart must remove newly created ppt/charts/chart*.xml part"
    );
    for pname in orig_pkg.part_names() {
        assert_eq!(
            orig_pkg.get_part(pname),
            restored_pkg.get_part(pname),
            "OPC part {} must restore byte-identically after triple undo",
            pname
        );
    }

    assert!(session.redo());
    assert!(session.redo());
    assert!(session.redo());
    let redone = session.resolve_slide(0).unwrap();
    assert!(redone
        .nodes
        .iter()
        .any(|n| n.id == 9501 && n.chart.is_some()));
}

#[test]
fn phase6_incremental_dirty_rect_zero_lsb_parity_and_webgpu_batch() {
    let root = corpus_root();
    let limits = corpus_limits();

    let drawing_raw = fs::read(root.join("PPTX2HTML/drawing.pptx")).unwrap();
    let mut session = PresentationSession::open(&drawing_raw, limits).unwrap();
    let mut editor = IncrementalSlideEditor::new(&session, 0, 96.0).unwrap();

    let initial_full = session.render_slide_raster(0, 96.0).unwrap();
    assert_eq!(editor.surface().pixels, initial_full.pixels);

    let s0 = session.resolve_slide(0).unwrap();
    let target_sp = s0
        .nodes
        .iter()
        .find(|n| n.table.is_none() && n.chart.is_none())
        .expect("drawing.pptx slide 0 must contain a leaf shape")
        .id;

    let step1 = editor
        .apply_incremental(
            &mut session,
            &[EditCommand::MoveShape {
                slide_index: 0,
                shape_id: target_sp,
                x: Emu(8_200_000),
                y: Emu(4_800_000),
            }],
        )
        .unwrap();
    assert!(step1.dirty_tiles > 0 && step1.dirty_tiles < 64);
    let full1 = session.render_slide_raster(0, 96.0).unwrap();
    assert_eq!(
        editor.surface().pixels,
        full1.pixels,
        "cross-slide teleport incremental update must match full raster to 0 LSB"
    );

    let step2 = editor
        .apply_incremental(
            &mut session,
            &[EditCommand::SetShapeSolidFill {
                slide_index: 0,
                shape_id: target_sp,
                color: RgbColor {
                    r: 0xD8,
                    g: 0x1B,
                    b: 0x60,
                },
            }],
        )
        .unwrap();
    assert!(step2.dirty_pixels < step2.total_pixels / 2);
    let full2 = session.render_slide_raster(0, 96.0).unwrap();
    assert_eq!(
        editor.surface().pixels,
        full2.pixels,
        "solid fill incremental update must match full raster to 0 LSB"
    );

    for (i, px) in editor.surface().pixels.iter().enumerate() {
        let rgba = px.to_rgba_bytes();
        assert_eq!(&editor.rgba_bytes()[i * 4..i * 4 + 4], &rgba[..]);
    }

    assert!(editor.undo_incremental(&mut session).unwrap().is_some());
    assert_eq!(editor.surface().pixels, full1.pixels);

    assert!(editor.undo_incremental(&mut session).unwrap().is_some());
    assert_eq!(editor.surface().pixels, initial_full.pixels);

    assert!(editor.redo_incremental(&mut session).unwrap().is_some());
    assert_eq!(editor.surface().pixels, full1.pixels);

    let objects_raw = fs::read(root.join("PPTX2HTML/objects.pptx")).unwrap();
    let obj_session = PresentationSession::open(&objects_raw, limits).unwrap();
    let mut chart_editor = IncrementalSlideEditor::new(&obj_session, 5, 96.0).unwrap();
    let gpu_batch = chart_editor.build_webgpu_batch(&obj_session).unwrap();
    assert!(gpu_batch.draw_call_count() >= 7);
    assert!(gpu_batch.triangle_count() > 400);
    assert!(gpu_batch
        .vertices_f32
        .iter()
        .all(|v| v.is_finite() && v.abs() <= 2.5));
}
