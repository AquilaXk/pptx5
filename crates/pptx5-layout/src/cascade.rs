//! 9-Level Bit-Masked OOXML Text Style Cascade & XSS-Safe Hyperlink Resolver.

use pptx5_model::{
    BulletMode, BulletSizeSpec, CapsKind, Emu, FillStyle, MasterTextStyles, NineLevelStyleSheet,
    ParaPropMask, ParagraphModel, RawShapeStyle, RgbColor, RunPropMask, RunStylePatch, StrikeKind,
    StrokeStyle, TextAlign, TextSpacing, UnderlineKind,
};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct ResolvedRunStyle {
    pub font_size_hundredths_pt: u32,
    pub bold: bool,
    pub italic: bool,
    pub underline: UnderlineKind,
    pub strike: StrikeKind,
    pub caps: CapsKind,
    pub color: RgbColor,
    pub fill: FillStyle,
    pub stroke: Option<StrokeStyle>,
    pub highlight: Option<RgbColor>,
    pub latin_font: String,
    pub ea_font: Option<String>,
    pub sym_font: Option<String>,
    pub char_spacing_hundredths_pt: i32,
    pub baseline_100k: i32,
    pub hyperlink_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ResolvedParaStyle {
    pub level: u8,
    pub align: TextAlign,
    pub mar_l: Emu,
    pub mar_r: Emu,
    pub indent: Emu,
    pub line_spacing: Option<TextSpacing>,
    pub space_before: TextSpacing,
    pub space_after: TextSpacing,
    pub bullet_mode: BulletMode,
    pub bullet_color: Option<RgbColor>,
    pub bullet_size: BulletSizeSpec,
    pub bullet_font: Option<String>,
    pub def_tab_sz: Emu,
    pub rtl: bool,
    pub tab_stops: Vec<(Emu, TextAlign)>,
    pub base_run_patch: RunStylePatch,
}

pub struct TextStyleCascade<'a> {
    pub default_text_style: Option<&'a NineLevelStyleSheet>,
    pub master_tx_styles: Option<&'a MasterTextStyles>,
    pub master_placeholder: Option<&'a RawShapeStyle>,
    pub layout_placeholder: Option<&'a RawShapeStyle>,
    pub slide_shape: &'a RawShapeStyle,
    pub slide_rels: Option<&'a BTreeMap<String, (String, String)>>,
    pub theme_minor_font: &'a str,
    pub theme_major_font: &'a str,
}

impl<'a> TextStyleCascade<'a> {
    pub fn resolve_paragraph(&self, para: &ParagraphModel, para_idx: usize) -> ResolvedParaStyle {
        let lvl = para.level.min(8);
        let mut merged = para.p_style.clone();

        if let Some(ref shape_lst) = self.slide_shape.lst_style {
            merged.coalesce_from(shape_lst.level(lvl));
        }

        if let Some(lp) = self.layout_placeholder {
            if let Some(lp_para) = lp
                .paragraphs
                .get(para_idx)
                .or_else(|| lp.paragraphs.first())
            {
                if lp_para.level == lvl || lp.paragraphs.len() == 1 {
                    merged.coalesce_from(&lp_para.p_style);
                }
            }
            if let Some(ref lp_lst) = lp.lst_style {
                merged.coalesce_from(lp_lst.level(lvl));
            }
        }

        if let Some(mp) = self.master_placeholder {
            if let Some(mp_para) = mp
                .paragraphs
                .get(para_idx)
                .or_else(|| mp.paragraphs.first())
            {
                if mp_para.level == lvl || mp.paragraphs.len() == 1 {
                    merged.coalesce_from(&mp_para.p_style);
                }
            }
            if let Some(ref mp_lst) = mp.lst_style {
                merged.coalesce_from(mp_lst.level(lvl));
            }
        }

        if let Some(ref fam) = self.slide_shape.style_font_family {
            if !merged.def_rpr.mask.has(RunPropMask::LATIN_FONT) {
                merged.def_rpr.latin_font = Some(fam.clone());
                merged.def_rpr.mask.set(RunPropMask::LATIN_FONT);
            }
        }
        if let Some(clr) = self.slide_shape.style_font_color {
            if !merged.def_rpr.mask.has(RunPropMask::COLOR) {
                merged.def_rpr.color = Some(clr);
                merged.def_rpr.mask.set(RunPropMask::COLOR);
            }
            if !merged.def_rpr.mask.has(RunPropMask::TEXT_FILL) {
                merged.def_rpr.text_fill = Some(FillStyle::solid_opaque(clr));
                merged.def_rpr.mask.set(RunPropMask::TEXT_FILL);
            }
        }

        if let Some(mtx) = self.master_tx_styles {
            let ph_type = self
                .slide_shape
                .placeholder
                .as_ref()
                .and_then(|p| p.ph_type.as_deref())
                .or_else(|| {
                    self.layout_placeholder
                        .and_then(|lp| lp.placeholder.as_ref())
                        .and_then(|p| p.ph_type.as_deref())
                });
            let is_ph = self.slide_shape.placeholder.is_some();
            let sheet = mtx.select_for_placeholder(ph_type, is_ph);
            merged.coalesce_from(sheet.level(lvl));
        }

        if let Some(dts) = self.default_text_style {
            merged.coalesce_from(dts.level(lvl));
        }

        let is_title = self
            .slide_shape
            .placeholder
            .as_ref()
            .and_then(|p| p.ph_type.as_deref())
            .is_some_and(|t| t == "title" || t == "ctrTitle");
        let fallback_font = if is_title {
            self.theme_major_font
        } else {
            self.theme_minor_font
        };
        let fallback_sz = if is_title { 4400 } else { 1800 };

        if !merged.def_rpr.mask.has(RunPropMask::FONT_SIZE) {
            merged.def_rpr.font_size_hundredths_pt = fallback_sz;
            merged.def_rpr.mask.set(RunPropMask::FONT_SIZE);
        }
        if !merged.def_rpr.mask.has(RunPropMask::LATIN_FONT) {
            merged.def_rpr.latin_font = Some(fallback_font.to_string());
            merged.def_rpr.mask.set(RunPropMask::LATIN_FONT);
        }
        if !merged.def_rpr.mask.has(RunPropMask::COLOR) {
            merged.def_rpr.color = Some(RgbColor::BLACK);
            merged.def_rpr.mask.set(RunPropMask::COLOR);
        }

        let resolved_align = if merged.rtl && !merged.p_mask.has(ParaPropMask::ALIGN) {
            TextAlign::Right
        } else {
            merged.align
        };

        ResolvedParaStyle {
            level: lvl,
            align: resolved_align,
            mar_l: merged.mar_l,
            mar_r: merged.mar_r,
            indent: merged.indent,
            line_spacing: merged.line_spacing,
            space_before: merged
                .space_before
                .unwrap_or(TextSpacing::PointsHundredths(0)),
            space_after: merged
                .space_after
                .unwrap_or(TextSpacing::PointsHundredths(0)),
            bullet_mode: merged.bullet_mode.unwrap_or(BulletMode::None),
            bullet_color: merged.bullet_color,
            bullet_size: merged
                .bullet_size
                .unwrap_or(BulletSizeSpec::Percent100k(100_000)),
            bullet_font: merged.bullet_font,
            def_tab_sz: if merged.def_tab_sz.0 > 0 {
                merged.def_tab_sz
            } else {
                Emu(914_400)
            },
            rtl: merged.rtl,
            tab_stops: merged.tab_stops,
            base_run_patch: merged.def_rpr,
        }
    }

