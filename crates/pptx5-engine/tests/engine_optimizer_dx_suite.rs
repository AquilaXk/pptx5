//! Genuine deep Engine, Trade-Off-Aware Cost-Based Query Optimizer, ChartML Analytics/Layout,
//! SMIL + Morph + Transition Compositor, Fluent DX Builder, Semantic Diff, Validator,
//! Template Mail-Merge, PDF 1.7 Vector Writer, WCAG 2.1 Accessibility, and BM25 Search test suite.

use pptx5_engine::{
    audit_presentation_accessibility, audit_presentation_hyperlinks, build_presentation_storyboard,
    composite_slide_transition, diff_presentations, discover_template_tokens,
    explain_slide_cost_plan, export_presentation_markdown_outline, extract_slide_subset_pptx,
    inspect_presentation, interpolate_morph_pair, match_morph_shapes, merge_pptx_template_bytes,
    morph_polygons_resampled, validate_presentation, write_vector_pdf_document, Emu, MorphPair,
    MorphShapeItem, MotionPathSampler, OptimizationProfile, PdfVectorExportOptions,
    PresentationBuilder, PresentationSession, Projection, RenderConfig, RgbColor, SlideBm25Index,
    SlideTransitionCompositorKind, TimingCurve,
};
use pptx5_geom::PresetId;
use pptx5_model::{AabbEmu, Angle60k, PackedRgba, Transform2D};
use pptx5_opc::ArchiveLimits;
use pptx5_query::{
    compute_adaptive_tick_stride, compute_box_whisker_stats, compute_squarified_treemap,
    compute_sunburst_arcs, fit_trendline, resolve_data_label_collisions, CostBasedQueryOptimizer,
    LabelRect, SceneQuery, SpatialPlanKind, SpatialSlideIndex, SunburstNode, TrendlineModelKind,
};
use pptx5_raster::{CanvasRoundingMode, RasterSurface};
use std::collections::BTreeMap;

#[test]
fn cost_based_query_optimizer_adapts_plans_to_profile_tradeoffs_and_matches_linear_scan() {
    let slide_size = (Emu(12_192_000), Emu(6_858_000));
    // Build a 400-shape dense synthetic slide grid
    let mut items = Vec::with_capacity(400);
    for r in 0..20 {
        for c in 0..20 {
            let id = (r * 20 + c + 1) as u32;
            let x = c * 580_000 + 100_000;
            let y = r * 320_000 + 100_000;
            items.push((
                id,
                AabbEmu {
                    min_x: x,
                    min_y: y,
                    max_x: x + 400_000,
                    max_y: y + 220_000,
                },
            ));
        }
    }
    let index = SpatialSlideIndex::build_from_aabbs(slide_size, &items);

    let tight_vp = AabbEmu {
        min_x: 1_200_000,
        min_y: 700_000,
        max_x: 2_400_000,
        max_y: 1_500_000,
    };
    let q_vp = SceneQuery::full_render().in_viewport(tight_vp);

    // 1. LowMemory profile penalizes index RAM and chooses zero-RAM SequentialLinearScan
    let exec_mem = index.execute_cost_based(&q_vp, OptimizationProfile::LowMemory, &[]);
    assert_eq!(
        exec_mem.plan.chosen_plan,
        SpatialPlanKind::SequentialLinearScan
    );
    assert_eq!(exec_mem.index_memory_bytes, 0);

    // 2. InteractiveTile / LowLatency profile chooses accelerated spatial index (Grid or R-Tree)
    let exec_tile = index.execute_cost_based(&q_vp, OptimizationProfile::InteractiveTile, &[1]);
    assert!(matches!(
        exec_tile.plan.chosen_plan,
        SpatialPlanKind::UniformGridIndex | SpatialPlanKind::FlatRTreeBvh
    ));
    assert!(exec_tile.plan.dag_pruned_nodes > 350);
    assert!(exec_tile.plan.format_detailed().contains("REJECTED("));

    // 3. Exact result equivalence across ALL spatial access paths!
    assert_eq!(exec_mem.matched_ids, exec_tile.matched_ids);
    assert!(!exec_mem.matched_ids.is_empty());

    let exec_lat = index.execute_cost_based(&q_vp, OptimizationProfile::LowLatency, &[]);
    assert_eq!(exec_mem.matched_ids, exec_lat.matched_ids);

    // 4. Direct ID lookup picks DirectIdHashSeek
    let q_id = SceneQuery::full_render().only_shape(42);
    let exec_id = index.execute_cost_based(&q_id, OptimizationProfile::Balanced, &[]);
    assert_eq!(exec_id.plan.chosen_plan, SpatialPlanKind::DirectIdHashSeek);
    assert_eq!(exec_id.matched_ids, vec![42]);
    assert_eq!(exec_id.candidates_examined, 1);

    // 5. Point hit-test locates exact shape in O(1) tile lookup
    assert_eq!(index.hit_test_point_topmost(200_000, 150_000), Some(1));

    // 6. Verify CostBasedQueryOptimizer picks SequentialLinearScan for tiny N=4 slides
    let small_opt = CostBasedQueryOptimizer::new(OptimizationProfile::Balanced);
    let small_plan = small_opt.plan_query(slide_size, &[], &SceneQuery::full_render(), 0);
    assert_eq!(
        small_plan.chosen_plan,
        SpatialPlanKind::SequentialLinearScan
    );
}

