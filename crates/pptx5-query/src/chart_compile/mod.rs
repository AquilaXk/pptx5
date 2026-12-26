//! Phase 5 Pure-Rust DrawingML ChartML (`c:chartSpace`) Vector & Glyph Compiler:
//! Supports Clustered/Stacked/100%-Stacked Column & Horizontal Bar, Line (Straight &
//! Catmull-Rom Cubic Bezier Smooth), Area, Pie (Exploded) & Doughnut, Scatter (with OLS
//! Linear Regression Trendline), Bubble, Radar, Stock (HLC/OHLC), Multi-Plot Combo Charts,
//! Error Bars, Data Labels, Legends, and `O(log N)` Monotonic Series Viewport Culling.

use crate::{ExplainPlan, Projection, SceneQuery, TextQueryContext};
use pptx5_geom::{ArenaPathRef, PathArena, SubpathFlags, SubpathShade};
use pptx5_layout::{compile_shape_text_layout, GlyphCacheKey, LayoutCseStats, TextStyleCascade};
pub use pptx5_layout::{ChartPrimitive, CompiledChart};
use pptx5_model::{
    Affine2D, Angle60k, ArrowEndKind, AxisFlags, AxisPos, BarGrouping, ChartPlotGroup,
    ChartSeriesModel, ChartSpaceModel, DashPreset, Emu, ErrorBarAmount, ErrorBarDir, FillStyle,
    LegendPos, MarkerSymbol, ParaPropMask, ParagraphModel, PlotKind, PropMask, RawShapeStyle,
    RgbColor, RunPropMask, RunStylePatch, SeriesFlags, ShapeFlags, StrokeStyle, TextAlign,
    TextAnchor, TextBodyProps, TextLevelStyle, TextRunModel, TextVerticalMode, ThemePalette,
};
use std::collections::{BTreeMap, HashMap};
use std::f64::consts::PI;

mod cartesian;
mod radial_and_legend;
use cartesian::*;
use radial_and_legend::*;

#[derive(Clone, Copy)]
pub(crate) struct NiceScale {
    min: f64,
    max: f64,
    step: f64,
}

impl NiceScale {
    #[inline]
    fn norm(self, v: f64) -> f64 {
        let span = (self.max - self.min).max(1e-9);
        ((v - self.min) / span).clamp(0.0, 1.0)
    }

    fn ticks(self) -> Vec<f64> {
        let mut out = Vec::new();
        if self.step <= 1e-12 || self.max < self.min {
            return vec![self.min, self.max];
        }
        let count = (((self.max - self.min) / self.step).round() as usize).min(32);
        for i in 0..=count {
            let v = self.min + (i as f64) * self.step;
            let snapped = if v.abs() < self.step * 1e-6 { 0.0 } else { v };
            if snapped <= self.max + self.step * 1e-4 {
                out.push(snapped);
            }
        }
        out
    }
}

pub(crate) fn compute_nice_scale(
    data_min: f64,
    data_max: f64,
    anchor_zero: bool,
    explicit_min: Option<f64>,
    explicit_max: Option<f64>,
    explicit_step: Option<f64>,
    pad_both_ends: bool,
) -> NiceScale {
    let mut lo = if anchor_zero {
        data_min.min(0.0)
    } else {
        data_min
    };
    let mut hi = if anchor_zero {
        data_max.max(0.0)
    } else {
        data_max
    };
    if !lo.is_finite() || !hi.is_finite() {
        lo = 0.0;
        hi = 1.0;
    }
    if (hi - lo).abs() < 1e-9 {
        if hi == 0.0 {
            hi = 1.0;
        } else if hi > 0.0 {
            lo = if anchor_zero { 0.0 } else { hi * 0.5 };
            hi *= 1.2;
        } else {
            hi = 0.0;
            lo *= 1.2;
        }
    }

    if pad_both_ends {
        let span = (hi - lo).max(1.0);
        if explicit_min.is_none() {
            lo -= span * 0.12;
            if data_min >= 0.0 && lo < 0.0 && data_min > span * 0.25 {
                lo = lo.max(0.0);
            }
        }
        if explicit_max.is_none() {
            hi += span * 0.12;
        }
    } else {
        let span = hi - lo;
        if explicit_max.is_none() && hi > 0.0 {
            hi += span * 0.05;
        }
        if explicit_min.is_none() && lo < 0.0 {
            lo -= span * 0.05;
        }
    }

    if let Some(emn) = explicit_min {
        lo = emn;
    }
    if let Some(emx) = explicit_max {
        hi = emx;
    }

    let raw_range = (hi - lo).abs().max(1e-9);
    let step = match explicit_step {
        Some(s) if s > 1e-9 => s,
        _ => {
            let rough = raw_range / 9.5;
            let exp = rough.log10().floor();
            let base = 10.0f64.powf(exp);
            let frac = rough / base;
            let nice_frac = if frac <= 1.0 {
                1.0
            } else if frac <= 2.0 {
                2.0
            } else if frac <= 5.0 {
                5.0
            } else {
                10.0
            };
            nice_frac * base
        }
    };

    let final_min = explicit_min.unwrap_or_else(|| (lo / step).floor() * step);
    let mut final_max = explicit_max.unwrap_or_else(|| (hi / step).ceil() * step);
    if final_max <= final_min {
        final_max = final_min + step;
    }

    NiceScale {
        min: final_min,
        max: final_max,
        step,
    }
}

