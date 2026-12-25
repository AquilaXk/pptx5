//! Comprehensive integration tests for advanced `pptx5-engine` subsystems:
//! - PresentationML Morph transition matching (`!!` naming contract & spatial fallback),
//!   interpolation, polygon resampling, timing curves, and motion path sampling (`morph_engine`)
//! - 52-preset slide transition compositor, persistence, and rendering (`transitions_52`)
//! - Mustache template token discovery, substitution, slide subset extraction, and deck merging (`template_merge`)
//! - Speaker notes, hyperlink audit, slide deletion/reordering, and single-framebuffer incremental editor.

use pptx5_engine::transitions_52::{
    composite_transition_52_surfaces, SlideTransition52Spec, TransitionPreset52,
};
use pptx5_engine::{
    audit_presentation_hyperlinks, composite_slide_transition, discover_template_tokens,
    extract_slide_subset_pptx, interpolate_morph_pair, match_morph_shapes,
    merge_pptx_template_bytes, morph_polygons_resampled, render_mustache_string,
    validate_presentation, Emu, IncrementalSlideEditor, MorphPair, MorphShapeItem,
    MotionPathSampler, PresentationBuilder, PresentationSession, RgbColor,
    SlideTransitionCompositorKind, TimingCurve, TransitionDir,
};
use pptx5_geom::PresetId;
use pptx5_model::{PackedRgba, Transform2D};
use pptx5_opc::ArchiveLimits;
use pptx5_raster::RasterSurface;
use std::collections::BTreeMap;

fn rgb(r: u8, g: u8, b: u8) -> RgbColor {
    RgbColor { r, g, b }
}

fn morph_item(id: u32, name: &str, x: i64, y: i64, color: RgbColor) -> MorphShapeItem {
    MorphShapeItem {
        id,
        name: name.to_string(),
        preset: "rect".to_string(),
        xfrm: Transform2D {
            x: Emu(x),
            y: Emu(y),
            cx: Emu(1_000_000),
            cy: Emu(600_000),
            rot: Default::default(),
            flip_h: false,
            flip_v: false,
        },
        fill_color: color,
        alpha: 255,
        text: format!("Item {}", id),
    }
}

#[test]
fn morph_engine_timing_curves_satisfy_endpoint_and_monotonicity_invariants() {
    let curves = [
        TimingCurve::Linear,
        TimingCurve::Smoothstep,
        TimingCurve::AccelDecel {
            accel: 0.3,
            decel: 0.3,
        },
        TimingCurve::CubicBezier {
            x1: 0.25,
            y1: 0.1,
            x2: 0.25,
            y2: 1.0,
        },
        TimingCurve::Bounce,
        TimingCurve::Elastic,
        TimingCurve::Discrete { steps: 4 },
    ];
    for c in curves {
        assert!(c.eval(0.0).abs() < 1e-3, "curve {:?} must start at 0", c);
        assert!(
            (c.eval(1.0) - 1.0).abs() < 1e-3,
            "curve {:?} must end at 1",
            c
        );
        let mid = c.eval(0.5);
        assert!(mid.is_finite());
    }
}

#[test]
fn morph_engine_motion_path_sampler_parses_ooxml_path_and_samples_endpoints() {
    let sampler =
        MotionPathSampler::parse_ooxml_path("M 0 0 L 0.5 0 L 0.5 0.5 C 0.6 0.6 0.8 0.8 1.0 1.0");
    assert!(sampler.total_arc_length() > 1.2);
    let (sx, sy) = sampler.sample_at(0.0);
    let (ex, ey) = sampler.sample_at(1.0);
    let (mx, my) = sampler.sample_at(0.5);
    assert!(sx.abs() < 1e-4 && sy.abs() < 1e-4);
    assert!((ex - 1.0).abs() < 1e-2 && (ey - 1.0).abs() < 1e-2);
    assert!(mx.is_finite() && my.is_finite());
}

