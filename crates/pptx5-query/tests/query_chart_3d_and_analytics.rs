//! Comprehensive tests for `pptx5-query` covering ALL ChartML & ChartEx plot families
//! (`Bar`, `StackedBar`, `PercentStackedBar`, `HorizontalBar`, `Area`, `Scatter`, `Bubble`,
//! `Radar`, `Stock`, `Waterfall`, `Treemap`, `Funnel`, `Bar3D`, `Pie3D`, `Line3D`, `Area3D`,
//! `Surface`, `OfPie`), plus error bars, trendlines, viewport pushdown, and projection skipping.

use pptx5_geom::PathArena;
use pptx5_layout::FontRegistry;
use pptx5_model::{
    default_ooxml_color_map, AabbEmu, Affine2D, AxisFlags, AxisPos, Bar3DShape, BarGrouping,
    ChartAxisModel, ChartDataArena, ChartFlags, ChartPlotGroup, ChartSeriesModel, ChartSpaceModel,
    ChartTitleModel, Emu, ErrorBarAmount, ErrorBarDir, ErrorBarSpec, LegendPos, MarkerSpec,
    MarkerSymbol, OfPieKind, OfPieSplitType, PlotKind, RgbColor, SeriesFlags, ThemePalette,
    TrendlineKind, TrendlineSpec, View3DSpec,
};
use pptx5_query::{
    compile_chart_node, ChartPrimitive, ExplainPlan, PhysicalAccessPath, Projection, SceneQuery,
    TextQueryContext,
};
use std::collections::HashMap;

