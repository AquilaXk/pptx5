#![forbid(unsafe_code)]
//! Pure-Rust Rich Text Typography, SFNT TrueType/CFF & EOT/MTX Embedded Font Compiler,
//! 9-Level Inheritance Cascade, CJK/Latin/UAX#9 RTL Line Wrapper, Picture Bullets, and `normAutofit` Solver.
//!
//! ## Example
//!
//! ```
//! use pptx5_layout::{compute_visual_bidi_order, is_kinsoku_no_start};
//!
//! let order = compute_visual_bidi_order(&['A', 'B', 'C'], false);
//! assert_eq!(order, vec![(0, false), (1, false), (2, false)]);
//! assert!(is_kinsoku_no_start('。'));
//! ```

mod autofit_bst;
mod bidi_rtl;
mod breaker;
mod cascade;
pub(crate) mod cff;
pub mod compiled_scene;
#[doc(hidden)]
pub mod eot_mtx;

pub use compiled_scene::{
    ChartPrimitive, CompiledChart, CompiledSceneNode, CompiledTable, CompiledTableBorderSegment,
    CompiledTableCell,
};
#[doc(hidden)]
pub mod fallback_glyphs;
mod font_metrics_engine;
mod font_registry;

pub use font_metrics_engine::{
    compute_justified_word_gaps, evaluate_line_break_pair, fallback_optical_kern_1000em,
    format_ooxml_autonum, is_hanging_punctuation, is_kinsoku_no_end, is_kinsoku_no_start,
    LineBreakOpportunity,
};
mod gpos_kern;
mod gsub_shaper;
pub use breaker::{can_break_between_with_korean, classify_char_break, KoreanWordBreak};
pub use gpos_kern::{is_combining_mark, KerningEngine};
pub use gsub_shaper::{
    has_arabic_joining_chars, has_indic_chars, map_cjk_vertical_presentation_char,
    shape_arabic_contextual_chars, shape_indic_syllables, ArabicJoinForm, ContextualSubstRule,
    GsubEngine,
};
mod math_layout;
mod opentype_var;
mod sfnt;

pub use opentype_var::{
    apply_gvar_iup_contour, compute_variation_tuple_scalar, f2dot14_to_f64,
    filter_lcd_subpixel_row, AvarSegmentMap, AvarTable, FvarTable, VariationAxis,
};
mod smartart_algorithms;
mod smartart_engine;
mod warp_layout;

pub use smartart_algorithms::{
    equalize_smartart_font_sizes, resolve_diagram_cycle_color, solve_smartart_layout,
    DiagramColorCycleMode, PlacedSmartArtShape, SmartArtFamily, SmartArtInputNode,
    SmartArtShapeRole,
};

pub use autofit_bst::{
    fit_paragraphs_font_size_hundredths_pt, fit_text_font_size_hundredths_pt,
    measure_multiline_block_at_size, FitBlockMeasurement, FitParagraphSpec, FitTextResult,
    FitTextSpec,
};
pub use bidi_rtl::{
    compute_visual_bidi_order, is_rtl_codepoint, mirror_rtl_bracket, paragraph_has_strong_rtl,
};
pub use breaker::{AutoNumberTracker, BreakClassBits};
pub use cascade::{sanitize_hyperlink_url, ResolvedParaStyle, ResolvedRunStyle, TextStyleCascade};
pub use eot_mtx::{decode_embedded_font_bytes, deobfuscate_odttf_bytes};
pub use font_registry::{FontRegistry, GlyphCacheKey, ResolvedGlyphMetrics, SharedFontDb};
use math_layout::{emit_math_box_into_layout, shape_math_ast};
pub use math_layout::{ShapedMathBox, SvgMathPath};
pub use sfnt::SfntFont;
pub use smartart_engine::{
    compile_smartart_diagram, DiagramDataGraph, SmartArtAlgorithmFamily, SmartArtLayoutSpec,
};
pub use warp_layout::{
    compute_ooxml_metric_line_height, format_ooxml_field_value,
    resolve_vertical_insets_for_overflow, warp_positioned_glyphs_in_arena, HeaderFooterVisibility,
    SlideFieldContext, PRESENTATIONML_DEFAULT_LINE_HEIGHT_RATIO,
};

use breaker::{can_break_between, resolve_next_tab_x};
use pptx5_geom::{ArenaPathRef, PathArena};
use pptx5_model::{
    Affine2D, AutofitMode, BulletMode, BulletSizeSpec, CapsKind, Emu, FillStyle, ParaPropMask,
    ParagraphModel, RgbColor, StrikeKind, StrokeStyle, TextAlign, TextAnchor, TextBodyProps,
    TextSpacing, TextVerticalMode, TextWarpKind, UnderlineKind, EMU_PER_PT,
};
use std::collections::HashMap;
use std::f64::consts::PI;

