//! Phase 5 2D TeX-Box Office MathML (`m:oMath`) Typesetter:
//! Fractions (`m:f`), Radicals (`m:rad`), Scripts (`m:sSup`, `m:sSub`, `m:sSubSup`, `m:sPre`),
//! N-ary Operators (`m:nary`), Stretchy Vector Delimiters (`m:d`), Matrices (`m:m`),
//! Equation Arrays (`m:eqArr`), Accents/Overbars (`m:acc`, `m:bar`), and Limits (`m:limLow`, `m:limUpp`).

use crate::{
    DecorationKind, FontRegistry, GlyphCacheKey, LayoutCseStats, PositionedGlyph,
    ResolvedGlyphMetrics, SvgTextSpan, TextDecorationQuad,
};
use pptx5_geom::{ArenaPathRef, PathArena, SubpathFlags};
use pptx5_model::{
    Affine2D, ArrowEndKind, DashPreset, Emu, FillStyle, MathNode, RgbColor, StrokeStyle,
    TextBodyProps, UnderlineKind, EMU_PER_PT,
};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct SvgMathPath {
    pub cmds: Vec<(char, [f64; 6])>,
    pub stroke_width_emu: f64,
    pub color: RgbColor,
}

#[derive(Debug, Clone)]
enum MathDrawOp {
    Glyph {
        ch: char,
        metrics: ResolvedGlyphMetrics,
        x_emu: f64,
        baseline_y_emu: f64,
        font_size_emu: f64,
        font_family: String,
        bold: bool,
        italic: bool,
        color: RgbColor,
    },
    Bar {
        x_emu: f64,
        y_emu: f64,
        w_emu: f64,
        h_emu: f64,
        color: RgbColor,
    },
    VectorStroke {
        cmds: Vec<(char, [f64; 6])>,
        stroke_width_emu: f64,
        color: RgbColor,
    },
}

#[derive(Debug, Clone, Default)]
pub struct ShapedMathBox {
    pub width_emu: f64,
    pub ascent_emu: f64,
    pub descent_emu: f64,
    ops: Vec<MathDrawOp>,
}