pub fn format_tick_with_numfmt(val: f64, fmt_code: Option<&str>, is_percent: bool) -> String {
    if fmt_code.is_some() {
        return pptx5_model::NumFmtFormatter::format_value(val, fmt_code, is_percent).text;
    }
    format_tick_number(val, is_percent)
}

pub(crate) fn format_tick_number(val: f64, is_percent: bool) -> String {
    if is_percent {
        return format!("{:.0}%", val);
    }
    if val.abs() < 1e-9 {
        return "0".to_string();
    }
    let rounded = (val * 1000.0).round() / 1000.0;
    if (rounded - rounded.round()).abs() < 1e-6 {
        format!("{:.0}", rounded.round())
    } else if (rounded * 10.0 - (rounded * 10.0).round()).abs() < 1e-5 {
        format!("{:.1}", rounded)
    } else {
        format!("{:.2}", rounded)
    }
}

pub(crate) fn apply_chart_style_accent_mod(c: RgbColor, style_id: u16) -> RgbColor {
    let base = if style_id > 100 {
        style_id - 100
    } else {
        style_id
    };
    if !(17..=24).contains(&base) && !(33..=40).contains(&base) {
        return c;
    }
    let rf = (c.r as f64) / 255.0;
    let gf = (c.g as f64) / 255.0;
    let bf = (c.b as f64) / 255.0;
    let max_c = rf.max(gf).max(bf);
    let min_c = rf.min(gf).min(bf);
    let mut l = 0.5 * (max_c + min_c);
    if (max_c - min_c).abs() < 1e-9 {
        let v = (l * 0.91 * 255.0).round().clamp(0.0, 255.0) as u8;
        return RgbColor { r: v, g: v, b: v };
    }
    let d = max_c - min_c;
    let mut s = if l > 0.5 {
        d / (2.0 - max_c - min_c)
    } else {
        d / (max_c + min_c)
    };
    let h = if (max_c - rf).abs() < 1e-9 {
        ((gf - bf) / d + if gf < bf { 6.0 } else { 0.0 }) / 6.0
    } else if (max_c - gf).abs() < 1e-9 {
        ((bf - rf) / d + 2.0) / 6.0
    } else {
        ((rf - gf) / d + 4.0) / 6.0
    };
    s = (s * 1.32).clamp(0.0, 1.0);
    l = (l * 0.91).clamp(0.0, 1.0);
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p_val = 2.0 * l - q;
    let hue2rgb = |t_in: f64| -> f64 {
        let mut t = t_in;
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            return p_val + (q - p_val) * 6.0 * t;
        }
        if t < 0.5 {
            return q;
        }
        if t < 2.0 / 3.0 {
            return p_val + (q - p_val) * (2.0 / 3.0 - t) * 6.0;
        }
        p_val
    };
    RgbColor {
        r: (hue2rgb(h + 1.0 / 3.0) * 255.0).round().clamp(0.0, 255.0) as u8,
        g: (hue2rgb(h) * 255.0).round().clamp(0.0, 255.0) as u8,
        b: (hue2rgb(h - 1.0 / 3.0) * 255.0).round().clamp(0.0, 255.0) as u8,
    }
}

pub(crate) fn resolve_accent_palette(
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
    style_id: u16,
) -> [RgbColor; 6] {
    const SLOTS: [&str; 6] = [
        "accent1", "accent2", "accent3", "accent4", "accent5", "accent6",
    ];
    const DEFAULTS: [RgbColor; 6] = [
        RgbColor {
            r: 68,
            g: 114,
            b: 196,
        },
        RgbColor {
            r: 237,
            g: 125,
            b: 49,
        },
        RgbColor {
            r: 165,
            g: 165,
            b: 165,
        },
        RgbColor {
            r: 255,
            g: 192,
            b: 0,
        },
        RgbColor {
            r: 91,
            g: 155,
            b: 213,
        },
        RgbColor {
            r: 112,
            g: 173,
            b: 71,
        },
    ];
    let mut out = DEFAULTS;
    for i in 0..6 {
        if let Some(c) = theme.resolve_slot(SLOTS[i], color_map) {
            out[i] = apply_chart_style_accent_mod(c, style_id);
        } else {
            out[i] = apply_chart_style_accent_mod(out[i], style_id);
        }
    }
    out
}

pub(crate) fn series_primary_color(
    ser: &ChartSeriesModel,
    palette: &[RgbColor; 6],
    global_idx: usize,
) -> RgbColor {
    if let Some(FillStyle::Solid { color, .. }) = ser.fill {
        return color;
    }
    if let Some(ref st) = ser.stroke {
        return st.color;
    }
    if let Some(FillStyle::Solid { color, .. }) = ser.marker.fill {
        return color;
    }
    palette[global_idx % 6]
}