#[derive(Debug, Clone)]
pub struct PositionedGlyph {
    pub path_ref: ArenaPathRef,
    pub local_affine_emu: Affine2D,
    pub color: RgbColor,
    pub fill: FillStyle,
    pub stroke: Option<StrokeStyle>,
    pub faux_bold_stroke_emu: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecorationKind {
    Highlight,
    Underline(UnderlineKind),
    Strikethrough,
}

#[derive(Debug, Clone)]
pub struct TextDecorationQuad {
    pub x_emu: f64,
    pub y_emu: f64,
    pub w_emu: f64,
    pub h_emu: f64,
    pub color: RgbColor,
    pub kind: DecorationKind,
}

#[derive(Debug, Clone)]
pub struct PictureBulletQuad {
    pub rel_id: String,
    pub x_emu: f64,
    pub y_emu: f64,
    pub w_emu: f64,
    pub h_emu: f64,
}

#[derive(Debug, Clone)]
pub struct SvgTextSpan {
    pub text: String,
    pub x_emu: f64,
    pub y_emu: f64,
    pub font_family: String,
    pub font_size_emu: f64,
    pub bold: bool,
    pub italic: bool,
    pub color: RgbColor,
    pub hyperlink_url: Option<String>,
    pub rotate_deg: f64,
}

#[derive(Debug, Clone, Default)]
pub struct CompiledTextLayout {
    pub glyphs: Vec<PositionedGlyph>,
    pub quads: Vec<TextDecorationQuad>,
    pub pic_bullets: Vec<PictureBulletQuad>,
    pub svg_spans: Vec<SvgTextSpan>,
    pub svg_math_paths: Vec<SvgMathPath>,
    pub body_affine_emu: Affine2D,
    pub applied_font_scale_100k: i32,
    pub content_height_emu: f64,
    pub max_line_width_emu: f64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct LayoutCseStats {
    pub glyph_compiles: usize,
    pub glyph_cache_hits: usize,
    pub total_positioned_glyphs: usize,
}

struct ShapedToken {
    display_ch: char,
    ligature_extra_text: Option<String>,
    brk: BreakClassBits,
    metrics: ResolvedGlyphMetrics,
    font_size_emu: f64,
    advance_emu: f64,
    baseline_shift_emu: f64,
    mark_dx_emu: f64,
    mark_dy_emu: f64,
    run_idx: usize,
    math_box: Option<Box<ShapedMathBox>>,
}

struct BulletLead {
    chars: Vec<(char, ResolvedGlyphMetrics)>,
    pic_rel_id: Option<String>,
    font_size_emu: f64,
    color: RgbColor,
    font_family: String,
    bold: bool,
    italic: bool,
    total_advance_emu: f64,
}

struct WrappedLine {
    tokens: Vec<ShapedToken>,
    x_start_emu: f64,
    avail_w_emu: f64,
    content_w_emu: f64,
    ascent_emu: f64,
    descent_emu: f64,
    line_advance_emu: f64,
    space_before_emu: f64,
    space_after_emu: f64,
    align: TextAlign,
    is_rtl: bool,
    is_last_in_para: bool,
    bullet: Option<BulletLead>,
    bullet_x_emu: f64,
}

struct TrialParagraph {
    runs: Vec<ResolvedRunStyle>,
    lines: Vec<WrappedLine>,
}

#[allow(clippy::too_many_arguments)]
pub fn compile_shape_text_layout(
    slide_number: u32,
    box_size: (Emu, Emu),
    body_props: TextBodyProps,
    paragraphs: &[ParagraphModel],
    cascade: &TextStyleCascade<'_>,
    fonts: &mut FontRegistry,
    arena: &mut PathArena,
    glyph_cse: &mut HashMap<GlyphCacheKey, ArenaPathRef>,
    stats: &mut LayoutCseStats,
) -> CompiledTextLayout {
    if paragraphs.is_empty() || box_size.0 .0 <= 0 || box_size.1 .0 <= 0 {
        return CompiledTextLayout::default();
    }

    let raw_w = box_size.0 .0 as f64;
    let raw_h = box_size.1 .0 as f64;
    let (frame_w, frame_h, body_affine_emu) = compute_vertical_frame_transform(
        raw_w,
        raw_h,
        body_props.vert,
        body_props.rot.to_degrees(),
    );

    let (raw_ins_l, raw_ins_r, raw_ins_t, raw_ins_b) = match body_props.vert {
        TextVerticalMode::Vert90 | TextVerticalMode::EaVert => (
            body_props.t_ins.0 as f64,
            body_props.b_ins.0 as f64,
            body_props.r_ins.0 as f64,
            body_props.l_ins.0 as f64,
        ),
        TextVerticalMode::Vert270 => (
            body_props.b_ins.0 as f64,
            body_props.t_ins.0 as f64,
            body_props.l_ins.0 as f64,
            body_props.r_ins.0 as f64,
        ),
        TextVerticalMode::Horz | TextVerticalMode::WordArtVert => (
            body_props.l_ins.0 as f64,
            body_props.r_ins.0 as f64,
            body_props.t_ins.0 as f64,
            body_props.b_ins.0 as f64,
        ),
    };

    let ins_l = raw_ins_l.min(frame_w * 0.45);
    let ins_r = raw_ins_r.min(frame_w * 0.45);
    let ins_t = raw_ins_t.min(frame_h * 0.45);
    let ins_b = raw_ins_b.min(frame_h * 0.45);

    let inner_w = (frame_w - ins_l - ins_r).max(38_100.0);
    let inner_h = (frame_h - ins_t - ins_b).max(38_100.0);

    let num_cols = (body_props.num_col.max(1)) as usize;
    let col_gap = if num_cols > 1 {
        (body_props.spc_col.0 as f64).min(inner_w * 0.25)
    } else {
        0.0
    };
    let col_w = ((inner_w - col_gap * ((num_cols - 1) as f64)) / (num_cols as f64)).max(38_100.0);

    let resolved_paras: Vec<(ResolvedParaStyle, Vec<ResolvedRunStyle>)> = paragraphs
        .iter()
        .enumerate()
        .map(|(p_idx, p)| {
            let mut ps = cascade.resolve_paragraph(p, p_idx);
            if !p.p_style.p_mask.has(ParaPropMask::RTL) && !ps.rtl {
                let auto_rtl = paragraph_has_strong_rtl(p.runs.iter().flat_map(|r| r.text.chars()));
                if auto_rtl {
                    ps.rtl = true;
                    if !p.p_style.p_mask.has(ParaPropMask::ALIGN) {
                        ps.align = TextAlign::Right;
                    }
                }
            }
            let is_pure_math = !p.runs.is_empty()
                && p.runs
                    .iter()
                    .all(|r| r.math_ast.is_some() || r.text.trim().is_empty())
                && p.runs.iter().any(|r| r.math_ast.is_some());
            if is_pure_math && !p.p_style.p_mask.has(ParaPropMask::ALIGN) {
                ps.align = TextAlign::Center;
            }
            let mut rs = Vec::with_capacity(p.runs.len().max(1));
            if p.runs.is_empty() {
                let patch = p.end_rpr.clone().unwrap_or_default();
                rs.push(cascade.resolve_run(&patch, &ps));
            } else {
                for r in &p.runs {
                    rs.push(cascade.resolve_run(&r.style, &ps));
                }
            }
            (ps, rs)
        })
        .collect();

    let (mut applied_scale_100k, ln_spc_red_100k) = match body_props.autofit {
        AutofitMode::Normal {
            font_scale_100k,
            ln_spc_reduction_100k,
        } => (font_scale_100k, ln_spc_reduction_100k),
        AutofitMode::NoAutofit | AutofitMode::ShapeAutofit => (100_000, 0),
    };

    let mut trial = shape_and_wrap_paragraphs(
        slide_number,
        paragraphs,
        &resolved_paras,
        col_w,
        body_props.wrap,
        body_props.vert,
        (applied_scale_100k as f64) / 100_000.0,
        (ln_spc_red_100k as f64) / 100_000.0,
        fonts,
    );

    if let AutofitMode::Normal {
        font_scale_100k: 100_000,
        ..
    } = body_props.autofit
    {
        let total_h = measure_columns_max_height(&trial, num_cols, inner_h);
        if total_h > inner_h * 1.02 {
            let mut lo = 0.45f64;
            let mut hi = 1.0f64;
            let mut best_scale = 0.45f64;
            let mut best_trial = None;
            for _ in 0..6 {
                let mid = 0.5 * (lo + hi);
                let cand = shape_and_wrap_paragraphs(
                    slide_number,
                    paragraphs,
                    &resolved_paras,
                    col_w,
                    body_props.wrap,
                    body_props.vert,
                    mid,
                    0.10,
                    fonts,
                );
                let h = measure_columns_max_height(&cand, num_cols, inner_h);
                if h <= inner_h * 1.01 {
                    best_scale = mid;
                    best_trial = Some(cand);
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            applied_scale_100k = (best_scale * 100_000.0).round() as i32;
            trial = match best_trial {
                Some(bt) => bt,
                None => shape_and_wrap_paragraphs(
                    slide_number,
                    paragraphs,
                    &resolved_paras,
                    col_w,
                    body_props.wrap,
                    body_props.vert,
                    best_scale,
                    0.15,
                    fonts,
                ),
            };
        }
    }

    emit_positioned_layout(
        &trial,
        ins_l,
        ins_t,
        inner_w,
        inner_h,
        col_w,
        col_gap,
        num_cols,
        body_props,
        body_affine_emu,
        applied_scale_100k,
        fonts,
        arena,
        glyph_cse,
        stats,
    )
}

fn compute_vertical_frame_transform(
    w: f64,
    h: f64,
    vert: TextVerticalMode,
    extra_rot_deg: f64,
) -> (f64, f64, Affine2D) {
    let base = match vert {
        TextVerticalMode::Horz | TextVerticalMode::WordArtVert => (w, h, Affine2D::IDENTITY),
        TextVerticalMode::Vert90 | TextVerticalMode::EaVert => (
            h,
            w,
            Affine2D {
                m00: 0.0,
                m01: -1.0,
                m10: 1.0,
                m11: 0.0,
                tx: w,
                ty: 0.0,
            },
        ),
        TextVerticalMode::Vert270 => (
            h,
            w,
            Affine2D {
                m00: 0.0,
                m01: 1.0,
                m10: -1.0,
                m11: 0.0,
                tx: 0.0,
                ty: h,
            },
        ),
    };
    if extra_rot_deg.abs() < 1e-4 {
        return base;
    }
    let rad = extra_rot_deg * (PI / 180.0);
    let (s, c) = rad.sin_cos();
    let cx = w * 0.5;
    let cy = h * 0.5;
    let rot_m = Affine2D {
        m00: c,
        m01: -s,
        m10: s,
        m11: c,
        tx: cx - c * cx + s * cy,
        ty: cy - s * cx - c * cy,
    };
    (base.0, base.1, rot_m.compose(&base.2))
}

#[allow(clippy::too_many_arguments)]
fn shape_and_wrap_paragraphs(
    slide_number: u32,
    raw_paras: &[ParagraphModel],
    resolved: &[(ResolvedParaStyle, Vec<ResolvedRunStyle>)],
    col_w_emu: f64,
    wrap_enabled: bool,
    vert_mode: TextVerticalMode,
    font_scale: f64,
    ln_spc_reduction: f64,
    fonts: &mut FontRegistry,
) -> Vec<TrialParagraph> {
    let mut tracker = AutoNumberTracker::new();
    let mut out = Vec::with_capacity(raw_paras.len());

    for (p_idx, para) in raw_paras.iter().enumerate() {
        let (ref p_style, ref r_styles) = resolved[p_idx];
        let mut tokens: Vec<ShapedToken> = Vec::new();
        let mut has_visible = false;

        for (r_idx, run) in para.runs.iter().enumerate() {
            let rs = &r_styles[r_idx];
            if run.is_line_break {
                let base_sz = ((rs.font_size_hundredths_pt as f64) / 100.0)
                    * (EMU_PER_PT as f64)
                    * font_scale;
                let m = fonts.resolve_char(
                    ' ',
                    &rs.latin_font,
                    rs.ea_font.as_deref(),
                    rs.sym_font.as_deref(),
                    rs.bold,
                    rs.italic,
                );
                tokens.push(ShapedToken {
                    display_ch: '\n',
                    ligature_extra_text: None,
                    brk: BreakClassBits(BreakClassBits::HARD_BR),
                    metrics: m,
                    font_size_emu: base_sz,
                    advance_emu: 0.0,
                    baseline_shift_emu: 0.0,
                    mark_dx_emu: 0.0,
                    mark_dy_emu: 0.0,
                    run_idx: r_idx,
                    math_box: None,
                });
                continue;
            }

            if let Some(ref math_nodes) = run.math_ast {
                has_visible = true;
                let base_sz = ((rs.font_size_hundredths_pt as f64) / 100.0)
                    * (EMU_PER_PT as f64)
                    * font_scale;
                let m = fonts.resolve_char('x', "Caladea", None, None, rs.bold, true);
                let shaped_mb = shape_math_ast(
                    math_nodes,
                    base_sz.max(12_700.0),
                    rs.color,
                    font_scale,
                    fonts,
                );
                let adv = shaped_mb.width_emu;
                tokens.push(ShapedToken {
                    display_ch: '\u{FFFC}',
                    ligature_extra_text: None,
                    brk: BreakClassBits(0),
                    metrics: m,
                    font_size_emu: base_sz,
                    advance_emu: adv,
                    baseline_shift_emu: 0.0,
                    mark_dx_emu: 0.0,
                    mark_dy_emu: 0.0,
                    run_idx: r_idx,
                    math_box: Some(Box::new(shaped_mb)),
                });
                continue;
            }

            let dynamic_buf;
            let effective_text: &str = match run.field_type.as_deref() {
                Some(ft) => {
                    dynamic_buf = format_ooxml_field_value(
                        ft,
                        &run.text,
                        slide_number.max(1),
                        None,
                        None,
                        None,
                    );
                    &dynamic_buf
                }
                None => &run.text,
            };
            let is_arabic_run = has_arabic_joining_chars(effective_text);
            let is_indic_run = !is_arabic_run && has_indic_chars(effective_text);
            let shaped_chars: Vec<(char, Option<ArabicJoinForm>)> = if is_arabic_run {
                shape_arabic_contextual_chars(effective_text)
            } else if is_indic_run {
                shape_indic_syllables(effective_text)
                    .into_iter()
                    .map(|c| (c, None))
                    .collect()
            } else {
                effective_text.chars().map(|c| (c, None)).collect()
            };
            let run_tok_start = tokens.len();
            let tracking_emu_run =
                ((rs.char_spacing_hundredths_pt as f64) / 100.0) * (EMU_PER_PT as f64) * font_scale;
            let mut prev_fid_gid: Option<(Option<u16>, u16)> = None;
            let mut prev_base_fid_gid: Option<(Option<u16>, u16, f64)> = None;
            let mut prev_was_mark = false;
            for (raw_ch, arabic_form) in shaped_chars {
                if !raw_ch.is_whitespace() {
                    has_visible = true;
                }
                let raw_ch = map_legacy_symbol_char(raw_ch, &rs.latin_font);
                let (disp_ch, cap_scale) = match rs.caps {
                    CapsKind::All => (raw_ch.to_ascii_uppercase(), 1.0),
                    CapsKind::Small => {
                        if raw_ch.is_ascii_lowercase() {
                            (raw_ch.to_ascii_uppercase(), 0.78)
                        } else {
                            (raw_ch, 1.0)
                        }
                    }
                    CapsKind::None => (raw_ch, 1.0),
                };

                let base_pt = (rs.font_size_hundredths_pt as f64) / 100.0;
                let (sub_scale, baseline_shift) = if rs.baseline_100k != 0 {
                    let frac = (rs.baseline_100k as f64) / 100_000.0;
                    (0.66, -frac * base_pt * (EMU_PER_PT as f64) * font_scale)
                } else {
                    (1.0, 0.0)
                };

                let eff_sz_emu =
                    (base_pt * (EMU_PER_PT as f64) * font_scale * cap_scale * sub_scale)
                        .max(6_350.0);
                let tracking_emu = tracking_emu_run;

                let eff_disp_ch = if matches!(vert_mode, TextVerticalMode::EaVert) {
                    map_cjk_vertical_presentation_char(disp_ch).unwrap_or(disp_ch)
                } else {
                    disp_ch
                };
                let mut metrics = fonts.resolve_char(
                    eff_disp_ch,
                    &rs.latin_font,
                    rs.ea_font.as_deref(),
                    rs.sym_font.as_deref(),
                    rs.bold,
                    rs.italic,
                );
                if matches!(vert_mode, TextVerticalMode::EaVert) {
                    metrics = fonts.apply_vertical_gsub(metrics);
                }
                if let Some(form) = arabic_form {
                    metrics = fonts.apply_arabic_gsub(metrics, form);
                } else if is_indic_run {
                    metrics = fonts.apply_indic_gsub(metrics);
                }

                let is_mark = is_combining_mark(disp_ch);
                let mut mark_dx_emu = 0.0f64;
                let mut mark_dy_emu = 0.0f64;

                if is_mark {
                    if let Some((bfid, bgid, base_adv)) = prev_base_fid_gid {
                        if bfid == metrics.font_id && metrics.glyph_id != 0 {
                            let target_gid = if prev_was_mark {
                                prev_fid_gid.map(|(_, g)| g).unwrap_or(bgid)
                            } else {
                                bgid
                            };
                            if let Some((dx, dy)) = fonts.query_mark_offset_emu(
                                bfid,
                                target_gid,
                                metrics.glyph_id,
                                prev_was_mark,
                                eff_sz_emu,
                            ) {
                                mark_dx_emu = dx - base_adv;
                                mark_dy_emu = dy;
                            } else {
                                mark_dx_emu = -base_adv * 0.5;
                            }
                        } else {
                            mark_dx_emu = -base_adv * 0.5;
                        }
                    }
                    prev_fid_gid = Some((metrics.font_id, metrics.glyph_id));
                    prev_was_mark = true;
                } else {
                    if let Some((pfid, pgid)) = prev_fid_gid {
                        if !prev_was_mark && pfid == metrics.font_id && metrics.glyph_id != 0 {
                            let kern_n = fonts.kern_norm(pfid, pgid, metrics.glyph_id);
                            if kern_n.abs() > 1e-6 {
                                if let Some(last_tok) = tokens.last_mut() {
                                    last_tok.advance_emu =
                                        (last_tok.advance_emu + kern_n * eff_sz_emu).max(0.0);
                                }
                            }
                        }
                    }
                    prev_fid_gid = Some((metrics.font_id, metrics.glyph_id));
                    prev_was_mark = false;
                }

                let mut brk = classify_char_break(disp_ch);
                if vert_mode == TextVerticalMode::WordArtVert && !brk.has(BreakClassBits::HARD_BR) {
                    brk = BreakClassBits(BreakClassBits::CJK_SYLLABLE);
                }

                let adv = if brk.has(BreakClassBits::HARD_BR) || is_mark {
                    0.0
                } else if vert_mode == TextVerticalMode::WordArtVert {
                    eff_sz_emu
                } else {
                    (metrics.advance_norm * eff_sz_emu + tracking_emu).max(0.0)
                };
                if !is_mark {
                    prev_base_fid_gid = Some((metrics.font_id, metrics.glyph_id, adv));
                }

                tokens.push(ShapedToken {
                    display_ch: disp_ch,
                    ligature_extra_text: None,
                    brk,
                    metrics,
                    font_size_emu: eff_sz_emu,
                    advance_emu: adv,
                    baseline_shift_emu: baseline_shift,
                    mark_dx_emu,
                    mark_dy_emu,
                    run_idx: r_idx,
                    math_box: None,
                });
            }

            // Apply OpenType GSUB LookupType 5/6 contextual substitution & LookupType 4 ligatures
            // across contiguous same-font glyph slices in this run.
            if tokens.len() > run_tok_start {
                let mut seg_start = run_tok_start;
                while seg_start < tokens.len() {
                    let Some(fid) = tokens[seg_start].metrics.font_id else {
                        seg_start += 1;
                        continue;
                    };
                    if tokens[seg_start].metrics.glyph_id == 0 {
                        seg_start += 1;
                        continue;
                    }
                    let mut seg_end = seg_start + 1;
                    while seg_end < tokens.len()
                        && tokens[seg_end].metrics.font_id == Some(fid)
                        && tokens[seg_end].metrics.glyph_id != 0
                        && !tokens[seg_end].brk.has(BreakClassBits::HARD_BR)
                    {
                        seg_end += 1;
                    }
                    if seg_end > seg_start {
                        let mut gids: Vec<u16> = tokens[seg_start..seg_end]
                            .iter()
                            .map(|t| t.metrics.glyph_id)
                            .collect();
                        if fonts.apply_contextual_gsub(fid, &mut gids) > 0 {
                            for (offset, &new_gid) in gids.iter().enumerate() {
                                let tok = &mut tokens[seg_start + offset];
                                if new_gid != tok.metrics.glyph_id {
                                    tok.metrics =
                                        fonts.metrics_for_glyph_id(fid, new_gid, tok.metrics);
                                    if !is_combining_mark(tok.display_ch)
                                        && vert_mode != TextVerticalMode::WordArtVert
                                    {
                                        tok.advance_emu = (tok.metrics.advance_norm
                                            * tok.font_size_emu
                                            + tracking_emu_run)
                                            .max(0.0);
                                    }
                                }
                            }
                        }
                        // LookupType 4 ligature substitution (collapses multi-glyph sequences;
                        // disabled in WordArtVert where characters stack one-per-row).
                        let mut seg_len = seg_end - seg_start;
                        if vert_mode != TextVerticalMode::WordArtVert {
                            let mut k = 0usize;
                            while k + 1 < seg_len {
                                let rem_gids: Vec<u16> = tokens[seg_start + k..seg_start + seg_len]
                                    .iter()
                                    .map(|t| t.metrics.glyph_id)
                                    .collect();
                                if let Some((lig_gid, consumed)) =
                                    fonts.substitute_ligature_gsub(fid, &rem_gids)
                                {
                                    let drop_n = (consumed - 1).min(seg_len - k - 1);
                                    let mut extra = String::with_capacity(drop_n);
                                    for dropped in
                                        &tokens[seg_start + k + 1..seg_start + k + 1 + drop_n]
                                    {
                                        extra.push(dropped.display_ch);
                                        if let Some(ref nested) = dropped.ligature_extra_text {
                                            extra.push_str(nested);
                                        }
                                    }
                                    let tok = &mut tokens[seg_start + k];
                                    tok.metrics =
                                        fonts.metrics_for_glyph_id(fid, lig_gid, tok.metrics);
                                    tok.advance_emu = (tok.metrics.advance_norm
                                        * tok.font_size_emu
                                        + tracking_emu_run)
                                        .max(0.0);
                                    if !extra.is_empty() {
                                        tok.ligature_extra_text
                                            .get_or_insert_with(String::new)
                                            .push_str(&extra);
                                    }
                                    tokens.drain(seg_start + k + 1..seg_start + k + 1 + drop_n);
                                    seg_len -= drop_n;
                                }
                                k += 1;
                            }
                        }
                        seg_start += seg_len;
                    } else {
                        seg_start = seg_end;
                    }
                }
            }
        }

        let first_rs = &r_styles[0];
        let ref_font_sz_emu =
            ((first_rs.font_size_hundredths_pt as f64) / 100.0) * (EMU_PER_PT as f64) * font_scale;

        let b_sz_emu = match p_style.bullet_size {
            BulletSizeSpec::Percent100k(pct) => ref_font_sz_emu * ((pct as f64) / 100_000.0),
            BulletSizeSpec::PointsHundredths(pts) => {
                ((pts as f64) / 100.0) * (EMU_PER_PT as f64) * font_scale
            }
        }
        .max(6_350.0);

        let bullet_lead = if let BulletMode::Picture { ref rel_id } = p_style.bullet_mode {
            if has_visible && !rel_id.is_empty() {
                Some(BulletLead {
                    chars: Vec::new(),
                    pic_rel_id: Some(rel_id.clone()),
                    font_size_emu: b_sz_emu,
                    color: p_style.bullet_color.unwrap_or(first_rs.color),
                    font_family: first_rs.latin_font.clone(),
                    bold: first_rs.bold,
                    italic: false,
                    total_advance_emu: b_sz_emu * 0.85,
                })
            } else {
                None
            }
        } else {
            tracker
                .next_prefix(p_style.level, &p_style.bullet_mode, has_visible)
                .map(|b_str| {
                    let b_color = p_style.bullet_color.unwrap_or(first_rs.color);
                    let b_font = p_style
                        .bullet_font
                        .clone()
                        .unwrap_or_else(|| first_rs.latin_font.clone());
                    let mut chars = Vec::with_capacity(b_str.len());
                    let mut adv_sum = 0.0;
                    for bc in b_str.chars() {
                        let bm = fonts.resolve_char(
                            bc,
                            &b_font,
                            first_rs.ea_font.as_deref(),
                            Some(&b_font),
                            first_rs.bold,
                            false,
                        );
                        adv_sum += bm.advance_norm * b_sz_emu;
                        chars.push((bc, bm));
                    }
                    BulletLead {
                        chars,
                        pic_rel_id: None,
                        font_size_emu: b_sz_emu,
                        color: b_color,
                        font_family: b_font,
                        bold: first_rs.bold,
                        italic: false,
                        total_advance_emu: adv_sum,
                    }
                })
        };

        let lines = wrap_paragraph_tokens(
            tokens,
            p_style,
            r_styles,
            bullet_lead,
            col_w_emu,
            wrap_enabled,
            vert_mode,
            ref_font_sz_emu,
            ln_spc_reduction,
            fonts,
        );

        out.push(TrialParagraph {
            runs: r_styles.clone(),
            lines,
        });
    }

    out
}

#[allow(clippy::too_many_arguments)]
fn wrap_paragraph_tokens(
    tokens: Vec<ShapedToken>,
    p_style: &ResolvedParaStyle,
    r_styles: &[ResolvedRunStyle],
    mut bullet: Option<BulletLead>,
    col_w_emu: f64,
    wrap_enabled: bool,
    vert_mode: TextVerticalMode,
    ref_font_sz_emu: f64,
    ln_spc_reduction: f64,
    fonts: &mut FontRegistry,
) -> Vec<WrappedLine> {
    let first_rs = &r_styles[0];
    let mar_l = (p_style.mar_l.0 as f64).clamp(0.0, col_w_emu * 0.80);
    let mar_r = (p_style.mar_r.0 as f64).clamp(0.0, col_w_emu * 0.50);
    let raw_indent = p_style.indent.0 as f64;
    let first_bullet_x = (mar_l + raw_indent).max(0.0);

    let first_text_x = if let Some(ref b) = bullet {
        let min_after_bullet = first_bullet_x + b.total_advance_emu + b.font_size_emu * 0.35;
        if mar_l >= min_after_bullet {
            mar_l
        } else {
            min_after_bullet.min(col_w_emu * 0.85)
        }
    } else {
        (mar_l + raw_indent).clamp(0.0, col_w_emu * 0.85)
    };
    let cont_text_x = mar_l;

    let wrap_limit = if vert_mode == TextVerticalMode::WordArtVert {
        ref_font_sz_emu * 1.05
    } else if wrap_enabled {
        (col_w_emu - mar_r).max(ref_font_sz_emu * 1.2)
    } else {
        1.0e12
    };

    let spc_bef_emu = eval_spacing(p_style.space_before, ref_font_sz_emu);
    let spc_aft_emu = eval_spacing(p_style.space_after, ref_font_sz_emu);

    if tokens.is_empty() {
        let m = fonts.resolve_char(
            ' ',
            &first_rs.latin_font,
            first_rs.ea_font.as_deref(),
            first_rs.sym_font.as_deref(),
            first_rs.bold,
            first_rs.italic,
        );
        let asc = m.ascender_norm * ref_font_sz_emu;
        let desc = m.descender_norm * ref_font_sz_emu;
        let natural = (m.ascender_norm + m.descender_norm + m.line_gap_norm) * ref_font_sz_emu;
        let ln_adv = eval_line_advance(
            p_style.line_spacing,
            natural,
            ref_font_sz_emu,
            ln_spc_reduction,
        );
        return vec![WrappedLine {
            tokens: Vec::new(),
            x_start_emu: if p_style.rtl { mar_r } else { first_text_x },
            avail_w_emu: (col_w_emu - mar_r - first_text_x).max(0.0),
            content_w_emu: 0.0,
            ascent_emu: asc,
            descent_emu: desc,
            line_advance_emu: ln_adv,
            space_before_emu: spc_bef_emu,
            space_after_emu: spc_aft_emu,
            align: p_style.align,
            is_rtl: p_style.rtl,
            is_last_in_para: true,
            bullet,
            bullet_x_emu: first_bullet_x,
        }];
    }

    let mut raw_slices: Vec<(Vec<ShapedToken>, bool)> = Vec::new();
    let mut cur_line: Vec<ShapedToken> = Vec::new();
    let mut cur_x = first_text_x;
    let mut last_break_len: Option<usize> = None;

    for tok in tokens {
        if tok.brk.has(BreakClassBits::HARD_BR) {
            raw_slices.push((std::mem::take(&mut cur_line), false));
            cur_x = cont_text_x;
            last_break_len = None;
            continue;
        }

        if !cur_line.is_empty() {
            let prev_brk = cur_line[cur_line.len() - 1].brk;
            if can_break_between(prev_brk, tok.brk) {
                last_break_len = Some(cur_line.len());
            }
        }

        let eff_adv = if tok.brk.has(BreakClassBits::TAB) {
            let nxt = resolve_next_tab_x(cur_x, mar_l, p_style.def_tab_sz, &p_style.tab_stops);
            (nxt - cur_x).max(tok.font_size_emu * 0.25)
        } else {
            tok.advance_emu
        };

        let is_trailing_space = tok.brk.has(BreakClassBits::SPACE);
        if !is_trailing_space && !cur_line.is_empty() && cur_x + eff_adv > wrap_limit {
            if let Some(split_at) = last_break_len.take() {
                let mut remainder: Vec<ShapedToken> = cur_line.drain(split_at..).collect();
                while remainder
                    .first()
                    .is_some_and(|t| t.brk.has(BreakClassBits::SPACE))
                {
                    remainder.remove(0);
                }
                raw_slices.push((std::mem::take(&mut cur_line), false));
                cur_x = cont_text_x;
                for mut r_tok in remainder {
                    if !cur_line.is_empty() {
                        let pb = cur_line[cur_line.len() - 1].brk;
                        if can_break_between(pb, r_tok.brk) {
                            last_break_len = Some(cur_line.len());
                        }
                    }
                    if r_tok.brk.has(BreakClassBits::TAB) {
                        let nxt = resolve_next_tab_x(
                            cur_x,
                            mar_l,
                            p_style.def_tab_sz,
                            &p_style.tab_stops,
                        );
                        r_tok.advance_emu = (nxt - cur_x).max(r_tok.font_size_emu * 0.25);
                    }
                    cur_x += r_tok.advance_emu;
                    cur_line.push(r_tok);
                }
            } else {
                raw_slices.push((std::mem::take(&mut cur_line), false));
                cur_x = cont_text_x;
            }
            if tok.brk.has(BreakClassBits::SPACE) && cur_line.is_empty() {
                continue;
            }
        }

        let mut pushed = tok;
        pushed.advance_emu = eff_adv;
        cur_x += pushed.advance_emu;
        cur_line.push(pushed);
    }
    raw_slices.push((cur_line, true));

    let total_lines = raw_slices.len();
    let mut wrapped = Vec::with_capacity(total_lines);

    for (l_idx, (mut slice_toks, is_para_end)) in raw_slices.into_iter().enumerate() {
        let lead_indent = if l_idx == 0 {
            first_text_x
        } else {
            cont_text_x
        };
        let x_start = if p_style.rtl { mar_r } else { lead_indent };
        let avail_w = (col_w_emu - mar_r - lead_indent).max(0.0);

        let mut trimmed_len = slice_toks.len();
        while trimmed_len > 0 && slice_toks[trimmed_len - 1].brk.has(BreakClassBits::SPACE) {
            trimmed_len -= 1;
        }
        slice_toks.truncate(trimmed_len);

        if !slice_toks.is_empty()
            && (p_style.rtl || slice_toks.iter().any(|t| is_rtl_codepoint(t.display_ch)))
        {
            let chars: Vec<char> = slice_toks.iter().map(|t| t.display_ch).collect();
            let order = compute_visual_bidi_order(&chars, p_style.rtl);
            let mut old_opts: Vec<Option<ShapedToken>> = slice_toks.into_iter().map(Some).collect();
            let mut reordered = Vec::with_capacity(order.len());
            for (orig_idx, needs_mirror) in order {
                if let Some(mut tok) = old_opts[orig_idx].take() {
                    if needs_mirror {
                        let mir = mirror_rtl_bracket(tok.display_ch);
                        if mir != tok.display_ch {
                            tok.display_ch = mir;
                            let rs = &r_styles[tok.run_idx];
                            tok.metrics = fonts.resolve_char(
                                mir,
                                &rs.latin_font,
                                rs.ea_font.as_deref(),
                                rs.sym_font.as_deref(),
                                rs.bold,
                                rs.italic,
                            );
                        }
                    }
                    reordered.push(tok);
                }
            }
            slice_toks = reordered;
        }

        let mut content_w = 0.0f64;
        let mut max_sz = ref_font_sz_emu;
        let mut max_asc = ref_font_sz_emu * 0.85;
        let mut max_desc = ref_font_sz_emu * 0.25;
        let mut max_natural = ref_font_sz_emu * 1.15;

        if !slice_toks.is_empty() {
            max_sz = 0.0;
            max_asc = 0.0;
            max_desc = 0.0;
            max_natural = 0.0;
            let mut has_math = false;
            for t in &slice_toks {
                content_w += t.advance_emu;
                max_sz = max_sz.max(t.font_size_emu);
                let (a, d, g) = if let Some(ref mb) = t.math_box {
                    has_math = true;
                    (mb.ascent_emu, mb.descent_emu, t.font_size_emu * 0.10)
                } else {
                    (
                        t.metrics.ascender_norm * t.font_size_emu,
                        t.metrics.descender_norm * t.font_size_emu,
                        t.metrics.line_gap_norm * t.font_size_emu,
                    )
                };
                max_asc = max_asc.max(a);
                max_desc = max_desc.max(d);
                max_natural = max_natural.max(a + d + g);
            }
            if !has_math && max_sz > 177_800.0 {
                let ratio = max_natural / max_sz;
                if (1.14..=1.26).contains(&ratio) {
                    max_natural = max_sz * 1.20;
                    max_asc = max_sz * 0.995;
                    max_desc = max_sz * 0.205;
                }
            }
        }

        let ln_adv = eval_line_advance(
            p_style.line_spacing,
            max_natural,
            max_sz.max(6_350.0),
            ln_spc_reduction,
        );

        wrapped.push(WrappedLine {
            tokens: slice_toks,
            x_start_emu: x_start,
            avail_w_emu: avail_w,
            content_w_emu: content_w,
            ascent_emu: max_asc,
            descent_emu: max_desc,
            line_advance_emu: ln_adv,
            space_before_emu: if l_idx == 0 { spc_bef_emu } else { 0.0 },
            space_after_emu: if l_idx + 1 == total_lines {
                spc_aft_emu
            } else {
                0.0
            },
            align: p_style.align,
            is_rtl: p_style.rtl,
            is_last_in_para: is_para_end || (l_idx + 1 == total_lines),
            bullet: if l_idx == 0 { bullet.take() } else { None },
            bullet_x_emu: first_bullet_x,
        });
    }

    wrapped
}

#[inline]
fn eval_spacing(spec: TextSpacing, ref_font_sz_emu: f64) -> f64 {
    match spec {
        TextSpacing::Percent100k(pct) => (ref_font_sz_emu * ((pct as f64) / 100_000.0)).max(0.0),
        TextSpacing::PointsHundredths(pts) => {
            (((pts as f64) / 100.0) * (EMU_PER_PT as f64)).max(0.0)
        }
    }
}

#[inline]
fn eval_line_advance(
    spec: Option<TextSpacing>,
    natural_line_h: f64,
    max_font_sz_emu: f64,
    ln_spc_reduction: f64,
) -> f64 {
    let red_factor = (1.0 - ln_spc_reduction).clamp(0.55, 1.0);
    match spec {
        None => (natural_line_h * red_factor).max(max_font_sz_emu * 0.75),
        Some(TextSpacing::Percent100k(pct)) => {
            let base_h = natural_line_h;
            let mult = ((pct as f64) / 100_000.0) * red_factor;
            (base_h * mult).max(max_font_sz_emu * 0.70)
        }
        Some(TextSpacing::PointsHundredths(pts)) => {
            ((((pts as f64) / 100.0) * (EMU_PER_PT as f64)) * red_factor)
                .max(max_font_sz_emu * 0.65)
        }
    }
}

fn measure_columns_max_height(paras: &[TrialParagraph], num_cols: usize, target_col_h: f64) -> f64 {
    if num_cols <= 1 {
        let mut h = 0.0f64;
        let mut first = true;
        for p in paras {
            for ln in &p.lines {
                if !first {
                    h += ln.space_before_emu;
                }
                first = false;
                h += ln.line_advance_emu + ln.space_after_emu;
            }
        }
        return h;
    }

    let mut max_h = 0.0f64;
    let mut col_idx = 0usize;
    let mut cur_h = 0.0f64;
    let mut first_in_col = true;
    for p in paras {
        for ln in &p.lines {
            let bef = if first_in_col {
                0.0
            } else {
                ln.space_before_emu
            };
            if !first_in_col
                && col_idx + 1 < num_cols
                && cur_h + bef + ln.line_advance_emu > target_col_h
            {
                max_h = max_h.max(cur_h);
                col_idx += 1;
                cur_h = 0.0;
                first_in_col = true;
            }
            if !first_in_col {
                cur_h += ln.space_before_emu;
            }
            first_in_col = false;
            cur_h += ln.line_advance_emu + ln.space_after_emu;
        }
    }
    max_h.max(cur_h)
}

#[allow(clippy::too_many_arguments)]
fn emit_positioned_layout(
    paras: &[TrialParagraph],
    ins_l: f64,
    ins_t: f64,
    inner_w: f64,
    inner_h: f64,
    col_w: f64,
    col_gap: f64,
    num_cols: usize,
    body_props: TextBodyProps,
    body_affine_emu: Affine2D,
    applied_font_scale_100k: i32,
    fonts: &mut FontRegistry,
    arena: &mut PathArena,
    glyph_cse: &mut HashMap<GlyphCacheKey, ArenaPathRef>,
    stats: &mut LayoutCseStats,
) -> CompiledTextLayout {
    let mut col_lines: Vec<Vec<(usize, usize)>> = vec![Vec::new(); num_cols];
    let mut col_heights: Vec<f64> = vec![0.0; num_cols];
    let mut c_idx = 0usize;
    let mut max_line_width_emu = 0.0f64;

    for (p_idx, p) in paras.iter().enumerate() {
        for (l_idx, ln) in p.lines.iter().enumerate() {
            max_line_width_emu = max_line_width_emu.max(ln.x_start_emu + ln.content_w_emu);
            let is_first = col_lines[c_idx].is_empty();
            let bef = if is_first { 0.0 } else { ln.space_before_emu };
            if !is_first
                && c_idx + 1 < num_cols
                && col_heights[c_idx] + bef + ln.line_advance_emu > inner_h
            {
                c_idx += 1;
            }
            let first_now = col_lines[c_idx].is_empty();
            if !first_now {
                col_heights[c_idx] += ln.space_before_emu;
            }
            col_heights[c_idx] += ln.line_advance_emu + ln.space_after_emu;
            col_lines[c_idx].push((p_idx, l_idx));
        }
    }

    let mut glyphs = Vec::new();
    let mut quads = Vec::new();
    let mut pic_bullets = Vec::new();
    let mut svg_spans = Vec::new();
    let mut svg_math_paths = Vec::new();

    for col in 0..num_cols {
        if col_lines[col].is_empty() {
            continue;
        }
        let phys_col = if body_props.rtl_col && num_cols > 1 {
            num_cols - 1 - col
        } else {
            col
        };
        let col_x_base = ins_l + (phys_col as f64) * (col_w + col_gap);
        let used_h = col_heights[col];
        let ins_b_est = (body_props.b_ins.0 as f64).max(0.0);
        let box_h_est = inner_h + ins_t + ins_b_est;
        let (eff_ins_t, eff_inner_h) = resolve_vertical_insets_for_overflow(
            box_h_est,
            ins_t,
            ins_b_est,
            used_h,
            body_props.anchor,
        );
        let y_anchor_shift = (eff_ins_t - ins_t)
            + match body_props.anchor {
                TextAnchor::Top => 0.0,
                TextAnchor::Middle => (eff_inner_h - used_h) * 0.5,
                TextAnchor::Bottom => eff_inner_h - used_h,
            };

        let mut max_content_w = 0.0f64;
        if body_props.anchor_ctr && num_cols == 1 {
            for &(pi, li) in &col_lines[col] {
                max_content_w = max_content_w.max(paras[pi].lines[li].content_w_emu);
            }
        }
        let box_ctr_shift = if body_props.anchor_ctr && num_cols == 1 && max_content_w < inner_w {
            (inner_w - max_content_w) * 0.5
        } else {
            0.0
        };

        let mut cursor_y = ins_t + y_anchor_shift;

        for (item_i, &(pi, li)) in col_lines[col].iter().enumerate() {
            let p = &paras[pi];
            let ln = &p.lines[li];
            if item_i > 0 {
                cursor_y += ln.space_before_emu;
            }

            let slack = (ln.avail_w_emu - ln.content_w_emu).max(0.0);
            let space_count = ln
                .tokens
                .iter()
                .filter(|t| t.brk.has(BreakClassBits::SPACE))
                .count();

            let (align_dx, extra_per_space, extra_per_char) = match ln.align {
                TextAlign::Left => (0.0, 0.0, 0.0),
                TextAlign::Center => (slack * 0.5, 0.0, 0.0),
                TextAlign::Right => (slack, 0.0, 0.0),
                TextAlign::Justify => {
                    if !ln.is_last_in_para && space_count > 0 && slack > 0.0 {
                        (0.0, slack / (space_count as f64), 0.0)
                    } else if ln.is_rtl {
                        (slack, 0.0, 0.0)
                    } else {
                        (0.0, 0.0, 0.0)
                    }
                }
                TextAlign::Distributed => {
                    if ln.tokens.len() > 1 && slack > 0.0 {
                        (0.0, 0.0, slack / ((ln.tokens.len() - 1) as f64))
                    } else {
                        (slack * 0.5, 0.0, 0.0)
                    }
                }
            };

            let baseline_y =
                cursor_y + (ln.line_advance_emu - ln.descent_emu).max(ln.ascent_emu * 0.72);
            let text_start_x = col_x_base + box_ctr_shift + ln.x_start_emu + align_dx;

            if let Some(ref b_lead) = ln.bullet {
                let bx_start = if ln.is_rtl {
                    let right_anchor =
                        (text_start_x + ln.content_w_emu + b_lead.font_size_emu * 0.35)
                            .max(col_x_base + col_w - ln.bullet_x_emu - b_lead.total_advance_emu);
                    right_anchor.min(col_x_base + col_w - b_lead.total_advance_emu)
                } else if matches!(ln.align, TextAlign::Center | TextAlign::Right) {
                    (text_start_x - b_lead.total_advance_emu - b_lead.font_size_emu * 0.35)
                        .max(col_x_base)
                } else {
                    col_x_base + box_ctr_shift + ln.bullet_x_emu
                };

                if let Some(ref rel_id) = b_lead.pic_rel_id {
                    let pic_sz = b_lead.total_advance_emu.max(6_350.0);
                    let pic_y = baseline_y - pic_sz * 0.85;
                    let (p0x, p0y) = body_affine_emu.apply(bx_start, pic_y);
                    let (p1x, p1y) = body_affine_emu.apply(bx_start + pic_sz, pic_y + pic_sz);
                    pic_bullets.push(PictureBulletQuad {
                        rel_id: rel_id.clone(),
                        x_emu: p0x.min(p1x),
                        y_emu: p0y.min(p1y),
                        w_emu: (p1x - p0x).abs().max(6_350.0),
                        h_emu: (p1y - p0y).abs().max(6_350.0),
                    });
                } else {
                    let mut bx = bx_start;
                    let mut b_text = String::new();
                    for &(bch, ref bm) in &b_lead.chars {
                        b_text.push(bch);
                        emit_single_glyph(
                            bch,
                            bm,
                            bx,
                            baseline_y,
                            b_lead.font_size_emu,
                            b_lead.color,
                            FillStyle::solid_opaque(b_lead.color),
                            None,
                            &body_affine_emu,
                            fonts,
                            arena,
                            glyph_cse,
                            stats,
                            &mut glyphs,
                        );
                        bx += bm.advance_norm * b_lead.font_size_emu;
                    }
                    if !b_text.is_empty() {
                        let (sx, sy) = body_affine_emu.apply(bx_start, baseline_y);
                        svg_spans.push(SvgTextSpan {
                            text: b_text,
                            x_emu: sx,
                            y_emu: sy,
                            font_family: b_lead.font_family.clone(),
                            font_size_emu: b_lead.font_size_emu,
                            bold: b_lead.bold,
                            italic: b_lead.italic,
                            color: b_lead.color,
                            hyperlink_url: None,
                            rotate_deg: svg_rot_deg(body_props),
                        });
                    }
                }
            }

            let mut pen_x = text_start_x;
            let mut active_span_run: Option<usize> = None;
            let mut active_span_x = pen_x;
            let mut active_span_y = baseline_y;
            let mut active_span_text = String::new();

            for (ti, tok) in ln.tokens.iter().enumerate() {
                let rs = &p.runs[tok.run_idx];
                let tok_adv = tok.advance_emu
                    + if tok.brk.has(BreakClassBits::SPACE) {
                        extra_per_space
                    } else {
                        0.0
                    }
                    + if ti + 1 < ln.tokens.len() {
                        extra_per_char
                    } else {
                        0.0
                    };
                let glyph_y = baseline_y + tok.baseline_shift_emu;

                if let Some(ref mb) = tok.math_box {
                    if let Some(prev_ri) = active_span_run.take() {
                        flush_svg_span(
                            &mut svg_spans,
                            &p.runs[prev_ri],
                            &mut active_span_text,
                            active_span_x,
                            active_span_y,
                            &body_affine_emu,
                            body_props,
                        );
                    }
                    emit_math_box_into_layout(
                        mb,
                        pen_x,
                        glyph_y,
                        &body_affine_emu,
                        body_props,
                        fonts,
                        arena,
                        glyph_cse,
                        stats,
                        &mut glyphs,
                        &mut quads,
                        &mut svg_spans,
                        &mut svg_math_paths,
                    );
                    pen_x += tok_adv;
                    continue;
                }

                if let Some(hl_color) = rs.highlight {
                    let top_y = baseline_y - tok.metrics.ascender_norm * tok.font_size_emu;
                    let h = (tok.metrics.ascender_norm + tok.metrics.descender_norm)
                        * tok.font_size_emu;
                    push_transformed_quad(
                        &mut quads,
                        &body_affine_emu,
                        pen_x,
                        top_y,
                        tok_adv.max(1.0),
                        h,
                        hl_color,
                        DecorationKind::Highlight,
                    );
                }

                if rs.underline != UnderlineKind::None {
                    let u_y = glyph_y + tok.metrics.underline_pos_norm * tok.font_size_emu;
                    let u_h = (tok.metrics.underline_thick_norm * tok.font_size_emu).max(9_525.0)
                        * if rs.underline == UnderlineKind::Heavy {
                            1.8
                        } else {
                            1.0
                        };
                    push_transformed_quad(
                        &mut quads,
                        &body_affine_emu,
                        pen_x,
                        u_y,
                        tok_adv.max(1.0),
                        u_h,
                        rs.color,
                        DecorationKind::Underline(rs.underline),
                    );
                    if rs.underline == UnderlineKind::Double {
                        push_transformed_quad(
                            &mut quads,
                            &body_affine_emu,
                            pen_x,
                            u_y + u_h * 2.1,
                            tok_adv.max(1.0),
                            u_h,
                            rs.color,
                            DecorationKind::Underline(UnderlineKind::Single),
                        );
                    }
                }

                if rs.strike != StrikeKind::None {
                    let s_y = glyph_y + tok.metrics.strike_pos_norm * tok.font_size_emu;
                    let s_h = (tok.metrics.strike_thick_norm * tok.font_size_emu).max(9_525.0);
                    push_transformed_quad(
                        &mut quads,
                        &body_affine_emu,
                        pen_x,
                        s_y,
                        tok_adv.max(1.0),
                        s_h,
                        rs.color,
                        DecorationKind::Strikethrough,
                    );
                    if rs.strike == StrikeKind::Double {
                        push_transformed_quad(
                            &mut quads,
                            &body_affine_emu,
                            pen_x,
                            s_y - s_h * 2.1,
                            tok_adv.max(1.0),
                            s_h,
                            rs.color,
                            DecorationKind::Strikethrough,
                        );
                    }
                }

                if !tok.display_ch.is_whitespace() {
                    emit_single_glyph(
                        tok.display_ch,
                        &tok.metrics,
                        pen_x + tok.mark_dx_emu,
                        glyph_y - tok.mark_dy_emu,
                        tok.font_size_emu,
                        rs.color,
                        rs.fill.clone(),
                        rs.stroke,
                        &body_affine_emu,
                        fonts,
                        arena,
                        glyph_cse,
                        stats,
                        &mut glyphs,
                    );
                }

                if active_span_run != Some(tok.run_idx) {
                    if let Some(prev_ri) = active_span_run {
                        flush_svg_span(
                            &mut svg_spans,
                            &p.runs[prev_ri],
                            &mut active_span_text,
                            active_span_x,
                            active_span_y,
                            &body_affine_emu,
                            body_props,
                        );
                    }
                    active_span_run = Some(tok.run_idx);
                    active_span_x = pen_x;
                    active_span_y = glyph_y;
                }
                active_span_text.push(if tok.brk.has(BreakClassBits::TAB) {
                    ' '
                } else {
                    tok.display_ch
                });
                if let Some(ref extra) = tok.ligature_extra_text {
                    active_span_text.push_str(extra);
                }

                pen_x += tok_adv;
            }

            if let Some(last_ri) = active_span_run {
                flush_svg_span(
                    &mut svg_spans,
                    &p.runs[last_ri],
                    &mut active_span_text,
                    active_span_x,
                    active_span_y,
                    &body_affine_emu,
                    body_props,
                );
            }

            cursor_y += ln.line_advance_emu + ln.space_after_emu;
        }
    }

    let eff_warp_spec = if body_props.warp_spec.is_active() {
        body_props.warp_spec
    } else if body_props.warp != TextWarpKind::None {
        let fallback_prst = match body_props.warp {
            TextWarpKind::None => pptx5_geom::TextWarpPreset::TextNoShape,
            TextWarpKind::Plain => pptx5_geom::TextWarpPreset::TextPlain,
            TextWarpKind::ArchUp => pptx5_geom::TextWarpPreset::TextArchUp,
            TextWarpKind::ArchDown => pptx5_geom::TextWarpPreset::TextArchDown,
            TextWarpKind::Circle => pptx5_geom::TextWarpPreset::TextCircle,
            TextWarpKind::Wave => pptx5_geom::TextWarpPreset::TextWave1,
            TextWarpKind::Inflate => pptx5_geom::TextWarpPreset::TextInflate,
            TextWarpKind::Deflate => pptx5_geom::TextWarpPreset::TextDeflate,
            TextWarpKind::SlantUp => pptx5_geom::TextWarpPreset::TextSlantUp,
            TextWarpKind::SlantDown => pptx5_geom::TextWarpPreset::TextSlantDown,
            TextWarpKind::Triangle => pptx5_geom::TextWarpPreset::TextTriangle,
            TextWarpKind::Chevron => pptx5_geom::TextWarpPreset::TextChevron,
            TextWarpKind::FadeRight => pptx5_geom::TextWarpPreset::TextFadeRight,
            TextWarpKind::FadeLeft => pptx5_geom::TextWarpPreset::TextFadeLeft,
            TextWarpKind::CascadeUp => pptx5_geom::TextWarpPreset::TextCascadeUp,
            TextWarpKind::CascadeDown => pptx5_geom::TextWarpPreset::TextCascadeDown,
        };
        pptx5_geom::TextWarpSpec::from_preset(fallback_prst)
    } else {
        pptx5_geom::TextWarpSpec::NONE
    };
    if eff_warp_spec.is_active() {
        warp_positioned_glyphs_in_arena(
            &mut glyphs,
            arena,
            eff_warp_spec,
            body_props.autofit,
            &body_affine_emu,
            ins_l + inner_w + ins_l,
            ins_t + inner_h + ins_t,
        );
    }

    let content_height_emu = col_heights.iter().copied().fold(0.0f64, f64::max);
    CompiledTextLayout {
        glyphs,
        quads,
        pic_bullets,
        svg_spans,
        svg_math_paths,
        body_affine_emu,
        applied_font_scale_100k,
        content_height_emu,
        max_line_width_emu,
    }
}

fn map_legacy_symbol_char(ch: char, latin_font: &str) -> char {
    if !latin_font.trim().eq_ignore_ascii_case("symbol") {
        return ch;
    }
    match ch {
        'a' => '\u{03B1}',
        'b' => '\u{03B2}',
        'g' => '\u{03B3}',
        'd' => '\u{03B4}',
        'e' => '\u{03B5}',
        'z' => '\u{03B6}',
        'h' => '\u{03B7}',
        'q' => '\u{03B8}',
        'i' => '\u{03B9}',
        'k' => '\u{03BA}',
        'l' => '\u{03BB}',
        'm' => '\u{03BC}',
        'n' => '\u{03BD}',
        'x' => '\u{03BE}',
        'o' => '\u{03BF}',
        'p' => '\u{03C0}',
        'r' => '\u{03C1}',
        's' => '\u{03C3}',
        't' => '\u{03C4}',
        'u' => '\u{03C5}',
        'f' => '\u{03C6}',
        'c' => '\u{03C7}',
        'y' => '\u{03C8}',
        'w' => '\u{03C9}',
        'A' => '\u{0391}',
        'B' => '\u{0392}',
        'G' => '\u{0393}',
        'D' => '\u{0394}',
        'P' => '\u{03A0}',
        'S' => '\u{03A3}',
        'W' => '\u{03A9}',
        other => other,
    }
}

fn svg_rot_deg(bp: TextBodyProps) -> f64 {
    let v_deg = match bp.vert {
        TextVerticalMode::Horz | TextVerticalMode::WordArtVert => 0.0,
        TextVerticalMode::Vert90 | TextVerticalMode::EaVert => 90.0,
        TextVerticalMode::Vert270 => -90.0,
    };
    v_deg + bp.rot.to_degrees()
}

fn flush_svg_span(
    out: &mut Vec<SvgTextSpan>,
    rs: &ResolvedRunStyle,
    buf: &mut String,
    x_emu: f64,
    y_emu: f64,
    body_affine: &Affine2D,
    bp: TextBodyProps,
) {
    if buf.is_empty() {
        return;
    }
    let text = std::mem::take(buf);
    let (sx, sy) = body_affine.apply(x_emu, y_emu);
    let sz_emu = ((rs.font_size_hundredths_pt as f64) / 100.0) * (EMU_PER_PT as f64);
    out.push(SvgTextSpan {
        text,
        x_emu: sx,
        y_emu: sy,
        font_family: rs.latin_font.clone(),
        font_size_emu: sz_emu,
        bold: rs.bold,
        italic: rs.italic,
        color: rs.color,
        hyperlink_url: rs.hyperlink_url.clone(),
        rotate_deg: svg_rot_deg(bp),
    });
}

#[allow(clippy::too_many_arguments)]
fn push_transformed_quad(
    out: &mut Vec<TextDecorationQuad>,
    body_affine: &Affine2D,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    color: RgbColor,
    kind: DecorationKind,
) {
    let (p0x, p0y) = body_affine.apply(x, y);
    let (p1x, p1y) = body_affine.apply(x + w, y + h);
    let min_x = p0x.min(p1x);
    let min_y = p0y.min(p1y);
    let qw = (p1x - p0x).abs().max(9_525.0);
    let qh = (p1y - p0y).abs().max(9_525.0);
    out.push(TextDecorationQuad {
        x_emu: min_x,
        y_emu: min_y,
        w_emu: qw,
        h_emu: qh,
        color,
        kind,
    });
}

#[allow(clippy::too_many_arguments)]
fn emit_single_glyph(
    ch: char,
    metrics: &ResolvedGlyphMetrics,
    pen_x: f64,
    baseline_y: f64,
    font_size_emu: f64,
    color: RgbColor,
    fill: FillStyle,
    stroke: Option<StrokeStyle>,
    body_affine: &Affine2D,
    fonts: &FontRegistry,
    arena: &mut PathArena,
    glyph_cse: &mut HashMap<GlyphCacheKey, ArenaPathRef>,
    stats: &mut LayoutCseStats,
    out: &mut Vec<PositionedGlyph>,
) {
    let pref = if let Some(&cached) = glyph_cse.get(&metrics.cache_key) {
        stats.glyph_cache_hits += 1;
        cached
    } else {
        stats.glyph_compiles += 1;
        let compiled = fonts.compile_glyph_into_arena(metrics, ch, arena);
        glyph_cse.insert(metrics.cache_key, compiled);
        compiled
    };
    if pref.sub_len == 0 {
        return;
    }

    let shear = if metrics.synthetic_italic { -0.21 } else { 0.0 };
    let glyph_to_frame = Affine2D {
        m00: font_size_emu,
        m01: shear * font_size_emu,
        m10: 0.0,
        m11: font_size_emu,
        tx: pen_x,
        ty: baseline_y,
    };
    let local_affine_emu = body_affine.compose(&glyph_to_frame);
    let faux_bold_stroke_emu = if metrics.synthetic_bold {
        font_size_emu * 0.035
    } else {
        0.0
    };

    stats.total_positioned_glyphs += 1;
    out.push(PositionedGlyph {
        path_ref: pref,
        local_affine_emu,
        color,
        fill,
        stroke,
        faux_bold_stroke_emu,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use pptx5_model::{
        BulletMode, ParaPropMask, PropMask, RawShapeStyle, RunPropMask, RunStylePatch, ShapeFlags,
        TextLevelStyle, TextRunModel,
    };

    fn dummy_shape(paragraphs: Vec<ParagraphModel>) -> RawShapeStyle {
        RawShapeStyle {
            id: 2,
            name: "TextBox".to_string(),
            prop_mask: PropMask(PropMask::TEXT),
            flags: ShapeFlags::default(),
            placeholder: None,
            xfrm: None,
            geom: None,
            fill: None,
            stroke: None,
            shadow: None,
            extra_effects: pptx5_model::ExtraShapeEffects::default(),
            style_font_color: None,
            style_font_family: None,
            body_props: Some(TextBodyProps::default()),
            lst_style: None,
            paragraphs,
        }
    }

    #[test]
    fn sfnt_registry_resolves_latin_and_hangul_with_glyph_cse() {
        let mut reg = FontRegistry::new();
        let mut arena = PathArena::with_capacity(64, 256);
        let mut cse = HashMap::new();
        let mut stats = LayoutCseStats::default();

        let r_patch = RunStylePatch {
            font_size_hundredths_pt: 2400,
            mask: RunPropMask(RunPropMask::FONT_SIZE),
            ..Default::default()
        };

        let p_style = TextLevelStyle {
            bullet_mode: Some(BulletMode::AutoNum {
                scheme: "arabicPeriod".to_string(),
                start_at: 1,
            }),
            p_mask: ParaPropMask(ParaPropMask::BULLET_MODE),
            ..Default::default()
        };

        let para = ParagraphModel {
            level: 0,
            p_style,
            end_rpr: None,
            runs: vec![TextRunModel {
                text: "AAAA 한글 테스트 가가가".to_string(),
                is_line_break: false,
                field_type: None,
                style: r_patch,
                math_ast: None,
            }],
        };

        let shape = dummy_shape(vec![para]);
        let cascade = TextStyleCascade {
            default_text_style: None,
            master_tx_styles: None,
            master_placeholder: None,
            layout_placeholder: None,
            slide_shape: &shape,
            slide_rels: None,
            theme_minor_font: "Calibri",
            theme_major_font: "Calibri Light",
        };

        let layout = compile_shape_text_layout(
            1,
            (Emu(3_600_000), Emu(1_800_000)),
            TextBodyProps::default(),
            &shape.paragraphs,
            &cascade,
            &mut reg,
            &mut arena,
            &mut cse,
            &mut stats,
        );

        assert!(!layout.glyphs.is_empty());
        assert!(
            stats.glyph_cache_hits >= 5,
            "repeated 'A' and '가' glyphs must hit Glyph Outline CSE cache"
        );
        assert_eq!(layout.svg_spans[0].text, "1.");
    }

    #[test]
    fn xss_hyperlink_sanitizer_blocks_dangerous_schemes() {
        assert_eq!(sanitize_hyperlink_url("javascript:alert(1)"), None);
        assert_eq!(sanitize_hyperlink_url("data:text/html,<h1>x</h1>"), None);
        assert_eq!(
            sanitize_hyperlink_url("https://example.org/spec"),
            Some("https://example.org/spec".to_string())
        );
    }
}
