//! Comprehensive behavioral integration tests for `pptx5-query`:
//! - Cost-based spatial query optimizer across all 4 `OptimizationProfile` presets
//! - `SpatialSlideIndex` viewport pushdown & z-order topmost point hit-testing
//! - `ShapeDependencyDag` transitive dirty invalidation & cycle termination
//! - `chart_layout`: data-label collision repulsion, all 6 trendline regression families,
//!   squarified treemaps, sunburst arcs, box-and-whisker quartiles, and adaptive tick stride
//! - `chart_compile`: line & pie chart compilation with auto-title & legend primitives
//! - `table_compile`: 13-region OOXML style cascade, merged cells, and shared-border deduplication
//! - `TextSearchIndex`: full-text indexing from `CompiledSceneNode` + speaker notes,
//!   case sensitivity, whole-word matching, and slide-scoped queries.

use pptx5_geom::PathArena;
use pptx5_layout::{CompiledSceneNode, FontRegistry};
use pptx5_model::{
    default_ooxml_color_map, AabbEmu, Affine2D, AxisFlags, AxisPos, BarGrouping, BorderSet,
    CellFlags, ChartAxisModel, ChartDataArena, ChartFlags, ChartPlotGroup, ChartSeriesModel,
    ChartSpaceModel, ChartTitleModel, Emu, FillStyle, LegendPos, MarkerSpec, MarkerSymbol,
    ParagraphModel, PlotKind, PropMask, RawSceneNode, RawShapeStyle, RawTableCell, RawTableNode,
    RawTableStylesXml, RgbColor, RunStylePatch, SeriesFlags, ShapeFlags, TableFlags, TextAnchor,
    TextBodyProps, TextRunModel, TextVerticalMode, ThemePalette, Transform2D,
};
use pptx5_query::{
    compile_chart_node, compile_table_node, compute_adaptive_tick_stride,
    compute_box_whisker_stats, compute_squarified_treemap, compute_sunburst_arcs, fit_trendline,
    resolve_data_label_collisions, ChartPrimitive, CostBasedQueryOptimizer, DependencyKind,
    ExplainPlan, FlatRTree, LabelRect, MortonRangeIndex, OptimizationProfile, PhysicalAccessPath,
    Projection, SceneQuery, SearchSourceKind, ShapeDependencyDag, SpatialPlanKind,
    SpatialSlideIndex, SunburstNode, TextQueryContext, TextSearchIndex, TextSearchOptions,
    TrendlineModelKind, UniformSpatialGrid,
};
use std::collections::HashMap;

fn make_grid_items(cols: usize, rows: usize) -> Vec<(u32, AabbEmu)> {
    let mut items = Vec::with_capacity(cols * rows);
    let mut id = 1u32;
    for r in 0..rows {
        for c in 0..cols {
            items.push((
                id,
                AabbEmu {
                    min_x: (c as i64) * 1_000_000,
                    min_y: (r as i64) * 600_000,
                    max_x: (c as i64) * 1_000_000 + 850_000,
                    max_y: (r as i64) * 600_000 + 500_000,
                },
            ));
            id += 1;
        }
    }
    items
}

fn make_raw_leaf(id: u32, x: i64, y: i64) -> RawSceneNode {
    RawSceneNode::leaf(RawShapeStyle {
        id,
        name: format!("Shape{}", id),
        prop_mask: PropMask(PropMask::XFRM),
        flags: ShapeFlags::default(),
        placeholder: None,
        xfrm: Some(Transform2D {
            x: Emu(x),
            y: Emu(y),
            cx: Emu(800_000),
            cy: Emu(500_000),
            rot: Default::default(),
            flip_h: false,
            flip_v: false,
        }),
        geom: None,
        fill: None,
        stroke: None,
        shadow: None,
        extra_effects: Default::default(),
        style_font_color: None,
        style_font_family: None,
        body_props: None,
        lst_style: None,
        paragraphs: Vec::new(),
    })
}

fn simple_para(text: &str) -> ParagraphModel {
    ParagraphModel {
        level: 0,
        p_style: Default::default(),
        end_rpr: None,
        runs: vec![TextRunModel {
            text: text.to_string(),
            is_line_break: false,
            field_type: None,
            style: RunStylePatch::default(),
            math_ast: None,
        }],
    }
}