pub(crate) fn emit_rect_primitive(
    prims: &mut Vec<ChartPrimitive>,
    arena: &mut PathArena,
    rect: [f64; 4],
    fill: FillStyle,
    stroke: Option<StrokeStyle>,
) {
    let [x, y, w, h] = rect;
    if w <= 0.5 || h <= 0.5 {
        return;
    }
    let sub_start = arena.mark_shape_start();
    let flags = match (&fill, &stroke) {
        (FillStyle::None, Some(_)) => SubpathFlags::stroke_only(),
        (_, Some(_)) => SubpathFlags::norm(),
        (_, None) => SubpathFlags::fill_only(SubpathShade::Norm),
    };
    let mut sb = arena.begin_subpath(flags);
    sb.rect_loop(x, y, w, h, true);
    sb.finish();
    let pref = arena.finish_shape(sub_start);
    prims.push(ChartPrimitive::Path {
        path_ref: pref,
        fill,
        stroke,
    });
}

pub(crate) fn emit_line_segment_primitive(
    prims: &mut Vec<ChartPrimitive>,
    arena: &mut PathArena,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    stroke: StrokeStyle,
) {
    let sub_start = arena.mark_shape_start();
    let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
    sb.move_to(x0, y0).line_to(x1, y1);
    sb.finish();
    let pref = arena.finish_shape(sub_start);
    prims.push(ChartPrimitive::Path {
        path_ref: pref,
        fill: FillStyle::None,
        stroke: Some(stroke),
    });
}

pub(crate) fn emit_polyline_primitive(
    prims: &mut Vec<ChartPrimitive>,
    arena: &mut PathArena,
    pts: &[(f64, f64)],
    smooth: bool,
    closed: bool,
    fill: FillStyle,
    stroke: Option<StrokeStyle>,
) {
    if pts.len() < 2 {
        return;
    }
    let sub_start = arena.mark_shape_start();
    let flags = match (&fill, &stroke) {
        (FillStyle::None, Some(_)) => SubpathFlags::stroke_only(),
        (_, Some(_)) => SubpathFlags::norm(),
        (_, None) => SubpathFlags::fill_only(SubpathShade::Norm),
    };
    let mut sb = arena.begin_subpath(flags);
    sb.move_to(pts[0].0, pts[0].1);

    if smooth && pts.len() >= 3 && !closed {
        let n = pts.len();
        for i in 0..(n - 1) {
            let p0 = if i == 0 { pts[0] } else { pts[i - 1] };
            let p1 = pts[i];
            let p2 = pts[i + 1];
            let p3 = if i + 2 < n { pts[i + 2] } else { pts[n - 1] };
            let c1x = p1.0 + (p2.0 - p0.0) / 6.0;
            let c1y = p1.1 + (p2.1 - p0.1) / 6.0;
            let c2x = p2.0 - (p3.0 - p1.0) / 6.0;
            let c2y = p2.1 - (p3.1 - p1.1) / 6.0;
            sb.cubic_to(c1x, c1y, c2x, c2y, p2.0, p2.1);
        }
    } else {
        for &(x, y) in &pts[1..] {
            sb.line_to(x, y);
        }
    }
    if closed {
        sb.close();
    }
    sb.finish();
    let pref = arena.finish_shape(sub_start);
    prims.push(ChartPrimitive::Path {
        path_ref: pref,
        fill,
        stroke,
    });
}