    pub fn resolve_run(
        &self,
        run_patch: &RunStylePatch,
        para_style: &ResolvedParaStyle,
    ) -> ResolvedRunStyle {
        let mut patch = run_patch.clone();
        patch.coalesce_from(&para_style.base_run_patch);

        let hyperlink_url = patch
            .hyperlink_rel_id
            .as_deref()
            .and_then(|rid| self.resolve_safe_hyperlink(rid, patch.hyperlink_action.as_deref()))
            .or_else(|| {
                patch
                    .hyperlink_action
                    .as_deref()
                    .and_then(sanitize_internal_action)
            });

        ResolvedRunStyle {
            font_size_hundredths_pt: patch.font_size_hundredths_pt.max(100),
            bold: patch.bold,
            italic: patch.italic,
            underline: patch.underline,
            strike: patch.strike,
            caps: patch.caps,
            color: patch.color.unwrap_or(RgbColor::BLACK),
            fill: patch
                .text_fill
                .unwrap_or_else(|| FillStyle::solid_opaque(patch.color.unwrap_or(RgbColor::BLACK))),
            stroke: patch.text_stroke,
            highlight: patch.highlight,
            latin_font: match patch.latin_font.as_deref() {
                None | Some("") | Some("+mn-lt") | Some("+mn-cs") => {
                    self.theme_minor_font.to_string()
                }
                Some("+mj-lt") | Some("+mj-cs") => self.theme_major_font.to_string(),
                Some(f) if f.starts_with("+mj") => self.theme_major_font.to_string(),
                Some(f) if f.starts_with("+mn") => self.theme_minor_font.to_string(),
                Some(f) => f.to_string(),
            },
            ea_font: patch.ea_font.and_then(|f| {
                let t = f.trim();
                if t.is_empty() || t.starts_with('+') {
                    None
                } else {
                    Some(f)
                }
            }),
            sym_font: patch.sym_font.and_then(|f| {
                let t = f.trim();
                if t.is_empty() || t.starts_with('+') {
                    None
                } else {
                    Some(f)
                }
            }),
            char_spacing_hundredths_pt: patch.char_spacing_hundredths_pt,
            baseline_100k: patch.baseline_100k,
            hyperlink_url,
        }
    }

    fn resolve_safe_hyperlink(&self, rel_id: &str, action: Option<&str>) -> Option<String> {
        let rels = self.slide_rels?;
        let (_rtype, target) = rels.get(rel_id)?;
        if let Some(act) = action {
            if let Some(internal) = sanitize_internal_action(act) {
                return Some(internal);
            }
        }
        sanitize_hyperlink_url(target)
    }
}

fn sanitize_internal_action(act: &str) -> Option<String> {
    let trimmed = act.trim();
    if trimmed.starts_with("ppaction://hlinksldjump") || trimmed.contains("slide") {
        Some("#slide-jump".to_string())
    } else {
        None
    }
}

pub fn sanitize_hyperlink_url(raw: &str) -> Option<String> {
    let t = raw.trim();
    if t.is_empty() {
        return None;
    }
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("javascript:")
        || lower.starts_with("data:")
        || lower.starts_with("vbscript:")
        || lower.starts_with("file:")
    {
        return None;
    }
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("mailto:")
        || lower.starts_with('#')
    {
        return Some(t.to_string());
    }
    if lower.contains("slides/slide") && lower.ends_with(".xml") {
        let digits: String = lower.chars().filter(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            return Some(format!("#slide{}", digits));
        }
    }
    None
}