fn empty_explain() -> ExplainPlan {
    ExplainPlan {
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
    }
}

#[test]
fn spatial_slide_index_cost_based_execution_and_topmost_z_order_hit_test() {
    let slide = (Emu(12_192_000), Emu(6_858_000));
    let mut items = make_grid_items(10, 8);
    items.push((
        999,
        AabbEmu {
            min_x: 1_000_000,
            min_y: 600_000,
            max_x: 2_500_000,
            max_y: 1_500_000,
        },
    ));
    let idx = SpatialSlideIndex::build_from_aabbs(slide, &items);

    assert_eq!(
        idx.hit_test_point_topmost(1_200_000, 700_000),
        Some(999),
        "topmost overlapping shape must win hit-test"
    );
    assert_eq!(idx.hit_test_point_topmost(100_000, 100_000), Some(1));
    assert_eq!(idx.hit_test_point_topmost(11_900_000, 6_800_000), None);

    let vp = AabbEmu {
        min_x: 1_100_000,
        min_y: 650_000,
        max_x: 3_900_000,
        max_y: 1_900_000,
    };
    let mut expected: Vec<u32> = items
        .iter()
        .filter(|(_, aabb)| aabb.intersects(&vp))
        .map(|(id, _)| *id)
        .collect();
    expected.sort();

    let query = SceneQuery::full_render()
        .in_viewport(vp)
        .with_projection(Projection::HIT_TEST);

    for profile in [
        OptimizationProfile::Balanced,
        OptimizationProfile::LowLatency,
        OptimizationProfile::LowMemory,
        OptimizationProfile::InteractiveTile,
    ] {
        let exec = idx.execute_cost_based(&query, profile, &[]);
        let mut got = exec.matched_ids.clone();
        got.sort();
        assert_eq!(
            got, expected,
            "profile {:?} returned mismatched viewport hits",
            profile
        );
        assert!(exec.plan.total_shapes == items.len());
        assert!(!exec.plan.format_detailed().is_empty());
    }
}

#[test]
fn cost_based_optimizer_plans_scale_and_empty_spatial_structures() {
    let slide = (Emu(12_192_000), Emu(6_858_000));
    let small_tree: Vec<RawSceneNode> = (0..6)
        .map(|i| make_raw_leaf((i + 1) as u32, (i as i64) * 500_000, 0))
        .collect();
    let full_q = SceneQuery::full_render();

    let opt_small = CostBasedQueryOptimizer::new(OptimizationProfile::LowMemory);
    let plan_small = opt_small.plan_query(slide, &small_tree, &full_q, 0);
    assert_eq!(
        plan_small.chosen_plan,
        SpatialPlanKind::SequentialLinearScan
    );

    let large_tree: Vec<RawSceneNode> = (0..300)
        .map(|i| {
            make_raw_leaf(
                (i + 1) as u32,
                ((i % 20) as i64) * 500_000,
                ((i / 20) as i64) * 400_000,
            )
        })
        .collect();
    let tile_vp = AabbEmu {
        min_x: 0,
        min_y: 0,
        max_x: 1_500_000,
        max_y: 1_000_000,
    };
    let tile_q = SceneQuery::full_render()
        .in_viewport(tile_vp)
        .with_projection(Projection::HIT_TEST);
    let opt_tile = CostBasedQueryOptimizer::new(OptimizationProfile::InteractiveTile);
    let plan_large = opt_tile.plan_query(slide, &large_tree, &tile_q, 0);
    assert_ne!(
        plan_large.chosen_plan,
        SpatialPlanKind::SequentialLinearScan
    );
    assert!(plan_large.candidates.len() >= 3);

    // Direct ID filter chooses DirectIdHashSeek
    let id_q = SceneQuery::full_render()
        .with_projection(Projection::BOUNDS_ONLY)
        .only_shape(42);
    let plan_id = opt_tile.plan_query(slide, &large_tree, &id_q, 0);
    assert_eq!(plan_id.chosen_plan, SpatialPlanKind::DirectIdHashSeek);

    let empty_rt = FlatRTree::bulk_load(vec![]);
    assert!(empty_rt.query_viewport(tile_vp).0.is_empty());
    let empty_grid = UniformSpatialGrid::build(slide, vec![]);
    assert!(empty_grid.query_viewport(tile_vp).is_empty());
    let empty_morton = MortonRangeIndex::build(slide, vec![]);
    assert!(empty_morton.query_viewport(tile_vp).is_empty());
}

