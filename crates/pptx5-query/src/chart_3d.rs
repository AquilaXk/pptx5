use crate::chart_compile::{
    emit_chart_label, emit_line_segment_primitive, emit_polyline_primitive, emit_rect_primitive,
    series_primary_color, ChartPrimitive,
};
use crate::{ExplainPlan, TextQueryContext};
use pptx5_geom::{ArenaPathRef, PathArena};
use pptx5_layout::GlyphCacheKey;
use pptx5_model::{
    ArrowEndKind, Bar3DShape, BarGrouping, ChartPlotGroup, ChartSpaceModel, DashPreset, Emu,
    FillStyle, NumFmtFormatter, OfPieKind, OfPieSplitType, RgbColor, SeriesFlags, StrokeStyle,
    TextAlign, TextAnchor, TextVerticalMode, View3DSpec,
};
use std::collections::HashMap;
use std::f64::consts::PI;

#[inline]
fn shade_rgb(c: RgbColor, factor: f64) -> RgbColor {
    let clamp_u8 = |v: f64| -> u8 { v.round().clamp(0.0, 255.0) as u8 };
    if factor <= 1.0 {
        RgbColor {
            r: clamp_u8((c.r as f64) * factor),
            g: clamp_u8((c.g as f64) * factor),
            b: clamp_u8((c.b as f64) * factor),
        }
    } else {
        let lift = (factor - 1.0).clamp(0.0, 1.0);
        RgbColor {
            r: clamp_u8((c.r as f64) + (255.0 - (c.r as f64)) * lift),
            g: clamp_u8((c.g as f64) + (255.0 - (c.g as f64)) * lift),
            b: clamp_u8((c.b as f64) + (255.0 - (c.b as f64)) * lift),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ChartIsometricProjector {
    pub dx_per_z: f64,
    pub dy_per_z: f64,
    pub depth_emu: f64,
}

impl ChartIsometricProjector {
    pub fn from_view3d(v: View3DSpec, plot_w: f64, plot_h: f64) -> Self {
        let rot_y = (v.rot_y_deg as f64).clamp(-90.0, 90.0) * (PI / 180.0);
        let rot_x = (v.rot_x_deg as f64).clamp(-90.0, 90.0) * (PI / 180.0);
        let base_depth =
            (plot_w.min(plot_h) * 0.085) * ((v.depth_pct as f64) / 100.0).clamp(0.25, 3.0);
        let dx = rot_y.sin().clamp(-0.85, 0.85);
        let dy = -rot_x.sin().clamp(-0.85, 0.85);
        Self {
            dx_per_z: if dx.abs() < 0.08 { 0.42 } else { dx },
            dy_per_z: if dy.abs() < 0.08 { -0.34 } else { dy },
            depth_emu: base_depth.max(25_400.0),
        }
    }

    #[inline]
    pub fn project(&self, x: f64, y: f64, z_frac: f64) -> (f64, f64) {
        let z = z_frac * self.depth_emu;
        (x + z * self.dx_per_z, y + z * self.dy_per_z)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn emit_3d_bar_solid(
    prims: &mut Vec<ChartPrimitive>,
    arena: &mut PathArena,
    proj: &ChartIsometricProjector,
    shape: Bar3DShape,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    horizontal: bool,
    base_color: RgbColor,
) {
    if w <= 1.0 || h <= 1.0 {
        return;
    }
    let front_c = base_color;
    let top_c = shade_rgb(base_color, 1.24);
    let side_c = shade_rgb(base_color, 0.72);
    let dark_c = shade_rgb(base_color, 0.56);

    match shape {
        Bar3DShape::Pyramid | Bar3DShape::PyramidToMax => {
            if horizontal {
                let apex_front = (x + w, y + h * 0.5);
                let apex_back = proj.project(x + w, y + h * 0.5, 1.0);
                let p_tl = (x, y);
                let p_bl = (x, y + h);
                let b_tl = proj.project(x, y, 1.0);
                emit_polyline_primitive(
                    prims,
                    arena,
                    &[p_tl, b_tl, apex_back, apex_front],
                    false,
                    true,
                    FillStyle::solid_opaque(top_c),
                    None,
                );
                emit_polyline_primitive(
                    prims,
                    arena,
                    &[p_tl, apex_front, p_bl],
                    false,
                    true,
                    FillStyle::solid_opaque(front_c),
                    None,
                );
            } else {
                let apex = proj.project(x + w * 0.5, y, 0.5);
                let f_bl = (x, y + h);
                let f_br = (x + w, y + h);
                let b_br = proj.project(x + w, y + h, 1.0);
                emit_polyline_primitive(
                    prims,
                    arena,
                    &[f_br, b_br, apex],
                    false,
                    true,
                    FillStyle::solid_opaque(side_c),
                    None,
                );
                emit_polyline_primitive(
                    prims,
                    arena,
                    &[f_bl, f_br, apex],
                    false,
                    true,
                    FillStyle::solid_opaque(front_c),
                    None,
                );
            }
        }
        Bar3DShape::Cone | Bar3DShape::ConeToMax => {
            let apex = if horizontal {
                proj.project(x + w, y + h * 0.5, 0.5)
            } else {
                proj.project(x + w * 0.5, y, 0.5)
            };
            let steps = 8usize;
            for s in 0..steps {
                let t0 = (s as f64) / (steps as f64);
                let t1 = ((s + 1) as f64) / (steps as f64);
                let shade_f = 1.18 - 0.52 * t0;
                let band_c = shade_rgb(base_color, shade_f);
                if horizontal {
                    let y0 = y + h * t0;
                    let y1 = y + h * t1;
                    emit_polyline_primitive(
                        prims,
                        arena,
                        &[(x, y0), apex, (x, y1)],
                        false,
                        true,
                        FillStyle::solid_opaque(band_c),
                        None,
                    );
                } else {
                    let x0 = x + w * t0;
                    let x1 = x + w * t1;
                    emit_polyline_primitive(
                        prims,
                        arena,
                        &[(x0, y + h), (x1, y + h), apex],
                        false,
                        true,
                        FillStyle::solid_opaque(band_c),
                        None,
                    );
                }
            }
        }
        Bar3DShape::Cylinder => {
            let bands = 6usize;
            for b in 0..bands {
                let t0 = (b as f64) / (bands as f64);
                let t1 = ((b + 1) as f64) / (bands as f64);
                let bell = ((t0 + 0.15) * PI).sin();
                let band_c = shade_rgb(base_color, 0.68 + 0.52 * bell);
                if horizontal {
                    emit_rect_primitive(
                        prims,
                        arena,
                        x,
                        y + h * t0,
                        w,
                        (h * (t1 - t0)).max(1.0),
                        FillStyle::solid_opaque(band_c),
                        None,
                    );
                } else {
                    emit_rect_primitive(
                        prims,
                        arena,
                        x + w * t0,
                        y,
                        (w * (t1 - t0)).max(1.0),
                        h,
                        FillStyle::solid_opaque(band_c),
                        None,
                    );
                }
            }
            if !horizontal {
                let cap_ry = (w * 0.16).min(proj.depth_emu * 0.45).max(9_525.0);
                let mut cap = Vec::with_capacity(20);
                for i in 0..20 {
                    let a = (i as f64) * (2.0 * PI / 20.0);
                    cap.push((x + w * 0.5 + (w * 0.5) * a.cos(), y + cap_ry * a.sin()));
                }
                emit_polyline_primitive(
                    prims,
                    arena,
                    &cap,
                    false,
                    true,
                    FillStyle::solid_opaque(top_c),
                    None,
                );
            }
        }
        Bar3DShape::Box => {
            let f_tl = (x, y);
            let f_tr = (x + w, y);
            let f_br = (x + w, y + h);
            let f_bl = (x, y + h);
            let b_tl = proj.project(x, y, 1.0);
            let b_tr = proj.project(x + w, y, 1.0);
            let b_br = proj.project(x + w, y + h, 1.0);

            if proj.dy_per_z <= 0.0 {
                emit_polyline_primitive(
                    prims,
                    arena,
                    &[f_tl, b_tl, b_tr, f_tr],
                    false,
                    true,
                    FillStyle::solid_opaque(top_c),
                    None,
                );
            }
            if proj.dx_per_z >= 0.0 {
                emit_polyline_primitive(
                    prims,
                    arena,
                    &[f_tr, b_tr, b_br, f_br],
                    false,
                    true,
                    FillStyle::solid_opaque(side_c),
                    None,
                );
            } else {
                let b_bl = proj.project(x, y + h, 1.0);
                emit_polyline_primitive(
                    prims,
                    arena,
                    &[f_tl, b_tl, b_bl, f_bl],
                    false,
                    true,
                    FillStyle::solid_opaque(dark_c),
                    None,
                );
            }
            emit_rect_primitive(
                prims,
                arena,
                x,
                y,
                w,
                h,
                FillStyle::solid_opaque(front_c),
                None,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_pie_3d(
    model: &ChartSpaceModel,
    pg: &ChartPlotGroup,
    view3d: View3DSpec,
    first_slice_deg: f64,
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
    let vals = model.arena.values_of(ser.y_slice);
    let cats = model.arena.categories_of(ser.cat_slice);
    let total: f64 = vals.iter().copied().filter(|&v| v > 0.0).sum();
    if total <= 1e-12 {
        return;
    }

    let tilt_deg = (view3d.rot_x_deg as f64).clamp(12.0, 75.0);
    let y_squash = (tilt_deg * (PI / 180.0)).sin().clamp(0.35, 0.88);
    let rx = (pw * 0.375).min((ph * 0.405) / y_squash).max(95_250.0);
    let ry = rx * y_squash;
    let thickness = (rx * 0.195 * (1.0 - y_squash * 0.36)).clamp(32_000.0, 340_000.0);
    let cx = px0 + pw * 0.497;
    let cy = py0 + ph * 0.545 - thickness * 0.12;

    let mut slices: Vec<(usize, f64, f64, RgbColor, f64)> = Vec::new();
    let mut cur_ang = (first_slice_deg - 90.0) * (PI / 180.0);

    for (i, &v) in vals.iter().enumerate() {
        if v <= 0.0 {
            continue;
        }
        let sweep = (v / total) * 2.0 * PI;
        let clr = ser
            .point_fills
            .iter()
            .find(|&&(idx, _)| idx as usize == i)
            .and_then(|(_, f)| match f {
                FillStyle::Solid { color, .. } => Some(*color),
                _ => None,
            })
            .unwrap_or(palette[i % 6]);
        let exp_pct = ser
            .point_explosions
            .iter()
            .find(|&&(idx, _)| idx as usize == i)
            .map(|&(_, e)| e)
            .unwrap_or(0.0);
        slices.push((i, cur_ang, cur_ang + sweep, clr, exp_pct));
        cur_ang += sweep;
    }

    let mut rim_quads: Vec<(f64, [(f64, f64); 4], RgbColor)> = Vec::new();
    for &(_, a0, a1, clr, exp_pct) in &slices {
        let mid = 0.5 * (a0 + a1);
        let exp_r = (exp_pct / 100.0).clamp(0.0, 0.45) * rx * 0.45;
        let ocx = cx + exp_r * mid.cos();
        let ocy = cy + exp_r * y_squash * mid.sin();

        let steps = (((a1 - a0).abs() / (PI / 24.0)).ceil() as usize).clamp(4, 64);
        for s in 0..steps {
            let t0 = a0 + (a1 - a0) * ((s as f64) / (steps as f64));
            let t1 = a0 + (a1 - a0) * (((s + 1) as f64) / (steps as f64));
            let tm = 0.5 * (t0 + t1);
            if tm.sin() > -0.15 {
                let x0 = ocx + rx * t0.cos();
                let y0 = ocy + ry * t0.sin();
                let x1 = ocx + rx * t1.cos();
                let y1 = ocy + ry * t1.sin();
                let shade = (0.58 + 0.22 * tm.cos()).clamp(0.42, 0.85);
                rim_quads.push((
                    tm.sin(),
                    [
                        (x0, y0),
                        (x1, y1),
                        (x1, y1 + thickness),
                        (x0, y0 + thickness),
                    ],
                    shade_rgb(clr, shade),
                ));
            }
        }

        for &ang in &[a0, a1] {
            let wall_depth = 0.5 * ang.sin();
            let wx = ocx + rx * ang.cos();
            let wy = ocy + ry * ang.sin();
            rim_quads.push((
                wall_depth - 0.02,
                [
                    (ocx, ocy),
                    (wx, wy),
                    (wx, wy + thickness),
                    (ocx, ocy + thickness),
                ],
                shade_rgb(clr, 0.64),
            ));
        }
    }

    rim_quads.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    if need_fill_stroke {
        for (_, quad, r_clr) in rim_quads {
            emit_polyline_primitive(
                prims,
                arena,
                &quad,
                false,
                true,
                FillStyle::solid_opaque(r_clr),
                None,
            );
        }
    }

    let mut top_order = slices.clone();
    top_order.sort_by(|a, b| {
        let ya = (0.5 * (a.1 + a.2)).sin();
        let yb = (0.5 * (b.1 + b.2)).sin();
        ya.partial_cmp(&yb).unwrap_or(std::cmp::Ordering::Equal)
    });

    let sep_stroke = StrokeStyle {
        color: lt1,
        alpha: 220,
        width: Emu(12_700),
        dash: DashPreset::Solid,
        head_end: ArrowEndKind::None,
        tail_end: ArrowEndKind::None,
    };

    for (orig_i, a0, a1, clr, exp_pct) in top_order {
        *points_compiled += 1;
        let mid = 0.5 * (a0 + a1);
        let exp_r = (exp_pct / 100.0).clamp(0.0, 0.45) * rx * 0.45;
        let ocx = cx + exp_r * mid.cos();
        let ocy = cy + exp_r * y_squash * mid.sin();

        if need_fill_stroke {
            let steps = (((a1 - a0).abs() / (PI / 28.0)).ceil() as usize).clamp(4, 72);
            let mut poly = Vec::with_capacity(steps + 2);
            poly.push((ocx, ocy));
            for s in 0..=steps {
                let ang = a0 + (a1 - a0) * ((s as f64) / (steps as f64));
                poly.push((ocx + rx * ang.cos(), ocy + ry * ang.sin()));
            }
            let top_lit = shade_rgb(clr, 1.06);
            emit_polyline_primitive(
                prims,
                arena,
                &poly,
                false,
                true,
                FillStyle::solid_opaque(top_lit),
                Some(sep_stroke),
            );
        }

        if need_text
            && (ser.flags.has(SeriesFlags::SHOW_VAL)
                || ser.flags.has(SeriesFlags::SHOW_PERCENT)
                || ser.flags.has(SeriesFlags::SHOW_CAT_NAME))
        {
            let mut parts = Vec::new();
            if ser.flags.has(SeriesFlags::SHOW_CAT_NAME) {
                if let Some(c) = cats.get(orig_i).filter(|s| !s.is_empty()) {
                    parts.push(c.clone());
                }
            }
            if ser.flags.has(SeriesFlags::SHOW_VAL) {
                parts.push(
                    NumFmtFormatter::format_value(vals[orig_i], ser.dlbl_num_fmt.as_deref(), false)
                        .text,
                );
            }
            if ser.flags.has(SeriesFlags::SHOW_PERCENT) {
                parts.push(format!("{:.0}%", (vals[orig_i] / total) * 100.0));
            }
            if !parts.is_empty() {
                let sep = ser.dlbl_separator.as_deref().unwrap_or(", ");
                let lbl = parts.join(sep);
                let lx = ocx + rx * 0.56 * mid.cos() - 300_000.0;
                let ly = ocy + ry * 0.56 * mid.sin() - 110_000.0;
                emit_chart_label(
                    prims,
                    &lbl,
                    lx as i64,
                    ly as i64,
                    600_000,
                    220_000,
                    1_100,
                    false,
                    dk1,
                    TextAlign::Center,
                    TextAnchor::Middle,
                    TextVerticalMode::Horz,
                    text_ctx,
                    arena,
                    glyph_cse,
                    explain,
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_of_pie_chart(
    model: &ChartSpaceModel,
    pg: &ChartPlotGroup,
    sub_kind: OfPieKind,
    split_type: OfPieSplitType,
    split_pos: f64,
    second_pie_scale_pct: u16,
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
    let vals = model.arena.values_of(ser.y_slice);
    let cats = model.arena.categories_of(ser.cat_slice);
    let total: f64 = vals.iter().copied().filter(|&v| v > 0.0).sum();
    if total <= 1e-12 {
        return;
    }

    let n = vals.len();
    let split_count = match split_type {
        OfPieSplitType::Position => {
            (split_pos.round() as usize).clamp(1, n.saturating_sub(1).max(1))
        }
        _ => 2.min(n.saturating_sub(1).max(1)),
    };

    let mut primary_items: Vec<(String, f64, RgbColor)> = Vec::new();
    let mut secondary_items: Vec<(String, f64, RgbColor)> = Vec::new();
    let mut sec_sum = 0.0f64;

    for (i, &v) in vals.iter().enumerate() {
        if v <= 0.0 {
            continue;
        }
        let name = cats
            .get(i)
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| format!("{}", i + 1));
        let is_sec = match split_type {
            OfPieSplitType::Value => v < split_pos,
            OfPieSplitType::Percent => (v / total) * 100.0 < split_pos,
            _ => i >= n.saturating_sub(split_count),
        };
        if is_sec && n > 1 {
            sec_sum += v;
            secondary_items.push((name, v, palette[(i + 1) % 6]));
        } else {
            primary_items.push((name, v, palette[i % 6]));
        }
    }

    if secondary_items.is_empty() && primary_items.len() > 1 {
        if let Some(last) = primary_items.pop() {
            sec_sum += last.1;
            secondary_items.push(last);
        }
    }

    let r1 = (pw * 0.24).min(ph * 0.38).max(95_250.0);
    let r2 = (r1 * ((second_pie_scale_pct as f64) / 100.0).clamp(0.45, 1.25)).min(ph * 0.34);
    let cx1 = px0 + pw * 0.30;
    let cy1 = py0 + ph * 0.50;
    let cx2 = px0 + pw * 0.76;
    let cy2 = py0 + ph * 0.50;

    let other_sweep = if sec_sum > 0.0 {
        (sec_sum / total) * 2.0 * PI
    } else {
        0.0
    };
    let mut cur_ang = other_sweep * 0.5;
    let sep_st = StrokeStyle {
        color: lt1,
        alpha: 240,
        width: Emu(12_700),
        dash: DashPreset::Solid,
        head_end: ArrowEndKind::None,
        tail_end: ArrowEndKind::None,
    };

    for (_, val, clr) in &primary_items {
        *points_compiled += 1;
        let sw = (*val / total) * 2.0 * PI;
        if need_fill_stroke {
            emit_pie_sector_2d(
                prims,
                arena,
                cx1,
                cy1,
                r1,
                cur_ang,
                cur_ang + sw,
                *clr,
                Some(sep_st),
            );
        }
        cur_ang += sw;
    }

    if sec_sum > 0.0 && need_fill_stroke {
        emit_pie_sector_2d(
            prims,
            arena,
            cx1,
            cy1,
            r1,
            -other_sweep * 0.5,
            other_sweep * 0.5,
            RgbColor {
                r: 165,
                g: 165,
                b: 165,
            },
            Some(sep_st),
        );
    }

    let conn_st = StrokeStyle {
        color: RgbColor {
            r: 130,
            g: 130,
            b: 130,
        },
        alpha: 220,
        width: Emu(12_700),
        dash: DashPreset::Solid,
        head_end: ArrowEndKind::None,
        tail_end: ArrowEndKind::None,
    };

    let p_top = (
        cx1 + r1 * (-other_sweep * 0.5).cos(),
        cy1 + r1 * (-other_sweep * 0.5).sin(),
    );
    let p_bot = (
        cx1 + r1 * (other_sweep * 0.5).cos(),
        cy1 + r1 * (other_sweep * 0.5).sin(),
    );

    match sub_kind {
        OfPieKind::PieOfPie => {
            if need_fill_stroke {
                emit_line_segment_primitive(prims, arena, p_top.0, p_top.1, cx2, cy2 - r2, conn_st);
                emit_line_segment_primitive(prims, arena, p_bot.0, p_bot.1, cx2, cy2 + r2, conn_st);
            }
            let mut sa = -PI * 0.5;
            for (_, sval, sclr) in &secondary_items {
                *points_compiled += 1;
                let sw = if sec_sum > 0.0 {
                    (*sval / sec_sum) * 2.0 * PI
                } else {
                    0.0
                };
                if need_fill_stroke {
                    emit_pie_sector_2d(
                        prims,
                        arena,
                        cx2,
                        cy2,
                        r2,
                        sa,
                        sa + sw,
                        *sclr,
                        Some(sep_st),
                    );
                }
                sa += sw;
            }
        }
        OfPieKind::BarOfPie => {
            let bw = (r2 * 0.95).max(95_250.0);
            let bh_total = (r2 * 1.75).max(152_400.0);
            let bx = cx2 - bw * 0.5;
            let by0 = cy2 - bh_total * 0.5;
            if need_fill_stroke {
                emit_line_segment_primitive(prims, arena, p_top.0, p_top.1, bx, by0, conn_st);
                emit_line_segment_primitive(
                    prims,
                    arena,
                    p_bot.0,
                    p_bot.1,
                    bx,
                    by0 + bh_total,
                    conn_st,
                );
            }
            let mut cur_y = by0;
            for (sname, sval, sclr) in &secondary_items {
                *points_compiled += 1;
                let sh = if sec_sum > 0.0 {
                    (*sval / sec_sum) * bh_total
                } else {
                    0.0
                };
                if need_fill_stroke {
                    emit_rect_primitive(
                        prims,
                        arena,
                        bx,
                        cur_y,
                        bw,
                        sh.max(9_525.0),
                        FillStyle::solid_opaque(*sclr),
                        Some(sep_st),
                    );
                }
                if need_text && sh > 120_000.0 {
                    emit_chart_label(
                        prims,
                        sname,
                        (bx + bw + 25_400.0) as i64,
                        cur_y as i64,
                        450_000,
                        sh as i64,
                        800,
                        false,
                        dk1,
                        TextAlign::Left,
                        TextAnchor::Middle,
                        TextVerticalMode::Horz,
                        text_ctx,
                        arena,
                        glyph_cse,
                        explain,
                    );
                }
                cur_y += sh;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_pie_sector_2d(
    prims: &mut Vec<ChartPrimitive>,
    arena: &mut PathArena,
    cx: f64,
    cy: f64,
    r: f64,
    a0: f64,
    a1: f64,
    color: RgbColor,
    stroke: Option<StrokeStyle>,
) {
    let steps = (((a1 - a0).abs() / (PI / 24.0)).ceil() as usize).clamp(3, 64);
    let mut pts = Vec::with_capacity(steps + 2);
    pts.push((cx, cy));
    for s in 0..=steps {
        let a = a0 + (a1 - a0) * ((s as f64) / (steps as f64));
        pts.push((cx + r * a.cos(), cy + r * a.sin()));
    }
    emit_polyline_primitive(
        prims,
        arena,
        &pts,
        false,
        true,
        FillStyle::solid_opaque(color),
        stroke,
    );
}

#[allow(clippy::too_many_arguments)]
pub fn render_surface_3d_chart(
    model: &ChartSpaceModel,
    pg: &ChartPlotGroup,
    view3d: View3DSpec,
    wireframe: bool,
    px0: f64,
    py0: f64,
    pw: f64,
    ph: f64,
    palette: &[RgbColor; 6],
    need_fill_stroke: bool,
    arena: &mut PathArena,
    prims: &mut Vec<ChartPrimitive>,
    points_compiled: &mut usize,
) {
    let rows = pg.series.len();
    if rows == 0 {
        return;
    }
    let cols = pg
        .series
        .iter()
        .map(|s| model.arena.values_of(s.y_slice).len())
        .max()
        .unwrap_or(0);
    if cols < 2 {
        return;
    }

    let mut min_v = f64::INFINITY;
    let mut max_v = f64::NEG_INFINITY;
    for s in &pg.series {
        for &v in model.arena.values_of(s.y_slice) {
            if v.is_finite() {
                min_v = min_v.min(v);
                max_v = max_v.max(v);
            }
        }
    }
    if !min_v.is_finite() || (max_v - min_v).abs() < 1e-9 {
        min_v = 0.0;
        max_v = 1.0;
    }
    let span_v = (max_v - min_v).max(1e-9);

    let proj = ChartIsometricProjector::from_view3d(view3d, pw, ph);
    let inner_w = pw * 0.78;
    let inner_h = ph * 0.68;
    let base_x = px0 + pw * 0.06;
    let base_y = py0 + ph * 0.86;

    let map_surface_pt = |r_idx: usize, c_idx: usize, val: f64| -> (f64, f64) {
        let u = (c_idx as f64) / ((cols - 1).max(1) as f64);
        let z = if rows > 1 {
            (r_idx as f64) / ((rows - 1) as f64) * 2.2
        } else {
            0.0
        };
        let h_norm = ((val - min_v) / span_v).clamp(0.0, 1.0);
        let x2d = base_x + u * inner_w;
        let y2d = base_y - h_norm * inner_h;
        proj.project(x2d, y2d, z)
    };

    let mesh_st = StrokeStyle {
        color: RgbColor {
            r: 70,
            g: 70,
            b: 70,
        },
        alpha: 200,
        width: Emu(9_525),
        dash: DashPreset::Solid,
        head_end: ArrowEndKind::None,
        tail_end: ArrowEndKind::None,
    };

    for r in (0..rows.saturating_sub(1).max(1)).rev() {
        let r1 = (r + 1).min(rows - 1);
        let row0 = model.arena.values_of(pg.series[r].y_slice);
        let row1 = model.arena.values_of(pg.series[r1].y_slice);
        for c in 0..(cols - 1) {
            *points_compiled += 1;
            let v00 = row0.get(c).copied().unwrap_or(min_v);
            let v01 = row0.get(c + 1).copied().unwrap_or(min_v);
            let v11 = row1.get(c + 1).copied().unwrap_or(v01);
            let v10 = row1.get(c).copied().unwrap_or(v00);

            if need_fill_stroke {
                let p00 = map_surface_pt(r, c, v00);
                let p01 = map_surface_pt(r, c + 1, v01);
                let p11 = map_surface_pt(r1, c + 1, v11);
                let p10 = map_surface_pt(r1, c, v10);
                let avg_norm = (((v00 + v01 + v11 + v10) * 0.25 - min_v) / span_v).clamp(0.0, 1.0);
                let band_idx = ((avg_norm * 5.99).floor() as usize).min(5);
                let fill = if wireframe {
                    FillStyle::None
                } else {
                    FillStyle::solid_opaque(palette[band_idx])
                };
                emit_polyline_primitive(
                    prims,
                    arena,
                    &[p00, p01, p11, p10],
                    false,
                    true,
                    fill,
                    Some(mesh_st),
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn emit_3d_line_or_area_ribbon(
    prims: &mut Vec<ChartPrimitive>,
    arena: &mut PathArena,
    proj: &ChartIsometricProjector,
    pts_front: &[(f64, f64)],
    baseline_y: f64,
    z_layer: f64,
    is_area: bool,
    color: RgbColor,
) {
    if pts_front.len() < 2 {
        return;
    }
    let z0 = z_layer;
    let z1 = z_layer + 0.75;
    let top_c = shade_rgb(color, 1.20);
    let front_c = color;
    let side_c = shade_rgb(color, 0.74);

    for w in pts_front.windows(2) {
        let f0 = proj.project(w[0].0, w[0].1, z0);
        let f1 = proj.project(w[1].0, w[1].1, z0);
        let b1 = proj.project(w[1].0, w[1].1, z1);
        let b0 = proj.project(w[0].0, w[0].1, z1);
        emit_polyline_primitive(
            prims,
            arena,
            &[f0, f1, b1, b0],
            false,
            true,
            FillStyle::solid_opaque(top_c),
            None,
        );
    }

    if is_area {
        let last = *pts_front.last().unwrap_or(&pts_front[0]);
        let r_top_f = proj.project(last.0, last.1, z0);
        let r_top_b = proj.project(last.0, last.1, z1);
        let r_bot_b = proj.project(last.0, baseline_y, z1);
        let r_bot_f = proj.project(last.0, baseline_y, z0);
        emit_polyline_primitive(
            prims,
            arena,
            &[r_top_f, r_top_b, r_bot_b, r_bot_f],
            false,
            true,
            FillStyle::solid_opaque(side_c),
            None,
        );

        let mut poly = Vec::with_capacity(pts_front.len() + 2);
        let first_x = pts_front[0].0;
        poly.push(proj.project(first_x, baseline_y, z0));
        for &(x, y) in pts_front {
            poly.push(proj.project(x, y, z0));
        }
        poly.push(proj.project(last.0, baseline_y, z0));
        emit_polyline_primitive(
            prims,
            arena,
            &poly,
            false,
            true,
            FillStyle::solid_opaque(front_c),
            None,
        );
    }
    let _ = (BarGrouping::Standard, series_primary_color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isometric_projector_and_bar3d_emit_non_empty_shaded_faces() {
        let mut arena = PathArena::default();
        let mut prims = Vec::new();
        let proj =
            ChartIsometricProjector::from_view3d(View3DSpec::default(), 4_000_000.0, 3_000_000.0);
        for shape in [
            Bar3DShape::Box,
            Bar3DShape::Cylinder,
            Bar3DShape::Cone,
            Bar3DShape::Pyramid,
        ] {
            let before = prims.len();
            emit_3d_bar_solid(
                &mut prims,
                &mut arena,
                &proj,
                shape,
                100_000.0,
                100_000.0,
                250_000.0,
                800_000.0,
                false,
                RgbColor {
                    r: 68,
                    g: 114,
                    b: 196,
                },
            );
            assert!(prims.len() > before);
        }
    }
}