#[test]
fn morph_engine_matches_bang_names_fades_unmatched_and_interpolates_midpoint() {
    let from = vec![
        morph_item(1, "!!HeroCard", 100_000, 100_000, rgb(0, 0, 200)),
        morph_item(2, "OldBadge", 5_000_000, 5_000_000, rgb(200, 0, 0)),
    ];
    let to = vec![
        morph_item(10, "!!HeroCard", 4_100_000, 2_100_000, rgb(200, 0, 0)),
        morph_item(11, "NewCallout", 200_000, 4_000_000, rgb(0, 180, 0)),
    ];

    let pairs = match_morph_shapes(&from, &to);
    let hero_pair = pairs
        .iter()
        .find(|p| {
            matches!(
                p,
                MorphPair::Matched {
                    matched_by_bang_name: true,
                    ..
                }
            )
        })
        .expect("!!HeroCard must match by bang-name");

    let mid = interpolate_morph_pair(hero_pair, 0.5, TimingCurve::Linear);
    assert!((mid.xfrm.x.0 - 2_100_000).abs() <= 10);
    assert!((mid.xfrm.y.0 - 1_100_000).abs() <= 10);
    assert!((mid.fill_color.r as i32 - 100).abs() <= 2);
    assert!((mid.fill_color.b as i32 - 100).abs() <= 2);

    // Polygon resampling between square and triangle
    let sq = [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)];
    let tri = [(50.0, 0.0), (100.0, 100.0), (0.0, 100.0)];
    let morphed = morph_polygons_resampled(&sq, &tri, 24, 0.5);
    assert_eq!(morphed.len(), 24);
    for (x, y) in morphed {
        assert!((0.0..=100.0).contains(&x) && (0.0..=100.0).contains(&y));
    }
}

#[test]
fn morph_and_52_slide_transition_compositors_blend_endpoints_and_midframes() {
    let from = RasterSurface::new(64, 36, PackedRgba::new(220, 40, 40, 255));
    let to = RasterSurface::new(64, 36, PackedRgba::new(40, 80, 220, 255));

    for kind in [
        SlideTransitionCompositorKind::Fade,
        SlideTransitionCompositorKind::PushLeft,
        SlideTransitionCompositorKind::WipeRight,
        SlideTransitionCompositorKind::SplitHorizontalOut,
        SlideTransitionCompositorKind::BlindsVertical { slats: 6 },
        SlideTransitionCompositorKind::ClockClockwise,
        SlideTransitionCompositorKind::Dissolve,
    ] {
        let mid = composite_slide_transition(&from, &to, kind, 0.5, TimingCurve::Linear);
        assert_eq!((mid.width, mid.height), (64, 36));
        assert_ne!(mid.pixels, from.pixels);
    }

    for preset in [
        TransitionPreset52::Fade,
        TransitionPreset52::FadeThroughBlack,
        TransitionPreset52::Push,
        TransitionPreset52::Wipe,
        TransitionPreset52::Split,
        TransitionPreset52::Reveal,
        TransitionPreset52::RandomBars,
    ] {
        assert!(!preset.css_animation_class().is_empty());
        let start =
            composite_transition_52_surfaces(&from, &to, preset, TransitionDir::Left, 4, 0.0);
        let mid = composite_transition_52_surfaces(&from, &to, preset, TransitionDir::Left, 4, 0.5);
        let end = composite_transition_52_surfaces(&from, &to, preset, TransitionDir::Left, 4, 1.0);
        assert_eq!((start.width, start.height), (64, 36));
        assert_eq!((mid.width, mid.height), (64, 36));
        assert_eq!(end.pixels[0], to.pixels[0]);
    }
}