#[test]
fn shape_dependency_dag_computes_transitive_invalidation_closure_with_cycles() {
    let mut dag = ShapeDependencyDag::default();
    dag.add_edge(10, 20, DependencyKind::ConnectorAttachment);
    dag.add_edge(20, 30, DependencyKind::GroupContainment);
    dag.add_edge(30, 40, DependencyKind::PlaceholderInherit);
    dag.add_edge(40, 20, DependencyKind::EffectHaloOverlap);
    assert_eq!(dag.edge_count(), 4);

    let closure = dag.compute_invalidation_closure(&[10]);
    assert!(closure.contains(&10));
    assert!(closure.contains(&20));
    assert!(closure.contains(&30));
    assert!(closure.contains(&40));

    let isolated = dag.compute_invalidation_closure(&[999]);
    assert_eq!(isolated.len(), 1);
    assert!(isolated.contains(&999));
}

#[test]
fn chart_layout_collision_repulsion_separates_overlapping_labels_in_bounds() {
    let mut labels = vec![
        LabelRect {
            x: 100.0,
            y: 100.0,
            w: 60.0,
            h: 18.0,
            anchor_x: 130.0,
            anchor_y: 109.0,
            needs_leader_line: false,
        },
        LabelRect {
            x: 104.0,
            y: 102.0,
            w: 60.0,
            h: 18.0,
            anchor_x: 134.0,
            anchor_y: 111.0,
            needs_leader_line: false,
        },
        LabelRect {
            x: 108.0,
            y: 104.0,
            w: 60.0,
            h: 18.0,
            anchor_x: 138.0,
            anchor_y: 113.0,
            needs_leader_line: false,
        },
    ];
    assert!(labels[0].overlaps(&labels[1], 2.0));
    resolve_data_label_collisions(&mut labels, 0.0, 0.0, 400.0, 300.0, 4.0, 64);

    for i in 0..labels.len() {
        assert!(labels[i].x >= 0.0 && labels[i].x + labels[i].w <= 400.0);
        assert!(labels[i].y >= 0.0 && labels[i].y + labels[i].h <= 300.0);
        for j in (i + 1)..labels.len() {
            assert!(
                !labels[i].overlaps(&labels[j], 1.0),
                "labels {} and {} still overlap",
                i,
                j
            );
        }
    }
}