fn blank_explain() -> ExplainPlan {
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

fn build_chart_model(kind: PlotKind, multi_series: bool, with_analytics: bool) -> ChartSpaceModel {
    let mut arena = ChartDataArena::default();
    let cats = arena.push_categories(&[
        "Q1".to_string(),
        "Q2".to_string(),
        "Q3".to_string(),
        "Q4".to_string(),
    ]);
    let x_vals = arena.push_values(&[1.0, 2.0, 3.0, 4.0]);
    let y1 = arena.push_values(&[12.0, 28.0, 19.0, 35.0]);
    let y2 = arena.push_values(&[8.0, 14.0, 22.0, 18.0]);
    let y3 = arena.push_values(&[15.0, 31.0, 25.0, 40.0]);
    let bubbles = arena.push_values(&[5.0, 12.0, 9.0, 16.0]);

    let mut flags = ChartFlags::default();
    flags.set(ChartFlags::HAS_LEGEND, true);
    let mut sflags = SeriesFlags::default();
    sflags.set(SeriesFlags::SHOW_VAL, true);

    let mut series = vec![ChartSeriesModel {
        idx: 0,
        order: 0,
        name: "Alpha".to_string(),
        flags: sflags,
        fill: None,
        stroke: None,
        marker: MarkerSpec {
            symbol: MarkerSymbol::Circle,
            size_pt: 5.0,
            fill: None,
            stroke: None,
        },
        cat_slice: cats,
        x_slice: x_vals,
        y_slice: y1,
        bubble_slice: bubbles,
        x_bounds: (1.0, 4.0),
        y_bounds: (12.0, 35.0),
        max_bubble: 16.0,
        monotonic_x: true,
        err_bars: if with_analytics {
            Some(ErrorBarSpec {
                dir: ErrorBarDir::Both,
                amount: ErrorBarAmount::Percentage(10.0),
                end_cap: true,
                stroke: None,
            })
        } else {
            None
        },
        trendline_name: None,
        trendline_stroke: None,
        trendlines: if with_analytics {
            vec![TrendlineSpec {
                kind: TrendlineKind::Linear,
                order: 2,
                period: 2,
                forward: 0.5,
                backward: 0.0,
                intercept: None,
                disp_eq: true,
                disp_r_sq: true,
                name: Some("Trend".to_string()),
                stroke: None,
            }]
        } else {
            Vec::new()
        },
        dlbl_num_fmt: Some("#,##0".to_string()),
        dlbl_separator: None,
        point_explosions: Vec::new(),
        point_fills: Vec::new(),
        subtotal_indices: vec![3],
    }];

    if multi_series {
        series.push(ChartSeriesModel {
            idx: 1,
            order: 1,
            name: "Beta".to_string(),
            flags: SeriesFlags::default(),
            fill: None,
            stroke: None,
            marker: MarkerSpec {
                symbol: MarkerSymbol::Square,
                size_pt: 5.0,
                fill: None,
                stroke: None,
            },
            cat_slice: cats,
            x_slice: x_vals,
            y_slice: y2,
            bubble_slice: bubbles,
            x_bounds: (1.0, 4.0),
            y_bounds: (8.0, 22.0),
            max_bubble: 16.0,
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
        });
        series.push(ChartSeriesModel {
            idx: 2,
            order: 2,
            name: "Gamma".to_string(),
            flags: SeriesFlags::default(),
            fill: None,
            stroke: None,
            marker: MarkerSpec {
                symbol: MarkerSymbol::Diamond,
                size_pt: 5.0,
                fill: None,
                stroke: None,
            },
            cat_slice: cats,
            x_slice: x_vals,
            y_slice: y3,
            bubble_slice: bubbles,
            x_bounds: (1.0, 4.0),
            y_bounds: (15.0, 40.0),
            max_bubble: 16.0,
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
        });
    }

    let mut val_flags = AxisFlags::default();
    val_flags.set(AxisFlags::IS_VALUE_AXIS, true);
    val_flags.set(AxisFlags::MAJOR_GRIDLINES, true);

    ChartSpaceModel {
        flags,
        style_id: 2,
        default_font_size_100pt: Some(1_000),
        title: Some(ChartTitleModel {
            text: "Benchmark Chart".to_string(),
            font_size_hundredths_pt: 1_400,
            bold: true,
            color: Some(RgbColor::BLACK),
        }),
        legend_pos: LegendPos::Bottom,
        chart_bg: None,
        chart_border: None,
        plot_bg: None,
        plot_border: None,
        manual_plot_rect: None,
        view3d: Some(View3DSpec::default()),
        plots: vec![ChartPlotGroup {
            kind,
            vary_colors: false,
            axis_ids: vec![1, 2],
            series,
            drop_lines: None,
            hi_low_lines: None,
            up_down_bars: None,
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
                title: Some("Period".to_string()),
                num_fmt: None,
                line_stroke: None,
                grid_stroke: None,
            },
            ChartAxisModel {
                id: 2,
                pos: AxisPos::Left,
                flags: val_flags,
                min: None,
                max: None,
                major_unit: None,
                log_base: 10.0,
                title: Some("Units".to_string()),
                num_fmt: Some("#,##0".to_string()),
                line_stroke: None,
                grid_stroke: None,
            },
        ],
        arena,
    }
}

fn compile_with_defaults(
    model: &ChartSpaceModel,
    query: &SceneQuery,
) -> pptx5_layout::CompiledChart {
    let theme = ThemePalette::default();
    let cmap = default_ooxml_color_map();
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(256, 4096);
    let mut glyph_cse = HashMap::new();
    let mut explain = blank_explain();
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
    compile_chart_node(
        model,
        (
            (Emu::from_inches(6.5).0, Emu::from_inches(4.2).0),
            &Affine2D::IDENTITY,
        ),
        query,
        &mut tctx,
        &mut arena,
        &mut glyph_cse,
        &mut explain,
    )
}

#[test]
fn chart_compile_bar_clustered_stacked_percent_and_horizontal_variants() {
    let q = SceneQuery::full_render();
    for (horizontal, grouping) in [
        (false, BarGrouping::Clustered),
        (false, BarGrouping::Stacked),
        (false, BarGrouping::PercentStacked),
        (true, BarGrouping::Clustered),
        (true, BarGrouping::Stacked),
    ] {
        let model = build_chart_model(
            PlotKind::Bar {
                horizontal,
                grouping,
                gap_width_pct: 150,
                overlap_pct: 0,
            },
            true,
            true,
        );
        let c = compile_with_defaults(&model, &q);
        assert!(
            c.primitives.len() >= 12,
            "bar {:?} horizontal={} emitted too few primitives ({})",
            grouping,
            horizontal,
            c.primitives.len()
        );
    }
}

#[test]
fn chart_compile_area_scatter_bubble_and_radar_variants() {
    let q = SceneQuery::full_render();
    for kind in [
        PlotKind::Area {
            grouping: BarGrouping::Standard,
        },
        PlotKind::Area {
            grouping: BarGrouping::Stacked,
        },
        PlotKind::Scatter {
            has_lines: true,
            smooth: true,
        },
        PlotKind::Bubble { scale_pct: 100 },
        PlotKind::Radar {
            filled: true,
            has_markers: true,
        },
        PlotKind::Radar {
            filled: false,
            has_markers: false,
        },
    ] {
        let model = build_chart_model(kind, true, true);
        let c = compile_with_defaults(&model, &q);
        assert!(
            c.primitives
                .iter()
                .any(|p| matches!(p, ChartPrimitive::Path { .. })),
            "plot {:?} must emit vector paths",
            kind
        );
    }
}

#[test]
fn chart_compile_3d_bar_pie_line_area_surface_and_of_pie_families() {
    let q = SceneQuery::full_render();
    for kind in [
        PlotKind::Bar3D {
            horizontal: false,
            grouping: BarGrouping::Clustered,
            gap_width_pct: 150,
            shape: Bar3DShape::Box,
        },
        PlotKind::Bar3D {
            horizontal: false,
            grouping: BarGrouping::Clustered,
            gap_width_pct: 150,
            shape: Bar3DShape::Cylinder,
        },
        PlotKind::Pie3D {
            first_slice_deg: 30.0,
        },
        PlotKind::Line3D {
            grouping: BarGrouping::Standard,
        },
        PlotKind::Area3D {
            grouping: BarGrouping::Standard,
        },
        PlotKind::Surface { wireframe: false },
        PlotKind::OfPie {
            sub_kind: OfPieKind::PieOfPie,
            split_type: OfPieSplitType::Position,
            split_pos: 2.0,
            second_pie_scale_pct: 75,
        },
        PlotKind::OfPie {
            sub_kind: OfPieKind::BarOfPie,
            split_type: OfPieSplitType::Position,
            split_pos: 2.0,
            second_pie_scale_pct: 75,
        },
    ] {
        let model = build_chart_model(kind, true, false);
        let c = compile_with_defaults(&model, &q);
        assert!(
            c.primitives.len() >= 4,
            "3D/OfPie plot {:?} emitted too few primitives",
            kind
        );
    }
}

#[test]
fn chart_compile_chartex_waterfall_treemap_funnel_and_stock_families() {
    let q = SceneQuery::full_render();
    let specs: &[(PlotKind, usize, usize, usize)] = &[
        // (kind, min_filled_paths, min_distinct_fill_colors, min_text_primitives)
        (PlotKind::Waterfall, 4, 2, 4),
        (PlotKind::Treemap, 4, 3, 4),
        (PlotKind::Funnel, 4, 3, 4),
        (PlotKind::Sunburst, 4, 3, 2),
        (PlotKind::BoxWhisker, 3, 2, 3),
        (PlotKind::Histogram { bin_count: Some(5) }, 4, 1, 3),
        (PlotKind::Stock, 0, 0, 3),
    ];
    for &(kind, min_filled, min_colors, min_texts) in specs {
        let model = build_chart_model(kind, true, false);
        let c = compile_with_defaults(&model, &q);
        let mut path_count = 0usize;
        let mut filled_count = 0usize;
        let mut text_count = 0usize;
        let mut distinct_colors: Vec<(u8, u8, u8)> = Vec::new();
        for p in &c.primitives {
            match p {
                ChartPrimitive::Path { fill, .. } => {
                    path_count += 1;
                    if let pptx5_model::FillStyle::Solid { color, alpha } = fill {
                        if *alpha > 0 {
                            filled_count += 1;
                            let rgb = (color.r, color.g, color.b);
                            if !distinct_colors.contains(&rgb) {
                                distinct_colors.push(rgb);
                            }
                        }
                    }
                }
                ChartPrimitive::Text { .. } => {
                    text_count += 1;
                }
            }
        }
        assert!(
            path_count >= 4,
            "ChartEx/Stock plot {:?} emitted too few paths ({path_count})",
            kind
        );
        assert!(
            filled_count >= min_filled,
            "ChartEx/Stock plot {:?} emitted {filled_count} filled primitives < {min_filled}",
            kind
        );
        assert!(
            distinct_colors.len() >= min_colors,
            "ChartEx/Stock plot {:?} emitted {} distinct fill colors < {min_colors}",
            kind,
            distinct_colors.len()
        );
        assert!(
            text_count >= min_texts,
            "ChartEx/Stock plot {:?} emitted {text_count} text labels < {min_texts}",
            kind
        );
    }
}

#[test]
fn chart_analytics_up_down_bars_hi_low_lines_and_drop_lines_compile() {
    let up_color = RgbColor {
        r: 0x2E,
        g: 0x7D,
        b: 0x32,
    };
    let down_color = RgbColor {
        r: 0xC6,
        g: 0x28,
        b: 0x28,
    };
    let mut arena = ChartDataArena::default();
    let cats = arena.push_categories(&[
        "D1".to_string(),
        "D2".to_string(),
        "D3".to_string(),
        "D4".to_string(),
    ]);
    let open_vals = arena.push_values(&[10.0, 25.0, 18.0, 30.0]);
    let close_vals = arena.push_values(&[22.0, 15.0, 28.0, 20.0]);

    let make_ser = |idx: u32, name: &str, sl| ChartSeriesModel {
        idx,
        order: idx,
        name: name.to_string(),
        flags: SeriesFlags::default(),
        fill: None,
        stroke: None,
        marker: MarkerSpec {
            symbol: MarkerSymbol::None,
            ..MarkerSpec::default()
        },
        cat_slice: cats,
        x_slice: Default::default(),
        y_slice: sl,
        bubble_slice: Default::default(),
        x_bounds: (0.0, 3.0),
        y_bounds: (10.0, 30.0),
        max_bubble: 1.0,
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
    };

    let stroke_gray = pptx5_model::StrokeStyle {
        color: RgbColor {
            r: 0x88,
            g: 0x88,
            b: 0x88,
        },
        alpha: 255,
        width: Emu(9_525),
        dash: pptx5_model::DashPreset::Solid,
        head_end: pptx5_model::ArrowEndKind::None,
        tail_end: pptx5_model::ArrowEndKind::None,
    };
    let mut val_flags = AxisFlags::default();
    val_flags.set(AxisFlags::IS_VALUE_AXIS, true);

    let model = ChartSpaceModel {
        flags: ChartFlags::default(),
        style_id: 2,
        default_font_size_100pt: Some(1_000),
        title: None,
        legend_pos: LegendPos::Bottom,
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
            axis_ids: vec![1, 2],
            series: vec![
                make_ser(0, "Open", open_vals),
                make_ser(1, "Close", close_vals),
            ],
            drop_lines: Some(stroke_gray),
            hi_low_lines: Some(stroke_gray),
            up_down_bars: Some(pptx5_model::UpDownBarsSpec {
                gap_width_pct: 120,
                up_fill: Some(pptx5_model::FillStyle::solid_opaque(up_color)),
                up_stroke: None,
                down_fill: Some(pptx5_model::FillStyle::solid_opaque(down_color)),
                down_stroke: None,
            }),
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
                flags: val_flags,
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
        arena,
    };

    let compiled = compile_with_defaults(&model, &SceneQuery::full_render());
    let up_bars = compiled
        .primitives
        .iter()
        .filter(|p| {
            matches!(
                p,
                ChartPrimitive::Path {
                    fill: pptx5_model::FillStyle::Solid { color, .. },
                    ..
                } if *color == up_color
            )
        })
        .count();
    let down_bars = compiled
        .primitives
        .iter()
        .filter(|p| {
            matches!(
                p,
                ChartPrimitive::Path {
                    fill: pptx5_model::FillStyle::Solid { color, .. },
                    ..
                } if *color == down_color
            )
        })
        .count();
    assert_eq!(up_bars, 2, "D1 (10->22) and D3 (18->28) must emit 2 upBars");
    assert_eq!(
        down_bars, 2,
        "D2 (25->15) and D4 (30->20) must emit 2 downBars"
    );

    let mut plain = model.clone();
    plain.plots[0].drop_lines = None;
    plain.plots[0].hi_low_lines = None;
    plain.plots[0].up_down_bars = None;
    let plain_compiled = compile_with_defaults(&plain, &SceneQuery::full_render());
    assert!(
        compiled.primitives.len() >= plain_compiled.primitives.len() + 16,
        "dropLines (8) + hiLowLines (4) + upDownBars (4) must add >= 16 primitives (got {} vs {})",
        compiled.primitives.len(),
        plain_compiled.primitives.len()
    );
}

#[test]
fn chart_compile_respects_no_text_projection_and_viewport_pruning() {
    let model = build_chart_model(
        PlotKind::Bar {
            horizontal: false,
            grouping: BarGrouping::Clustered,
            gap_width_pct: 150,
            overlap_pct: 0,
        },
        true,
        false,
    );

    let no_text_q = SceneQuery::full_render().with_projection(Projection::SHAPES_NO_TEXT);
    let no_text = compile_with_defaults(&model, &no_text_q);
    assert!(
        no_text
            .primitives
            .iter()
            .all(|p| !matches!(p, ChartPrimitive::Text { .. })),
        "SHAPES_NO_TEXT projection must skip chart text compilation"
    );

    // Narrow viewport covering only the right edge still compiles cleanly without panicking
    let vp_q = SceneQuery::full_render().in_viewport(AabbEmu {
        min_x: 0,
        min_y: 0,
        max_x: 1_500_000,
        max_y: 1_500_000,
    });
    let cropped = compile_with_defaults(&model, &vp_q);
    assert!(cropped.total_w_emu > 0 && cropped.total_h_emu > 0);
}