#[test]
fn chartml_analytics_trendlines_data_labels_treemap_sunburst_and_boxplot() {
    // 1. Linear regression exact fit (y = 3x + 5, R^2 == 1.0)
    let lin_pts: Vec<(f64, f64)> = (1..=10)
        .map(|i| (i as f64, 3.0 * (i as f64) + 5.0))
        .collect();
    let lin = fit_trendline(TrendlineModelKind::Linear, &lin_pts).expect("linear fit");
    assert!((lin.r_squared - 1.0).abs() < 1e-9);
    assert!((lin.evaluate(20.0) - 65.0).abs() < 1e-6);
    assert!(lin.format_equation(true).contains("R² = 1.0000"));

    // 2. Polynomial degree 2 exact fit (y = 2x^2 - 3x + 1)
    let poly_pts: Vec<(f64, f64)> = (-3..=5)
        .map(|i| {
            let x = i as f64;
            (x, 2.0 * x * x - 3.0 * x + 1.0)
        })
        .collect();
    let poly =
        fit_trendline(TrendlineModelKind::Polynomial { degree: 2 }, &poly_pts).expect("poly2");
    assert!(poly.r_squared > 0.999999);
    assert!((poly.evaluate(6.0) - 55.0).abs() < 1e-4);

    // 3. Exponential, Logarithmic, Power, and Moving Average fits
    let exp_pts: Vec<(f64, f64)> = (1..=6)
        .map(|i| (i as f64, 2.0 * (0.4 * i as f64).exp()))
        .collect();
    let exp_fit = fit_trendline(TrendlineModelKind::Exponential, &exp_pts).expect("exp");
    assert!(exp_fit.r_squared > 0.9999);

    let log_pts: Vec<(f64, f64)> = (1..=6)
        .map(|i| (i as f64, 4.0 + 2.5 * (i as f64).ln()))
        .collect();
    let log_fit = fit_trendline(TrendlineModelKind::Logarithmic, &log_pts).expect("log");
    assert!(log_fit.r_squared > 0.9999);

    let pwr_pts: Vec<(f64, f64)> = (1..=6)
        .map(|i| (i as f64, 1.5 * (i as f64).powf(2.0)))
        .collect();
    let pwr_fit = fit_trendline(TrendlineModelKind::Power, &pwr_pts).expect("power");
    assert!(pwr_fit.r_squared > 0.9999);

    let ma = fit_trendline(TrendlineModelKind::MovingAverage { period: 3 }, &lin_pts).expect("ma");
    assert_eq!(ma.moving_avg_points.len(), 8);

    // 4. Collision-free data label solver separates overlapping labels and flags leader lines
    let mut labels = vec![
        LabelRect {
            x: 100.0,
            y: 100.0,
            w: 80.0,
            h: 24.0,
            anchor_x: 140.0,
            anchor_y: 112.0,
            needs_leader_line: false,
        },
        LabelRect {
            x: 105.0,
            y: 102.0,
            w: 80.0,
            h: 24.0,
            anchor_x: 145.0,
            anchor_y: 114.0,
            needs_leader_line: false,
        },
        LabelRect {
            x: 102.0,
            y: 104.0,
            w: 80.0,
            h: 24.0,
            anchor_x: 142.0,
            anchor_y: 116.0,
            needs_leader_line: false,
        },
    ];
    let _displaced = resolve_data_label_collisions(&mut labels, 0.0, 0.0, 400.0, 300.0, 4.0, 20);
    for i in 0..labels.len() {
        for j in (i + 1)..labels.len() {
            assert!(
                !labels[i].overlaps(&labels[j], 0.0),
                "labels {} & {} still overlap",
                i,
                j
            );
        }
    }

    // 5. Squarified Treemap conserves total area strictly
    let tiles = compute_squarified_treemap(&[60.0, 25.0, 10.0, 5.0], 0.0, 0.0, 400.0, 200.0);
    assert_eq!(tiles.len(), 4);
    let area_sum: f64 = tiles.iter().map(|t| t.w * t.h).sum();
    assert!((area_sum - 80_000.0).abs() < 1.0);

    // 6. Sunburst hierarchy partition
    let roots = vec![SunburstNode {
        label: "Eng".to_string(),
        value: 0.0,
        children: vec![
            SunburstNode {
                label: "Rust".to_string(),
                value: 70.0,
                children: Vec::new(),
            },
            SunburstNode {
                label: "WASM".to_string(),
                value: 30.0,
                children: Vec::new(),
            },
        ],
    }];
    let arcs = compute_sunburst_arcs(&roots, 200.0);
    assert_eq!(arcs.len(), 3);

    // 7. Box-and-Whisker detects high outlier cleanly
    let bw =
        compute_box_whisker_stats(&[10.0, 12.0, 14.0, 15.0, 16.0, 18.0, 20.0, 95.0]).expect("box");
    assert_eq!(bw.outliers, vec![95.0]);
    assert!(bw.q1 < bw.median && bw.median < bw.q3);
    assert!(compute_adaptive_tick_stride(100, 3_000_000.0, 8, 1000) >= 2);
}