pub(crate) fn emit_marker_primitive(
    prims: &mut Vec<ChartPrimitive>,
    arena: &mut PathArena,
    center: (f64, f64),
    r_emu: f64,
    sym_info: (MarkerSymbol, usize),
    fill: FillStyle,
    stroke: Option<StrokeStyle>,
) {
    let (cx, cy) = center;
    let (sym, auto_idx) = sym_info;
    let eff_sym = match sym {
        MarkerSymbol::None => return,
        MarkerSymbol::Auto => match auto_idx % 4 {
            0 => MarkerSymbol::Circle,
            1 => MarkerSymbol::Square,
            2 => MarkerSymbol::Diamond,
            _ => MarkerSymbol::Triangle,
        },
        other => other,
    };

    let sub_start = arena.mark_shape_start();
    let flags = match (&fill, &stroke) {
        (FillStyle::None, Some(_)) => SubpathFlags::stroke_only(),
        (_, Some(_)) => SubpathFlags::norm(),
        (_, None) => SubpathFlags::fill_only(SubpathShade::Norm),
    };
    let mut sb = arena.begin_subpath(flags);
    match eff_sym {
        MarkerSymbol::Circle => {
            sb.ellipse_loop(cx, cy, r_emu, r_emu, true);
        }
        MarkerSymbol::Square => {
            sb.rect_loop(cx - r_emu, cy - r_emu, r_emu * 2.0, r_emu * 2.0, true);
        }
        MarkerSymbol::Diamond => {
            let dr = r_emu * 1.15;
            sb.move_to(cx, cy - dr)
                .line_to(cx + dr, cy)
                .line_to(cx, cy + dr)
                .line_to(cx - dr, cy)
                .close();
        }
        MarkerSymbol::Triangle => {
            let tr = r_emu * 1.15;
            sb.move_to(cx, cy - tr)
                .line_to(cx + tr, cy + tr)
                .line_to(cx - tr, cy + tr)
                .close();
        }
        MarkerSymbol::Cross => {
            sb.move_to(cx - r_emu, cy)
                .line_to(cx + r_emu, cy)
                .move_to(cx, cy - r_emu)
                .line_to(cx, cy + r_emu);
        }
        MarkerSymbol::None | MarkerSymbol::Auto => {}
    }
    sb.finish();
    let pref = arena.finish_shape(sub_start);
    let eff_stroke = if eff_sym == MarkerSymbol::Cross && stroke.is_none() {
        if let FillStyle::Solid { color, alpha } = fill {
            Some(StrokeStyle {
                color,
                alpha,
                width: Emu(19_050),
                dash: DashPreset::Solid,
                head_end: ArrowEndKind::None,
                tail_end: ArrowEndKind::None,
            })
        } else {
            None
        }
    } else {
        stroke
    };
    prims.push(ChartPrimitive::Path {
        path_ref: pref,
        fill,
        stroke: eff_stroke,
    });
}
pub(crate) fn emit_chart_label(
    prims: &mut Vec<ChartPrimitive>,
    text: &str,
    rect: [i64; 4],
    font: (u32, bool, RgbColor),
    layout_opts: (TextAlign, TextAnchor, TextVerticalMode),
    sink: (
        &mut Option<&mut TextQueryContext<'_>>,
        &mut PathArena,
        &mut HashMap<GlyphCacheKey, ArenaPathRef>,
        &mut ExplainPlan,
    ),
) {
    let [x_emu, y_emu, w_emu, h_emu] = rect;
    let (font_size_100pt, bold, color) = font;
    let (align, anchor, vert) = layout_opts;
    let (text_ctx, arena, glyph_cse, explain) = sink;
    if text.trim().is_empty() || w_emu <= 6_350 || h_emu <= 6_350 {
        return;
    }
    let tctx = match text_ctx.as_deref_mut() {
        Some(tc) => tc,
        None => return,
    };

    let r_patch = RunStylePatch {
        font_size_hundredths_pt: font_size_100pt,
        bold,
        color: Some(color),
        text_fill: Some(FillStyle::solid_opaque(color)),
        latin_font: Some(tctx.theme_minor_font.to_string()),
        mask: RunPropMask(
            RunPropMask::FONT_SIZE
                | RunPropMask::BOLD
                | RunPropMask::COLOR
                | RunPropMask::TEXT_FILL
                | RunPropMask::LATIN_FONT,
        ),
        ..Default::default()
    };

    let p_style = TextLevelStyle {
        align,
        p_mask: ParaPropMask(ParaPropMask::ALIGN),
        ..Default::default()
    };

    let para = ParagraphModel {
        level: 0,
        p_style,
        end_rpr: None,
        runs: vec![TextRunModel {
            text: text.to_string(),
            is_line_break: false,
            field_type: None,
            style: r_patch,
            math_ast: None,
        }],
    };

    let bp = TextBodyProps {
        l_ins: Emu(0),
        r_ins: Emu(0),
        t_ins: Emu(0),
        b_ins: Emu(0),
        anchor,
        wrap: false,
        vert,
        ..Default::default()
    };

    let synth_shape = RawShapeStyle {
        id: 0,
        name: String::new(),
        prop_mask: PropMask(PropMask::TEXT),
        flags: ShapeFlags::default(),
        placeholder: None,
        xfrm: None,
        geom: None,
        fill: None,
        stroke: None,
        shadow: None,
        extra_effects: pptx5_model::ExtraShapeEffects::default(),
        style_font_color: Some(color),
        style_font_family: Some(tctx.theme_minor_font.to_string()),
        body_props: Some(bp),
        lst_style: None,
        paragraphs: Vec::new(),
    };

    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &synth_shape,
        slide_rels: None,
        theme_minor_font: tctx.theme_minor_font,
        theme_major_font: tctx.theme_major_font,
    };

    let mut l_stats = LayoutCseStats::default();
    let tl = compile_shape_text_layout(
        tctx.slide_number,
        (Emu(w_emu), Emu(h_emu)),
        bp,
        &[para],
        &cascade,
        tctx.fonts,
        arena,
        glyph_cse,
        &mut l_stats,
    );
    explain.glyph_cse_compiles += l_stats.glyph_compiles;
    explain.glyph_cse_hits += l_stats.glyph_cache_hits;
    explain.positioned_glyphs += l_stats.total_positioned_glyphs;

    prims.push(ChartPrimitive::Text {
        x_emu,
        y_emu,
        layout: tl,
    });
}

pub(crate) fn eval_error_delta(amount: ErrorBarAmount, val: f64, series_vals: &[f64]) -> f64 {
    match amount {
        ErrorBarAmount::Fixed(v) => v.abs(),
        ErrorBarAmount::Percentage(pct) => (val * (pct / 100.0)).abs(),
        ErrorBarAmount::StdDev(mult) => {
            if series_vals.len() <= 1 {
                return 0.0;
            }
            let mean = series_vals.iter().sum::<f64>() / (series_vals.len() as f64);
            let var = series_vals
                .iter()
                .map(|&x| (x - mean) * (x - mean))
                .sum::<f64>()
                / ((series_vals.len() - 1) as f64);
            var.sqrt() * mult.abs()
        }
    }
}

