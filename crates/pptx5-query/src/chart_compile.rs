//! Phase 5 Clean-Room DrawingML ChartML (`c:chartSpace`) Vector & Glyph Compiler:
//! Supports Clustered/Stacked/100%-Stacked Column & Horizontal Bar, Line (Straight &
//! Catmull-Rom Cubic Bezier Smooth), Area, Pie (Exploded) & Doughnut, Scatter (with OLS
//! Linear Regression Trendline), Bubble, Radar, Stock (HLC/OHLC), Multi-Plot Combo Charts,
//! Error Bars, Data Labels, Legends, and `O(log N)` Monotonic Series Viewport Culling.

use crate::{ExplainPlan, Projection, SceneQuery, TextQueryContext};
use pptx5_geom::{ArenaPathRef, PathArena, SubpathFlags, SubpathShade};
use pptx5_layout::{
    compile_shape_text_layout, CompiledTextLayout, GlyphCacheKey, LayoutCseStats, TextStyleCascade,
};
use pptx5_model::{
    Affine2D, Angle60k, ArrowEndKind, AxisFlags, AxisPos, BarGrouping, ChartPlotGroup,
    ChartSeriesModel, ChartSpaceModel, DashPreset, Emu, ErrorBarAmount, ErrorBarDir, FillStyle,
    LegendPos, MarkerSymbol, ParaPropMask, ParagraphModel, PlotKind, PropMask, RawShapeStyle,
    RgbColor, RunPropMask, RunStylePatch, SeriesFlags, ShapeFlags, StrokeStyle, TextAlign,
    TextAnchor, TextBodyProps, TextLevelStyle, TextRunModel, TextVerticalMode, ThemePalette,
};
use std::collections::{BTreeMap, HashMap};
use std::f64::consts::PI;

#[derive(Debug, Clone)]
pub enum ChartPrimitive {
    Path {
        path_ref: ArenaPathRef,
        fill: FillStyle,
        stroke: Option<StrokeStyle>,
    },
    Text {
        x_emu: i64,
        y_emu: i64,
        layout: CompiledTextLayout,
    },
}

#[derive(Debug, Clone)]
pub struct CompiledChart {
    pub total_w_emu: i64,
    pub total_h_emu: i64,
    pub primitives: Vec<ChartPrimitive>,
    pub series_count: usize,
    pub points_compiled: usize,
    pub points_pruned_by_viewport: usize,
}