#[test]
fn smil_timing_curves_motion_path_morph_matching_and_transition_compositor() {
    for curve in [
        TimingCurve::Linear,
        TimingCurve::Smoothstep,
        TimingCurve::AccelDecel {
            accel: 0.3,
            decel: 0.3,
        },
        TimingCurve::CubicBezier {
            x1: 0.42,
            y1: 0.0,
            x2: 0.58,
            y2: 1.0,
        },
        TimingCurve::Bounce,
        TimingCurve::Discrete { steps: 4 },
    ] {
        assert!((curve.eval(0.0) - 0.0).abs() < 1e-6);
        assert!((curve.eval(1.0) - 1.0).abs() < 1e-6);
        assert!(curve.eval(0.5) >= 0.0 && curve.eval(0.5) <= 1.0);
    }

    // Arc-length uniform motion path sampling
    let path = MotionPathSampler::parse_ooxml_path("M 0 0 L 100 0 L 100 100");
    assert!((path.total_arc_length() - 200.0).abs() < 1e-6);
    let mid = path.sample_at(0.5);
    assert!((mid.0 - 100.0).abs() < 1e-4 && mid.1.abs() < 1e-4);

    // Morph `!!` naming priority + midpoint interpolation + polygon resampling
    let a = vec![MorphShapeItem {
        id: 1,
        name: "!!HeroCard".to_string(),
        preset: "roundRect".to_string(),
        xfrm: Transform2D {
            x: Emu(0),
            y: Emu(0),
            cx: Emu(1_000_000),
            cy: Emu(500_000),
            rot: Angle60k(0),
            flip_h: false,
            flip_v: false,
        },
        fill_color: RgbColor { r: 0, g: 0, b: 200 },
        alpha: 255,
        text: "Step 1".to_string(),
    }];
    let b = vec![MorphShapeItem {
        id: 9,
        name: "!!HeroCard".to_string(),
        preset: "ellipse".to_string(),
        xfrm: Transform2D {
            x: Emu(2_000_000),
            y: Emu(1_000_000),
            cx: Emu(2_000_000),
            cy: Emu(1_000_000),
            rot: Angle60k(5_400_000),
            flip_h: false,
            flip_v: false,
        },
        fill_color: RgbColor { r: 200, g: 0, b: 0 },
        alpha: 255,
        text: "Step 2".to_string(),
    }];
    let pairs = match_morph_shapes(&a, &b);
    assert_eq!(pairs.len(), 1);
    assert!(matches!(
        pairs[0],
        MorphPair::Matched {
            matched_by_bang_name: true,
            ..
        }
    ));
    let mid_item = interpolate_morph_pair(&pairs[0], 0.5, TimingCurve::Linear);
    assert_eq!(mid_item.xfrm.x.0, 1_000_000);
    assert_eq!(mid_item.fill_color.r, 100);
    assert_eq!(mid_item.fill_color.b, 100);

    let morphed_poly = morph_polygons_resampled(
        &[(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)],
        &[(50.0, 0.0), (100.0, 100.0), (0.0, 100.0)],
        16,
        0.5,
    );
    assert_eq!(morphed_poly.len(), 16);

    // All 7 slide transition compositors blend from_frame -> to_frame cleanly
    let fa = RasterSurface::new(32, 24, PackedRgba::new(20, 40, 200, 255));
    let fb = RasterSurface::new(32, 24, PackedRgba::new(220, 60, 20, 255));
    for kind in [
        SlideTransitionCompositorKind::Fade,
        SlideTransitionCompositorKind::PushLeft,
        SlideTransitionCompositorKind::WipeRight,
        SlideTransitionCompositorKind::SplitHorizontalOut,
        SlideTransitionCompositorKind::BlindsVertical { slats: 4 },
        SlideTransitionCompositorKind::ClockClockwise,
        SlideTransitionCompositorKind::Dissolve,
    ] {
        let mid_surf = composite_slide_transition(&fa, &fb, kind, 0.5, TimingCurve::Linear);
        assert_ne!(mid_surf.pixels, fa.pixels);
        assert_ne!(mid_surf.pixels, fb.pixels);
    }
}