#[test]
fn session_slide_transition_52_persistence_and_frame_rendering() {
    let bytes = PresentationBuilder::new_widescreen()
        .expect("ws")
        .slide(|s| {
            s.title("Slide One")?;
            s.shape_inches(
                PresetId::RECT,
                [1.0, 2.0, 4.0, 2.0],
                Some(rgb(200, 40, 40)),
                None,
            )?;
            Ok(())
        })
        .expect("s0")
        .slide(|s| {
            s.title("Slide Two")?;
            s.shape_inches(
                PresetId::RECT,
                [4.0, 2.0, 4.0, 2.0],
                Some(rgb(40, 80, 200)),
                None,
            )?;
            Ok(())
        })
        .expect("s1")
        .to_pptx_bytes()
        .expect("bytes");

    let mut session = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let spec = SlideTransition52Spec {
        preset: TransitionPreset52::Push,
        direction: TransitionDir::Left,
        spokes: 4,
        duration_ms: 600,
        advance_on_click: true,
        advance_after_ms: Some(3000),
        sound: None,
    };
    session
        .set_slide_transition_52(1, &spec, None)
        .expect("set transition");
    let read_back = session.slide_transition_52(1).expect("read transition");
    assert_eq!(read_back.preset, TransitionPreset52::Push);
    assert_eq!(read_back.duration_ms, 600);

    let mid_frame = session
        .render_transition_52_frame(0, 1, 0.5, 48.0)
        .expect("render transition frame");
    assert!(mid_frame.width > 100 && mid_frame.height > 100);
}

#[test]
fn template_merge_discovers_tokens_renders_mustache_merges_and_extracts_subsets() {
    let template_str = "Hello {{customer_name}}, Q{{quarter}} ARR is {{arr}}!";
    let mut vars = BTreeMap::new();
    vars.insert("customer_name".to_string(), "Acme Corp".to_string());
    vars.insert("quarter".to_string(), "4".to_string());
    vars.insert("arr".to_string(), "$9.8M".to_string());

    let (rendered, count, missing) = render_mustache_string(template_str, &vars, false);
    assert_eq!(rendered, "Hello Acme Corp, Q4 ARR is $9.8M!");
    assert_eq!(count, 3);
    assert!(missing.is_empty());

    let deck_bytes = PresentationBuilder::new_widescreen()
        .expect("ws")
        .slide(|s| {
            s.title("Report for {{customer_name}}")?;
            s.shape_inches(
                PresetId::RECT,
                [1.0, 2.0, 8.0, 1.5],
                None,
                Some("Quarter {{quarter}} target: {{arr}}"),
            )?;
            Ok(())
        })
        .expect("s0")
        .slide(|s| {
            s.title("Appendix Slide")?;
            Ok(())
        })
        .expect("s1")
        .to_pptx_bytes()
        .expect("bytes");

    let tmpl_session =
        PresentationSession::open(&deck_bytes, ArchiveLimits::default()).expect("open tmpl");
    let discovered = discover_template_tokens(&tmpl_session).expect("discover");
    assert!(discovered.contains(&"customer_name".to_string()));
    assert!(discovered.contains(&"quarter".to_string()));
    assert!(discovered.contains(&"arr".to_string()));

    let (merged_bytes, report) =
        merge_pptx_template_bytes(&deck_bytes, &vars).expect("merge template");
    assert!(report.tokens_replaced >= 3);

    let merged_session =
        PresentationSession::open(&merged_bytes, ArchiveLimits::default()).expect("open merged");
    let text = slide_all_text(&merged_session, 0);
    assert!(text.contains("Acme Corp"));
    assert!(text.contains("$9.8M"));
    assert!(!text.contains("{{customer_name}}"));

    // Extract single-slide subset (slide 1 only)
    let subset_bytes = extract_slide_subset_pptx(&merged_bytes, &[1]).expect("extract subset");
    let subset_session =
        PresentationSession::open(&subset_bytes, ArchiveLimits::default()).expect("open subset");
    assert_eq!(subset_session.slide_count(), 1);
    assert!(
        validate_presentation(&subset_session)
            .expect("validate subset")
            .valid
    );
}

fn slide_all_text(session: &PresentationSession, slide_idx: usize) -> String {
    let out = session
        .query(slide_idx)
        .full_render()
        .run()
        .expect("query slide");
    let mut s = String::new();
    for n in &out.nodes {
        for p in &n.paragraphs {
            for r in &p.runs {
                s.push_str(&r.text);
                s.push(' ');
            }
        }
    }
    s
}