pub(crate) fn emit_vertical_error_bar(
    prims: &mut Vec<ChartPrimitive>,
    arena: &mut PathArena,
    bar: (f64, f64, f64),
    dir_cap: (ErrorBarDir, bool),
    stroke: Option<StrokeStyle>,
    plot_y: (NiceScale, f64, f64),
) {
    let (cx, val, delta) = bar;
    let (dir, end_cap) = dir_cap;
    let (y_scale, py0, ph) = plot_y;
    let hi_v = match dir {
        ErrorBarDir::Both | ErrorBarDir::Plus => val + delta,
        ErrorBarDir::Minus => val,
    };
    let lo_v = match dir {
        ErrorBarDir::Both | ErrorBarDir::Minus => val - delta,
        ErrorBarDir::Plus => val,
    };
    let y_hi_raw = py0 + ph * (1.0 - (hi_v - y_scale.min) / (y_scale.max - y_scale.min).max(1e-9));
    let y_lo_raw = py0 + ph * (1.0 - (lo_v - y_scale.min) / (y_scale.max - y_scale.min).max(1e-9));
    let hi_unclipped = y_hi_raw >= py0 - 1_000.0;
    let lo_unclipped = y_lo_raw <= py0 + ph + 1_000.0;
    let y_hi = y_hi_raw.clamp(py0, py0 + ph);
    let y_lo = y_lo_raw.clamp(py0, py0 + ph);
    let st = stroke.unwrap_or(StrokeStyle {
        color: RgbColor::BLACK,
        alpha: 255,
        width: Emu(9_525),
        dash: DashPreset::Solid,
        head_end: ArrowEndKind::None,
        tail_end: ArrowEndKind::None,
    });
    emit_line_segment_primitive(prims, arena, cx, y_hi, cx, y_lo, st);
    if end_cap {
        let cap_half = 28_575.0;
        if hi_unclipped && matches!(dir, ErrorBarDir::Both | ErrorBarDir::Plus) {
            emit_line_segment_primitive(prims, arena, cx - cap_half, y_hi, cx + cap_half, y_hi, st);
        }
        if lo_unclipped && matches!(dir, ErrorBarDir::Both | ErrorBarDir::Minus) {
            emit_line_segment_primitive(prims, arena, cx - cap_half, y_lo, cx + cap_half, y_lo, st);
        }
    }
}