impl ShapedMathBox {
    fn translate(&mut self, dx: f64, dy: f64) {
        for op in &mut self.ops {
            match op {
                MathDrawOp::Glyph {
                    ref mut x_emu,
                    ref mut baseline_y_emu,
                    ..
                } => {
                    *x_emu += dx;
                    *baseline_y_emu += dy;
                }
                MathDrawOp::Bar {
                    ref mut x_emu,
                    ref mut y_emu,
                    ..
                } => {
                    *x_emu += dx;
                    *y_emu += dy;
                }
                MathDrawOp::VectorStroke { ref mut cmds, .. } => {
                    for &mut (op_ch, ref mut coords) in cmds {
                        match op_ch {
                            'M' | 'L' => {
                                coords[0] += dx;
                                coords[1] += dy;
                            }
                            'C' => {
                                coords[0] += dx;
                                coords[1] += dy;
                                coords[2] += dx;
                                coords[3] += dy;
                                coords[4] += dx;
                                coords[5] += dy;
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    fn merge_at(&mut self, mut child: ShapedMathBox, dx: f64, dy: f64) {
        child.translate(dx, dy);
        self.ops.extend(child.ops);
    }
}

#[inline]
fn is_auto_italic_math_var(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ('\u{03B1}'..='\u{03C9}').contains(&ch)
}

#[inline]
fn is_binary_or_rel_math_op(ch: char) -> bool {
    matches!(
        ch,
        '=' | '+'
            | '-'
            | '\u{2212}'
            | '\u{00B1}'
            | '\u{2213}'
            | '\u{00D7}'
            | '\u{00F7}'
            | '\u{2264}'
            | '\u{2265}'
            | '\u{2260}'
            | '\u{2248}'
            | '\u{2261}'
            | '<'
            | '>'
            | '\u{2192}'
            | '\u{21D2}'
    )
}

pub fn shape_math_ast(
    nodes: &[MathNode],
    root_font_size_emu: f64,
    base_color: RgbColor,
    font_scale: f64,
    fonts: &mut FontRegistry,
) -> ShapedMathBox {
    layout_math_seq(
        nodes,
        root_font_size_emu,
        root_font_size_emu,
        base_color,
        font_scale,
        0,
        fonts,
    )
}

fn layout_math_seq(
    nodes: &[MathNode],
    sz_emu: f64,
    root_sz_emu: f64,
    default_color: RgbColor,
    font_scale: f64,
    depth: u8,
    fonts: &mut FontRegistry,
) -> ShapedMathBox {
    let mut out = ShapedMathBox {
        width_emu: 0.0,
        ascent_emu: sz_emu * 0.72,
        descent_emu: sz_emu * 0.22,
        ops: Vec::new(),
    };
    let mut cursor_x = 0.0f64;
    let mut prev_was_op_or_start = true;

    for node in nodes {
        let sub_box = layout_single_node(
            node,
            sz_emu,
            root_sz_emu,
            default_color,
            font_scale,
            depth,
            &mut prev_was_op_or_start,
            fonts,
        );
        out.ascent_emu = out.ascent_emu.max(sub_box.ascent_emu);
        out.descent_emu = out.descent_emu.max(sub_box.descent_emu);
        let w = sub_box.width_emu;
        out.merge_at(sub_box, cursor_x, 0.0);
        cursor_x += w;
    }

    out.width_emu = cursor_x;
    out
}

#[allow(clippy::too_many_arguments)]
fn layout_single_node(
    node: &MathNode,
    sz_emu: f64,
    root_sz_emu: f64,
    default_color: RgbColor,
    font_scale: f64,
    depth: u8,
    prev_was_op_or_start: &mut bool,
    fonts: &mut FontRegistry,
) -> ShapedMathBox {
    let math_font = "Caladea";
    match node {
        MathNode::Run {
            text,
            plain_upright,
            bold,
            color,
            size_hundredths_pt,
        } => {
            let eff_color = color.unwrap_or(default_color);
            let run_sz = match size_hundredths_pt {
                Some(pts100) => {
                    let ratio = sz_emu / root_sz_emu.max(1.0);
                    ((*pts100 as f64) / 100.0) * (EMU_PER_PT as f64) * font_scale * ratio
                }
                None => sz_emu,
            }
            .max(6_350.0);

            let mut bx = ShapedMathBox {
                width_emu: 0.0,
                ascent_emu: run_sz * 0.74,
                descent_emu: run_sz * 0.22,
                ops: Vec::new(),
            };
            let mut x = 0.0f64;

            for raw_ch in text.chars() {
                if raw_ch == ' ' {
                    x += run_sz * 0.25;
                    continue;
                }
                let ch = if raw_ch == '-' { '\u{2212}' } else { raw_ch };
                let is_op = is_binary_or_rel_math_op(ch);
                let is_unary_pm =
                    matches!(ch, '\u{2212}' | '+' | '\u{00B1}') && *prev_was_op_or_start;

                if is_op && !is_unary_pm && (x > 0.0 || !*prev_was_op_or_start) {
                    x += run_sz * 0.18;
                }

                let italic = !*plain_upright && is_auto_italic_math_var(ch);
                let sym_hint = if !ch.is_ascii() {
                    Some("DejaVu Math TeX Gyre")
                } else {
                    None
                };
                let m = fonts.resolve_char(ch, math_font, None, sym_hint, *bold, italic);
                let adv = (m.advance_norm * run_sz).max(run_sz * 0.18);
                bx.ascent_emu = bx.ascent_emu.max(m.ascender_norm * run_sz * 0.90);
                bx.descent_emu = bx.descent_emu.max(m.descender_norm * run_sz * 0.90);

                bx.ops.push(MathDrawOp::Glyph {
                    ch,
                    metrics: m,
                    x_emu: x,
                    baseline_y_emu: 0.0,
                    font_size_emu: run_sz,
                    font_family: math_font.to_string(),
                    bold: *bold,
                    italic,
                    color: eff_color,
                });
                x += adv + if italic { run_sz * 0.03 } else { 0.0 };

                if is_op {
                    x += if is_unary_pm {
                        run_sz * 0.05
                    } else {
                        run_sz * 0.18
                    };
                    *prev_was_op_or_start = true;
                } else {
                    *prev_was_op_or_start = matches!(ch, '(' | '[' | '{' | ',');
                }
            }
            bx.width_emu = x;
            bx
        }
        MathNode::Fraction { num, den, no_bar } => {
            *prev_was_op_or_start = false;
            let child_sz = if depth == 0 {
                sz_emu * 0.94
            } else {
                (sz_emu * 0.78).max(root_sz_emu * 0.50)
            };
            let num_box = layout_math_seq(
                num,
                child_sz,
                root_sz_emu,
                default_color,
                font_scale,
                depth.saturating_add(1),
                fonts,
            );
            let den_box = layout_math_seq(
                den,
                child_sz,
                root_sz_emu,
                default_color,
                font_scale,
                depth.saturating_add(1),
                fonts,
            );

            let axis_h = 0.26 * sz_emu;
            let rule_t = (0.055 * sz_emu).max(9_525.0);
            let pad_x = 0.12 * sz_emu;
            let gap_v = 0.15 * sz_emu;
            let inner_w = num_box.width_emu.max(den_box.width_emu);
            let total_w = inner_w + pad_x * 2.4;

            let y_num = -axis_h - rule_t * 0.5 - gap_v - num_box.descent_emu;
            let y_den = -axis_h + rule_t * 0.5 + gap_v + den_box.ascent_emu;
            let ascent = (-y_num + num_box.ascent_emu).max(axis_h + rule_t);
            let descent = (y_den + den_box.descent_emu).max(0.10 * sz_emu);

            let mut out = ShapedMathBox {
                width_emu: total_w,
                ascent_emu: ascent,
                descent_emu: descent,
                ops: Vec::new(),
            };
            let num_dx = (total_w - num_box.width_emu) * 0.5;
            let den_dx = (total_w - den_box.width_emu) * 0.5;
            out.merge_at(num_box, num_dx, y_num);
            out.merge_at(den_box, den_dx, y_den);

            if !*no_bar {
                let bar_margin = 0.04 * sz_emu;
                out.ops.push(MathDrawOp::Bar {
                    x_emu: bar_margin,
                    y_emu: -axis_h - rule_t * 0.5,
                    w_emu: (total_w - bar_margin * 2.0).max(rule_t),
                    h_emu: rule_t,
                    color: default_color,
                });
            }
            out
        }
        MathNode::Radical { degree, radicand } => {
            *prev_was_op_or_start = false;
            let rad_box = layout_math_seq(
                radicand,
                sz_emu,
                root_sz_emu,
                default_color,
                font_scale,
                depth,
                fonts,
            );
            let rule_t = (0.052 * sz_emu).max(9_525.0);
            let top_gap = 0.13 * sz_emu;
            let pad_r = 0.10 * sz_emu;
            let y_top = -(rad_box.ascent_emu + top_gap + rule_t * 0.5);
            let y_bot = rad_box.descent_emu + 0.05 * sz_emu;
            let span_h = y_bot - y_top;
            let surd_w = (0.58 * sz_emu).max(span_h * 0.34);

            let mut deg_lead_x = 0.0;
            let mut out = ShapedMathBox {
                width_emu: 0.0,
                ascent_emu: (-y_top + rule_t),
                descent_emu: y_bot.max(rad_box.descent_emu),
                ops: Vec::new(),
            };

            if let Some(ref deg_nodes) = degree {
                let deg_sz = (sz_emu * 0.56).max(root_sz_emu * 0.45);
                let deg_box = layout_math_seq(
                    deg_nodes,
                    deg_sz,
                    root_sz_emu,
                    default_color,
                    font_scale,
                    depth.saturating_add(1),
                    fonts,
                );
                let dw = deg_box.width_emu;
                let deg_y = y_top + span_h * 0.42;
                out.ascent_emu = out.ascent_emu.max(-deg_y + deg_box.ascent_emu);
                out.merge_at(deg_box, 0.04 * sz_emu, deg_y);
                deg_lead_x = (dw - surd_w * 0.35).max(0.0);
            }

            let sx0 = deg_lead_x + 0.04 * sz_emu;
            let y_hook = y_top + span_h * 0.56;
            let apex_x = sx0 + surd_w;
            let bar_end_x = apex_x + rad_box.width_emu + pad_r * 1.6;

            let cmds = vec![
                ('M', [sx0, y_hook, 0.0, 0.0, 0.0, 0.0]),
                (
                    'L',
                    [
                        sx0 + surd_w * 0.16,
                        y_hook - 0.09 * sz_emu,
                        0.0,
                        0.0,
                        0.0,
                        0.0,
                    ],
                ),
                ('L', [sx0 + surd_w * 0.46, y_bot, 0.0, 0.0, 0.0, 0.0]),
                ('L', [apex_x, y_top, 0.0, 0.0, 0.0, 0.0]),
                ('L', [bar_end_x, y_top, 0.0, 0.0, 0.0, 0.0]),
            ];
            out.ops.push(MathDrawOp::VectorStroke {
                cmds,
                stroke_width_emu: rule_t,
                color: default_color,
            });
            out.merge_at(rad_box, apex_x + pad_r * 0.6, 0.0);
            out.width_emu = bar_end_x + 0.05 * sz_emu;
            out
        }
        MathNode::Script { base, sub, sup } => {
            *prev_was_op_or_start = false;
            let base_box = layout_math_seq(
                base,
                sz_emu,
                root_sz_emu,
                default_color,
                font_scale,
                depth,
                fonts,
            );
            let scr_sz = (sz_emu * 0.68).max(root_sz_emu * 0.48);
            let bw = base_box.width_emu;
            let mut max_scr_w = 0.0f64;
            let mut ascent = base_box.ascent_emu;
            let mut descent = base_box.descent_emu;

            let mut out = base_box;

            let sup_box_opt = sup.as_ref().map(|sp| {
                layout_math_seq(
                    sp,
                    scr_sz,
                    root_sz_emu,
                    default_color,
                    font_scale,
                    depth.saturating_add(1),
                    fonts,
                )
            });
            let sub_box_opt = sub.as_ref().map(|sb| {
                layout_math_seq(
                    sb,
                    scr_sz,
                    root_sz_emu,
                    default_color,
                    font_scale,
                    depth.saturating_add(1),
                    fonts,
                )
            });

            let mut sup_shift = (ascent - 0.36 * scr_sz).max(0.42 * sz_emu);
            let mut sub_shift = (descent + 0.16 * scr_sz).max(0.22 * sz_emu);

            if let (Some(ref spb), Some(ref sbb)) = (&sup_box_opt, &sub_box_opt) {
                let gap = (sup_shift - spb.descent_emu) - (-sub_shift + sbb.ascent_emu);
                let min_gap = 0.16 * scr_sz;
                if gap < min_gap {
                    let fix = (min_gap - gap) * 0.5;
                    sup_shift += fix;
                    sub_shift += fix;
                }
            }

            if let Some(spb) = sup_box_opt {
                max_scr_w = max_scr_w.max(spb.width_emu);
                ascent = ascent.max(sup_shift + spb.ascent_emu);
                out.merge_at(spb, bw + 0.02 * sz_emu, -sup_shift);
            }
            if let Some(sbb) = sub_box_opt {
                max_scr_w = max_scr_w.max(sbb.width_emu);
                descent = descent.max(sub_shift + sbb.descent_emu);
                out.merge_at(sbb, bw, sub_shift);
            }

            out.width_emu = bw + max_scr_w + 0.05 * sz_emu;
            out.ascent_emu = ascent;
            out.descent_emu = descent;
            out
        }
        MathNode::PreScript { sub, sup, base } => {
            *prev_was_op_or_start = false;
            let base_box = layout_math_seq(
                base,
                sz_emu,
                root_sz_emu,
                default_color,
                font_scale,
                depth,
                fonts,
            );
            let scr_sz = (sz_emu * 0.68).max(root_sz_emu * 0.48);
            let sup_b = sup.as_ref().map(|sp| {
                layout_math_seq(
                    sp,
                    scr_sz,
                    root_sz_emu,
                    default_color,
                    font_scale,
                    depth.saturating_add(1),
                    fonts,
                )
            });
            let sub_b = sub.as_ref().map(|sb| {
                layout_math_seq(
                    sb,
                    scr_sz,
                    root_sz_emu,
                    default_color,
                    font_scale,
                    depth.saturating_add(1),
                    fonts,
                )
            });
            let lead_w = sup_b
                .as_ref()
                .map(|b| b.width_emu)
                .unwrap_or(0.0)
                .max(sub_b.as_ref().map(|b| b.width_emu).unwrap_or(0.0));

            let sup_shift = (base_box.ascent_emu - 0.36 * scr_sz).max(0.42 * sz_emu);
            let sub_shift = (base_box.descent_emu + 0.16 * scr_sz).max(0.22 * sz_emu);
            let mut out = ShapedMathBox {
                width_emu: lead_w + 0.04 * sz_emu + base_box.width_emu,
                ascent_emu: base_box.ascent_emu,
                descent_emu: base_box.descent_emu,
                ops: Vec::new(),
            };
            if let Some(spb) = sup_b {
                out.ascent_emu = out.ascent_emu.max(sup_shift + spb.ascent_emu);
                let dx = lead_w - spb.width_emu;
                out.merge_at(spb, dx, -sup_shift);
            }
            if let Some(sbb) = sub_b {
                out.descent_emu = out.descent_emu.max(sub_shift + sbb.descent_emu);
                let dx = lead_w - sbb.width_emu;
                out.merge_at(sbb, dx, sub_shift);
            }
            out.merge_at(base_box, lead_w + 0.04 * sz_emu, 0.0);
            out
        }
        MathNode::Nary {
            chr,
            sub,
            sup,
            body,
            under_over,
        } => {
            *prev_was_op_or_start = false;
            let op_sz = sz_emu * 1.55;
            let op_m = fonts.resolve_char(
                *chr,
                math_font,
                None,
                Some("DejaVu Math TeX Gyre"),
                false,
                false,
            );
            let op_w = (op_m.advance_norm * op_sz).max(0.75 * sz_emu);
            let axis_h = 0.26 * sz_emu;
            let op_asc = op_m.ascender_norm * op_sz * 0.85;
            let op_desc = op_m.descender_norm * op_sz * 0.85;
            let op_baseline_y = -axis_h + (op_asc - op_desc) * 0.5;

            let lim_sz = (sz_emu * 0.64).max(root_sz_emu * 0.46);
            let sup_b = sup.as_ref().map(|sp| {
                layout_math_seq(
                    sp,
                    lim_sz,
                    root_sz_emu,
                    default_color,
                    font_scale,
                    depth.saturating_add(1),
                    fonts,
                )
            });
            let sub_b = sub.as_ref().map(|sb| {
                layout_math_seq(
                    sb,
                    lim_sz,
                    root_sz_emu,
                    default_color,
                    font_scale,
                    depth.saturating_add(1),
                    fonts,
                )
            });
            let body_b = layout_math_seq(
                body,
                sz_emu,
                root_sz_emu,
                default_color,
                font_scale,
                depth,
                fonts,
            );

            let mut out = ShapedMathBox::default();
            if *under_over {
                let col_w = op_w
                    .max(sup_b.as_ref().map(|b| b.width_emu).unwrap_or(0.0))
                    .max(sub_b.as_ref().map(|b| b.width_emu).unwrap_or(0.0));
                let op_x = (col_w - op_w) * 0.5;
                out.ops.push(MathDrawOp::Glyph {
                    ch: *chr,
                    metrics: op_m,
                    x_emu: op_x,
                    baseline_y_emu: op_baseline_y,
                    font_size_emu: op_sz,
                    font_family: "DejaVu Math TeX Gyre".to_string(),
                    bold: false,
                    italic: false,
                    color: default_color,
                });
                let op_top = op_baseline_y - op_asc;
                let op_bot = op_baseline_y + op_desc;
                let mut asc = (-op_top).max(body_b.ascent_emu);
                let mut desc = op_bot.max(body_b.descent_emu);

                if let Some(spb) = sup_b {
                    let sy = op_top - 0.10 * sz_emu - spb.descent_emu;
                    asc = asc.max(-sy + spb.ascent_emu);
                    let sx = (col_w - spb.width_emu) * 0.5;
                    out.merge_at(spb, sx, sy);
                }
                if let Some(sbb) = sub_b {
                    let sy = op_bot + 0.10 * sz_emu + sbb.ascent_emu;
                    desc = desc.max(sy + sbb.descent_emu);
                    let sx = (col_w - sbb.width_emu) * 0.5;
                    out.merge_at(sbb, sx, sy);
                }
                let body_x = col_w + 0.14 * sz_emu;
                let bw = body_b.width_emu;
                out.merge_at(body_b, body_x, 0.0);
                out.width_emu = body_x + bw;
                out.ascent_emu = asc;
                out.descent_emu = desc;
            } else {
                out.ops.push(MathDrawOp::Glyph {
                    ch: *chr,
                    metrics: op_m,
                    x_emu: 0.0,
                    baseline_y_emu: op_baseline_y,
                    font_size_emu: op_sz,
                    font_family: "DejaVu Math TeX Gyre".to_string(),
                    bold: false,
                    italic: false,
                    color: default_color,
                });
                let op_top = op_baseline_y - op_asc;
                let op_bot = op_baseline_y + op_desc;
                let mut asc = (-op_top).max(body_b.ascent_emu);
                let mut desc = op_bot.max(body_b.descent_emu);
                let mut lim_w = 0.0f64;

                if let Some(spb) = sup_b {
                    lim_w = lim_w.max(spb.width_emu);
                    let sy = op_top + 0.25 * lim_sz;
                    asc = asc.max(-sy + spb.ascent_emu);
                    out.merge_at(spb, op_w + 0.04 * sz_emu, sy);
                }
                if let Some(sbb) = sub_b {
                    lim_w = lim_w.max(sbb.width_emu);
                    let sy = op_bot - 0.10 * lim_sz;
                    desc = desc.max(sy + sbb.descent_emu);
                    out.merge_at(sbb, op_w, sy);
                }
                let body_x = op_w + lim_w + 0.14 * sz_emu;
                let bw = body_b.width_emu;
                out.merge_at(body_b, body_x, 0.0);
                out.width_emu = body_x + bw;
                out.ascent_emu = asc;
                out.descent_emu = desc;
            }
            out
        }
        MathNode::Delimiter {
            beg_chr,
            end_chr,
            sep_chr,
            items,
        } => {
            *prev_was_op_or_start = false;
            let mut item_boxes = Vec::with_capacity(items.len());
            let mut inner_asc = sz_emu * 0.72;
            let mut inner_desc = sz_emu * 0.22;
            for it in items {
                let ib = layout_math_seq(
                    it,
                    sz_emu,
                    root_sz_emu,
                    default_color,
                    font_scale,
                    depth,
                    fonts,
                );
                inner_asc = inner_asc.max(ib.ascent_emu);
                inner_desc = inner_desc.max(ib.descent_emu);
                item_boxes.push(ib);
            }

            let axis_h = 0.26 * sz_emu;
            let half_span = (inner_asc - axis_h)
                .max(inner_desc + axis_h)
                .max(0.50 * sz_emu)
                + 0.06 * sz_emu;
            let top_y = -axis_h - half_span;
            let bot_y = -axis_h + half_span;
            let rule_t = (0.052 * sz_emu).max(9_525.0);
            let delim_w = (0.32 * sz_emu).max(half_span * 0.24);

            let mut out = ShapedMathBox {
                width_emu: 0.0,
                ascent_emu: (-top_y).max(inner_asc),
                descent_emu: bot_y.max(inner_desc),
                ops: Vec::new(),
            };
            let mut cx = 0.0f64;

            if *beg_chr != '\0' {
                append_stretchy_delimiter(
                    &mut out.ops,
                    *beg_chr,
                    true,
                    cx,
                    delim_w,
                    top_y,
                    bot_y,
                    rule_t,
                    default_color,
                );
                cx += delim_w + 0.06 * sz_emu;
            }

            for (idx, ib) in item_boxes.into_iter().enumerate() {
                if idx > 0 && *sep_chr != '\0' {
                    if *sep_chr == '|' {
                        cx += 0.10 * sz_emu;
                        append_stretchy_delimiter(
                            &mut out.ops,
                            '|',
                            true,
                            cx,
                            rule_t * 2.0,
                            top_y,
                            bot_y,
                            rule_t,
                            default_color,
                        );
                        cx += rule_t * 2.0 + 0.12 * sz_emu;
                    } else {
                        let sm = fonts.resolve_char(*sep_chr, math_font, None, None, false, false);
                        let sw = (sm.advance_norm * sz_emu).max(0.20 * sz_emu);
                        out.ops.push(MathDrawOp::Glyph {
                            ch: *sep_chr,
                            metrics: sm,
                            x_emu: cx,
                            baseline_y_emu: 0.0,
                            font_size_emu: sz_emu,
                            font_family: math_font.to_string(),
                            bold: false,
                            italic: false,
                            color: default_color,
                        });
                        cx += sw + 0.16 * sz_emu;
                    }
                }
                let iw = ib.width_emu;
                out.merge_at(ib, cx, 0.0);
                cx += iw;
            }

            if *end_chr != '\0' {
                cx += 0.06 * sz_emu;
                append_stretchy_delimiter(
                    &mut out.ops,
                    *end_chr,
                    false,
                    cx,
                    delim_w,
                    top_y,
                    bot_y,
                    rule_t,
                    default_color,
                );
                cx += delim_w;
            }
            out.width_emu = cx;
            out
        }
        MathNode::Matrix { rows } => {
            *prev_was_op_or_start = false;
            if rows.is_empty() {
                return ShapedMathBox::default();
            }
            let r_cnt = rows.len();
            let c_cnt = rows.iter().map(|r| r.len()).max().unwrap_or(1).max(1);
            let cell_sz = (sz_emu * 0.90).max(root_sz_emu * 0.55);
            let mut grid: Vec<Vec<ShapedMathBox>> = Vec::with_capacity(r_cnt);
            let mut col_widths = vec![0.0f64; c_cnt];
            let mut row_asc = vec![cell_sz * 0.72; r_cnt];
            let mut row_desc = vec![cell_sz * 0.22; r_cnt];

            for (ri, r) in rows.iter().enumerate() {
                let mut r_boxes = Vec::with_capacity(c_cnt);
                for (ci, cell_nodes) in r.iter().enumerate() {
                    let cb = layout_math_seq(
                        cell_nodes,
                        cell_sz,
                        root_sz_emu,
                        default_color,
                        font_scale,
                        depth.saturating_add(1),
                        fonts,
                    );
                    col_widths[ci] = col_widths[ci].max(cb.width_emu);
                    row_asc[ri] = row_asc[ri].max(cb.ascent_emu);
                    row_desc[ri] = row_desc[ri].max(cb.descent_emu);
                    r_boxes.push(cb);
                }
                grid.push(r_boxes);
            }

            let col_gap = 0.55 * sz_emu;
            let row_gap = 0.28 * sz_emu;
            let total_w: f64 =
                col_widths.iter().sum::<f64>() + col_gap * ((c_cnt.saturating_sub(1)) as f64);
            let total_h: f64 = (0..r_cnt).map(|ri| row_asc[ri] + row_desc[ri]).sum::<f64>()
                + row_gap * ((r_cnt.saturating_sub(1)) as f64);
            let axis_h = 0.26 * sz_emu;
            let top_y = -axis_h - total_h * 0.5;

            let mut out = ShapedMathBox {
                width_emu: total_w,
                ascent_emu: (-top_y).max(sz_emu * 0.72),
                descent_emu: (top_y + total_h).max(sz_emu * 0.22),
                ops: Vec::new(),
            };

            let mut cur_y = top_y;
            for (ri, r_boxes) in grid.into_iter().enumerate() {
                let base_y = cur_y + row_asc[ri];
                let mut cur_x = 0.0f64;
                for (ci, cb) in r_boxes.into_iter().enumerate() {
                    let dx = cur_x + (col_widths[ci] - cb.width_emu) * 0.5;
                    out.merge_at(cb, dx, base_y);
                    cur_x += col_widths[ci] + col_gap;
                }
                cur_y += row_asc[ri] + row_desc[ri] + row_gap;
            }
            out
        }
        MathNode::EqArray { rows } => {
            *prev_was_op_or_start = false;
            if rows.is_empty() {
                return ShapedMathBox::default();
            }
            let mut r_boxes = Vec::with_capacity(rows.len());
            let mut max_w = 0.0f64;
            for r in rows {
                let rb = layout_math_seq(
                    r,
                    sz_emu,
                    root_sz_emu,
                    default_color,
                    font_scale,
                    depth,
                    fonts,
                );
                max_w = max_w.max(rb.width_emu);
                r_boxes.push(rb);
            }
            let row_gap = 0.25 * sz_emu;
            let total_h: f64 = r_boxes
                .iter()
                .map(|b| b.ascent_emu + b.descent_emu)
                .sum::<f64>()
                + row_gap * ((r_boxes.len().saturating_sub(1)) as f64);
            let axis_h = 0.26 * sz_emu;
            let top_y = -axis_h - total_h * 0.5;

            let mut out = ShapedMathBox {
                width_emu: max_w,
                ascent_emu: (-top_y).max(sz_emu * 0.72),
                descent_emu: (top_y + total_h).max(sz_emu * 0.22),
                ops: Vec::new(),
            };
            let mut cur_y = top_y;
            for rb in r_boxes {
                let asc = rb.ascent_emu;
                let desc = rb.descent_emu;
                out.merge_at(rb, 0.0, cur_y + asc);
                cur_y += asc + desc + row_gap;
            }
            out
        }
        MathNode::Accent {
            chr,
            base,
            is_overbar,
        } => {
            *prev_was_op_or_start = false;
            let mut base_b = layout_math_seq(
                base,
                sz_emu,
                root_sz_emu,
                default_color,
                font_scale,
                depth,
                fonts,
            );
            let rule_t = (0.05 * sz_emu).max(9_525.0);
            if *is_overbar {
                let bar_y = -base_b.ascent_emu - 0.12 * sz_emu;
                base_b.ops.push(MathDrawOp::Bar {
                    x_emu: 0.0,
                    y_emu: bar_y,
                    w_emu: base_b.width_emu.max(0.3 * sz_emu),
                    h_emu: rule_t,
                    color: default_color,
                });
                base_b.ascent_emu = (-bar_y + rule_t).max(base_b.ascent_emu);
            } else {
                let am = fonts.resolve_char(
                    *chr,
                    math_font,
                    None,
                    Some("DejaVu Math TeX Gyre"),
                    false,
                    false,
                );
                let aw = am.advance_norm * sz_emu;
                let ax = ((base_b.width_emu - aw) * 0.5).max(0.0);
                let ay = -base_b.ascent_emu + 0.35 * sz_emu;
                base_b.ops.push(MathDrawOp::Glyph {
                    ch: *chr,
                    metrics: am,
                    x_emu: ax,
                    baseline_y_emu: ay,
                    font_size_emu: sz_emu,
                    font_family: math_font.to_string(),
                    bold: false,
                    italic: false,
                    color: default_color,
                });
                base_b.ascent_emu += 0.25 * sz_emu;
            }
            base_b
        }
        MathNode::UnderOver { base, under, over } => {
            *prev_was_op_or_start = false;
            let base_b = layout_math_seq(
                base,
                sz_emu,
                root_sz_emu,
                default_color,
                font_scale,
                depth,
                fonts,
            );
            let lim_sz = (sz_emu * 0.65).max(root_sz_emu * 0.46);
            let u_b = under.as_ref().map(|u| {
                layout_math_seq(
                    u,
                    lim_sz,
                    root_sz_emu,
                    default_color,
                    font_scale,
                    depth.saturating_add(1),
                    fonts,
                )
            });
            let o_b = over.as_ref().map(|o| {
                layout_math_seq(
                    o,
                    lim_sz,
                    root_sz_emu,
                    default_color,
                    font_scale,
                    depth.saturating_add(1),
                    fonts,
                )
            });
            let total_w = base_b
                .width_emu
                .max(u_b.as_ref().map(|b| b.width_emu).unwrap_or(0.0))
                .max(o_b.as_ref().map(|b| b.width_emu).unwrap_or(0.0));

            let mut out = ShapedMathBox {
                width_emu: total_w,
                ascent_emu: base_b.ascent_emu,
                descent_emu: base_b.descent_emu,
                ops: Vec::new(),
            };
            let bdx = (total_w - base_b.width_emu) * 0.5;
            let b_asc = base_b.ascent_emu;
            let b_desc = base_b.descent_emu;
            out.merge_at(base_b, bdx, 0.0);

            if let Some(ub) = u_b {
                let uy = b_desc + 0.10 * sz_emu + ub.ascent_emu;
                out.descent_emu = out.descent_emu.max(uy + ub.descent_emu);
                let udx = (total_w - ub.width_emu) * 0.5;
                out.merge_at(ub, udx, uy);
            }
            if let Some(ob) = o_b {
                let oy = -b_asc - 0.10 * sz_emu - ob.descent_emu;
                out.ascent_emu = out.ascent_emu.max(-oy + ob.ascent_emu);
                let odx = (total_w - ob.width_emu) * 0.5;
                out.merge_at(ob, odx, oy);
            }
            out
        }
        MathNode::GroupChar { chr, pos_top, base } => {
            *prev_was_op_or_start = false;
            let mut base_b = layout_math_seq(
                base,
                sz_emu,
                root_sz_emu,
                default_color,
                font_scale,
                depth,
                fonts,
            );
            let w = base_b.width_emu.max(0.45 * sz_emu);
            let rule_t = (0.048 * sz_emu).max(9_525.0);
            let brace_h = 0.18 * sz_emu;
            let mid_x = w * 0.5;
            if *pos_top {
                let y_base = -base_b.ascent_emu - 0.08 * sz_emu;
                let y_tip = y_base - brace_h;
                let cmds = if *chr == '_' || *chr == '\u{203E}' {
                    vec![
                        ('M', [0.0, y_base, 0.0, 0.0, 0.0, 0.0]),
                        ('L', [w, y_base, 0.0, 0.0, 0.0, 0.0]),
                    ]
                } else {
                    vec![
                        ('M', [0.0, y_base, 0.0, 0.0, 0.0, 0.0]),
                        ('C', [0.0, y_tip, mid_x * 0.85, y_base, mid_x, y_tip]),
                        ('C', [mid_x * 1.15, y_base, w, y_tip, w, y_base]),
                    ]
                };
                base_b.ops.push(MathDrawOp::VectorStroke {
                    cmds,
                    stroke_width_emu: rule_t,
                    color: default_color,
                });
                base_b.ascent_emu = (-y_tip + rule_t).max(base_b.ascent_emu);
            } else {
                let y_base = base_b.descent_emu + 0.08 * sz_emu;
                let y_tip = y_base + brace_h;
                let cmds = if *chr == '_' {
                    vec![
                        ('M', [0.0, y_base, 0.0, 0.0, 0.0, 0.0]),
                        ('L', [w, y_base, 0.0, 0.0, 0.0, 0.0]),
                    ]
                } else {
                    vec![
                        ('M', [0.0, y_base, 0.0, 0.0, 0.0, 0.0]),
                        ('C', [0.0, y_tip, mid_x * 0.85, y_base, mid_x, y_tip]),
                        ('C', [mid_x * 1.15, y_base, w, y_tip, w, y_base]),
                    ]
                };
                base_b.ops.push(MathDrawOp::VectorStroke {
                    cmds,
                    stroke_width_emu: rule_t,
                    color: default_color,
                });
                base_b.descent_emu = (y_tip + rule_t).max(base_b.descent_emu);
            }
            base_b
        }
        MathNode::BorderBox {
            base,
            strike_bltr,
            strike_tlbr,
            strike_h,
            strike_v,
        } => {
            *prev_was_op_or_start = false;
            let inner = layout_math_seq(
                base,
                sz_emu,
                root_sz_emu,
                default_color,
                font_scale,
                depth,
                fonts,
            );
            let pad = 0.14 * sz_emu;
            let rule_t = (0.045 * sz_emu).max(9_525.0);
            let total_w = inner.width_emu + 2.0 * pad;
            let top_y = -inner.ascent_emu - pad;
            let bot_y = inner.descent_emu + pad;
            let mut out = ShapedMathBox {
                width_emu: total_w,
                ascent_emu: -top_y,
                descent_emu: bot_y,
                ops: Vec::new(),
            };
            out.merge_at(inner, pad, 0.0);
            out.ops.push(MathDrawOp::VectorStroke {
                cmds: vec![
                    ('M', [0.0, top_y, 0.0, 0.0, 0.0, 0.0]),
                    ('L', [total_w, top_y, 0.0, 0.0, 0.0, 0.0]),
                    ('L', [total_w, bot_y, 0.0, 0.0, 0.0, 0.0]),
                    ('L', [0.0, bot_y, 0.0, 0.0, 0.0, 0.0]),
                    ('L', [0.0, top_y, 0.0, 0.0, 0.0, 0.0]),
                ],
                stroke_width_emu: rule_t,
                color: default_color,
            });
            if *strike_bltr {
                out.ops.push(MathDrawOp::VectorStroke {
                    cmds: vec![
                        ('M', [0.0, bot_y, 0.0, 0.0, 0.0, 0.0]),
                        ('L', [total_w, top_y, 0.0, 0.0, 0.0, 0.0]),
                    ],
                    stroke_width_emu: rule_t,
                    color: default_color,
                });
            }
            if *strike_tlbr {
                out.ops.push(MathDrawOp::VectorStroke {
                    cmds: vec![
                        ('M', [0.0, top_y, 0.0, 0.0, 0.0, 0.0]),
                        ('L', [total_w, bot_y, 0.0, 0.0, 0.0, 0.0]),
                    ],
                    stroke_width_emu: rule_t,
                    color: default_color,
                });
            }
            if *strike_h {
                let my = 0.5 * (top_y + bot_y);
                out.ops.push(MathDrawOp::VectorStroke {
                    cmds: vec![
                        ('M', [0.0, my, 0.0, 0.0, 0.0, 0.0]),
                        ('L', [total_w, my, 0.0, 0.0, 0.0, 0.0]),
                    ],
                    stroke_width_emu: rule_t,
                    color: default_color,
                });
            }
            if *strike_v {
                let mx = total_w * 0.5;
                out.ops.push(MathDrawOp::VectorStroke {
                    cmds: vec![
                        ('M', [mx, top_y, 0.0, 0.0, 0.0, 0.0]),
                        ('L', [mx, bot_y, 0.0, 0.0, 0.0, 0.0]),
                    ],
                    stroke_width_emu: rule_t,
                    color: default_color,
                });
            }
            out
        }
        MathNode::Phantom {
            base,
            show,
            zero_wid,
            zero_asc,
            zero_desc,
        } => {
            *prev_was_op_or_start = false;
            let mut b = layout_math_seq(
                base,
                sz_emu,
                root_sz_emu,
                default_color,
                font_scale,
                depth,
                fonts,
            );
            if !*show {
                b.ops.clear();
            }
            if *zero_wid {
                b.width_emu = 0.0;
            }
            if *zero_asc {
                b.ascent_emu = 0.0;
            }
            if *zero_desc {
                b.descent_emu = 0.0;
            }
            b
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn append_stretchy_delimiter(
    ops: &mut Vec<MathDrawOp>,
    chr: char,
    is_open: bool,
    x: f64,
    w: f64,
    top_y: f64,
    bot_y: f64,
    rule_t: f64,
    color: RgbColor,
) {
    let mid_y = 0.5 * (top_y + bot_y);
    let h = bot_y - top_y;
    let cmds = match chr {
        '[' | ']' => {
            let open = chr == '[' || (chr != ']' && is_open);
            let (spine_x, tip_x) = if open {
                (x + w * 0.25, x + w * 0.92)
            } else {
                (x + w * 0.75, x + w * 0.08)
            };
            vec![
                ('M', [tip_x, top_y, 0.0, 0.0, 0.0, 0.0]),
                ('L', [spine_x, top_y, 0.0, 0.0, 0.0, 0.0]),
                ('L', [spine_x, bot_y, 0.0, 0.0, 0.0, 0.0]),
                ('L', [tip_x, bot_y, 0.0, 0.0, 0.0, 0.0]),
            ]
        }
        '{' | '}' => {
            let open = chr == '{' || (chr != '}' && is_open);
            let (tip_x, spine_x, beak_x) = if open {
                (x + w * 0.92, x + w * 0.48, x + w * 0.08)
            } else {
                (x + w * 0.08, x + w * 0.52, x + w * 0.92)
            };
            vec![
                ('M', [tip_x, top_y, 0.0, 0.0, 0.0, 0.0]),
                (
                    'C',
                    [
                        spine_x,
                        top_y,
                        spine_x,
                        top_y + h * 0.15,
                        spine_x,
                        top_y + h * 0.30,
                    ],
                ),
                (
                    'C',
                    [spine_x, mid_y - h * 0.06, spine_x, mid_y, beak_x, mid_y],
                ),
                (
                    'C',
                    [
                        spine_x,
                        mid_y,
                        spine_x,
                        mid_y + h * 0.06,
                        spine_x,
                        bot_y - h * 0.30,
                    ],
                ),
                (
                    'C',
                    [spine_x, bot_y - h * 0.15, spine_x, bot_y, tip_x, bot_y],
                ),
            ]
        }
        '|' => {
            let cx = x + w * 0.5;
            vec![
                ('M', [cx, top_y, 0.0, 0.0, 0.0, 0.0]),
                ('L', [cx, bot_y, 0.0, 0.0, 0.0, 0.0]),
            ]
        }
        _ => {
            let open = chr == '(' || (chr != ')' && is_open);
            let (tip_x, ctrl_x) = if open {
                (x + w * 0.88, x + w * 0.04)
            } else {
                (x + w * 0.12, x + w * 0.96)
            };
            vec![
                ('M', [tip_x, top_y, 0.0, 0.0, 0.0, 0.0]),
                (
                    'C',
                    [
                        ctrl_x,
                        top_y + h * 0.24,
                        ctrl_x,
                        bot_y - h * 0.24,
                        tip_x,
                        bot_y,
                    ],
                ),
            ]
        }
    };
    ops.push(MathDrawOp::VectorStroke {
        cmds,
        stroke_width_emu: rule_t,
        color,
    });
}

#[allow(clippy::too_many_arguments)]
pub fn emit_math_box_into_layout(
    mb: &ShapedMathBox,
    origin_x_emu: f64,
    baseline_y_emu: f64,
    body_affine_emu: &Affine2D,
    body_props: TextBodyProps,
    fonts: &mut FontRegistry,
    arena: &mut PathArena,
    glyph_cse: &mut HashMap<GlyphCacheKey, ArenaPathRef>,
    stats: &mut LayoutCseStats,
    glyphs: &mut Vec<PositionedGlyph>,
    quads: &mut Vec<TextDecorationQuad>,
    svg_spans: &mut Vec<SvgTextSpan>,
    svg_math_paths: &mut Vec<SvgMathPath>,
) {
    let rot_deg = match body_props.vert {
        pptx5_model::TextVerticalMode::Vert90 | pptx5_model::TextVerticalMode::EaVert => 90.0,
        pptx5_model::TextVerticalMode::Vert270 => -90.0,
        _ => 0.0,
    } + body_props.rot.to_degrees();

    for op in &mb.ops {
        match op {
            MathDrawOp::Glyph {
                ch,
                metrics,
                x_emu,
                baseline_y_emu: rel_by,
                font_size_emu,
                font_family,
                bold,
                italic,
                color,
            } => {
                let gx = origin_x_emu + *x_emu;
                let gy = baseline_y_emu + *rel_by;
                let pref = if let Some(&cached) = glyph_cse.get(&metrics.cache_key) {
                    stats.glyph_cache_hits += 1;
                    cached
                } else {
                    stats.glyph_compiles += 1;
                    let compiled = fonts.compile_glyph_into_arena(metrics, *ch, arena);
                    glyph_cse.insert(metrics.cache_key, compiled);
                    compiled
                };
                stats.total_positioned_glyphs += 1;

                let shear_x = if metrics.synthetic_italic { -0.21 } else { 0.0 };
                let glyph_local = Affine2D {
                    m00: *font_size_emu,
                    m01: shear_x * (*font_size_emu),
                    m10: 0.0,
                    m11: *font_size_emu,
                    tx: gx,
                    ty: gy,
                };
                let faux_bold = if metrics.synthetic_bold {
                    (*font_size_emu * 0.032).max(6_350.0)
                } else {
                    0.0
                };
                glyphs.push(PositionedGlyph {
                    path_ref: pref,
                    local_affine_emu: body_affine_emu.compose(&glyph_local),
                    color: *color,
                    fill: FillStyle::solid_opaque(*color),
                    stroke: None,
                    faux_bold_stroke_emu: faux_bold,
                });

                let (sx, sy) = body_affine_emu.apply(gx, gy);
                svg_spans.push(SvgTextSpan {
                    text: ch.to_string(),
                    x_emu: sx,
                    y_emu: sy,
                    font_family: font_family.clone(),
                    font_size_emu: *font_size_emu,
                    bold: *bold,
                    italic: *italic,
                    color: *color,
                    hyperlink_url: None,
                    rotate_deg: rot_deg,
                });
            }
            MathDrawOp::Bar {
                x_emu,
                y_emu,
                w_emu,
                h_emu,
                color,
            } => {
                let bx = origin_x_emu + *x_emu;
                let by = baseline_y_emu + *y_emu;
                let (p0x, p0y) = body_affine_emu.apply(bx, by);
                let (p1x, p1y) = body_affine_emu.apply(bx + *w_emu, by + *h_emu);
                quads.push(TextDecorationQuad {
                    x_emu: p0x.min(p1x),
                    y_emu: p0y.min(p1y),
                    w_emu: (p1x - p0x).abs().max(*h_emu),
                    h_emu: (p1y - p0y).abs().max(*h_emu),
                    color: *color,
                    kind: DecorationKind::Underline(UnderlineKind::Single),
                });
            }
            MathDrawOp::VectorStroke {
                cmds,
                stroke_width_emu,
                color,
            } => {
                let sub_start = arena.mark_shape_start();
                let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
                let mut svg_cmds = Vec::with_capacity(cmds.len());

                for &(op_ch, ref c) in cmds {
                    match op_ch {
                        'M' => {
                            let (wx, wy) =
                                body_affine_emu.apply(origin_x_emu + c[0], baseline_y_emu + c[1]);
                            sb.move_to(wx, wy);
                            svg_cmds.push(('M', [wx, wy, 0.0, 0.0, 0.0, 0.0]));
                        }
                        'L' => {
                            let (wx, wy) =
                                body_affine_emu.apply(origin_x_emu + c[0], baseline_y_emu + c[1]);
                            sb.line_to(wx, wy);
                            svg_cmds.push(('L', [wx, wy, 0.0, 0.0, 0.0, 0.0]));
                        }
                        'C' => {
                            let (x1, y1) =
                                body_affine_emu.apply(origin_x_emu + c[0], baseline_y_emu + c[1]);
                            let (x2, y2) =
                                body_affine_emu.apply(origin_x_emu + c[2], baseline_y_emu + c[3]);
                            let (x3, y3) =
                                body_affine_emu.apply(origin_x_emu + c[4], baseline_y_emu + c[5]);
                            sb.cubic_to(x1, y1, x2, y2, x3, y3);
                            svg_cmds.push(('C', [x1, y1, x2, y2, x3, y3]));
                        }
                        _ => {}
                    }
                }
                sb.finish();
                let pref = arena.finish_shape(sub_start);

                let st = StrokeStyle {
                    color: *color,
                    alpha: 255,
                    width: Emu((stroke_width_emu.round() as i64).max(9_525)),
                    dash: DashPreset::Solid,
                    head_end: ArrowEndKind::None,
                    tail_end: ArrowEndKind::None,
                };
                glyphs.push(PositionedGlyph {
                    path_ref: pref,
                    local_affine_emu: Affine2D::IDENTITY,
                    color: *color,
                    fill: FillStyle::None,
                    stroke: Some(st),
                    faux_bold_stroke_emu: 0.0,
                });
                svg_math_paths.push(SvgMathPath {
                    cmds: svg_cmds,
                    stroke_width_emu: *stroke_width_emu,
                    color: *color,
                });
            }
        }
    }
}