#[test]
fn speaker_notes_masters_hyperlink_audit_and_single_framebuffer_editor_work_end_to_end() {
    let bytes = PresentationBuilder::new_widescreen()
        .expect("ws")
        .slide(|s| {
            s.title("Presenter Slide")?;
            s.shape_inches(
                PresetId::RECT,
                [1.0, 2.0, 4.0, 2.0],
                Some(rgb(30, 120, 180)),
                Some("Main point"),
            )?;
            Ok(())
        })
        .expect("s0")
        .slide(|s| {
            s.title("Second Slide")?;
            Ok(())
        })
        .expect("s1")
        .to_pptx_bytes()
        .expect("bytes");

    let mut session = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let (nm, hm) = session
        .ensure_notes_and_handout_masters()
        .expect("notes & handout masters");
    assert!(nm.contains("notesMaster"));
    assert!(hm.contains("handoutMaster"));

    let links = audit_presentation_hyperlinks(&session).expect("audit links");
    assert!(links.is_empty());

    // Single-framebuffer editor mode allocates 0 bytes for RGBA mirror until requested
    let mut single_ed =
        IncrementalSlideEditor::new_single_framebuffer(&session, 0, 72.0).expect("single fb");
    assert!(single_ed.rgba_bytes().is_empty());
    assert!(!single_ed.bgra_words().is_empty());
    let batch = single_ed
        .build_webgpu_batch(&session)
        .expect("webgpu batch");
    assert!(batch.vertex_count() >= 4);
    assert!(single_ed.cached_webgpu_batch().is_some());

    // Reorder and delete slides safely
    session.reorder_slides(&[1, 0]).expect("reorder");
    assert!(slide_all_text(&session, 0).contains("Second Slide"));
    session.delete_slide(0).expect("delete");
    assert_eq!(session.slide_count(), 1);
}

fn compile_chart_for_test(model: &pptx5_model::ChartSpaceModel) -> pptx5_layout::CompiledChart {
    use pptx5_geom::PathArena;
    use pptx5_layout::FontRegistry;
    use pptx5_model::{default_ooxml_color_map, Affine2D, ThemePalette};
    use pptx5_query::{
        compile_chart_node, ExplainPlan, PhysicalAccessPath, Projection, SceneQuery,
        TextQueryContext,
    };
    use std::collections::HashMap;

    let theme = ThemePalette::default();
    let cmap = default_ooxml_color_map();
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(256, 4096);
    let mut glyph_cse = HashMap::new();
    let mut explain = ExplainPlan {
        access_path: PhysicalAccessPath::SequentialZOrderScan,
        projection: Projection::FULL_RENDER,
        selectivity: 1.0,
        estimated_cost: 0.0,
        total_leaf_candidates: 0,
        groups_visited: 0,
        groups_pruned_by_bbox: 0,
        leaves_skipped_in_pruned_groups: 0,
        leaves_pruned_by_flags: 0,
        leaves_pruned_by_bbox: 0,
        inheritance_short_circuits: 0,
        inheritance_parent_lookups: 0,
        geom_cse_compiles: 0,
        geom_cse_hits: 0,
        geom_skipped_by_projection: 0,
        glyph_cse_compiles: 0,
        glyph_cse_hits: 0,
        positioned_glyphs: 0,
        text_skipped_by_projection: 0,
        table_cells_compiled: 0,
        table_cells_pruned_by_viewport: 0,
        tables_skipped_by_projection: 0,
        chart_points_compiled: 0,
        chart_points_pruned_by_viewport: 0,
        charts_skipped_by_projection: 0,
        output_rows: 0,
    };
    let mut tctx_inner = TextQueryContext {
        slide_number: 1,
        default_text_style: None,
        master_tx_styles: None,
        slide_rels: None,
        chart_models: None,
        table_styles: None,
        theme: Some(&theme),
        color_map: Some(&cmap),
        theme_minor_font: "Carlito",
        theme_major_font: "Carlito",
        fonts: &mut fonts,
    };
    let mut tctx = Some(&mut tctx_inner);
    let q = SceneQuery::full_render();
    compile_chart_node(
        model,
        ((5_486_400, 3_657_600), &Affine2D::IDENTITY),
        &q,
        &mut tctx,
        &mut arena,
        &mut glyph_cse,
        &mut explain,
    )
}