#[test]
fn chart_layout_all_six_trendlines_treemap_sunburst_boxwhisker_and_ticks() {
    let lin_pts: Vec<(f64, f64)> = (1..=8)
        .map(|i| (i as f64, 3.0 * (i as f64) + 2.0))
        .collect();
    let lin = fit_trendline(TrendlineModelKind::Linear, &lin_pts).expect("linear fit");
    assert!((lin.evaluate(10.0) - 32.0).abs() < 1e-6);
    assert!((lin.r_squared - 1.0).abs() < 1e-6);
    assert!(lin.format_equation(true).contains("R²"));

    let poly_pts: Vec<(f64, f64)> = (1..=8)
        .map(|i| {
            let x = i as f64;
            (x, 2.0 * x * x - x + 5.0)
        })
        .collect();
    let poly =
        fit_trendline(TrendlineModelKind::Polynomial { degree: 2 }, &poly_pts).expect("poly fit");
    assert!((poly.evaluate(5.0) - 50.0).abs() < 1e-4);
    assert!(poly.r_squared > 0.999);

    let log_pts: Vec<(f64, f64)> = (1..=8)
        .map(|i| {
            let x = i as f64;
            (x, 4.0 * x.ln() + 1.0)
        })
        .collect();
    let logf = fit_trendline(TrendlineModelKind::Logarithmic, &log_pts).expect("log fit");
    assert!((logf.evaluate(4.0) - (4.0 * 4.0f64.ln() + 1.0)).abs() < 1e-5);

    let exp_pts: Vec<(f64, f64)> = (1..=7)
        .map(|i| {
            let x = i as f64;
            (x, 2.0 * (0.3 * x).exp())
        })
        .collect();
    let expf = fit_trendline(TrendlineModelKind::Exponential, &exp_pts).expect("exp fit");
    assert!((expf.evaluate(3.0) - 2.0 * (0.9f64).exp()).abs() < 1e-3);

    let pow_pts: Vec<(f64, f64)> = (1..=7)
        .map(|i| {
            let x = i as f64;
            (x, 3.0 * x * x)
        })
        .collect();
    let powf = fit_trendline(TrendlineModelKind::Power, &pow_pts).expect("pow fit");
    assert!((powf.evaluate(4.0) - 48.0).abs() < 1e-3);

    let ma = fit_trendline(TrendlineModelKind::MovingAverage { period: 3 }, &lin_pts)
        .expect("moving avg");
    assert!(ma.evaluate(5.0).is_finite());

    let weights = [50.0, 30.0, 15.0, 5.0];
    let tiles = compute_squarified_treemap(&weights, 0.0, 0.0, 400.0, 200.0);
    assert_eq!(tiles.len(), 4);
    let total_area: f64 = tiles.iter().map(|t| t.w * t.h).sum();
    assert!((total_area - 80_000.0).abs() < 1.0);

    let roots = vec![
        SunburstNode {
            label: "A".to_string(),
            value: 0.0,
            children: vec![
                SunburstNode {
                    label: "A1".to_string(),
                    value: 60.0,
                    children: vec![],
                },
                SunburstNode {
                    label: "A2".to_string(),
                    value: 40.0,
                    children: vec![],
                },
            ],
        },
        SunburstNode {
            label: "B".to_string(),
            value: 100.0,
            children: vec![],
        },
    ];
    assert!((roots[0].total_value() - 100.0).abs() < 1e-9);
    assert_eq!(roots[0].max_depth(), 2);
    let arcs = compute_sunburst_arcs(&roots, 100.0);
    assert_eq!(arcs.len(), 4);

    let stats = compute_box_whisker_stats(&[10.0, 12.0, 13.0, 14.0, 15.0, 16.0, 18.0, 95.0])
        .expect("box stats");
    assert!(stats.q1 <= stats.median && stats.median <= stats.q3);
    assert!(stats.outliers.contains(&95.0));
    assert!(compute_box_whisker_stats(&[]).is_none());

    assert_eq!(compute_adaptive_tick_stride(4, 4_000_000.0, 4, 1_000), 1);
    assert!(compute_adaptive_tick_stride(100, 4_000_000.0, 6, 1_000) >= 8);
}

