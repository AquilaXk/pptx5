use super::*;

type PieSink<'a, 'b, 'c> = (
    &'a mut Option<&'b mut TextQueryContext<'c>>,
    &'a mut PathArena,
    &'a mut HashMap<GlyphCacheKey, ArenaPathRef>,
    &'a mut Vec<ChartPrimitive>,
    &'a mut usize,
    &'a mut ExplainPlan,
);

pub(super) fn render_pie_or_doughnut(
    model: &ChartSpaceModel,
    pg: &ChartPlotGroup,
    plot_rect: [f64; 4],
    colors: (&[RgbColor; 6], RgbColor, RgbColor),
    flags: (bool, bool),
    sink: PieSink<'_, '_, '_>,
) {
    let [px0, py0, pw, ph] = plot_rect;
    let (palette, dk1, lt1) = colors;
    let (need_fill_stroke, need_text) = flags;
    let (text_ctx, arena, glyph_cse, prims, points_compiled, explain) = sink;
    let (hole_pct, first_deg) = match pg.kind {
        PlotKind::Pie {
            hole_size_pct,
            first_slice_deg,
        } => (hole_size_pct, first_slice_deg),
        _ => (0, 0.0),
    };
    let ser = match pg.series.first() {
        Some(s) => s,
        None => return,
    };
    let vals = model.arena.values_of(ser.y_slice);
    let cats = model.arena.categories_of(ser.cat_slice);
    let sum: f64 = vals.iter().copied().filter(|&v| v > 0.0).sum();
    if sum <= 1e-9 {
        return;
    }

    let cx = px0 + pw * 0.50;
    let cy = py0 + ph * 0.50;
    let _ = lt1;
    let has_outer_labels = ser.flags.has(SeriesFlags::SHOW_VAL)
        || ser.flags.has(SeriesFlags::SHOW_PERCENT)
        || ser.flags.has(SeriesFlags::SHOW_CAT_NAME)
        || !ser.point_explosions.is_empty();
    let r_outer = if hole_pct > 0 {
        pw.min(ph) * 0.495
    } else if has_outer_labels {
        pw.min(ph) * 0.435
    } else {
        pw.min(ph) * 0.485
    };
    let r_inner = r_outer * ((hole_pct as f64) / 100.0);
    let mut cur_deg = -90.0 + first_deg;
    let seam_stroke = ser.stroke;

    for (pi, &v) in vals.iter().enumerate() {
        if v <= 0.0 {
            continue;
        }
        *points_compiled += 1;
        let frac = v / sum;
        let sweep_deg = (frac * 360.0).clamp(0.2, 359.99);
        let mid_rad = (cur_deg + sweep_deg * 0.5) * (PI / 180.0);

        let exp_pct = ser
            .point_explosions
            .iter()
            .find(|&&(idx, _)| idx as usize == pi || idx == u32::MAX)
            .map(|&(_, e)| e)
            .unwrap_or(0.0);
        let exp_dist = r_outer * (exp_pct / 100.0);
        let scx = cx + exp_dist * mid_rad.cos();
        let scy = cy + exp_dist * mid_rad.sin();

        let fill = ser
            .point_fills
            .iter()
            .find(|&&(idx, _)| idx as usize == pi)
            .map(|(_, f)| f.clone())
            .unwrap_or_else(|| FillStyle::solid_opaque(palette[pi % 6]));

        if need_fill_stroke {
            let sub_start = arena.mark_shape_start();
            let flags = if seam_stroke.is_some() {
                SubpathFlags::norm()
            } else {
                SubpathFlags::fill_only(SubpathShade::Norm)
            };
            let mut sb = arena.begin_subpath(flags);
            let st_rad = cur_deg * (PI / 180.0);
            let x_out_0 = scx + r_outer * st_rad.cos();
            let y_out_0 = scy + r_outer * st_rad.sin();

            if r_inner > 1.0 {
                let end_deg = cur_deg + sweep_deg;
                let end_rad = end_deg * (PI / 180.0);
                let x_in_1 = scx + r_inner * end_rad.cos();
                let y_in_1 = scy + r_inner * end_rad.sin();
                sb.move_to(x_out_0, y_out_0)
                    .dml_arc_to(r_outer, r_outer, cur_deg, sweep_deg)
                    .line_to(x_in_1, y_in_1)
                    .dml_arc_to(r_inner, r_inner, end_deg, -sweep_deg)
                    .close();
            } else {
                sb.move_to(scx, scy)
                    .line_to(x_out_0, y_out_0)
                    .dml_arc_to(r_outer, r_outer, cur_deg, sweep_deg)
                    .close();
            }
            sb.finish();
            let pref = arena.finish_shape(sub_start);
            prims.push(ChartPrimitive::Path {
                path_ref: pref,
                fill,
                stroke: seam_stroke,
            });
        }

        if need_text
            && (ser.flags.has(SeriesFlags::SHOW_PERCENT)
                || ser.flags.has(SeriesFlags::SHOW_VAL)
                || ser.flags.has(SeriesFlags::SHOW_CAT_NAME))
        {
            let mut parts = Vec::new();
            if ser.flags.has(SeriesFlags::SHOW_CAT_NAME) {
                if let Some(cn) = cats.get(pi) {
                    if !cn.is_empty() {
                        parts.push(cn.clone());
                    }
                }
            }
            if ser.flags.has(SeriesFlags::SHOW_VAL) {
                parts.push(format_tick_number(v, false));
            }
            if ser.flags.has(SeriesFlags::SHOW_PERCENT) {
                parts.push(format!("{:.0}%", frac * 100.0));
            }
            let lbl_text = parts.join(" ");
            let place_outside = ser.flags.has(SeriesFlags::DLBL_OUTSIDE_END)
                || (ser.flags.has(SeriesFlags::SHOW_LEADER_LINES) && sweep_deg < 34.0);
            let r_lbl = if place_outside {
                r_outer * 1.18
            } else if r_inner > 1.0 {
                0.5 * (r_inner + r_outer)
            } else {
                r_outer * 0.70
            };
            if place_outside && need_fill_stroke && ser.flags.has(SeriesFlags::SHOW_LEADER_LINES) {
                let p0x = scx + r_outer * mid_rad.cos();
                let p0y = scy + r_outer * mid_rad.sin();
                let p1x = scx + (r_outer * 1.09) * mid_rad.cos();
                let p1y = scy + (r_outer * 1.09) * mid_rad.sin();
                let shelf_dx = if mid_rad.cos() >= 0.0 {
                    57_150.0
                } else {
                    -57_150.0
                };
                let leader_st = StrokeStyle {
                    color: RgbColor {
                        r: 140,
                        g: 140,
                        b: 140,
                    },
                    alpha: 255,
                    width: Emu(9_525),
                    dash: DashPreset::Solid,
                    head_end: ArrowEndKind::None,
                    tail_end: ArrowEndKind::None,
                };
                emit_polyline_primitive(
                    prims,
                    arena,
                    &[(p0x, p0y), (p1x, p1y), (p1x + shelf_dx, p1y)],
                    false,
                    false,
                    FillStyle::None,
                    Some(leader_st),
                );
            }
            let lx = scx + r_lbl * mid_rad.cos();
            let ly = scy + r_lbl * mid_rad.sin();
            let lw = 480_000i64;
            let lh = 160_000i64;
            emit_chart_label(
                prims,
                &lbl_text,
                [(lx as i64) - lw / 2, (ly as i64) - lh / 2, lw, lh],
                (900, false, dk1),
                (
                    TextAlign::Center,
                    TextAnchor::Middle,
                    TextVerticalMode::Horz,
                ),
                (text_ctx, arena, glyph_cse, explain),
            );
        }

        cur_deg += sweep_deg;
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_radar_plot(
    model: &ChartSpaceModel,
    pg: &ChartPlotGroup,
    px0: f64,
    py0: f64,
    pw: f64,
    ph: f64,
    palette: &[RgbColor; 6],
    dk1: RgbColor,
    need_fill_stroke: bool,
    need_text: bool,
    text_ctx: &mut Option<&mut TextQueryContext<'_>>,
    arena: &mut PathArena,
    glyph_cse: &mut HashMap<GlyphCacheKey, ArenaPathRef>,
    prims: &mut Vec<ChartPrimitive>,
    points_compiled: &mut usize,
    explain: &mut ExplainPlan,
) {
    let (filled, has_markers) = match pg.kind {
        PlotKind::Radar {
            filled,
            has_markers,
        } => (filled, has_markers),
        _ => (false, true),
    };
    let n_axes = pg
        .series
        .iter()
        .map(|s| model.arena.values_of(s.y_slice).len())
        .max()
        .unwrap_or(0);
    if n_axes < 3 {
        return;
    }

    let mut max_v = 1.0f64;
    for s in &pg.series {
        for &v in model.arena.values_of(s.y_slice) {
            if v > max_v {
                max_v = v;
            }
        }
    }
    let scale = compute_nice_scale(0.0, max_v, true, Some(0.0), None, None, false);
    let cx = px0 + pw * 0.5;
    let cy = py0 + ph * 0.535;
    let r_max = pw.min(ph) * 0.505;

    let grid_st = StrokeStyle {
        color: RgbColor {
            r: 140,
            g: 140,
            b: 140,
        },
        alpha: 255,
        width: Emu(9_525),
        dash: DashPreset::Solid,
        head_end: ArrowEndKind::None,
        tail_end: ArrowEndKind::None,
    };

    if need_fill_stroke {
        let ticks = scale.ticks();
        for &tv in &ticks {
            let rf = scale.norm(tv) * r_max;
            if rf < 2_000.0 {
                continue;
            }
            let mut ring = Vec::with_capacity(n_axes);
            for i in 0..n_axes {
                let ang = -PI * 0.5 + (2.0 * PI * (i as f64)) / (n_axes as f64);
                ring.push((cx + rf * ang.cos(), cy + rf * ang.sin()));
            }
            emit_polyline_primitive(
                prims,
                arena,
                &ring,
                false,
                true,
                FillStyle::None,
                Some(grid_st),
            );
        }
        for i in 0..n_axes {
            let ang = -PI * 0.5 + (2.0 * PI * (i as f64)) / (n_axes as f64);
            emit_line_segment_primitive(
                prims,
                arena,
                cx,
                cy,
                cx + r_max * ang.cos(),
                cy + r_max * ang.sin(),
                grid_st,
            );
        }
    }

    if need_text {
        let cats = pg
            .series
            .first()
            .map(|s| model.arena.categories_of(s.cat_slice))
            .unwrap_or(&[]);
        for i in 0..n_axes {
            let lbl = cats
                .get(i)
                .filter(|s| !s.is_empty())
                .cloned()
                .unwrap_or_else(|| format!("{}", i + 1));
            let ang = -PI * 0.5 + (2.0 * PI * (i as f64)) / (n_axes as f64);
            let rl = r_max + 135_000.0;
            let lx = cx + rl * ang.cos();
            let ly = cy + rl * ang.sin();
            emit_chart_label(
                prims,
                &lbl,
                [
                    (lx as i64) - 180_000,
                    (ly as i64) - 80_000,
                    360_000,
                    160_000,
                ],
                (900, false, dk1),
                (
                    TextAlign::Center,
                    TextAnchor::Middle,
                    TextVerticalMode::Horz,
                ),
                (text_ctx, arena, glyph_cse, explain),
            );
        }
    }

    if need_fill_stroke {
        for (si, ser) in pg.series.iter().enumerate() {
            let clr = series_primary_color(ser, palette, si);
            let vals = model.arena.values_of(ser.y_slice);
            let mut pts = Vec::with_capacity(n_axes);
            for i in 0..n_axes {
                let v = vals.get(i).copied().unwrap_or(0.0);
                let rf = scale.norm(v) * r_max;
                let ang = -PI * 0.5 + (2.0 * PI * (i as f64)) / (n_axes as f64);
                pts.push((cx + rf * ang.cos(), cy + rf * ang.sin()));
                *points_compiled += 1;
            }
            let fill = if filled {
                FillStyle::Solid {
                    color: clr,
                    alpha: 120,
                }
            } else {
                FillStyle::None
            };
            let st = ser.stroke.unwrap_or(StrokeStyle {
                color: clr,
                alpha: 255,
                width: Emu(22_225),
                dash: DashPreset::Solid,
                head_end: ArrowEndKind::None,
                tail_end: ArrowEndKind::None,
            });
            emit_polyline_primitive(prims, arena, &pts, false, true, fill, Some(st));

            if has_markers || ser.marker.symbol != MarkerSymbol::None {
                let mr = Emu::from_pt(ser.marker.size_pt * 0.5).0 as f64;
                for &(mx, my) in &pts {
                    emit_marker_primitive(
                        prims,
                        arena,
                        (mx, my),
                        mr,
                        (
                            if has_markers && ser.marker.symbol == MarkerSymbol::None {
                                MarkerSymbol::Auto
                            } else {
                                ser.marker.symbol
                            },
                            si + 1,
                        ),
                        ser.marker
                            .fill
                            .clone()
                            .unwrap_or_else(|| FillStyle::solid_opaque(clr)),
                        ser.marker.stroke,
                    );
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_chart_legend(
    entries: &[LegendEntry],
    pos: LegendPos,
    label_font_100pt: u32,
    wf: f64,
    hf: f64,
    has_title: bool,
    reverse_vertical: bool,
    dk1: RgbColor,
    need_fill_stroke: bool,
    need_text: bool,
    text_ctx: &mut Option<&mut TextQueryContext<'_>>,
    arena: &mut PathArena,
    glyph_cse: &mut HashMap<GlyphCacheKey, ArenaPathRef>,
    prims: &mut Vec<ChartPrimitive>,
    explain: &mut ExplainPlan,
) {
    let ordered: Vec<&LegendEntry> = if reverse_vertical
        && matches!(
            pos,
            LegendPos::Right | LegendPos::Left | LegendPos::TopRight
        ) {
        entries.iter().rev().collect()
    } else {
        entries.iter().collect()
    };

    match pos {
        LegendPos::Bottom | LegendPos::Top => {
            let cy = if pos == LegendPos::Bottom {
                hf * 0.945
            } else if has_title {
                hf * 0.19
            } else {
                hf * 0.07
            };
            let item_widths: Vec<f64> = ordered
                .iter()
                .map(|e| {
                    let sw = if e.is_line { 230_000.0 } else { 95_000.0 };
                    let char_w = ((label_font_100pt as f64) * 78.0).max(72_000.0);
                    sw + (e.label.chars().count() as f64) * char_w + 135_000.0
                })
                .collect();
            let total_row_w: f64 = item_widths.iter().sum();
            let mut cur_x = ((wf - total_row_w) * 0.5).max(wf * 0.04);

            for (idx, e) in ordered.iter().enumerate() {
                let iw = item_widths[idx];
                let sw_w = if e.is_line {
                    if need_fill_stroke {
                        let st = StrokeStyle {
                            color: e.color,
                            alpha: 255,
                            width: Emu(if e.is_trendline { 12_700 } else { 19_050 }),
                            dash: DashPreset::Solid,
                            head_end: ArrowEndKind::None,
                            tail_end: ArrowEndKind::None,
                        };
                        emit_line_segment_primitive(
                            prims,
                            arena,
                            cur_x,
                            cy,
                            cur_x + 210_000.0,
                            cy,
                            st,
                        );
                        if e.marker != MarkerSymbol::None {
                            emit_marker_primitive(
                                prims,
                                arena,
                                (cur_x + 105_000.0, cy),
                                33_000.0,
                                (e.marker, e.auto_idx),
                                FillStyle::solid_opaque(e.color),
                                None,
                            );
                        }
                    }
                    235_000.0
                } else if e.marker_only {
                    if need_fill_stroke {
                        emit_marker_primitive(
                            prims,
                            arena,
                            (cur_x + 42_000.0, cy),
                            36_000.0,
                            (e.marker, e.auto_idx),
                            FillStyle::solid_opaque(e.color),
                            None,
                        );
                    }
                    105_000.0
                } else {
                    if need_fill_stroke {
                        emit_rect_primitive(
                            prims,
                            arena,
                            [cur_x, cy - 38_000.0, 76_000.0, 76_000.0],
                            FillStyle::solid_opaque(e.color),
                            None,
                        );
                    }
                    105_000.0
                };

                if need_text {
                    let lh = ((label_font_100pt as i64) * 180).max(160_000);
                    emit_chart_label(
                        prims,
                        &e.label,
                        [
                            (cur_x + sw_w) as i64,
                            (cy as i64) - lh / 2,
                            (iw - sw_w).max(80_000.0) as i64,
                            lh,
                        ],
                        (label_font_100pt, false, dk1),
                        (TextAlign::Left, TextAnchor::Middle, TextVerticalMode::Horz),
                        (text_ctx, arena, glyph_cse, explain),
                    );
                }
                cur_x += iw;
            }
        }
        LegendPos::Right | LegendPos::Left | LegendPos::TopRight => {
            let lx = if pos == LegendPos::Left {
                wf * 0.025
            } else {
                wf * 0.822
            };
            let row_h = ((label_font_100pt as f64) * 205.0).max(195_000.0);
            let sw_sz = ((label_font_100pt as f64) * 78.0).clamp(76_000.0, 128_000.0);
            let block_h = row_h * (ordered.len() as f64);
            let mut cur_y = if pos == LegendPos::TopRight {
                hf * 0.20
            } else {
                ((hf - block_h) * 0.50 + row_h * 0.50).max(hf * 0.14)
            };

            for e in ordered {
                let sw_advance = if e.is_line {
                    let line_w = (sw_sz * 1.9).clamp(140_000.0, 210_000.0);
                    if need_fill_stroke {
                        let st = StrokeStyle {
                            color: e.color,
                            alpha: 255,
                            width: Emu(if e.is_trendline { 14_288 } else { 22_225 }),
                            dash: if e.is_trendline {
                                DashPreset::Dash
                            } else {
                                DashPreset::Solid
                            },
                            head_end: ArrowEndKind::None,
                            tail_end: ArrowEndKind::None,
                        };
                        emit_line_segment_primitive(
                            prims,
                            arena,
                            lx,
                            cur_y,
                            lx + line_w,
                            cur_y,
                            st,
                        );
                        if e.marker != MarkerSymbol::None {
                            emit_marker_primitive(
                                prims,
                                arena,
                                (lx + line_w * 0.5, cur_y),
                                33_000.0,
                                (e.marker, e.auto_idx),
                                FillStyle::solid_opaque(e.color),
                                None,
                            );
                        }
                    }
                    line_w + 36_000.0
                } else if e.marker_only {
                    if need_fill_stroke {
                        emit_marker_primitive(
                            prims,
                            arena,
                            (lx + sw_sz * 0.5, cur_y),
                            36_000.0,
                            (e.marker, e.auto_idx),
                            FillStyle::solid_opaque(e.color),
                            None,
                        );
                    }
                    sw_sz + 36_000.0
                } else {
                    if need_fill_stroke {
                        emit_rect_primitive(
                            prims,
                            arena,
                            [lx, cur_y - sw_sz * 0.5, sw_sz, sw_sz],
                            FillStyle::solid_opaque(e.color),
                            None,
                        );
                    }
                    sw_sz + 36_000.0
                };
                if need_text {
                    let lh = ((label_font_100pt as i64) * 185).max(180_000);
                    emit_chart_label(
                        prims,
                        &e.label,
                        [
                            (lx + sw_advance) as i64,
                            (cur_y as i64) - lh / 2,
                            (wf * 0.21).max(180_000.0) as i64,
                            lh,
                        ],
                        (label_font_100pt, false, dk1),
                        (TextAlign::Left, TextAnchor::Middle, TextVerticalMode::Horz),
                        (text_ctx, arena, glyph_cse, explain),
                    );
                }
                cur_y += row_h;
            }
        }
    }
    let _ = Angle60k(0);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_treemap_or_funnel(
    model: &ChartSpaceModel,
    pg: &ChartPlotGroup,
    px0: f64,
    py0: f64,
    pw: f64,
    ph: f64,
    palette: &[RgbColor; 6],
    dk1: RgbColor,
    lt1: RgbColor,
    need_fill_stroke: bool,
    need_text: bool,
    text_ctx: &mut Option<&mut TextQueryContext<'_>>,
    arena: &mut PathArena,
    glyph_cse: &mut HashMap<GlyphCacheKey, ArenaPathRef>,
    prims: &mut Vec<ChartPrimitive>,
    points_compiled: &mut usize,
    explain: &mut ExplainPlan,
) {
    let ser = match pg.series.first() {
        Some(s) => s,
        None => return,
    };
    let yv = model.arena.values_of(ser.y_slice);
    let cats = model.arena.categories_of(ser.cat_slice);
    if yv.is_empty() {
        return;
    }

    if matches!(pg.kind, PlotKind::Funnel) {
        let max_v = yv
            .iter()
            .copied()
            .fold(0.0f64, |a, b| a.max(b.abs()))
            .max(1e-9);
        let n = yv.len();
        let row_h = ph / (n as f64);
        let cat_col_w = (pw * 0.22).min(680_000.0);
        let bar_area_x = px0 + cat_col_w;
        let bar_area_w = (pw - cat_col_w).max(120_000.0);
        for (i, &v) in yv.iter().enumerate() {
            *points_compiled += 1;
            let frac = (v.abs() / max_v).clamp(0.04, 1.0);
            let bw = bar_area_w * frac;
            let bx = bar_area_x + (bar_area_w - bw) * 0.5;
            let by = py0 + (i as f64) * row_h + row_h * 0.08;
            let bh = (row_h * 0.84).max(19_050.0);
            if need_fill_stroke {
                emit_rect_primitive(
                    prims,
                    arena,
                    [bx, by, bw, bh],
                    FillStyle::solid_opaque(palette[i % 6]),
                    None,
                );
            }
            if need_text {
                if let Some(cat) = cats.get(i).filter(|s| !s.is_empty()) {
                    emit_chart_label(
                        prims,
                        cat,
                        [
                            px0 as i64,
                            by as i64,
                            (cat_col_w - 38_100.0).max(76_200.0) as i64,
                            bh as i64,
                        ],
                        (900, false, dk1),
                        (TextAlign::Right, TextAnchor::Middle, TextVerticalMode::Horz),
                        (text_ctx, arena, glyph_cse, explain),
                    );
                }
                let vs = format_tick_number(v, false);
                emit_chart_label(
                    prims,
                    &vs,
                    [bx as i64, by as i64, bw as i64, bh as i64],
                    (900, true, lt1),
                    (
                        TextAlign::Center,
                        TextAnchor::Middle,
                        TextVerticalMode::Horz,
                    ),
                    (text_ctx, arena, glyph_cse, explain),
                );
            }
        }
        return;
    }

    let mut items: Vec<(usize, f64)> = yv
        .iter()
        .enumerate()
        .filter_map(|(i, &v)| if v > 0.0 { Some((i, v)) } else { None })
        .collect();
    items.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    if items.is_empty() {
        return;
    }

    fn subdivide_treemap(
        slice: &[(usize, f64)],
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        out: &mut Vec<(usize, f64, f64, f64, f64)>,
    ) {
        if slice.is_empty() || w <= 1.0 || h <= 1.0 {
            return;
        }
        if slice.len() == 1 {
            out.push((slice[0].0, x, y, w, h));
            return;
        }
        let total: f64 = slice.iter().map(|p| p.1).sum();
        if total <= 1e-12 {
            return;
        }
        let mut acc = 0.0f64;
        let mut split = 1usize;
        for (i, item) in slice[..slice.len() - 1].iter().enumerate() {
            acc += item.1;
            split = i + 1;
            if acc >= total * 0.5 {
                break;
            }
        }
        let left_sum: f64 = slice[..split].iter().map(|p| p.1).sum();
        let ratio = (left_sum / total).clamp(0.05, 0.95);
        if w >= h {
            let w1 = w * ratio;
            subdivide_treemap(&slice[..split], x, y, w1, h, out);
            subdivide_treemap(&slice[split..], x + w1, y, w - w1, h, out);
        } else {
            let h1 = h * ratio;
            subdivide_treemap(&slice[..split], x, y, w, h1, out);
            subdivide_treemap(&slice[split..], x, y + h1, w, h - h1, out);
        }
    }

    let mut rects = Vec::with_capacity(items.len());
    subdivide_treemap(&items, px0, py0, pw, ph, &mut rects);
    let border_st = StrokeStyle {
        color: lt1,
        alpha: 255,
        width: Emu(19_050),
        dash: DashPreset::Solid,
        head_end: ArrowEndKind::None,
        tail_end: ArrowEndKind::None,
    };
    for (orig_idx, rx, ry, rw, rh) in rects {
        *points_compiled += 1;
        if need_fill_stroke {
            emit_rect_primitive(
                prims,
                arena,
                [rx, ry, rw, rh],
                FillStyle::solid_opaque(palette[orig_idx % 6]),
                Some(border_st),
            );
        }
        if need_text && rw > 220_000.0 && rh > 160_000.0 {
            let cat = cats
                .get(orig_idx)
                .filter(|s| !s.is_empty())
                .cloned()
                .unwrap_or_else(|| format!("{}", orig_idx + 1));
            let lbl = format!("{} ({})", cat, format_tick_number(yv[orig_idx], false));
            emit_chart_label(
                prims,
                &lbl,
                [
                    (rx + 38_100.0) as i64,
                    (ry + 28_575.0) as i64,
                    (rw - 76_200.0) as i64,
                    (rh - 57_150.0) as i64,
                ],
                (900, true, lt1),
                (TextAlign::Left, TextAnchor::Top, TextVerticalMode::Horz),
                (text_ctx, arena, glyph_cse, explain),
            );
        }
    }
}
