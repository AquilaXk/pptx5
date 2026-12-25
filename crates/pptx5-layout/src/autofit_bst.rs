use crate::breaker::{can_break_between, classify_char_break, BreakClassBits};
use crate::font_registry::FontRegistry;
use crate::warp_layout::PRESENTATIONML_DEFAULT_LINE_HEIGHT_RATIO;
use pptx5_model::{Emu, EMU_PER_PT};

#[derive(Debug, Clone)]
pub struct FitParagraphSpec {
    pub text: String,
    pub level: u8,
    pub margin_left_emu: i64,
    pub first_line_indent_emu: i64,
    pub line_spacing_ratio: f64,
    pub space_before_pt: f64,
    pub space_after_pt: f64,
    pub has_bullet: bool,
}

impl FitParagraphSpec {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            level: 0,
            margin_left_emu: 0,
            first_line_indent_emu: 0,
            line_spacing_ratio: 1.0,
            space_before_pt: 0.0,
            space_after_pt: 0.0,
            has_bullet: false,
        }
    }

    pub fn bulleted(text: impl Into<String>, level: u8) -> Self {
        let lvl = level.min(8) as i64;
        Self {
            text: text.into(),
            level: level.min(8),
            margin_left_emu: 228_600 + lvl * 457_200,
            first_line_indent_emu: -228_600,
            line_spacing_ratio: 1.0,
            space_before_pt: 0.0,
            space_after_pt: 4.0,
            has_bullet: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct FitTextSpec {
    pub font_family: String,
    pub east_asian_family: Option<String>,
    pub bold: bool,
    pub italic: bool,
    pub min_size_hundredths_pt: u32,
    pub max_size_hundredths_pt: u32,
    pub step_hundredths_pt: u32,
    pub box_width: Emu,
    pub box_height: Emu,
    pub inset_left: Emu,
    pub inset_right: Emu,
    pub inset_top: Emu,
    pub inset_bottom: Emu,
    pub word_wrap: bool,
    pub allow_symmetric_inset_collapse: bool,
}

impl FitTextSpec {
    pub fn new(font_family: impl Into<String>, box_width: Emu, box_height: Emu) -> Self {
        Self {
            font_family: font_family.into(),
            east_asian_family: None,
            bold: false,
            italic: false,
            min_size_hundredths_pt: 400,
            max_size_hundredths_pt: 9600,
            step_hundredths_pt: 100,
            box_width,
            box_height,
            inset_left: Emu(91_440),
            inset_right: Emu(91_440),
            inset_top: Emu(45_720),
            inset_bottom: Emu(45_720),
            word_wrap: true,
            allow_symmetric_inset_collapse: false,
        }
    }

    pub fn font_bounds_pt(mut self, min_pt: f64, max_pt: f64) -> Self {
        let lo = (min_pt.max(1.0) * 100.0).round() as u32;
        let hi = (max_pt.max(min_pt).max(1.0) * 100.0).round() as u32;
        self.min_size_hundredths_pt = lo;
        self.max_size_hundredths_pt = hi;
        self
    }

    pub fn fine_tenth_pt_steps(mut self) -> Self {
        self.step_hundredths_pt = 10;
        self
    }

    pub fn bold(mut self, yes: bool) -> Self {
        self.bold = yes;
        self
    }

    pub fn italic(mut self, yes: bool) -> Self {
        self.italic = yes;
        self
    }

    pub fn insets_emu(mut self, left: i64, top: i64, right: i64, bottom: i64) -> Self {
        self.inset_left = Emu(left.max(0));
        self.inset_top = Emu(top.max(0));
        self.inset_right = Emu(right.max(0));
        self.inset_bottom = Emu(bottom.max(0));
        self
    }

    pub fn word_wrap(mut self, wrap: bool) -> Self {
        self.word_wrap = wrap;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FitBlockMeasurement {
    pub font_size_hundredths_pt: u32,
    pub total_lines: usize,
    pub max_line_width_emu: f64,
    pub total_height_emu: f64,
    pub fits_horizontally: bool,
    pub fits_vertically: bool,
}

impl FitBlockMeasurement {
    pub fn fits(self) -> bool {
        self.fits_horizontally && self.fits_vertically
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FitTextResult {
    pub chosen_size_hundredths_pt: u32,
    pub overflowed_at_min: bool,
    pub total_lines: usize,
    pub max_line_width_emu: f64,
    pub total_height_emu: f64,
    pub evaluations: usize,
}

#[derive(Clone, Copy)]
struct PreResolvedChar {
    brk: BreakClassBits,
    advance_norm: f64,
    ascender_norm: f64,
    descender_norm: f64,
    line_gap_norm: f64,
    kern_from_prev_norm: f64,
    breaks_unbreakable_token: bool,
}

struct PreResolvedParagraph {
    chars: Vec<PreResolvedChar>,
    margin_left_emu: f64,
    first_line_indent_emu: f64,
    line_spacing_ratio: f64,
    space_before_emu: f64,
    space_after_emu: f64,
    bullet_extra_norm: f64,
}

fn pre_resolve_paragraphs(
    paragraphs: &[FitParagraphSpec],
    spec: &FitTextSpec,
    fonts: &mut FontRegistry,
) -> Vec<PreResolvedParagraph> {
    let mut out = Vec::with_capacity(paragraphs.len().max(1));
    if paragraphs.is_empty() {
        out.push(PreResolvedParagraph {
            chars: Vec::new(),
            margin_left_emu: 0.0,
            first_line_indent_emu: 0.0,
            line_spacing_ratio: 1.0,
            space_before_emu: 0.0,
            space_after_emu: 0.0,
            bullet_extra_norm: 0.0,
        });
        return out;
    }

    for para in paragraphs {
        let mut chars = Vec::with_capacity(para.text.chars().count());
        let mut prev_fid: Option<u16> = None;
        let mut prev_gid: u16 = 0;
        let mut prev_brk = BreakClassBits(0);
        for (idx, ch) in para.text.chars().enumerate() {
            if ch == '\r' {
                continue;
            }
            let brk = classify_char_break(ch);
            if brk.has(BreakClassBits::HARD_BR) {
                chars.push(PreResolvedChar {
                    brk,
                    advance_norm: 0.0,
                    ascender_norm: 0.90,
                    descender_norm: 0.22,
                    line_gap_norm: 0.07,
                    kern_from_prev_norm: 0.0,
                    breaks_unbreakable_token: true,
                });
                prev_fid = None;
                prev_gid = 0;
                prev_brk = brk;
                continue;
            }
            let m = fonts.resolve_char(
                ch,
                &spec.font_family,
                spec.east_asian_family.as_deref(),
                None,
                spec.bold,
                spec.italic,
            );
            let kern_norm = if idx > 0 && prev_fid.is_some() && prev_fid == m.font_id {
                fonts.kern_norm(m.font_id, prev_gid, m.glyph_id)
            } else {
                0.0
            };
            let can_brk = idx > 0 && can_break_between(prev_brk, brk);
            chars.push(PreResolvedChar {
                brk,
                advance_norm: if brk.has(BreakClassBits::TAB) {
                    m.advance_norm.max(1.2)
                } else {
                    m.advance_norm
                },
                ascender_norm: m.ascender_norm,
                descender_norm: m.descender_norm,
                line_gap_norm: m.line_gap_norm,
                kern_from_prev_norm: kern_norm,
                breaks_unbreakable_token: can_brk,
            });
            prev_fid = m.font_id;
            prev_gid = m.glyph_id;
            prev_brk = brk;
        }
        out.push(PreResolvedParagraph {
            chars,
            margin_left_emu: para.margin_left_emu as f64,
            first_line_indent_emu: para.first_line_indent_emu as f64,
            line_spacing_ratio: para.line_spacing_ratio.clamp(0.5, 4.0),
            space_before_emu: para.space_before_pt.max(0.0) * (EMU_PER_PT as f64),
            space_after_emu: para.space_after_pt.max(0.0) * (EMU_PER_PT as f64),
            bullet_extra_norm: if para.has_bullet { 0.85 } else { 0.0 },
        });
    }
    out
}

fn evaluate_pre_resolved_at_size(
    resolved: &[PreResolvedParagraph],
    spec: &FitTextSpec,
    size_hundredths_pt: u32,
) -> FitBlockMeasurement {
    let pt = (size_hundredths_pt.max(10) as f64) / 100.0;
    let font_emu = pt * (EMU_PER_PT as f64);
    let inner_w = ((spec.box_width.0 - spec.inset_left.0 - spec.inset_right.0).max(1)) as f64;
    let v_insets = if spec.allow_symmetric_inset_collapse {
        0.0
    } else {
        (spec.inset_top.0 + spec.inset_bottom.0).max(0) as f64
    };
    let inner_h = ((spec.box_height.0 as f64) - v_insets).max(1.0);

    let mut total_lines = 0usize;
    let mut max_line_w = 0.0f64;
    let mut max_unbroken_token_w = 0.0f64;
    let mut total_h = 0.0f64;

    for (p_idx, para) in resolved.iter().enumerate() {
        if p_idx > 0 {
            total_h += para.space_before_emu;
        }
        let first_avail = (inner_w - (para.margin_left_emu + para.first_line_indent_emu).max(0.0))
            .max(font_emu * 0.5);
        let cont_avail = (inner_w - para.margin_left_emu.max(0.0)).max(font_emu * 0.5);

        if para.chars.is_empty() {
            let line_h =
                font_emu * PRESENTATIONML_DEFAULT_LINE_HEIGHT_RATIO * para.line_spacing_ratio;
            total_lines += 1;
            total_h += line_h + para.space_after_emu;
            continue;
        }

        let mut is_first_line = true;
        let mut cur_line_w = if para.bullet_extra_norm > 0.0 && para.first_line_indent_emu >= 0.0 {
            para.bullet_extra_norm * font_emu
        } else {
            0.0
        };
        let mut cur_line_non_space_w = cur_line_w;
        let mut cur_line_max_metric_norm = PRESENTATIONML_DEFAULT_LINE_HEIGHT_RATIO;
        let mut last_break_idx: Option<(usize, f64)> = None;
        let mut token_accum_w = 0.0f64;

        let mut idx = 0usize;
        let mut line_start_idx = 0usize;
        while idx < para.chars.len() {
            let ch = para.chars[idx];
            let metric_norm = (ch.ascender_norm + ch.descender_norm + ch.line_gap_norm)
                .max(PRESENTATIONML_DEFAULT_LINE_HEIGHT_RATIO);
            if ch.brk.has(BreakClassBits::HARD_BR) {
                total_lines += 1;
                max_line_w = max_line_w.max(cur_line_non_space_w);
                max_unbroken_token_w = max_unbroken_token_w.max(token_accum_w);
                total_h += cur_line_max_metric_norm * font_emu * para.line_spacing_ratio;
                is_first_line = false;
                cur_line_w = 0.0;
                cur_line_non_space_w = 0.0;
                cur_line_max_metric_norm = PRESENTATIONML_DEFAULT_LINE_HEIGHT_RATIO;
                last_break_idx = None;
                token_accum_w = 0.0;
                idx += 1;
                line_start_idx = idx;
                continue;
            }

            if ch.breaks_unbreakable_token {
                last_break_idx = Some((idx, cur_line_non_space_w));
                max_unbroken_token_w = max_unbroken_token_w.max(token_accum_w);
                token_accum_w = 0.0;
            }

            let kern_emu = if idx > line_start_idx {
                ch.kern_from_prev_norm * font_emu
            } else {
                0.0
            };
            let adv_emu = (ch.advance_norm * font_emu + kern_emu).max(0.0);
            let is_ws = ch.brk.has(BreakClassBits::SPACE);
            if !is_ws {
                token_accum_w += adv_emu;
            } else {
                max_unbroken_token_w = max_unbroken_token_w.max(token_accum_w);
                token_accum_w = 0.0;
            }

            let avail = if is_first_line {
                first_avail
            } else {
                cont_avail
            };
            let candidate_w = cur_line_w + adv_emu;

            if spec.word_wrap && !is_ws && idx > line_start_idx && candidate_w > avail + 0.5 {
                if let Some((brk_at, w_at_brk)) = last_break_idx {
                    if brk_at > line_start_idx {
                        total_lines += 1;
                        max_line_w = max_line_w.max(w_at_brk);
                        total_h += cur_line_max_metric_norm * font_emu * para.line_spacing_ratio;
                        is_first_line = false;
                        cur_line_w = 0.0;
                        cur_line_non_space_w = 0.0;
                        cur_line_max_metric_norm = PRESENTATIONML_DEFAULT_LINE_HEIGHT_RATIO;
                        last_break_idx = None;
                        token_accum_w = 0.0;
                        idx = brk_at;
                        while idx < para.chars.len()
                            && para.chars[idx].brk.has(BreakClassBits::SPACE)
                        {
                            idx += 1;
                        }
                        line_start_idx = idx;
                        continue;
                    }
                }
                total_lines += 1;
                max_line_w = max_line_w.max(cur_line_non_space_w);
                total_h += cur_line_max_metric_norm * font_emu * para.line_spacing_ratio;
                is_first_line = false;
                cur_line_w = 0.0;
                cur_line_non_space_w = 0.0;
                cur_line_max_metric_norm = PRESENTATIONML_DEFAULT_LINE_HEIGHT_RATIO;
                last_break_idx = None;
                token_accum_w = 0.0;
                line_start_idx = idx;
                continue;
            }

            cur_line_w = candidate_w;
            if !is_ws {
                cur_line_non_space_w = cur_line_w;
            }
            cur_line_max_metric_norm = cur_line_max_metric_norm.max(metric_norm);
            idx += 1;
        }

        max_unbroken_token_w = max_unbroken_token_w.max(token_accum_w);
        total_lines += 1;
        max_line_w = max_line_w.max(cur_line_non_space_w);
        total_h +=
            cur_line_max_metric_norm * font_emu * para.line_spacing_ratio + para.space_after_emu;
    }

    let horiz_limit = inner_w + 1.0;
    let fits_horizontally = if spec.word_wrap {
        max_unbroken_token_w <= horiz_limit && max_line_w <= horiz_limit
    } else {
        max_line_w <= horiz_limit
    };
    let fits_vertically = total_h <= inner_h + 1.0;

    FitBlockMeasurement {
        font_size_hundredths_pt: size_hundredths_pt,
        total_lines,
        max_line_width_emu: max_line_w,
        total_height_emu: total_h,
        fits_horizontally,
        fits_vertically,
    }
}

pub fn measure_multiline_block_at_size(
    paragraphs: &[FitParagraphSpec],
    spec: &FitTextSpec,
    size_hundredths_pt: u32,
    fonts: &mut FontRegistry,
) -> FitBlockMeasurement {
    let resolved = pre_resolve_paragraphs(paragraphs, spec, fonts);
    evaluate_pre_resolved_at_size(&resolved, spec, size_hundredths_pt)
}

pub fn fit_paragraphs_font_size_hundredths_pt(
    paragraphs: &[FitParagraphSpec],
    spec: &FitTextSpec,
    fonts: &mut FontRegistry,
) -> FitTextResult {
    let step = spec.step_hundredths_pt.max(10);
    let min_sz = spec.min_size_hundredths_pt.max(100);
    let max_sz = spec.max_size_hundredths_pt.max(min_sz);
    let resolved = pre_resolve_paragraphs(paragraphs, spec, fonts);

    let total_steps = ((max_sz - min_sz) / step) as usize;
    let mut evaluations = 0usize;

    let max_eval = evaluate_pre_resolved_at_size(&resolved, spec, max_sz);
    evaluations += 1;
    if max_eval.fits() {
        return FitTextResult {
            chosen_size_hundredths_pt: max_sz,
            overflowed_at_min: false,
            total_lines: max_eval.total_lines,
            max_line_width_emu: max_eval.max_line_width_emu,
            total_height_emu: max_eval.total_height_emu,
            evaluations,
        };
    }

    let min_eval = evaluate_pre_resolved_at_size(&resolved, spec, min_sz);
    evaluations += 1;
    if !min_eval.fits() {
        return FitTextResult {
            chosen_size_hundredths_pt: min_sz,
            overflowed_at_min: true,
            total_lines: min_eval.total_lines,
            max_line_width_emu: min_eval.max_line_width_emu,
            total_height_emu: min_eval.total_height_emu,
            evaluations,
        };
    }

    let mut lo_idx = 0usize;
    let mut hi_idx = total_steps;
    let mut best_eval = min_eval;

    while lo_idx <= hi_idx {
        let mid_idx = lo_idx + (hi_idx - lo_idx) / 2;
        let cand_sz = (min_sz + (mid_idx as u32) * step).min(max_sz);
        let ev = evaluate_pre_resolved_at_size(&resolved, spec, cand_sz);
        evaluations += 1;
        if ev.fits() {
            best_eval = ev;
            lo_idx = mid_idx + 1;
        } else {
            if mid_idx == 0 {
                break;
            }
            hi_idx = mid_idx - 1;
        }
    }

    FitTextResult {
        chosen_size_hundredths_pt: best_eval.font_size_hundredths_pt,
        overflowed_at_min: false,
        total_lines: best_eval.total_lines,
        max_line_width_emu: best_eval.max_line_width_emu,
        total_height_emu: best_eval.total_height_emu,
        evaluations,
    }
}

pub fn fit_text_font_size_hundredths_pt(
    text: &str,
    spec: &FitTextSpec,
    fonts: &mut FontRegistry,
) -> FitTextResult {
    let paras: Vec<FitParagraphSpec> = text
        .split('\n')
        .map(|line| FitParagraphSpec::plain(line.trim_end_matches('\r')))
        .collect();
    fit_paragraphs_font_size_hundredths_pt(&paras, spec, fonts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_search_fit_text_shrinks_monotonically_with_text_length() {
        let mut reg = FontRegistry::new();
        let spec =
            FitTextSpec::new("Calibri", Emu(2_743_200), Emu(914_400)).font_bounds_pt(6.0, 48.0);
        let short_res = fit_text_font_size_hundredths_pt("Q4 Summary", &spec, &mut reg);
        let long_res = fit_text_font_size_hundredths_pt(
            "Quarterly revenue expanded across North America, EMEA, and APAC enterprise segments while gross margin improved by 340 bps.",
            &spec,
            &mut reg,
        );
        assert!(short_res.chosen_size_hundredths_pt > long_res.chosen_size_hundredths_pt);
        assert!(!long_res.overflowed_at_min);
        assert!(long_res.evaluations <= 10);
    }
}