#[test]
fn chart_compile_emits_paths_and_text_for_line_and_pie_charts() {
    let theme = ThemePalette::default();
    let cmap = default_ooxml_color_map();
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(256, 2048);
    let mut glyph_cse = HashMap::new();
    let mut explain = empty_explain();

    let mut data_arena = ChartDataArena::default();
    let cats =
        data_arena.push_categories(&["Jan".to_string(), "Feb".to_string(), "Mar".to_string()]);
    let vals = data_arena.push_values(&[10.0, 25.0, 18.0]);

    let mut flags = ChartFlags::default();
    flags.set(ChartFlags::HAS_LEGEND, true);
    let mut val_ax_flags = AxisFlags::default();
    val_ax_flags.set(AxisFlags::IS_VALUE_AXIS, true);
    val_ax_flags.set(AxisFlags::MAJOR_GRIDLINES, true);

    let line_model = ChartSpaceModel {
        style_id: 2,
        flags,
        default_font_size_100pt: Some(1_000),
        title: Some(ChartTitleModel {
            text: "Sales".to_string(),
            font_size_hundredths_pt: 1400,
            bold: true,
            color: Some(RgbColor::BLACK),
        }),
        legend_pos: LegendPos::Right,
        chart_bg: None,
        chart_border: None,
        plot_bg: None,
        plot_border: None,
        manual_plot_rect: None,
        view3d: None,
        plots: vec![ChartPlotGroup {
            kind: PlotKind::Line {
                grouping: BarGrouping::Standard,
            },
            vary_colors: false,
            drop_lines: None,
            hi_low_lines: None,
            up_down_bars: None,
            series: vec![ChartSeriesModel {
                idx: 0,
                order: 0,
                name: "Sales".to_string(),
                flags: SeriesFlags::default(),
                fill: None,
                stroke: None,
                marker: MarkerSpec {
                    symbol: MarkerSymbol::Circle,
                    size_pt: 6.0,
                    fill: None,
                    stroke: None,
                },
                cat_slice: cats,
                x_slice: Default::default(),
                y_slice: vals,
                bubble_slice: Default::default(),
                x_bounds: (0.0, 2.0),
                y_bounds: (10.0, 25.0),
                max_bubble: 0.0,
                monotonic_x: true,
                err_bars: None,
                trendline_name: None,
                trendline_stroke: None,
                trendlines: Vec::new(),
                dlbl_num_fmt: None,
                dlbl_separator: None,
                point_explosions: Vec::new(),
                point_fills: Vec::new(),
                subtotal_indices: Vec::new(),
            }],
            axis_ids: vec![1, 2],
        }],
        axes: vec![
            ChartAxisModel {
                id: 1,
                pos: AxisPos::Bottom,
                flags: AxisFlags::default(),
                min: None,
                max: None,
                major_unit: None,
                log_base: 10.0,
                title: None,
                num_fmt: None,
                line_stroke: None,
                grid_stroke: None,
            },
            ChartAxisModel {
                id: 2,
                pos: AxisPos::Left,
                flags: val_ax_flags,
                min: None,
                max: None,
                major_unit: None,
                log_base: 10.0,
                title: None,
                num_fmt: None,
                line_stroke: None,
                grid_stroke: None,
            },
        ],
        arena: data_arena,
    };

    let q = SceneQuery::full_render();
    let mut tctx_inner = TextQueryContext {
        slide_number: 1,
        default_text_style: None,
        master_tx_styles: None,
        slide_rels: None,
        chart_models: None,
        table_styles: None,
        theme: Some(&theme),
        color_map: Some(&cmap),
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri",
        fonts: &mut fonts,
    };
    let mut tctx = Some(&mut tctx_inner);

    let compiled = compile_chart_node(
        &line_model,
        (
            (Emu::from_inches(6.0).0, Emu::from_inches(4.0).0),
            &Affine2D::IDENTITY,
        ),
        &q,
        &mut tctx,
        &mut arena,
        &mut glyph_cse,
        &mut explain,
    );
    assert!(compiled.primitives.len() >= 6);
    assert!(compiled.points_compiled >= 3);
    assert!(compiled
        .primitives
        .iter()
        .any(|p| matches!(p, ChartPrimitive::Path { .. })));
    assert!(compiled
        .primitives
        .iter()
        .any(|p| matches!(p, ChartPrimitive::Text { .. })));

    let mut pie_model = line_model;
    pie_model.axes.clear();
    pie_model.plots[0].kind = PlotKind::Pie {
        hole_size_pct: 0,
        first_slice_deg: 0.0,
    };
    let pcomp = compile_chart_node(
        &pie_model,
        (
            (Emu::from_inches(6.0).0, Emu::from_inches(4.0).0),
            &Affine2D::IDENTITY,
        ),
        &q,
        &mut tctx,
        &mut arena,
        &mut glyph_cse,
        &mut explain,
    );
    let path_count = pcomp
        .primitives
        .iter()
        .filter(|p| matches!(p, ChartPrimitive::Path { .. }))
        .count();
    assert!(
        path_count >= 3,
        "pie chart must emit at least 3 slice paths"
    );
}