#[derive(Clone)]
pub(crate) struct LegendEntry {
    label: String,
    color: RgbColor,
    is_line: bool,
    marker_only: bool,
    marker: MarkerSymbol,
    auto_idx: usize,
    is_trendline: bool,
}
pub fn compile_chart_node(
    model: &ChartSpaceModel,
    placement: ((i64, i64), &Affine2D),
    query: &SceneQuery,
    text_ctx: &mut Option<&mut TextQueryContext<'_>>,
    arena: &mut PathArena,
    glyph_cse: &mut HashMap<GlyphCacheKey, ArenaPathRef>,
    explain: &mut ExplainPlan,
) -> CompiledChart {
    let (box_size_emu, world_affine) = placement;
    let total_w = box_size_emu.0.max(381_000);
    let total_h = box_size_emu.1.max(285_750);
    let wf = total_w as f64;
    let hf = total_h as f64;

    let need_text = query.projection.has(Projection::TEXT);
    let need_fill_stroke = query.projection.has(Projection::FILL_STROKE);

    let fallback_theme = ThemePalette::default();
    let fallback_cmap = BTreeMap::new();
    let (palette, dk1, lt1) = {
        let (tr, cm) = match text_ctx.as_deref() {
            Some(tc) => (
                tc.theme.unwrap_or(&fallback_theme),
                tc.color_map.unwrap_or(&fallback_cmap),
            ),
            None => (&fallback_theme, &fallback_cmap),
        };
        (
            resolve_accent_palette(tr, cm, model.style_id),
            tr.resolve_slot("dk1", cm).unwrap_or(RgbColor::BLACK),
            tr.resolve_slot("lt1", cm).unwrap_or(RgbColor::WHITE),
        )
    };

    let base_font_100pt: u32 = model
        .default_font_size_100pt
        .or_else(|| {
            let base_st = if model.style_id > 100 {
                model.style_id - 100
            } else {
                model.style_id
            };
            if base_st >= 17 {
                text_ctx
                    .as_deref()
                    .and_then(|tc| tc.default_text_style)
                    .and_then(|dts| {
                        if dts.levels[0].def_rpr.mask.has(RunPropMask::FONT_SIZE) {
                            Some(dts.levels[0].def_rpr.font_size_hundredths_pt)
                        } else {
                            None
                        }
                    })
            } else {
                Some(1000)
            }
        })
        .unwrap_or(1000)
        .clamp(700, 1800);
    let label_font_100pt: u32 = ((base_font_100pt * 95) / 100).max(750);

    let mut prims: Vec<ChartPrimitive> = Vec::new();
    let mut series_total = 0usize;
    let mut points_compiled = 0usize;
    let mut points_pruned = 0usize;

    if need_fill_stroke && (model.chart_bg.is_some() || model.chart_border.is_some()) {
        emit_rect_primitive(
            &mut prims,
            arena,
            [0.0, 0.0, wf, hf],
            model.chart_bg.clone().unwrap_or(FillStyle::None),
            model.chart_border,
        );
    }

    let has_title =
        model.title.is_some() && !model.flags.has(pptx5_model::ChartFlags::AUTO_TITLE_DELETED);
    if has_title && need_text {
        if let Some(ref tm) = model.title {
            let th = (hf * 0.14).clamp(180_000.0, 460_000.0);
            emit_chart_label(
                &mut prims,
                &tm.text,
                [
                    (wf * 0.03) as i64,
                    (hf * 0.015) as i64,
                    (wf * 0.94) as i64,
                    th as i64,
                ],
                (tm.font_size_hundredths_pt, tm.bold, tm.color.unwrap_or(dk1)),
                (
                    TextAlign::Center,
                    TextAnchor::Middle,
                    TextVerticalMode::Horz,
                ),
                (text_ctx, arena, glyph_cse, explain),
            );
        }
    }

    let has_legend = model.flags.has(pptx5_model::ChartFlags::HAS_LEGEND);
    let first_kind = model.plots[0].kind;
    let is_pie = matches!(
        first_kind,
        PlotKind::Pie { .. } | PlotKind::Pie3D { .. } | PlotKind::OfPie { .. }
    );
    let is_surface = matches!(first_kind, PlotKind::Surface { .. });
    let is_radar = matches!(first_kind, PlotKind::Radar { .. });
    let is_treemap_or_funnel = matches!(
        first_kind,
        PlotKind::Treemap
            | PlotKind::Funnel
            | PlotKind::Sunburst
            | PlotKind::BoxWhisker
            | PlotKind::Histogram { .. }
    );
    let is_horiz_bar = matches!(
        first_kind,
        PlotKind::Bar {
            horizontal: true,
            ..
        } | PlotKind::Bar3D {
            horizontal: true,
            ..
        }
    );
    let has_data_table = model.flags.has(pptx5_model::ChartFlags::SHOW_DATA_TABLE)
        && !is_pie
        && !is_radar
        && !is_treemap_or_funnel;
    let has_right_val_axis = !is_pie
        && !is_radar
        && !is_treemap_or_funnel
        && model.axes.iter().any(|a| {
            a.flags.has(AxisFlags::IS_VALUE_AXIS)
                && !a.flags.has(AxisFlags::DELETED)
                && matches!(a.pos, AxisPos::Right)
        });

    let y_axis_title = model
        .axes
        .iter()
        .find(|a| a.flags.has(AxisFlags::IS_VALUE_AXIS) && matches!(a.pos, AxisPos::Left))
        .and_then(|a| a.title.clone());

    let (px0, py0, pw, ph) = if let Some(ml) = model.manual_plot_rect {
        (ml.x * wf, ml.y * hf, ml.w * wf, ml.h * hf)
    } else {
        let mut left = if is_pie || is_radar || is_treemap_or_funnel {
            wf * 0.04
        } else if is_horiz_bar {
            let max_cat_len = model
                .plots
                .first()
                .and_then(|pg| pg.series.first())
                .map(|s| {
                    model
                        .arena
                        .categories_of(s.cat_slice)
                        .iter()
                        .map(|c| c.chars().count())
                        .max()
                        .unwrap_or(4)
                })
                .unwrap_or(4);
            let frac = (0.045 + (max_cat_len as f64) * 0.0155).clamp(0.075, 0.22);
            (wf * frac).max(165_000.0)
        } else {
            let is_pct_stacked = model.plots.iter().any(|pg| {
                matches!(
                    pg.kind,
                    PlotKind::Bar {
                        grouping: BarGrouping::PercentStacked,
                        ..
                    } | PlotKind::Bar3D {
                        grouping: BarGrouping::PercentStacked,
                        ..
                    } | PlotKind::Area {
                        grouping: BarGrouping::PercentStacked,
                    } | PlotKind::Area3D {
                        grouping: BarGrouping::PercentStacked,
                    } | PlotKind::Line {
                        grouping: BarGrouping::PercentStacked,
                    }
                )
            });
            let max_y_val = model
                .plots
                .iter()
                .flat_map(|pg| pg.series.iter())
                .flat_map(|s| model.arena.values_of(s.y_slice).iter().copied())
                .fold(0.0f64, |acc, v| acc.max(v.abs()));
            let y_margin = if is_pct_stacked {
                (wf * 0.115).max(275_000.0)
            } else if max_y_val >= 100.0 {
                (wf * 0.095).max(225_000.0)
            } else if max_y_val >= 10.0 {
                (wf * 0.078).max(185_000.0)
            } else {
                (wf * 0.056).max(130_000.0)
            };
            y_margin
                + if y_axis_title.is_some() {
                    265_000.0
                } else {
                    0.0
                }
        };
        let mut right = if has_right_val_axis {
            wf - (wf * 0.088).max(220_000.0)
        } else {
            wf * 0.975
        };
        let mut top = if has_title { hf * 0.174 } else { hf * 0.021 };
        let cat_ax_deleted = !is_pie
            && !is_radar
            && !is_treemap_or_funnel
            && !is_surface
            && model
                .axes
                .iter()
                .any(|a| !a.flags.has(AxisFlags::IS_VALUE_AXIS) && a.flags.has(AxisFlags::DELETED));
        let mut bottom = if is_pie || is_radar || is_treemap_or_funnel || is_surface {
            hf * 0.95
        } else if has_data_table {
            hf * 0.68
        } else if cat_ax_deleted {
            hf * 0.96
        } else {
            hf * 0.898
        };

        if has_legend && !model.flags.has(pptx5_model::ChartFlags::LEGEND_OVERLAY) {
            match model.legend_pos {
                LegendPos::Bottom => {
                    bottom = if has_data_table {
                        hf * 0.62
                    } else if is_pie || is_radar || is_treemap_or_funnel {
                        hf * 0.855
                    } else {
                        hf * 0.818
                    };
                }
                LegendPos::Top => {
                    top += hf * 0.10;
                }
                LegendPos::Right | LegendPos::TopRight => {
                    let max_leg_chars = model
                        .plots
                        .iter()
                        .flat_map(|pg| pg.series.iter())
                        .map(|s| s.name.chars().count())
                        .max()
                        .unwrap_or(8)
                        .clamp(4, 24);
                    let leg_frac = (0.135 + (max_leg_chars as f64) * 0.011).clamp(0.185, 0.27);
                    right = wf * (1.0 - leg_frac);
                }
                LegendPos::Left => {
                    left += wf * 0.19;
                }
            }
        }
        let pw_c = (right - left).max(150_000.0);
        let ph_c = (bottom - top).max(150_000.0);
        (left, top, pw_c, ph_c)
    };

    if need_fill_stroke && (model.plot_bg.is_some() || model.plot_border.is_some()) {
        emit_rect_primitive(
            &mut prims,
            arena,
            [px0, py0, pw, ph],
            model.plot_bg.clone().unwrap_or(FillStyle::None),
            model.plot_border,
        );
    }

    let mut legend_entries: Vec<LegendEntry> = Vec::new();
    for pg in &model.plots {
        for (si, ser) in pg.series.iter().enumerate() {
            let g_idx = series_total + si;
            if is_pie || (pg.vary_colors && pg.series.len() == 1) {
                let cats = model.arena.categories_of(ser.cat_slice);
                let yv = model.arena.values_of(ser.y_slice);
                let cnt = yv.len().max(cats.len());
                for pi in 0..cnt {
                    let lbl = cats
                        .get(pi)
                        .filter(|s| !s.is_empty())
                        .cloned()
                        .unwrap_or_else(|| format!("{}", pi + 1));
                    let clr = ser
                        .point_fills
                        .iter()
                        .find(|&&(idx, _)| idx as usize == pi)
                        .and_then(|(_, f)| match f {
                            FillStyle::Solid { color, .. } => Some(*color),
                            _ => None,
                        })
                        .unwrap_or(palette[pi % 6]);
                    legend_entries.push(LegendEntry {
                        label: lbl,
                        color: clr,
                        is_line: false,
                        marker_only: false,
                        marker: MarkerSymbol::None,
                        auto_idx: pi,
                        is_trendline: false,
                    });
                }
            } else if matches!(pg.kind, PlotKind::Stock) {
                if pg.series.len() >= 3 && si + 1 == pg.series.len() {
                    legend_entries.push(LegendEntry {
                        label: ser.name.clone(),
                        color: RgbColor::BLACK,
                        is_line: true,
                        marker_only: false,
                        marker: MarkerSymbol::None,
                        auto_idx: g_idx,
                        is_trendline: false,
                    });
                }
            } else {
                let clr = series_primary_color(ser, &palette, g_idx);
                let is_line_kind = matches!(
                    pg.kind,
                    PlotKind::Line { .. }
                        | PlotKind::Scatter {
                            has_lines: true,
                            ..
                        }
                        | PlotKind::Radar { filled: false, .. }
                ) && !ser.flags.has(SeriesFlags::EXPLICIT_NO_LINE);
                let is_bubble_kind = matches!(pg.kind, PlotKind::Bubble { .. });
                let is_scatter_mk = matches!(pg.kind, PlotKind::Scatter { .. }) && !is_line_kind;
                let mk_sym = if is_bubble_kind {
                    MarkerSymbol::Circle
                } else if is_scatter_mk && ser.marker.symbol == MarkerSymbol::None {
                    MarkerSymbol::Diamond
                } else {
                    ser.marker.symbol
                };
                legend_entries.push(LegendEntry {
                    label: ser.name.clone(),
                    color: clr,
                    is_line: is_line_kind,
                    marker_only: is_bubble_kind || is_scatter_mk,
                    marker: mk_sym,
                    auto_idx: g_idx,
                    is_trendline: false,
                });
                if ser.flags.has(SeriesFlags::HAS_LINEAR_TRENDLINE) {
                    let tl_clr = ser
                        .trendline_stroke
                        .map(|s| s.color)
                        .unwrap_or(RgbColor::BLACK);
                    legend_entries.push(LegendEntry {
                        label: ser
                            .trendline_name
                            .clone()
                            .unwrap_or_else(|| format!("Linear ({})", ser.name)),
                        color: tl_clr,
                        is_line: true,
                        marker_only: false,
                        marker: MarkerSymbol::None,
                        auto_idx: g_idx,
                        is_trendline: true,
                    });
                }
            }
        }
        series_total += pg.series.len();
    }

    if let PlotKind::Pie3D { first_slice_deg } = first_kind {
        crate::chart_3d::render_pie_3d(
            model,
            &model.plots[0],
            model.view3d.unwrap_or_default(),
            first_slice_deg,
            px0,
            py0,
            pw,
            ph,
            &palette,
            dk1,
            lt1,
            need_fill_stroke,
            need_text,
            text_ctx,
            arena,
            glyph_cse,
            &mut prims,
            &mut points_compiled,
            explain,
        );
    } else if let PlotKind::OfPie {
        sub_kind,
        split_type,
        split_pos,
        second_pie_scale_pct,
    } = first_kind
    {
        crate::chart_3d::render_of_pie_chart(
            model,
            &model.plots[0],
            sub_kind,
            split_type,
            split_pos,
            second_pie_scale_pct,
            px0,
            py0,
            pw,
            ph,
            &palette,
            dk1,
            lt1,
            need_fill_stroke,
            need_text,
            text_ctx,
            arena,
            glyph_cse,
            &mut prims,
            &mut points_compiled,
            explain,
        );
    } else if let PlotKind::Surface { wireframe } = first_kind {
        crate::chart_3d::render_surface_3d_chart(
            model,
            &model.plots[0],
            model.view3d.unwrap_or_default(),
            wireframe,
            px0,
            py0,
            pw,
            ph,
            &palette,
            need_fill_stroke,
            arena,
            &mut prims,
            &mut points_compiled,
        );
    } else if is_pie {
        render_pie_or_doughnut(
            model,
            &model.plots[0],
            [px0, py0, pw, ph],
            (&palette, dk1, lt1),
            (need_fill_stroke, need_text),
            (
                text_ctx,
                arena,
                glyph_cse,
                &mut prims,
                &mut points_compiled,
                explain,
            ),
        );
    } else if matches!(first_kind, PlotKind::Sunburst) {
        render_sunburst_chart(
            model,
            &model.plots[0],
            px0,
            py0,
            pw,
            ph,
            &palette,
            dk1,
            lt1,
            need_fill_stroke,
            need_text,
            text_ctx,
            arena,
            glyph_cse,
            &mut prims,
            &mut points_compiled,
            explain,
        );
    } else if matches!(first_kind, PlotKind::BoxWhisker) {
        render_box_whisker_chart(
            model,
            &model.plots[0],
            px0,
            py0,
            pw,
            ph,
            label_font_100pt,
            &palette,
            dk1,
            need_fill_stroke,
            need_text,
            text_ctx,
            arena,
            glyph_cse,
            &mut prims,
            &mut points_compiled,
            explain,
        );
    } else if let PlotKind::Histogram { bin_count } = first_kind {
        render_histogram_chart(
            model,
            &model.plots[0],
            bin_count,
            px0,
            py0,
            pw,
            ph,
            label_font_100pt,
            &palette,
            dk1,
            need_fill_stroke,
            need_text,
            text_ctx,
            arena,
            glyph_cse,
            &mut prims,
            &mut points_compiled,
            explain,
        );
    } else if is_treemap_or_funnel {
        render_treemap_or_funnel(
            model,
            &model.plots[0],
            px0,
            py0,
            pw,
            ph,
            &palette,
            dk1,
            lt1,
            need_fill_stroke,
            need_text,
            text_ctx,
            arena,
            glyph_cse,
            &mut prims,
            &mut points_compiled,
            explain,
        );
    } else if is_radar {
        render_radar_plot(
            model,
            &model.plots[0],
            px0,
            py0,
            pw,
            ph,
            &palette,
            dk1,
            need_fill_stroke,
            need_text,
            text_ctx,
            arena,
            glyph_cse,
            &mut prims,
            &mut points_compiled,
            explain,
        );
    } else {
        render_cartesian_plots(
            model,
            [px0, py0, pw, ph],
            (label_font_100pt, y_axis_title.as_deref(), &palette, dk1),
            (world_affine, query, need_fill_stroke, need_text),
            (
                text_ctx,
                arena,
                glyph_cse,
                &mut prims,
                &mut points_compiled,
                &mut points_pruned,
                explain,
            ),
        );
    }

    if has_data_table {
        let dt_top = py0 + ph + 38_100.0;
        let dt_bottom = if has_legend
            && !model.flags.has(pptx5_model::ChartFlags::LEGEND_OVERLAY)
            && model.legend_pos == LegendPos::Bottom
        {
            hf * 0.84
        } else {
            hf * 0.94
        };
        crate::chart_analytics::render_chart_data_table(
            model,
            px0,
            dt_top,
            pw,
            (dt_bottom - dt_top).max(152_400.0),
            label_font_100pt,
            &palette,
            dk1,
            need_fill_stroke,
            need_text,
            text_ctx,
            arena,
            glyph_cse,
            &mut prims,
            explain,
        );
    }

    if has_legend && !legend_entries.is_empty() {
        render_chart_legend(
            &legend_entries,
            model.legend_pos,
            label_font_100pt,
            wf,
            hf,
            has_title,
            is_horiz_bar,
            dk1,
            need_fill_stroke,
            need_text,
            text_ctx,
            arena,
            glyph_cse,
            &mut prims,
            explain,
        );
    }

    explain.chart_points_compiled += points_compiled;
    explain.chart_points_pruned_by_viewport += points_pruned;

    CompiledChart {
        total_w_emu: total_w,
        total_h_emu: total_h,
        primitives: prims,
        series_count: series_total,
        points_compiled,
        points_pruned_by_viewport: points_pruned,
    }
}