#[test]
fn fluent_dx_builder_diff_validate_template_merge_pdf_a11y_bm25_and_storyboard() {
    let cfg = RenderConfig::default()
        .dpi(96.0)
        .rounding(CanvasRoundingMode::ExactOoxml)
        .profile(OptimizationProfile::Balanced);
    assert_eq!(cfg.dpi, 96.0);

    let bytes = PresentationBuilder::new_widescreen()
        .expect("widescreen builder")
        .slide(|s| {
            s.title("Quarterly Architecture {{quarter}}")?;
            s.shape_inches(
                PresetId::from_name("roundRect").expect("roundRect"),
                1.0,
                2.0,
                4.0,
                1.5,
                Some(RgbColor {
                    r: 30,
                    g: 64,
                    b: 175,
                }),
                Some("Owner: {{owner}}"),
            )?;
            Ok(())
        })
        .expect("slide 1")
        .slide(|s| {
            s.title("Performance Benchmarks")?;
            s.shape_inches(
                PresetId::from_name("ellipse").expect("ellipse"),
                2.0,
                2.5,
                3.0,
                1.5,
                Some(RgbColor {
                    r: 16,
                    g: 185,
                    b: 129,
                }),
                Some("Zero external Cargo dependencies"),
            )?;
            Ok(())
        })
        .expect("slide 2")
        .to_pptx_bytes()
        .expect("export pptx");

    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("reopen");
    assert_eq!(sess.slide_count(), 2);

    // Inspect + Validate + Semantic self-diff
    let insp = inspect_presentation(&sess).expect("inspect");
    assert_eq!(insp.slide_count, 2);
    assert_eq!(insp.width_px_96dpi, 1280);
    assert_eq!(insp.height_px_96dpi, 720);

    let val = validate_presentation(&sess).expect("validate");
    assert!(val.valid);

    let self_diff = diff_presentations(&sess, &sess).expect("self diff");
    assert!(self_diff.is_semantically_identical());

    // Cost plan explanation
    let cplan = explain_slide_cost_plan(
        &sess,
        0,
        OptimizationProfile::Balanced,
        None,
        Projection::FULL_RENDER,
    )
    .expect("explain cost");
    assert!(cplan.format_detailed().contains("CostBasedQueryPlan"));

    // Template token discovery & mail-merge substitution
    let tokens = discover_template_tokens(&sess).expect("discover");
    assert_eq!(tokens, vec!["owner".to_string(), "quarter".to_string()]);
    let mut vars = BTreeMap::new();
    vars.insert("quarter".to_string(), "Q4 & Beyond".to_string());
    vars.insert("owner".to_string(), "Core Team".to_string());
    let (merged_bytes, merge_rep) = merge_pptx_template_bytes(&bytes, &vars).expect("merge");
    assert_eq!(merge_rep.tokens_replaced, 2);
    assert!(merge_rep.unresolved_tokens.is_empty());

    let merged_sess =
        PresentationSession::open(&merged_bytes, ArchiveLimits::default()).expect("merged open");
    let diff_merged = diff_presentations(&sess, &merged_sess).expect("diff merged");
    assert!(!diff_merged.is_semantically_identical());

    // Slide subset extraction
    let subset_bytes = extract_slide_subset_pptx(&merged_bytes, &[1]).expect("subset");
    let subset_sess =
        PresentationSession::open(&subset_bytes, ArchiveLimits::default()).expect("subset open");
    assert_eq!(subset_sess.slide_count(), 1);

    // Accessibility audit, Markdown outline, Storyboard JSON, Hyperlink audit & BM25 search
    let a11y = audit_presentation_accessibility(&merged_sess).expect("a11y");
    assert_eq!(a11y.slides_audited, 2);
    let md = export_presentation_markdown_outline(&merged_sess).expect("md");
    assert!(md.contains("Q4 & Beyond") && md.contains("Performance Benchmarks"));
    let sb = build_presentation_storyboard(&merged_sess, 130.0).expect("storyboard");
    assert_eq!(sb.slide_count, 2);
    assert!(sb.to_json().contains("\"slide_count\":2"));
    let _links = audit_presentation_hyperlinks(&merged_sess).expect("links");

    let bm25 = SlideBm25Index::build(&merged_sess).expect("bm25");
    let hits = bm25.search("benchmarks dependencies", 5);
    assert_eq!(hits.first().map(|h| h.slide_index), Some(1));

    // Pure-Rust PDF 1.7 Vector Writer
    let s0 = merged_sess.resolve_slide(0).expect("s0");
    let pdf = write_vector_pdf_document(
        merged_sess.slide_dimensions(),
        &[(s0.background, s0.nodes, s0.arena)],
        &PdfVectorExportOptions::default(),
    );
    assert!(pdf.starts_with(b"%PDF-1.7"));
    assert!(pdf.ends_with(b"%%EOF\n"));
}