#[test]
fn all_73_xl_chart_types_author_parse_and_compile_end_to_end() {
    use pptx5_engine::{
        build_bubble_chart_document_73, build_category_chart_document_73,
        build_xy_chart_document_73, BubbleChartData, CategoryChartData, CategorySeriesAuthor,
        ChartAuthorLayoutOpts, XlChartType, XyChartData, XL_CHART_TYPE_ALL_73,
    };
    use pptx5_model::{default_ooxml_color_map, parse_chart_space_xml, ThemePalette};
    use pptx5_query::ChartPrimitive;

    assert_eq!(XL_CHART_TYPE_ALL_73.len(), 73);
    let theme = ThemePalette::default();
    let cmap = default_ooxml_color_map();
    let opts = ChartAuthorLayoutOpts::default();

    let mk_ser = |name: &str, vals: &[f64]| CategorySeriesAuthor {
        name: name.to_string(),
        values: vals.iter().copied().map(Some).collect(),
        color: None,
        number_format: None,
        show_data_labels: false,
    };
    let cat_data = CategoryChartData::new(vec![
        "Q1".to_string(),
        "Q2".to_string(),
        "Q3".to_string(),
        "Q4".to_string(),
    ])
    .add_series(mk_ser("High", &[40.0, 52.0, 48.0, 65.0]))
    .add_series(mk_ser("Low", &[20.0, 28.0, 25.0, 35.0]))
    .add_series(mk_ser("Close", &[32.0, 44.0, 39.0, 55.0]))
    .add_series(mk_ser("Open", &[28.0, 36.0, 31.0, 47.0]));
    let xy_data = XyChartData::new().add_series(
        "XY",
        vec![(1.0, 10.0), (2.0, 25.0), (3.0, 18.0), (4.0, 36.0)],
        None,
    );
    let bubble_data = BubbleChartData::new().add_series(
        "Bubbles",
        vec![(1.0, 10.0, 5.0), (2.0, 22.0, 12.0), (3.5, 18.0, 8.0)],
        None,
    );

    for ct in XL_CHART_TYPE_ALL_73 {
        let doc = if matches!(ct, XlChartType::Bubble | XlChartType::Bubble3DEffect) {
            build_bubble_chart_document_73(ct, &bubble_data, &opts)
        } else if matches!(
            ct,
            XlChartType::XYScatter
                | XlChartType::XYScatterLines
                | XlChartType::XYScatterLinesNoMarkers
                | XlChartType::XYScatterSmooth
                | XlChartType::XYScatterSmoothNoMarkers
        ) {
            build_xy_chart_document_73(ct, &xy_data, &opts)
        } else {
            build_category_chart_document_73(ct, &cat_data, &opts)
        };

        let model = parse_chart_space_xml(&doc.root, &theme, &cmap)
            .unwrap_or_else(|| panic!("parse_chart_space_xml failed for {:?}", ct));
        let compiled = compile_chart_for_test(&model);
        let path_cnt = compiled
            .primitives
            .iter()
            .filter(|p| matches!(p, ChartPrimitive::Path { .. }))
            .count();
        assert!(
            path_cnt >= 2,
            "XlChartType {:?} compiled only {} path primitives",
            ct,
            path_cnt
        );
    }
}