#[derive(Clone, Copy)]
struct NiceScale {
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

fn compute_nice_scale(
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

fn format_tick_number(val: f64, is_percent: bool) -> String {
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

fn apply_chart_style_accent_mod(c: RgbColor, style_id: u16) -> RgbColor {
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

fn resolve_accent_palette(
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
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    fill: FillStyle,
    stroke: Option<StrokeStyle>,
) {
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

fn emit_marker_primitive(
    prims: &mut Vec<ChartPrimitive>,
    arena: &mut PathArena,
    cx: f64,
    cy: f64,
    r_emu: f64,
    sym: MarkerSymbol,
    auto_idx: usize,
    fill: FillStyle,
    stroke: Option<StrokeStyle>,
) {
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

#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_chart_label(
    prims: &mut Vec<ChartPrimitive>,
    text: &str,
    x_emu: i64,
    y_emu: i64,
    w_emu: i64,
    h_emu: i64,
    font_size_100pt: u32,
    bold: bool,
    color: RgbColor,
    align: TextAlign,
    anchor: TextAnchor,
    vert: TextVerticalMode,
    text_ctx: &mut Option<&mut TextQueryContext<'_>>,
    arena: &mut PathArena,
    glyph_cse: &mut HashMap<GlyphCacheKey, ArenaPathRef>,
    explain: &mut ExplainPlan,
) {
    if text.trim().is_empty() || w_emu <= 6_350 || h_emu <= 6_350 {
        return;
    }
    let tctx = match text_ctx.as_deref_mut() {
        Some(tc) => tc,
        None => return,
    };

    let mut r_patch = RunStylePatch::default();
    r_patch.font_size_hundredths_pt = font_size_100pt;
    r_patch.bold = bold;
    r_patch.color = Some(color);
    r_patch.text_fill = Some(FillStyle::solid_opaque(color));
    r_patch.latin_font = Some(tctx.theme_minor_font.to_string());
    r_patch.mask.set(
        RunPropMask::FONT_SIZE
            | RunPropMask::BOLD
            | RunPropMask::COLOR
            | RunPropMask::TEXT_FILL
            | RunPropMask::LATIN_FONT,
    );

    let mut p_style = TextLevelStyle::default();
    p_style.align = align;
    p_style.p_mask.set(ParaPropMask::ALIGN);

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

    let mut bp = TextBodyProps::default();
    bp.l_ins = Emu(0);
    bp.r_ins = Emu(0);
    bp.t_ins = Emu(0);
    bp.b_ins = Emu(0);
    bp.anchor = anchor;
    bp.wrap = false;
    bp.vert = vert;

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

fn eval_error_delta(amount: ErrorBarAmount, val: f64, series_vals: &[f64]) -> f64 {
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

fn emit_vertical_error_bar(
    prims: &mut Vec<ChartPrimitive>,
    arena: &mut PathArena,
    cx: f64,
    val: f64,
    delta: f64,
    dir: ErrorBarDir,
    end_cap: bool,
    stroke: Option<StrokeStyle>,
    y_scale: NiceScale,
    py0: f64,
    ph: f64,
) {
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
struct LegendEntry {
    label: String,
    color: RgbColor,
    is_line: bool,
    marker_only: bool,
    marker: MarkerSymbol,
    auto_idx: usize,
    is_trendline: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn compile_chart_node(
    model: &ChartSpaceModel,
    box_size_emu: (i64, i64),
    world_affine: &Affine2D,
    query: &SceneQuery,
    text_ctx: &mut Option<&mut TextQueryContext<'_>>,
    arena: &mut PathArena,
    glyph_cse: &mut HashMap<GlyphCacheKey, ArenaPathRef>,
    explain: &mut ExplainPlan,
) -> CompiledChart {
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
            0.0,
            0.0,
            wf,
            hf,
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
                (wf * 0.03) as i64,
                (hf * 0.015) as i64,
                (wf * 0.94) as i64,
                th as i64,
                tm.font_size_hundredths_pt,
                tm.bold,
                tm.color.unwrap_or(dk1),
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

    let has_legend = model.flags.has(pptx5_model::ChartFlags::HAS_LEGEND);
    let first_kind = model.plots[0].kind;
    let is_pie = matches!(
        first_kind,
        PlotKind::Pie { .. } | PlotKind::Pie3D { .. } | PlotKind::OfPie { .. }
    );
    let is_surface = matches!(first_kind, PlotKind::Surface { .. });
    let is_radar = matches!(first_kind, PlotKind::Radar { .. });
    let is_treemap_or_funnel = matches!(first_kind, PlotKind::Treemap | PlotKind::Funnel);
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
            let frac = (0.062 + (max_cat_len as f64) * 0.0102).clamp(0.11, 0.175);
            (wf * frac).max(220_000.0)
        } else {
            (wf * 0.095).max(225_000.0)
                + if y_axis_title.is_some() {
                    145_000.0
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
        let mut bottom = if is_pie || is_radar || is_treemap_or_funnel || is_surface {
            hf * 0.95
        } else if has_data_table {
            hf * 0.68
        } else {
            hf * 0.898
        };

        if has_legend && !model.flags.has(pptx5_model::ChartFlags::LEGEND_OVERLAY) {
            match model.legend_pos {
                LegendPos::Bottom => {
                    bottom = if is_pie || is_radar || is_treemap_or_funnel {
                        hf * 0.855
                    } else {
                        hf * 0.818
                    };
                }
                LegendPos::Top => {
                    top += hf * 0.10;
                }
                LegendPos::Right | LegendPos::TopRight => {
                    right = wf * 0.765;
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
            px0,
            py0,
            pw,
            ph,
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
            label_font_100pt,
            px0,
            py0,
            pw,
            ph,
            y_axis_title.as_deref(),
            &palette,
            dk1,
            world_affine,
            query,
            need_fill_stroke,
            need_text,
            text_ctx,
            arena,
            glyph_cse,
            &mut prims,
            &mut points_compiled,
            &mut points_pruned,
            explain,
        );
    }

    if has_data_table {
        crate::chart_analytics::render_chart_data_table(
            model,
            px0,
            py0 + ph + 38_100.0,
            pw,
            (hf * 0.92 - (py0 + ph + 38_100.0)).max(152_400.0),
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

#[allow(clippy::too_many_arguments)]
fn render_pie_or_doughnut(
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
    let r_outer = pw.min(ph) * 0.43;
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
                (lx as i64) - lw / 2,
                (ly as i64) - lh / 2,
                lw,
                lh,
                900,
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

        cur_deg += sweep_deg;
    }
}

#[allow(clippy::too_many_arguments)]
fn render_radar_plot(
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
    let cy = py0 + ph * 0.53;
    let r_max = pw.min(ph) * 0.425;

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
                (lx as i64) - 180_000,
                (ly as i64) - 80_000,
                360_000,
                160_000,
                900,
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
                        mx,
                        my,
                        mr,
                        if has_markers && ser.marker.symbol == MarkerSymbol::None {
                            MarkerSymbol::Auto
                        } else {
                            ser.marker.symbol
                        },
                        si + 1,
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
fn render_cartesian_plots(
    model: &ChartSpaceModel,
    label_font_100pt: u32,
    px0: f64,
    py0: f64,
    pw: f64,
    ph: f64,
    y_axis_title: Option<&str>,
    palette: &[RgbColor; 6],
    dk1: RgbColor,
    world_affine: &Affine2D,
    query: &SceneQuery,
    need_fill_stroke: bool,
    need_text: bool,
    text_ctx: &mut Option<&mut TextQueryContext<'_>>,
    arena: &mut PathArena,
    glyph_cse: &mut HashMap<GlyphCacheKey, ArenaPathRef>,
    prims: &mut Vec<ChartPrimitive>,
    points_compiled: &mut usize,
    points_pruned: &mut usize,
    explain: &mut ExplainPlan,
) {
    let first_kind = model.plots[0].kind;
    let is_xy = matches!(
        first_kind,
        PlotKind::Scatter { .. } | PlotKind::Bubble { .. }
    );
    let is_bubble = matches!(first_kind, PlotKind::Bubble { .. });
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
    let is_pct_stacked = model.plots.iter().any(|p| {
        matches!(
            p.kind,
            PlotKind::Bar {
                grouping: BarGrouping::PercentStacked,
                ..
            } | PlotKind::Area {
                grouping: BarGrouping::PercentStacked
            } | PlotKind::Line {
                grouping: BarGrouping::PercentStacked
            }
        )
    });

    let val_axes: Vec<_> = model
        .axes
        .iter()
        .filter(|a| a.flags.has(AxisFlags::IS_VALUE_AXIS))
        .collect();
    let (x_val_ax, y_val_ax, sec_y_val_ax) = if is_xy && val_axes.len() >= 2 {
        let xax = val_axes
            .iter()
            .copied()
            .find(|a| matches!(a.pos, AxisPos::Bottom | AxisPos::Top))
            .unwrap_or(val_axes[0]);
        let yax = val_axes
            .iter()
            .copied()
            .find(|a| a.id != xax.id)
            .unwrap_or(val_axes[1]);
        (Some(xax), Some(yax), None)
    } else {
        let prim = val_axes
            .iter()
            .copied()
            .find(|a| !matches!(a.pos, AxisPos::Right))
            .or_else(|| val_axes.first().copied());
        let sec = val_axes
            .iter()
            .copied()
            .find(|a| matches!(a.pos, AxisPos::Right) && prim.map_or(true, |p| p.id != a.id));
        (None, prim, sec)
    };

    let mut max_cats = 0usize;
    let mut primary_cats: Vec<String> = Vec::new();
    let mut data_min = f64::INFINITY;
    let mut data_max = f64::NEG_INFINITY;
    let mut sec_min = f64::INFINITY;
    let mut sec_max = f64::NEG_INFINITY;
    let mut x_min_data = f64::INFINITY;
    let mut x_max_data = f64::NEG_INFINITY;
    let mut max_bubble_val = 1.0f64;

    for pg in &model.plots {
        let on_sec = sec_y_val_ax.map_or(false, |sa| pg.axis_ids.contains(&sa.id));
        let (target_min, target_max) = if on_sec {
            (&mut sec_min, &mut sec_max)
        } else {
            (&mut data_min, &mut data_max)
        };
        for ser in &pg.series {
            let cats = model.arena.categories_of(ser.cat_slice);
            max_cats = max_cats.max(ser.y_slice.len as usize).max(cats.len());
            if primary_cats.is_empty() && !cats.is_empty() {
                primary_cats = cats.to_vec();
            }
            if ser.max_bubble > max_bubble_val {
                max_bubble_val = ser.max_bubble;
            }
            x_min_data = x_min_data.min(ser.x_bounds.0);
            x_max_data = x_max_data.max(ser.x_bounds.1);
        }

        match pg.kind {
            PlotKind::Waterfall => {
                for ser in &pg.series {
                    let yv = model.arena.values_of(ser.y_slice);
                    let mut running = 0.0f64;
                    *target_min = target_min.min(0.0);
                    *target_max = target_max.max(0.0);
                    for (ci, &v) in yv.iter().enumerate() {
                        if ser.subtotal_indices.contains(&(ci as u32)) {
                            running = v;
                        } else {
                            running += v;
                        }
                        *target_min = target_min.min(running);
                        *target_max = target_max.max(running);
                    }
                }
            }
            PlotKind::Bar {
                grouping: BarGrouping::PercentStacked,
                ..
            }
            | PlotKind::Area {
                grouping: BarGrouping::PercentStacked,
            } => {
                *target_min = target_min.min(0.0);
                *target_max = target_max.max(100.0);
            }
            PlotKind::Bar {
                grouping: BarGrouping::Stacked,
                ..
            }
            | PlotKind::Area {
                grouping: BarGrouping::Stacked,
            }
            | PlotKind::Line {
                grouping: BarGrouping::Stacked,
            } => {
                for ci in 0..max_cats {
                    let mut pos_sum = 0.0f64;
                    let mut neg_sum = 0.0f64;
                    for ser in &pg.series {
                        let v = model
                            .arena
                            .values_of(ser.y_slice)
                            .get(ci)
                            .copied()
                            .unwrap_or(0.0);
                        if v >= 0.0 {
                            pos_sum += v;
                        } else {
                            neg_sum += v;
                        }
                    }
                    *target_max = target_max.max(pos_sum);
                    *target_min = target_min.min(neg_sum);
                }
            }
            _ => {
                for ser in &pg.series {
                    *target_min = target_min.min(ser.y_bounds.0);
                    *target_max = target_max.max(ser.y_bounds.1);
                }
            }
        }
    }

    if !data_min.is_finite() {
        data_min = 0.0;
        data_max = 1.0;
    }

    let val_scale = if is_pct_stacked {
        NiceScale {
            min: 0.0,
            max: 100.0,
            step: if ph < 1_800_000.0 { 20.0 } else { 10.0 },
        }
    } else {
        compute_nice_scale(
            data_min,
            data_max,
            true,
            y_val_ax.and_then(|a| a.min),
            y_val_ax.and_then(|a| a.max),
            y_val_ax.and_then(|a| a.major_unit),
            false,
        )
    };

    let sec_val_scale: Option<NiceScale> = sec_y_val_ax.map(|sa| {
        let smin = if sec_min.is_finite() { sec_min } else { 0.0 };
        let smax = if sec_max.is_finite() { sec_max } else { 1.0 };
        compute_nice_scale(smin, smax, true, sa.min, sa.max, sa.major_unit, false)
    });

    let x_scale = if is_xy {
        if !x_min_data.is_finite() {
            x_min_data = 0.0;
            x_max_data = 1.0;
        }
        compute_nice_scale(
            x_min_data,
            x_max_data,
            !is_bubble,
            x_val_ax.and_then(|a| a.min),
            x_val_ax.and_then(|a| a.max),
            x_val_ax.and_then(|a| a.major_unit),
            is_bubble,
        )
    } else {
        NiceScale {
            min: 0.0,
            max: max_cats.max(1) as f64,
            step: 1.0,
        }
    };

    let vp_local_x: Option<(f64, f64)> = match query.viewport {
        Some(ref vp)
            if world_affine.m01.abs() < 1e-6
                && world_affine.m10.abs() < 1e-6
                && world_affine.m00 > 1e-6 =>
        {
            let inv_sx = 1.0 / world_affine.m00;
            Some((
                ((vp.min_x as f64) - world_affine.tx) * inv_sx - 95_250.0,
                ((vp.max_x as f64) - world_affine.tx) * inv_sx + 95_250.0,
            ))
        }
        _ => None,
    };

    let axis_gray = RgbColor {
        r: 136,
        g: 136,
        b: 136,
    };
    let grid_st = y_val_ax.and_then(|a| a.grid_stroke).unwrap_or(StrokeStyle {
        color: axis_gray,
        alpha: 255,
        width: Emu(9_525),
        dash: DashPreset::Solid,
        head_end: ArrowEndKind::None,
        tail_end: ArrowEndKind::None,
    });
    let axis_st = StrokeStyle {
        color: axis_gray,
        alpha: 255,
        width: Emu(9_525),
        dash: DashPreset::Solid,
        head_end: ArrowEndKind::None,
        tail_end: ArrowEndKind::None,
    };

    let is_pct_fmt =
        is_pct_stacked || y_val_ax.map_or(false, |a| a.flags.has(AxisFlags::PERCENT_FORMAT));

    if is_horiz_bar {
        let ticks = val_scale.ticks();
        for &tv in &ticks {
            let tx = px0 + pw * val_scale.norm(tv);
            if need_fill_stroke {
                emit_line_segment_primitive(
                    prims,
                    arena,
                    tx,
                    py0,
                    tx,
                    py0 + ph + 38_100.0,
                    grid_st,
                );
            }
            if need_text {
                let s = format_tick_number(tv, is_pct_fmt);
                let lh = ((label_font_100pt as i64) * 180).max(150_000);
                emit_chart_label(
                    prims,
                    &s,
                    (tx as i64) - 220_000,
                    (py0 + ph + 42_000.0) as i64,
                    440_000,
                    lh,
                    label_font_100pt,
                    false,
                    dk1,
                    TextAlign::Center,
                    TextAnchor::Top,
                    TextVerticalMode::Horz,
                    text_ctx,
                    arena,
                    glyph_cse,
                    explain,
                );
            }
        }
        if need_fill_stroke {
            emit_line_segment_primitive(prims, arena, px0, py0 + ph, px0 + pw, py0 + ph, axis_st);
            emit_line_segment_primitive(prims, arena, px0, py0, px0, py0 + ph, axis_st);
        }
        if max_cats > 0 {
            let slot_h = ph / (max_cats as f64);
            for ci in 0..max_cats {
                let slot_top = py0 + ph - ((ci + 1) as f64) * slot_h;
                if need_fill_stroke {
                    emit_line_segment_primitive(
                        prims,
                        arena,
                        px0 - 38_100.0,
                        slot_top,
                        px0,
                        slot_top,
                        axis_st,
                    );
                }
                if need_text {
                    let lbl = primary_cats
                        .get(ci)
                        .filter(|s| !s.is_empty())
                        .cloned()
                        .unwrap_or_else(|| format!("{}", ci + 1));
                    let lw = (px0 - 55_000.0).max(80_000.0) as i64;
                    emit_chart_label(
                        prims,
                        &lbl,
                        0,
                        slot_top as i64,
                        lw,
                        slot_h as i64,
                        label_font_100pt,
                        false,
                        dk1,
                        TextAlign::Right,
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
    } else {
        let ticks = val_scale.ticks();
        let min_tick_gap = ((label_font_100pt as f64) * 145.0).max(120_000.0);
        let y_tick_stride = if ticks.len() > 2 && (ph / ((ticks.len() - 1) as f64)) < min_tick_gap {
            2usize
        } else {
            1usize
        };
        for (t_idx, &tv) in ticks.iter().enumerate() {
            let ty = py0 + ph * (1.0 - val_scale.norm(tv));
            if need_fill_stroke {
                emit_line_segment_primitive(
                    prims,
                    arena,
                    px0 - 32_000.0,
                    ty,
                    px0 + pw,
                    ty,
                    grid_st,
                );
            }
            if need_text && (t_idx % y_tick_stride == 0) {
                let s = format_tick_number(tv, is_pct_fmt);
                let title_pad = if y_axis_title.is_some() {
                    135_000.0
                } else {
                    0.0
                };
                let lw = (px0 - title_pad - 45_000.0).max(70_000.0) as i64;
                emit_chart_label(
                    prims,
                    &s,
                    title_pad as i64,
                    (ty as i64) - ((label_font_100pt as i64) * 90).max(75_000),
                    lw,
                    ((label_font_100pt as i64) * 180).max(150_000),
                    label_font_100pt,
                    false,
                    dk1,
                    TextAlign::Right,
                    TextAnchor::Middle,
                    TextVerticalMode::Horz,
                    text_ctx,
                    arena,
                    glyph_cse,
                    explain,
                );
            }
        }

        if need_text {
            if let Some(yt) = y_axis_title {
                emit_chart_label(
                    prims,
                    yt,
                    9_525,
                    py0 as i64,
                    135_000,
                    ph as i64,
                    900,
                    true,
                    dk1,
                    TextAlign::Center,
                    TextAnchor::Middle,
                    TextVerticalMode::Vert270,
                    text_ctx,
                    arena,
                    glyph_cse,
                    explain,
                );
            }
        }

        if need_fill_stroke {
            emit_line_segment_primitive(prims, arena, px0, py0, px0, py0 + ph, axis_st);
            emit_line_segment_primitive(prims, arena, px0, py0 + ph, px0 + pw, py0 + ph, axis_st);
            if sec_val_scale.is_some() {
                emit_line_segment_primitive(
                    prims,
                    arena,
                    px0 + pw,
                    py0,
                    px0 + pw,
                    py0 + ph,
                    axis_st,
                );
            }
        }
        if let (Some(sa), Some(s_scale)) = (sec_y_val_ax, sec_val_scale) {
            if !sa.flags.has(AxisFlags::DELETED) {
                let sticks = s_scale.ticks();
                let sec_pct = sa.flags.has(AxisFlags::PERCENT_FORMAT);
                let s_stride =
                    if sticks.len() > 2 && (ph / ((sticks.len() - 1) as f64)) < min_tick_gap {
                        2usize
                    } else {
                        1usize
                    };
                for (si_t, &stv) in sticks.iter().enumerate() {
                    let sty = py0 + ph * (1.0 - s_scale.norm(stv));
                    if need_fill_stroke {
                        emit_line_segment_primitive(
                            prims,
                            arena,
                            px0 + pw,
                            sty,
                            px0 + pw + 32_000.0,
                            sty,
                            axis_st,
                        );
                    }
                    if need_text && (si_t % s_stride == 0) {
                        let ss = format_tick_number(stv, sec_pct);
                        emit_chart_label(
                            prims,
                            &ss,
                            (px0 + pw + 42_000.0) as i64,
                            (sty as i64) - ((label_font_100pt as i64) * 90).max(75_000),
                            240_000,
                            ((label_font_100pt as i64) * 180).max(150_000),
                            label_font_100pt,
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
                }
            }
        }

        if is_xy {
            let x_ticks = x_scale.ticks();
            for &xv in &x_ticks {
                let tx = px0 + pw * x_scale.norm(xv);
                if need_fill_stroke {
                    emit_line_segment_primitive(
                        prims,
                        arena,
                        tx,
                        py0 + ph,
                        tx,
                        py0 + ph + 35_000.0,
                        axis_st,
                    );
                }
                if need_text {
                    let s = format_tick_number(xv, false);
                    emit_chart_label(
                        prims,
                        &s,
                        (tx as i64) - 180_000,
                        (py0 + ph + 40_000.0) as i64,
                        360_000,
                        ((label_font_100pt as i64) * 180).max(150_000),
                        label_font_100pt,
                        false,
                        dk1,
                        TextAlign::Center,
                        TextAnchor::Top,
                        TextVerticalMode::Horz,
                        text_ctx,
                        arena,
                        glyph_cse,
                        explain,
                    );
                }
            }
        } else if max_cats > 0 {
            let is_area_std = matches!(first_kind, PlotKind::Area { .. } | PlotKind::Area3D { .. })
                && !y_val_ax.map_or(false, |ax| ax.flags.has(AxisFlags::CROSS_BETWEEN_BETWEEN));
            let slot_w = pw / (max_cats as f64);
            let area_step_w = if max_cats > 1 {
                pw / ((max_cats - 1) as f64)
            } else {
                pw
            };
            let label_stride = ((max_cats / 14) + 1).max(1);
            for ci in 0..max_cats {
                let tick_x = if is_area_std && max_cats > 1 {
                    px0 + (ci as f64) * area_step_w
                } else {
                    px0 + ((ci + 1) as f64) * slot_w
                };
                if need_fill_stroke {
                    emit_line_segment_primitive(
                        prims,
                        arena,
                        tick_x,
                        py0 + ph,
                        tick_x,
                        py0 + ph + 35_000.0,
                        axis_st,
                    );
                }
                if need_text && ci % label_stride == 0 {
                    let lbl = primary_cats
                        .get(ci)
                        .filter(|s| !s.is_empty())
                        .cloned()
                        .unwrap_or_else(|| format!("{}", ci + 1));
                    let cx = if is_area_std && max_cats > 1 {
                        px0 + (ci as f64) * area_step_w
                    } else {
                        px0 + (ci as f64 + 0.5) * slot_w
                    };
                    let lw = (slot_w * (label_stride as f64)).max(240_000.0) as i64;
                    emit_chart_label(
                        prims,
                        &lbl,
                        (cx as i64) - lw / 2,
                        (py0 + ph + 40_000.0) as i64,
                        lw,
                        ((label_font_100pt as i64) * 180).max(155_000),
                        label_font_100pt,
                        false,
                        dk1,
                        TextAlign::Center,
                        TextAnchor::Top,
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

    let val_scale_primary = val_scale;
    let mut global_ser_offset = 0usize;
    for pg in &model.plots {
        let val_scale = match (sec_y_val_ax, sec_val_scale) {
            (Some(sa), Some(sc)) if pg.axis_ids.contains(&sa.id) => sc,
            _ => val_scale_primary,
        };
        let s_count = pg.series.len().max(1);
        match pg.kind {
            PlotKind::Bar {
                horizontal,
                grouping,
                gap_width_pct,
                ..
            }
            | PlotKind::Bar3D {
                horizontal,
                grouping,
                gap_width_pct,
                ..
            } => {
                let bar_3d_shape = match pg.kind {
                    PlotKind::Bar3D { shape, .. } => Some(shape),
                    _ => None,
                };
                let bar_3d_proj = crate::chart_3d::ChartIsometricProjector::from_view3d(
                    model.view3d.unwrap_or_default(),
                    pw,
                    ph,
                );
                if max_cats == 0 {
                    global_ser_offset += pg.series.len();
                    continue;
                }
                let slot_span = if horizontal {
                    ph / (max_cats as f64)
                } else {
                    pw / (max_cats as f64)
                };
                let (cat_lo, cat_hi) = if !horizontal && max_cats >= 16 {
                    if let Some((vx_min, vx_max)) = vp_local_x {
                        let lo =
                            (((vx_min - px0) / slot_span).floor().max(0.0) as usize).min(max_cats);
                        let hi =
                            (((vx_max - px0) / slot_span).ceil().max(0.0) as usize).min(max_cats);
                        *points_pruned +=
                            (max_cats.saturating_sub(hi.saturating_sub(lo))) * pg.series.len();
                        (lo, hi)
                    } else {
                        (0, max_cats)
                    }
                } else {
                    (0, max_cats)
                };

                let gap_ratio = (gap_width_pct as f64) / 100.0;
                let zero_norm = val_scale.norm(0.0);

                for ci in cat_lo..cat_hi {
                    let cat_sum: f64 = if grouping == BarGrouping::PercentStacked {
                        pg.series
                            .iter()
                            .map(|s| {
                                model
                                    .arena
                                    .values_of(s.y_slice)
                                    .get(ci)
                                    .copied()
                                    .unwrap_or(0.0)
                                    .abs()
                            })
                            .sum::<f64>()
                            .max(1e-9)
                    } else {
                        1.0
                    };
                    let mut stack_pos = 0.0f64;
                    let mut stack_neg = 0.0f64;

                    for (si, ser) in pg.series.iter().enumerate() {
                        let yv = model.arena.values_of(ser.y_slice);
                        let raw_v = yv.get(ci).copied().unwrap_or(0.0);
                        *points_compiled += 1;

                        let clr = if pg.vary_colors && pg.series.len() == 1 {
                            palette[ci % 6]
                        } else {
                            series_primary_color(ser, palette, global_ser_offset + si)
                        };
                        let fill = ser
                            .point_fills
                            .iter()
                            .find(|&&(idx, _)| idx as usize == ci)
                            .map(|(_, f)| f.clone())
                            .or_else(|| ser.fill.clone())
                            .unwrap_or_else(|| FillStyle::solid_opaque(clr));

                        let (v_lo, v_hi) = match grouping {
                            BarGrouping::Clustered | BarGrouping::Standard => {
                                (0.0f64.min(raw_v), 0.0f64.max(raw_v))
                            }
                            BarGrouping::Stacked => {
                                if raw_v >= 0.0 {
                                    let a = stack_pos;
                                    stack_pos += raw_v;
                                    (a, stack_pos)
                                } else {
                                    let a = stack_neg;
                                    stack_neg += raw_v;
                                    (stack_neg, a)
                                }
                            }
                            BarGrouping::PercentStacked => {
                                let pct = (raw_v.abs() / cat_sum) * 100.0;
                                let a = stack_pos;
                                stack_pos += pct;
                                (a, stack_pos)
                            }
                        };

                        if horizontal {
                            let slot_bottom = py0 + ph - (ci as f64) * slot_span;
                            let (bar_y, bar_h) = if matches!(
                                grouping,
                                BarGrouping::Stacked | BarGrouping::PercentStacked
                            ) {
                                let bh = slot_span / (1.0 + gap_ratio * 0.65);
                                let pad = (slot_span - bh) * 0.5;
                                (slot_bottom - pad - bh, bh)
                            } else {
                                let bw_unit = slot_span / ((s_count as f64) + gap_ratio);
                                let grp_h = bw_unit * (s_count as f64);
                                let pad = (slot_span - grp_h) * 0.5;
                                (slot_bottom - pad - ((si + 1) as f64) * bw_unit, bw_unit)
                            };
                            let x0 = px0
                                + pw * val_scale
                                    .norm(v_lo)
                                    .min(zero_norm.max(val_scale.norm(v_lo)));
                            let x1 = px0 + pw * val_scale.norm(v_hi);
                            if need_fill_stroke {
                                if let Some(bshape) = bar_3d_shape {
                                    crate::chart_3d::emit_3d_bar_solid(
                                        prims,
                                        arena,
                                        &bar_3d_proj,
                                        bshape,
                                        x0.min(x1),
                                        bar_y,
                                        (x1 - x0).abs().max(9_525.0),
                                        bar_h,
                                        true,
                                        clr,
                                    );
                                } else {
                                    emit_rect_primitive(
                                        prims,
                                        arena,
                                        x0.min(x1),
                                        bar_y,
                                        (x1 - x0).abs().max(9_525.0),
                                        bar_h,
                                        fill,
                                        ser.stroke,
                                    );
                                }
                            }
                        } else {
                            let slot_left = px0 + (ci as f64) * slot_span;
                            let (bar_x, bar_w) = if matches!(
                                grouping,
                                BarGrouping::Stacked | BarGrouping::PercentStacked
                            ) {
                                let bw = slot_span / (1.0 + gap_ratio);
                                (slot_left + (slot_span - bw) * 0.5, bw)
                            } else {
                                let bw_unit = slot_span / ((s_count as f64) + gap_ratio);
                                let grp_w = bw_unit * (s_count as f64);
                                let pad = (slot_span - grp_w) * 0.5;
                                (slot_left + pad + (si as f64) * bw_unit, bw_unit)
                            };
                            let y_top = py0 + ph * (1.0 - val_scale.norm(v_hi));
                            let y_bot = py0 + ph * (1.0 - val_scale.norm(v_lo));
                            if need_fill_stroke {
                                emit_rect_primitive(
                                    prims,
                                    arena,
                                    bar_x,
                                    y_top.min(y_bot),
                                    bar_w,
                                    (y_bot - y_top).abs().max(4_762.0),
                                    fill,
                                    ser.stroke,
                                );
                                if let Some(ref eb) = ser.err_bars {
                                    let delta = eval_error_delta(eb.amount, raw_v, yv);
                                    emit_vertical_error_bar(
                                        prims,
                                        arena,
                                        bar_x + bar_w * 0.5,
                                        v_hi,
                                        delta,
                                        eb.dir,
                                        eb.end_cap,
                                        eb.stroke,
                                        val_scale,
                                        py0,
                                        ph,
                                    );
                                }
                            }
                            if need_text && ser.flags.has(SeriesFlags::SHOW_VAL) {
                                let s = format_tick_number(raw_v, false);
                                emit_chart_label(
                                    prims,
                                    &s,
                                    (bar_x + bar_w * 0.5) as i64 - 180_000,
                                    (y_top as i64) - 155_000,
                                    360_000,
                                    145_000,
                                    900,
                                    false,
                                    dk1,
                                    TextAlign::Center,
                                    TextAnchor::Bottom,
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
            }
            PlotKind::Area { grouping } | PlotKind::Area3D { grouping } => {
                if max_cats < 2 {
                    global_ser_offset += pg.series.len();
                    continue;
                }
                let is_mid_cat = false;
                let slot_w = pw / (max_cats as f64);
                let step_w = pw / ((max_cats - 1) as f64);
                let mut prev_stack = vec![0.0f64; max_cats];
                let mut area_polys = Vec::with_capacity(pg.series.len());

                for (si, ser) in pg.series.iter().enumerate() {
                    let clr = series_primary_color(ser, palette, global_ser_offset + si);
                    let yv = model.arena.values_of(ser.y_slice);
                    let mut top_pts = Vec::with_capacity(max_cats);
                    let mut bot_pts = Vec::with_capacity(max_cats);

                    for ci in 0..max_cats {
                        let cx = if is_mid_cat {
                            px0 + (ci as f64) * step_w
                        } else {
                            px0 + (ci as f64 + 0.5) * slot_w
                        };
                        let raw_v = yv.get(ci).copied().unwrap_or(0.0);
                        *points_compiled += 1;
                        let (lo_v, hi_v) = match grouping {
                            BarGrouping::Stacked => {
                                let lo = prev_stack[ci];
                                let hi = lo + raw_v;
                                prev_stack[ci] = hi;
                                (lo, hi)
                            }
                            BarGrouping::PercentStacked => {
                                let sum: f64 = pg
                                    .series
                                    .iter()
                                    .map(|s| {
                                        model
                                            .arena
                                            .values_of(s.y_slice)
                                            .get(ci)
                                            .copied()
                                            .unwrap_or(0.0)
                                            .abs()
                                    })
                                    .sum::<f64>()
                                    .max(1e-9);
                                let lo = prev_stack[ci];
                                let hi = lo + (raw_v.abs() / sum) * 100.0;
                                prev_stack[ci] = hi;
                                (lo, hi)
                            }
                            _ => (0.0, raw_v),
                        };
                        top_pts.push((cx, py0 + ph * (1.0 - val_scale.norm(hi_v))));
                        bot_pts.push((cx, py0 + ph * (1.0 - val_scale.norm(lo_v))));
                    }

                    if need_fill_stroke {
                        let mut poly = top_pts;
                        bot_pts.reverse();
                        poly.extend(bot_pts);
                        let fill = ser
                            .fill
                            .clone()
                            .unwrap_or_else(|| FillStyle::solid_opaque(clr));
                        area_polys.push((poly, fill, ser.stroke));
                    }
                }

                if matches!(grouping, BarGrouping::Standard | BarGrouping::Clustered) {
                    area_polys.reverse();
                }
                for (poly, fill, stroke) in area_polys {
                    emit_polyline_primitive(prims, arena, &poly, false, true, fill, stroke);
                }
            }
            PlotKind::Line { grouping } | PlotKind::Line3D { grouping } => {
                if max_cats == 0 {
                    global_ser_offset += pg.series.len();
                    continue;
                }
                let slot_w = pw / (max_cats as f64);
                let (cat_lo, cat_hi) = if max_cats >= 16 {
                    if let Some((vx_min, vx_max)) = vp_local_x {
                        let lo = (((vx_min - px0) / slot_w).floor().max(0.0) as usize)
                            .saturating_sub(1)
                            .min(max_cats);
                        let hi = ((((vx_max - px0) / slot_w).ceil().max(0.0) as usize) + 1)
                            .min(max_cats);
                        *points_pruned +=
                            (max_cats.saturating_sub(hi.saturating_sub(lo))) * pg.series.len();
                        (lo, hi)
                    } else {
                        (0, max_cats)
                    }
                } else {
                    (0, max_cats)
                };

                let mut prev_stack = vec![0.0f64; max_cats];
                for (si, ser) in pg.series.iter().enumerate() {
                    let g_idx = global_ser_offset + si;
                    let clr = series_primary_color(ser, palette, g_idx);
                    let yv = model.arena.values_of(ser.y_slice);
                    let mut pts = Vec::with_capacity(cat_hi.saturating_sub(cat_lo));
                    let mut raw_for_err = Vec::with_capacity(pts.capacity());

                    for ci in cat_lo..cat_hi {
                        let cx = px0 + (ci as f64 + 0.5) * slot_w;
                        let raw_v = yv.get(ci).copied().unwrap_or(0.0);
                        *points_compiled += 1;
                        let eff_v = if grouping == BarGrouping::Stacked {
                            prev_stack[ci] += raw_v;
                            prev_stack[ci]
                        } else {
                            raw_v
                        };
                        let cy = py0 + ph * (1.0 - val_scale.norm(eff_v));
                        pts.push((cx, cy));
                        raw_for_err.push((cx, eff_v, raw_v));
                    }

                    if need_fill_stroke {
                        if !ser.flags.has(SeriesFlags::EXPLICIT_NO_LINE) && pts.len() >= 2 {
                            let st = ser.stroke.unwrap_or(StrokeStyle {
                                color: clr,
                                alpha: 255,
                                width: Emu(22_225),
                                dash: DashPreset::Solid,
                                head_end: ArrowEndKind::None,
                                tail_end: ArrowEndKind::None,
                            });
                            let smooth = ser.flags.has(SeriesFlags::SMOOTH);
                            emit_polyline_primitive(
                                prims,
                                arena,
                                &pts,
                                smooth,
                                false,
                                FillStyle::None,
                                Some(st),
                            );
                        }
                        if let Some(ref eb) = ser.err_bars {
                            for &(cx, eff_v, raw_v) in &raw_for_err {
                                let d = eval_error_delta(eb.amount, raw_v, yv);
                                emit_vertical_error_bar(
                                    prims, arena, cx, eff_v, d, eb.dir, eb.end_cap, eb.stroke,
                                    val_scale, py0, ph,
                                );
                            }
                        }
                        if ser.marker.symbol != MarkerSymbol::None && pts.len() <= 256 {
                            let mr = Emu::from_pt(ser.marker.size_pt * 0.5).0 as f64;
                            for &(mx, my) in &pts {
                                emit_marker_primitive(
                                    prims,
                                    arena,
                                    mx,
                                    my,
                                    mr,
                                    ser.marker.symbol,
                                    g_idx,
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
            PlotKind::Scatter { has_lines, smooth } => {
                for (si, ser) in pg.series.iter().enumerate() {
                    let g_idx = global_ser_offset + si;
                    let clr = series_primary_color(ser, palette, g_idx);
                    let xv = model.arena.values_of(ser.x_slice);
                    let yv = model.arena.values_of(ser.y_slice);
                    let n = xv.len().min(yv.len());
                    if n == 0 {
                        continue;
                    }

                    let is_monotonic_x = ser.monotonic_x;
                    let (i_lo, i_hi) = if is_monotonic_x && n >= 16 {
                        if let Some((vx_min, vx_max)) = vp_local_x {
                            let x_val_min = x_scale.min
                                + ((vx_min - px0) / pw.max(1.0)) * (x_scale.max - x_scale.min);
                            let x_val_max = x_scale.min
                                + ((vx_max - px0) / pw.max(1.0)) * (x_scale.max - x_scale.min);
                            let lo = xv.partition_point(|&x| x < x_val_min).saturating_sub(1);
                            let hi = (xv.partition_point(|&x| x <= x_val_max) + 1).min(n);
                            *points_pruned += n.saturating_sub(hi.saturating_sub(lo));
                            (lo, hi)
                        } else {
                            (0, n)
                        }
                    } else {
                        (0, n)
                    };

                    let mut pts = Vec::with_capacity(i_hi.saturating_sub(i_lo));
                    for idx in i_lo..i_hi {
                        let px = px0 + pw * x_scale.norm(xv[idx]);
                        let py = py0 + ph * (1.0 - val_scale.norm(yv[idx]));
                        pts.push((px, py));
                        *points_compiled += 1;
                    }

                    if need_fill_stroke {
                        if has_lines
                            && !ser.flags.has(SeriesFlags::EXPLICIT_NO_LINE)
                            && pts.len() >= 2
                        {
                            let st = ser.stroke.unwrap_or(StrokeStyle {
                                color: clr,
                                alpha: 255,
                                width: Emu(19_050),
                                dash: DashPreset::Solid,
                                head_end: ArrowEndKind::None,
                                tail_end: ArrowEndKind::None,
                            });
                            emit_polyline_primitive(
                                prims,
                                arena,
                                &pts,
                                smooth || ser.flags.has(SeriesFlags::SMOOTH),
                                false,
                                FillStyle::None,
                                Some(st),
                            );
                        }

                        if ser.marker.symbol != MarkerSymbol::None {
                            let mr = Emu::from_pt(ser.marker.size_pt * 0.5).0 as f64;
                            let m_sym = if ser.marker.symbol == MarkerSymbol::Auto {
                                MarkerSymbol::Diamond
                            } else {
                                ser.marker.symbol
                            };
                            let m_clr = if ser.flags.has(SeriesFlags::EXPLICIT_NO_LINE)
                                && ser.fill.is_none()
                                && ser.marker.fill.is_none()
                            {
                                clr.apply_tint(50_000)
                            } else {
                                clr
                            };
                            for &(mx, my) in &pts {
                                emit_marker_primitive(
                                    prims,
                                    arena,
                                    mx,
                                    my,
                                    mr,
                                    m_sym,
                                    g_idx,
                                    ser.marker
                                        .fill
                                        .clone()
                                        .unwrap_or_else(|| FillStyle::solid_opaque(m_clr)),
                                    ser.marker.stroke,
                                );
                            }
                        }

                        if ser.flags.has(SeriesFlags::HAS_LINEAR_TRENDLINE) && n >= 2 {
                            let nf = n as f64;
                            let sx: f64 = xv[..n].iter().sum();
                            let sy: f64 = yv[..n].iter().sum();
                            let sxx: f64 = xv[..n].iter().map(|&x| x * x).sum();
                            let sxy: f64 = xv[..n]
                                .iter()
                                .zip(yv[..n].iter())
                                .map(|(&x, &y)| x * y)
                                .sum();
                            let denom = nf * sxx - sx * sx;
                            if denom.abs() > 1e-12 {
                                let slope = (nf * sxy - sx * sy) / denom;
                                let intercept = (sy - slope * sx) / nf;
                                let xmin = xv[..n].iter().copied().fold(f64::INFINITY, f64::min);
                                let xmax =
                                    xv[..n].iter().copied().fold(f64::NEG_INFINITY, f64::max);
                                let tx0 = px0 + pw * x_scale.norm(xmin);
                                let ty0 =
                                    py0 + ph * (1.0 - val_scale.norm(slope * xmin + intercept));
                                let tx1 = px0 + pw * x_scale.norm(xmax);
                                let ty1 =
                                    py0 + ph * (1.0 - val_scale.norm(slope * xmax + intercept));
                                let tst = ser.trendline_stroke.unwrap_or(StrokeStyle {
                                    color: RgbColor::BLACK,
                                    alpha: 255,
                                    width: Emu(9_525),
                                    dash: DashPreset::Solid,
                                    head_end: ArrowEndKind::None,
                                    tail_end: ArrowEndKind::None,
                                });
                                emit_line_segment_primitive(prims, arena, tx0, ty0, tx1, ty1, tst);
                            }
                        }
                    }
                }
            }
            PlotKind::Bubble { scale_pct } => {
                let max_r = pw.min(ph) * 0.105 * ((scale_pct as f64) / 100.0);
                for (si, ser) in pg.series.iter().enumerate() {
                    let clr = series_primary_color(ser, palette, global_ser_offset + si);
                    let xv = model.arena.values_of(ser.x_slice);
                    let yv = model.arena.values_of(ser.y_slice);
                    let bv = model.arena.values_of(ser.bubble_slice);
                    let n = xv.len().min(yv.len());
                    for idx in 0..n {
                        *points_compiled += 1;
                        if !need_fill_stroke {
                            continue;
                        }
                        let b_sz = bv.get(idx).copied().unwrap_or(1.0).max(0.01);
                        let r = ((b_sz / max_bubble_val).sqrt() * max_r).max(28_575.0);
                        let bx = px0 + pw * x_scale.norm(xv[idx]);
                        let by = py0 + ph * (1.0 - val_scale.norm(yv[idx]));
                        emit_marker_primitive(
                            prims,
                            arena,
                            bx,
                            by,
                            r,
                            MarkerSymbol::Circle,
                            0,
                            ser.fill
                                .clone()
                                .unwrap_or_else(|| FillStyle::solid_opaque(clr)),
                            ser.stroke,
                        );
                    }
                }
            }
            PlotKind::Stock => {
                if pg.series.len() >= 3 && max_cats > 0 {
                    let slot_w = pw / (max_cats as f64);
                    let is_ohlc = pg.series.len() >= 4;
                    let (open_opt, high_s, low_s, close_s) = if is_ohlc {
                        (
                            Some(&pg.series[0]),
                            &pg.series[1],
                            &pg.series[2],
                            &pg.series[3],
                        )
                    } else {
                        (None, &pg.series[0], &pg.series[1], &pg.series[2])
                    };
                    let hv = model.arena.values_of(high_s.y_slice);
                    let lv = model.arena.values_of(low_s.y_slice);
                    let cv = model.arena.values_of(close_s.y_slice);
                    let ov = open_opt.map(|o| model.arena.values_of(o.y_slice));
                    let st = StrokeStyle {
                        color: RgbColor::BLACK,
                        alpha: 255,
                        width: Emu(12_700),
                        dash: DashPreset::Solid,
                        head_end: ArrowEndKind::None,
                        tail_end: ArrowEndKind::None,
                    };
                    let tick_w = (slot_w * 0.16).clamp(38_100.0, 140_000.0);
                    for ci in 0..max_cats {
                        *points_compiled += 1;
                        if !need_fill_stroke {
                            continue;
                        }
                        let cx = px0 + (ci as f64 + 0.5) * slot_w;
                        let yh =
                            py0 + ph * (1.0 - val_scale.norm(hv.get(ci).copied().unwrap_or(0.0)));
                        let yl =
                            py0 + ph * (1.0 - val_scale.norm(lv.get(ci).copied().unwrap_or(0.0)));
                        let yc =
                            py0 + ph * (1.0 - val_scale.norm(cv.get(ci).copied().unwrap_or(0.0)));
                        emit_line_segment_primitive(prims, arena, cx, yh, cx, yl, st);
                        emit_line_segment_primitive(
                            prims,
                            arena,
                            cx - tick_w,
                            yc,
                            cx + tick_w,
                            yc,
                            st,
                        );
                        if let Some(o_slice) = ov {
                            let yo = py0
                                + ph * (1.0
                                    - val_scale.norm(o_slice.get(ci).copied().unwrap_or(0.0)));
                            emit_line_segment_primitive(prims, arena, cx - tick_w, yo, cx, yo, st);
                        }
                    }
                }
            }
            PlotKind::Waterfall => {
                if let Some(ser) = pg.series.first() {
                    let yv = model.arena.values_of(ser.y_slice);
                    let n = yv.len().min(max_cats.max(yv.len()));
                    if n > 0 {
                        let slot_w = pw / (n as f64);
                        let bar_w = slot_w * 0.64;
                        let mut running = 0.0f64;
                        let mut prev_end_y: Option<(f64, f64)> = None;
                        let conn_st = StrokeStyle {
                            color: RgbColor {
                                r: 150,
                                g: 150,
                                b: 150,
                            },
                            alpha: 255,
                            width: Emu(9_525),
                            dash: DashPreset::Dot,
                            head_end: ArrowEndKind::None,
                            tail_end: ArrowEndKind::None,
                        };
                        for ci in 0..n {
                            let v = yv[ci];
                            let is_sub = ser.subtotal_indices.contains(&(ci as u32));
                            let (v0, v1, clr) = if is_sub {
                                running = v;
                                (0.0, v, palette[2])
                            } else {
                                let start = running;
                                running += v;
                                let c = if v >= 0.0 { palette[0] } else { palette[1] };
                                (start, running, c)
                            };
                            *points_compiled += 1;
                            let bx = px0 + (ci as f64) * slot_w + (slot_w - bar_w) * 0.5;
                            let y0 = py0 + ph * (1.0 - val_scale.norm(v0));
                            let y1 = py0 + ph * (1.0 - val_scale.norm(v1));
                            if need_fill_stroke {
                                if let Some((px_end, py_end)) = prev_end_y {
                                    emit_line_segment_primitive(
                                        prims, arena, px_end, py_end, bx, py_end, conn_st,
                                    );
                                }
                                emit_rect_primitive(
                                    prims,
                                    arena,
                                    bx,
                                    y0.min(y1),
                                    bar_w,
                                    (y1 - y0).abs().max(9_525.0),
                                    FillStyle::solid_opaque(clr),
                                    ser.stroke,
                                );
                            }
                            prev_end_y = Some((bx + bar_w, y1));
                            if need_text && ser.flags.has(SeriesFlags::SHOW_VAL) {
                                let s = format_tick_number(v, false);
                                emit_chart_label(
                                    prims,
                                    &s,
                                    (bx + bar_w * 0.5) as i64 - 180_000,
                                    (y0.min(y1) as i64) - 150_000,
                                    360_000,
                                    140_000,
                                    850,
                                    false,
                                    dk1,
                                    TextAlign::Center,
                                    TextAnchor::Bottom,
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
            }
            PlotKind::Pie { .. }
            | PlotKind::Pie3D { .. }
            | PlotKind::OfPie { .. }
            | PlotKind::Surface { .. }
            | PlotKind::Radar { .. }
            | PlotKind::Treemap
            | PlotKind::Funnel => {}
        }
        for (si, ser) in pg.series.iter().enumerate() {
            if ser.trendlines.is_empty() || matches!(pg.kind, PlotKind::Scatter { .. }) {
                continue;
            }
            let yv = model.arena.values_of(ser.y_slice);
            if yv.len() < 2 {
                continue;
            }
            let xs: Vec<f64> = (0..yv.len()).map(|i| (i + 1) as f64).collect();
            let slot_span = pw / (max_cats.max(1) as f64);
            let def_clr = series_primary_color(ser, palette, global_ser_offset + si);
            for tl_spec in &ser.trendlines {
                if let Some(ev) =
                    crate::chart_analytics::solve_trendline_curve(tl_spec, &xs, yv, 36)
                {
                    if need_fill_stroke {
                        let pts_px: Vec<(f64, f64)> = ev
                            .samples
                            .iter()
                            .map(|&(xv, yval)| {
                                (
                                    px0 + (xv - 0.5) * slot_span,
                                    py0 + ph * (1.0 - val_scale.norm(yval)),
                                )
                            })
                            .collect();
                        let tl_st = tl_spec.stroke.unwrap_or(StrokeStyle {
                            color: def_clr,
                            alpha: 235,
                            width: Emu(19_050),
                            dash: DashPreset::Dash,
                            head_end: ArrowEndKind::None,
                            tail_end: ArrowEndKind::None,
                        });
                        emit_polyline_primitive(
                            prims,
                            arena,
                            &pts_px,
                            false,
                            false,
                            FillStyle::None,
                            Some(tl_st),
                        );
                    }
                    if need_text && (tl_spec.disp_eq || tl_spec.disp_r_sq) {
                        let mut eq_parts = Vec::new();
                        if tl_spec.disp_eq {
                            eq_parts.push(ev.equation_text);
                        }
                        if tl_spec.disp_r_sq {
                            eq_parts.push(format!("R^2 = {:.4}", ev.r_squared));
                        }
                        let txt = eq_parts.join("  ");
                        emit_chart_label(
                            prims,
                            &txt,
                            (px0 + pw * 0.52) as i64,
                            (py0 + 38_100.0 + (si as f64) * 180_000.0) as i64,
                            (pw * 0.46) as i64,
                            180_000,
                            800,
                            false,
                            dk1,
                            TextAlign::Right,
                            TextAnchor::Top,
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
        global_ser_offset += pg.series.len();
    }
}

#[allow(clippy::too_many_arguments)]
fn render_chart_legend(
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
                                cur_x + 105_000.0,
                                cy,
                                33_000.0,
                                e.marker,
                                e.auto_idx,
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
                            cur_x + 42_000.0,
                            cy,
                            36_000.0,
                            e.marker,
                            e.auto_idx,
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
                            cur_x,
                            cy - 38_000.0,
                            76_000.0,
                            76_000.0,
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
                        (cur_x + sw_w) as i64,
                        (cy as i64) - lh / 2,
                        (iw - sw_w).max(80_000.0) as i64,
                        lh,
                        label_font_100pt,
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
                cur_x += iw;
            }
        }
        LegendPos::Right | LegendPos::Left | LegendPos::TopRight => {
            let lx = if pos == LegendPos::Left {
                wf * 0.025
            } else {
                wf * 0.805
            };
            let row_h = ((label_font_100pt as f64) * 205.0).max(195_000.0);
            let sw_sz = ((label_font_100pt as f64) * 78.0).clamp(76_000.0, 128_000.0);
            let block_h = row_h * (ordered.len() as f64);
            let mut cur_y = if pos == LegendPos::TopRight {
                hf * 0.20
            } else {
                ((hf - block_h) * 0.50).max(hf * 0.12)
            };

            for e in ordered {
                if need_fill_stroke {
                    emit_rect_primitive(
                        prims,
                        arena,
                        lx,
                        cur_y - sw_sz * 0.5,
                        sw_sz,
                        sw_sz,
                        FillStyle::solid_opaque(e.color),
                        None,
                    );
                }
                if need_text {
                    let lh = ((label_font_100pt as i64) * 185).max(180_000);
                    emit_chart_label(
                        prims,
                        &e.label,
                        (lx + sw_sz + 36_000.0) as i64,
                        (cur_y as i64) - lh / 2,
                        (wf * 0.21).max(180_000.0) as i64,
                        lh,
                        label_font_100pt,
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
                cur_y += row_h;
            }
        }
    }
    let _ = Angle60k(0);
}

#[allow(clippy::too_many_arguments)]
fn render_treemap_or_funnel(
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
                    bx,
                    by,
                    bw,
                    bh,
                    FillStyle::solid_opaque(palette[i % 6]),
                    None,
                );
            }
            if need_text {
                if let Some(cat) = cats.get(i).filter(|s| !s.is_empty()) {
                    emit_chart_label(
                        prims,
                        cat,
                        px0 as i64,
                        by as i64,
                        (cat_col_w - 38_100.0).max(76_200.0) as i64,
                        bh as i64,
                        900,
                        false,
                        dk1,
                        TextAlign::Right,
                        TextAnchor::Middle,
                        TextVerticalMode::Horz,
                        text_ctx,
                        arena,
                        glyph_cse,
                        explain,
                    );
                }
                let vs = format_tick_number(v, false);
                emit_chart_label(
                    prims,
                    &vs,
                    bx as i64,
                    by as i64,
                    bw as i64,
                    bh as i64,
                    900,
                    true,
                    lt1,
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
        for i in 0..slice.len() - 1 {
            acc += slice[i].1;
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
                rx,
                ry,
                rw,
                rh,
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
                (rx + 38_100.0) as i64,
                (ry + 28_575.0) as i64,
                (rw - 76_200.0) as i64,
                (rh - 57_150.0) as i64,
                900,
                true,
                lt1,
                TextAlign::Left,
                TextAnchor::Top,
                TextVerticalMode::Horz,
                text_ctx,
                arena,
                glyph_cse,
                explain,
            );
        }
    }
}