#[test]
fn table_compile_resolves_builtin_style_spans_and_shared_borders() {
    let theme = ThemePalette::default();
    let cmap = default_ooxml_color_map();
    let table_styles = RawTableStylesXml::default();
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(256, 2048);
    let mut glyph_cse = HashMap::new();
    let mut explain = empty_explain();

    let mut tflags = TableFlags::default();
    tflags.set(TableFlags::FIRST_ROW, true);
    tflags.set(TableFlags::BAND_ROW, true);

    let make_cell = |text: &str, grid_span: u16, h_merge: bool| {
        let mut cf = CellFlags::default();
        if h_merge {
            cf.set(CellFlags::H_MERGE, true);
        }
        RawTableCell {
            grid_span,
            row_span: 1,
            flags: cf,
            mar_l: Emu(91_440),
            mar_r: Emu(91_440),
            mar_t: Emu(45_720),
            mar_b: Emu(45_720),
            anchor: TextAnchor::Top,
            vert: TextVerticalMode::Horz,
            fill: None,
            borders: BorderSet::default(),
            body_props: Some(TextBodyProps::default()),
            lst_style: None,
            paragraphs: if text.is_empty() {
                vec![]
            } else {
                vec![simple_para(text)]
            },
        }
    };

    let tbl = RawTableNode {
        id: 5,
        name: "StyledTable".to_string(),
        flags: ShapeFlags::default(),
        xfrm: Transform2D {
            x: Emu(457_200),
            y: Emu(457_200),
            cx: Emu(4_572_000),
            cy: Emu(1_828_800),
            rot: Default::default(),
            flip_h: false,
            flip_v: false,
        },
        rows: 2,
        cols: 2,
        col_widths: vec![Emu(2_286_000), Emu(2_286_000)],
        row_heights: vec![Emu(914_400), Emu(914_400)],
        table_flags: tflags,
        style_id: Some("{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}".to_string()),
        cells: vec![
            make_cell("H1", 1, false),
            make_cell("H2", 1, false),
            make_cell("Merged", 2, false),
            make_cell("", 1, true),
        ],
    };

    let q = SceneQuery::full_render();
    let mut tctx_inner = TextQueryContext {
        slide_number: 1,
        default_text_style: None,
        master_tx_styles: None,
        slide_rels: None,
        chart_models: None,
        table_styles: Some(&table_styles),
        theme: Some(&theme),
        color_map: Some(&cmap),
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri",
        fonts: &mut fonts,
    };
    let mut tctx = Some(&mut tctx_inner);

    let compiled = compile_table_node(
        &tbl,
        &Affine2D::IDENTITY,
        &q,
        &mut tctx,
        &mut arena,
        &mut glyph_cse,
        &mut explain,
    );
    assert_eq!(
        compiled.cells.len(),
        3,
        "2x2 with 1 hMerge yields 3 visible cells"
    );
    assert!(!compiled.border_segments.is_empty());
    let merged = compiled
        .cells
        .iter()
        .find(|c| c.row == 1 && c.col == 0)
        .expect("merged cell");
    assert!(merged.w_emu >= 4_500_000);
}

#[test]
fn text_search_index_indexes_compiled_nodes_and_speaker_notes() {
    let mut idx = TextSearchIndex::new();
    let node0 = CompiledSceneNode {
        id: 10,
        z_order: 0,
        name: "Title".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(2_000_000), Emu(500_000)),
        local_xfrm: Transform2D::default(),
        world_affine: Affine2D::IDENTITY,
        world_aabb: AabbEmu {
            min_x: 0,
            min_y: 0,
            max_x: 2_000_000,
            max_y: 500_000,
        },
        preset_name: "rect".to_string(),
        path_ref: None,
        fill: FillStyle::None,
        stroke: None,
        shadow: None,
        extra_effects: Default::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: vec![simple_para("Quarterly Revenue reached $4.2M in Q4")],
        text_layout: None,
        table: None,
        chart: None,
    };
    idx.index_compiled_slide(0, &[node0], None, 12_192_000, 6_858_000);
    idx.index_compiled_slide(
        1,
        &[],
        Some("Mention revenue growth and revamping pipeline"),
        12_192_000,
        6_858_000,
    );

    assert_eq!(idx.record_count(), 2);
    assert!(idx.unique_token_count() >= 6);

    let both = idx.search("revenue", TextSearchOptions::default());
    assert_eq!(both.len(), 2);

    let exact_case = idx.search(
        "Revenue",
        TextSearchOptions {
            case_sensitive: true,
            ..Default::default()
        },
    );
    assert_eq!(exact_case.len(), 1);
    assert_eq!(exact_case[0].slide_index, 0);

    let whole_miss = idx.search(
        "rev",
        TextSearchOptions {
            whole_word: true,
            ..Default::default()
        },
    );
    assert!(whole_miss.is_empty());

    let slide1_only = idx.search_on_slide(1, "pipeline", TextSearchOptions::default());
    assert_eq!(slide1_only.len(), 1);
    assert_eq!(slide1_only[0].source, SearchSourceKind::SpeakerNotes);
}