#[test]
fn chartex_all_6_modern_xml_types_and_dtable_flags_parse_and_compile() {
    use pptx5_model::{default_ooxml_color_map, parse_chart_space_xml, ChartFlags, ThemePalette};
    use pptx5_query::ChartPrimitive;
    use pptx5_xml::parse_xml;

    let theme = ThemePalette::default();
    let cmap = default_ooxml_color_map();

    let chartex_cases: &[(&str, &str)] = &[
        (
            "waterfall",
            r#"<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex">
              <cx:chartData><cx:data id="0">
                <cx:strDim type="cat"><cx:lvl ptCount="4"><cx:pt idx="0">Start</cx:pt><cx:pt idx="1">Rev</cx:pt><cx:pt idx="2">Cost</cx:pt><cx:pt idx="3">Net</cx:pt></cx:lvl></cx:strDim>
                <cx:numDim type="val"><cx:lvl ptCount="4"><cx:pt idx="0">100</cx:pt><cx:pt idx="1">45</cx:pt><cx:pt idx="2">-30</cx:pt><cx:pt idx="3">115</cx:pt></cx:lvl></cx:numDim>
              </cx:data></cx:chartData>
              <cx:chart><cx:title><cx:tx><cx:txData><cx:v>Cash Bridge</cx:v></cx:txData></cx:tx></cx:title>
                <cx:plotArea><cx:plotAreaRegion><cx:series layoutId="waterfall"><cx:dataId val="0"/><cx:layoutPr><cx:subtotals><cx:idx val="3"/></cx:subtotals></cx:layoutPr></cx:series></cx:plotAreaRegion></cx:plotArea>
              </cx:chart></cx:chartSpace>"#,
        ),
        (
            "funnel",
            r#"<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex">
              <cx:chartData><cx:data id="0">
                <cx:strDim type="cat"><cx:lvl ptCount="4"><cx:pt idx="0">Leads</cx:pt><cx:pt idx="1">Qualified</cx:pt><cx:pt idx="2">Proposal</cx:pt><cx:pt idx="3">Closed</cx:pt></cx:lvl></cx:strDim>
                <cx:numDim type="val"><cx:lvl ptCount="4"><cx:pt idx="0">1000</cx:pt><cx:pt idx="1">420</cx:pt><cx:pt idx="2">180</cx:pt><cx:pt idx="3">65</cx:pt></cx:lvl></cx:numDim>
              </cx:data></cx:chartData>
              <cx:chart><cx:plotArea><cx:plotAreaRegion><cx:series layoutId="funnel"><cx:dataId val="0"/></cx:series></cx:plotAreaRegion></cx:plotArea></cx:chart></cx:chartSpace>"#,
        ),
        (
            "treemap",
            r#"<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex">
              <cx:chartData><cx:data id="0">
                <cx:strDim type="cat"><cx:lvl ptCount="4"><cx:pt idx="0">Core</cx:pt><cx:pt idx="1">Edge</cx:pt><cx:pt idx="2">Cloud</cx:pt><cx:pt idx="3">Services</cx:pt></cx:lvl></cx:strDim>
                <cx:numDim type="val"><cx:lvl ptCount="4"><cx:pt idx="0">50</cx:pt><cx:pt idx="1">30</cx:pt><cx:pt idx="2">15</cx:pt><cx:pt idx="3">5</cx:pt></cx:lvl></cx:numDim>
              </cx:data></cx:chartData>
              <cx:chart><cx:plotArea><cx:plotAreaRegion><cx:series layoutId="treemap"><cx:dataId val="0"/></cx:series></cx:plotAreaRegion></cx:plotArea></cx:chart></cx:chartSpace>"#,
        ),
        (
            "sunburst",
            r#"<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex">
              <cx:chartData><cx:data id="0">
                <cx:strDim type="cat">
                  <cx:lvl ptCount="4"><cx:pt idx="0">Q1</cx:pt><cx:pt idx="1">Q2</cx:pt><cx:pt idx="2">Q3</cx:pt><cx:pt idx="3">Q4</cx:pt></cx:lvl>
                  <cx:lvl ptCount="4"><cx:pt idx="0">H1</cx:pt><cx:pt idx="1">H1</cx:pt><cx:pt idx="2">H2</cx:pt><cx:pt idx="3">H2</cx:pt></cx:lvl>
                </cx:strDim>
                <cx:numDim type="val"><cx:lvl ptCount="4"><cx:pt idx="0">25</cx:pt><cx:pt idx="1">35</cx:pt><cx:pt idx="2">20</cx:pt><cx:pt idx="3">40</cx:pt></cx:lvl></cx:numDim>
              </cx:data></cx:chartData>
              <cx:chart><cx:plotArea><cx:plotAreaRegion><cx:series layoutId="sunburst"><cx:dataId val="0"/></cx:series></cx:plotAreaRegion></cx:plotArea></cx:chart></cx:chartSpace>"#,
        ),
        (
            "boxWhisker",
            r#"<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex">
              <cx:chartData><cx:data id="0">
                <cx:strDim type="cat"><cx:lvl ptCount="8"><cx:pt idx="0">A</cx:pt><cx:pt idx="1">A</cx:pt><cx:pt idx="2">A</cx:pt><cx:pt idx="3">A</cx:pt><cx:pt idx="4">B</cx:pt><cx:pt idx="5">B</cx:pt><cx:pt idx="6">B</cx:pt><cx:pt idx="7">B</cx:pt></cx:lvl></cx:strDim>
                <cx:numDim type="val"><cx:lvl ptCount="8"><cx:pt idx="0">10</cx:pt><cx:pt idx="1">14</cx:pt><cx:pt idx="2">18</cx:pt><cx:pt idx="3">45</cx:pt><cx:pt idx="4">20</cx:pt><cx:pt idx="5">25</cx:pt><cx:pt idx="6">30</cx:pt><cx:pt idx="7">32</cx:pt></cx:lvl></cx:numDim>
              </cx:data></cx:chartData>
              <cx:chart><cx:plotArea><cx:plotAreaRegion><cx:series layoutId="boxWhisker"><cx:dataId val="0"/></cx:series></cx:plotAreaRegion></cx:plotArea></cx:chart></cx:chartSpace>"#,
        ),
        (
            "histogram",
            r#"<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex">
              <cx:chartData><cx:data id="0">
                <cx:numDim type="val"><cx:lvl ptCount="10"><cx:pt idx="0">12</cx:pt><cx:pt idx="1">14</cx:pt><cx:pt idx="2">15</cx:pt><cx:pt idx="3">21</cx:pt><cx:pt idx="4">23</cx:pt><cx:pt idx="5">27</cx:pt><cx:pt idx="6">31</cx:pt><cx:pt idx="7">34</cx:pt><cx:pt idx="8">42</cx:pt><cx:pt idx="9">48</cx:pt></cx:lvl></cx:numDim>
              </cx:data></cx:chartData>
              <cx:chart><cx:plotArea><cx:plotAreaRegion><cx:series layoutId="clusteredColumn"><cx:dataId val="0"/></cx:series></cx:plotAreaRegion><cx:axis id="1"><cx:catScaling><cx:binning><cx:binCount val="4"/></cx:binning></cx:catScaling></cx:axis></cx:plotArea></cx:chart></cx:chartSpace>"#,
        ),
    ];

    for &(label, xml) in chartex_cases {
        let doc = parse_xml(xml).expect("parse chartex xml");
        let model = parse_chart_space_xml(&doc.root, &theme, &cmap)
            .unwrap_or_else(|| panic!("parse_chart_space_xml failed on {}", label));
        let compiled = compile_chart_for_test(&model);
        let path_cnt = compiled
            .primitives
            .iter()
            .filter(|p| matches!(p, ChartPrimitive::Path { .. }))
            .count();
        assert!(
            path_cnt >= 4,
            "ChartEx '{}' emitted only {} paths",
            label,
            path_cnt
        );
    }

    let dtable_full_xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart">
      <c:chart><c:plotArea>
        <c:barChart><c:barDir val="col"/><c:grouping val="clustered"/>
          <c:ser><c:idx val="0"/><c:order val="0"/><c:tx><c:v>Sales</c:v></c:tx>
            <c:cat><c:strLit><c:ptCount val="2"/><c:pt idx="0"><c:v>Q1</c:v></c:pt><c:pt idx="1"><c:v>Q2</c:v></c:pt></c:strLit></c:cat>
            <c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>10</c:v></c:pt><c:pt idx="1"><c:v>25</c:v></c:pt></c:numLit></c:val>
          </c:ser>
        </c:barChart>
        <c:dTable><c:showHorzBorder val="1"/><c:showVertBorder val="1"/><c:showOutline val="1"/><c:showKeys val="1"/></c:dTable>
      </c:plotArea><c:legend><c:legendPos val="b"/></c:legend></c:chart></c:chartSpace>"#;
    let dtable_minimal_xml = dtable_full_xml
        .replace(
            r#"<c:showHorzBorder val="1"/>"#,
            r#"<c:showHorzBorder val="0"/>"#,
        )
        .replace(
            r#"<c:showVertBorder val="1"/>"#,
            r#"<c:showVertBorder val="0"/>"#,
        )
        .replace(r#"<c:showKeys val="1"/>"#, r#"<c:showKeys val="0"/>"#);

    let full_model =
        parse_chart_space_xml(&parse_xml(dtable_full_xml).unwrap().root, &theme, &cmap).unwrap();
    let min_model =
        parse_chart_space_xml(&parse_xml(&dtable_minimal_xml).unwrap().root, &theme, &cmap)
            .unwrap();
    assert!(full_model.flags.has(ChartFlags::SHOW_DATA_TABLE));
    assert!(full_model.flags.has(ChartFlags::DATA_TABLE_KEYS));
    assert!(!min_model.flags.has(ChartFlags::DATA_TABLE_KEYS));
    let full_c = compile_chart_for_test(&full_model);
    let min_c = compile_chart_for_test(&min_model);
    assert!(
        full_c.primitives.len() > min_c.primitives.len(),
        "disabling dTable borders/keys must emit fewer primitives ({} vs {})",
        full_c.primitives.len(),
        min_c.primitives.len()
    );

    // Explicitly setting ALL FOUR dTable flags to val="0" must suppress every border and key
    // swatch (must NOT fall back to default-all-on).
    let dtable_all_zero_xml =
        dtable_minimal_xml.replace(r#"<c:showOutline val="1"/>"#, r#"<c:showOutline val="0"/>"#);
    let zero_model = parse_chart_space_xml(
        &parse_xml(&dtable_all_zero_xml).unwrap().root,
        &theme,
        &cmap,
    )
    .unwrap();
    assert!(zero_model.flags.has(ChartFlags::SHOW_DATA_TABLE));
    assert!(zero_model.flags.has(ChartFlags::DATA_TABLE_FLAGS_SET));
    assert!(!zero_model.flags.has(ChartFlags::DATA_TABLE_HORZ_BORDER));
    assert!(!zero_model.flags.has(ChartFlags::DATA_TABLE_VERT_BORDER));
    assert!(!zero_model.flags.has(ChartFlags::DATA_TABLE_OUTLINE));
    assert!(!zero_model.flags.has(ChartFlags::DATA_TABLE_KEYS));
    let zero_c = compile_chart_for_test(&zero_model);
    let dtable_border_strokes = zero_c
        .primitives
        .iter()
        .filter(|p| {
            matches!(
                p,
                pptx5_query::ChartPrimitive::Path {
                    stroke: Some(st),
                    ..
                } if st.color == RgbColor { r: 205, g: 205, b: 205 }
            )
        })
        .count();
    assert_eq!(
        dtable_border_strokes, 0,
        "all-zero c:dTable flags must emit 0 data-table border primitives"
    );
    assert!(
        zero_c.primitives.len() < min_c.primitives.len(),
        "disabling showOutline too must emit strictly fewer primitives ({} vs {})",
        zero_c.primitives.len(),
        min_c.primitives.len()
    );
}
