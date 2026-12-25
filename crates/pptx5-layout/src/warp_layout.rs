use crate::PositionedGlyph;
use pptx5_geom::{
    compile_custom_mapped_path_into_arena, compile_warped_path_into_arena, CmdOpcode, PathArena,
    TextWarpPreset, TextWarpSpec,
};
use pptx5_model::{Affine2D, AutofitMode, ParagraphModel, PlaceholderRef, TextAnchor};
use std::f64::consts::PI;

pub const PRESENTATIONML_DEFAULT_LINE_HEIGHT_RATIO: f64 = 1.19;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeaderFooterVisibility {
    pub show_sld_num: bool,
    pub show_dt: bool,
    pub show_hdr: bool,
    pub show_ftr: bool,
}

impl Default for HeaderFooterVisibility {
    fn default() -> Self {
        Self {
            show_sld_num: true,
            show_dt: true,
            show_hdr: true,
            show_ftr: true,
        }
    }
}

impl HeaderFooterVisibility {
    pub const ALL_VISIBLE: Self = Self {
        show_sld_num: true,
        show_dt: true,
        show_hdr: true,
        show_ftr: true,
    };

    pub const ALL_HIDDEN: Self = Self {
        show_sld_num: false,
        show_dt: false,
        show_hdr: false,
        show_ftr: false,
    };

    pub fn from_optional_flags(
        sld_num: Option<bool>,
        dt: Option<bool>,
        hdr: Option<bool>,
        ftr: Option<bool>,
    ) -> Self {
        Self {
            show_sld_num: sld_num.unwrap_or(true),
            show_dt: dt.unwrap_or(true),
            show_hdr: hdr.unwrap_or(true),
            show_ftr: ftr.unwrap_or(true),
        }
    }

    pub fn apply_override(
        self,
        sld_num: Option<bool>,
        dt: Option<bool>,
        hdr: Option<bool>,
        ftr: Option<bool>,
    ) -> Self {
        Self {
            show_sld_num: sld_num.unwrap_or(self.show_sld_num),
            show_dt: dt.unwrap_or(self.show_dt),
            show_hdr: hdr.unwrap_or(self.show_hdr),
            show_ftr: ftr.unwrap_or(self.show_ftr),
        }
    }

    pub fn allows_placeholder_type(self, ph_type: Option<&str>) -> bool {
        let t = match ph_type {
            Some(s) => s.trim(),
            None => return true,
        };
        if t.eq_ignore_ascii_case("sldNum") {
            return self.show_sld_num;
        }
        if t.eq_ignore_ascii_case("dt") {
            return self.show_dt;
        }
        if t.eq_ignore_ascii_case("hdr") {
            return self.show_hdr;
        }
        if t.eq_ignore_ascii_case("ftr") {
            return self.show_ftr;
        }
        true
    }

    pub fn allows_placeholder_ref(self, ph: Option<&PlaceholderRef>) -> bool {
        match ph {
            Some(p) => self.allows_placeholder_type(p.ph_type.as_deref()),
            None => true,
        }
    }

    pub fn to_ooxml_hf_attributes(self) -> Vec<(&'static str, &'static str)> {
        let mut attrs = Vec::new();
        if !self.show_sld_num {
            attrs.push(("sldNum", "0"));
        }
        if !self.show_dt {
            attrs.push(("dt", "0"));
        }
        if !self.show_hdr {
            attrs.push(("hdr", "0"));
        }
        if !self.show_ftr {
            attrs.push(("ftr", "0"));
        }
        attrs
    }
}

#[derive(Debug, Clone, Default)]
pub struct SlideFieldContext {
    pub slide_number: u32,
    pub datetime_text: Option<String>,
    pub header_text: Option<String>,
    pub footer_text: Option<String>,
    pub visibility: HeaderFooterVisibility,
}

impl SlideFieldContext {
    pub fn for_slide(slide_number: u32) -> Self {
        Self {
            slide_number,
            datetime_text: None,
            header_text: None,
            footer_text: None,
            visibility: HeaderFooterVisibility::ALL_VISIBLE,
        }
    }

    pub fn with_visibility(mut self, visibility: HeaderFooterVisibility) -> Self {
        self.visibility = visibility;
        self
    }

    pub fn resolve_paragraphs(&self, paragraphs: &[ParagraphModel]) -> Vec<ParagraphModel> {
        let mut out = Vec::with_capacity(paragraphs.len());
        for p in paragraphs {
            let mut cloned_p = p.clone();
            for run in &mut cloned_p.runs {
                if let Some(ref ft) = run.field_type {
                    run.text = format_ooxml_field_value(
                        ft,
                        &run.text,
                        self.slide_number,
                        self.datetime_text.as_deref(),
                        self.header_text.as_deref(),
                        self.footer_text.as_deref(),
                    );
                }
            }
            out.push(cloned_p);
        }
        out
    }
}

#[inline]
pub fn compute_ooxml_metric_line_height(
    ascender_emu: f64,
    descender_emu: f64,
    line_gap_emu: f64,
    font_size_emu: f64,
) -> f64 {
    let raw_metric = ascender_emu + descender_emu + line_gap_emu;
    let floor_metric = font_size_emu * PRESENTATIONML_DEFAULT_LINE_HEIGHT_RATIO;
    if raw_metric < font_size_emu * 1.05 {
        floor_metric
    } else {
        raw_metric.max(font_size_emu * 1.12)
    }
}

#[inline]
pub fn resolve_vertical_insets_for_overflow(
    box_h_emu: f64,
    ins_t_emu: f64,
    ins_b_emu: f64,
    used_content_h_emu: f64,
    anchor: TextAnchor,
) -> (f64, f64) {
    let inner_h = (box_h_emu - ins_t_emu - ins_b_emu).max(0.0);
    if used_content_h_emu <= inner_h || (ins_t_emu + ins_b_emu) <= 1e-6 {
        return (ins_t_emu, inner_h);
    }
    if used_content_h_emu <= box_h_emu {
        let rem = (box_h_emu - used_content_h_emu).max(0.0);
        let sum_ins = (ins_t_emu + ins_b_emu).max(1.0);
        let collapsed_t = rem * (ins_t_emu / sum_ins);
        return (collapsed_t, used_content_h_emu);
    }
    match anchor {
        TextAnchor::Top => (0.0, box_h_emu.max(0.0)),
        TextAnchor::Middle => (0.0, box_h_emu.max(0.0)),
        TextAnchor::Bottom => (0.0, box_h_emu.max(0.0)),
    }
}

fn collect_glyph_ink_bounds(
    glyphs: &[PositionedGlyph],
    arena: &PathArena,
    inv_body: &Affine2D,
) -> Option<(Vec<Affine2D>, f64, f64, f64, f64)> {
    let mut glyph_body_affines: Vec<Affine2D> = Vec::with_capacity(glyphs.len());
    let mut ink_min_x = f64::INFINITY;
    let mut ink_max_x = f64::NEG_INFINITY;
    let mut ink_min_y = f64::INFINITY;
    let mut ink_max_y = f64::NEG_INFINITY;

    for g in glyphs.iter() {
        let in_body = inv_body.compose(&g.local_affine_emu);
        for sp in arena.subpaths_of(g.path_ref) {
            for cmd in arena.cmds_of(*sp) {
                let n = match cmd.opcode {
                    CmdOpcode::MoveTo | CmdOpcode::LineTo => 2,
                    CmdOpcode::QuadTo => 4,
                    CmdOpcode::CubicTo => 6,
                    CmdOpcode::DmlArcTo => 8,
                    CmdOpcode::Close => 0,
                };
                if n >= 2 {
                    let c = arena.coords_at(cmd.coord_offset, n);
                    let (px, py) = if n == 8 {
                        (c[6], c[7])
                    } else {
                        (c[n - 2], c[n - 1])
                    };
                    let (bx, by) = in_body.apply(px, py);
                    if bx.is_finite() && by.is_finite() {
                        ink_min_x = ink_min_x.min(bx);
                        ink_max_x = ink_max_x.max(bx);
                        ink_min_y = ink_min_y.min(by);
                        ink_max_y = ink_max_y.max(by);
                    }
                }
            }
        }
        glyph_body_affines.push(in_body);
    }

    if !ink_min_x.is_finite() || !ink_min_y.is_finite() {
        return None;
    }
    Some((
        glyph_body_affines,
        ink_min_x,
        ink_min_y,
        ink_max_x,
        ink_max_y,
    ))
}

pub fn warp_positioned_glyphs_in_arena(
    glyphs: &mut [PositionedGlyph],
    arena: &mut PathArena,
    spec: TextWarpSpec,
    autofit: AutofitMode,
    body_affine: &Affine2D,
    frame_w: f64,
    frame_h: f64,
) {
    if !spec.is_active() || glyphs.is_empty() || frame_w <= 1.0 || frame_h <= 1.0 {
        return;
    }
    if matches!(autofit, AutofitMode::ShapeAutofit) {
        return;
    }

    let inv_body = match body_affine.inverse() {
        Some(v) => v,
        None => return,
    };

    let (glyph_body_affines, ink_min_x, ink_min_y, ink_max_x, ink_max_y) =
        match collect_glyph_ink_bounds(glyphs, arena, &inv_body) {
            Some(v) => v,
            None => return,
        };

    let ink_span_w = (ink_max_x - ink_min_x).max(12_700.0);
    let ink_span_h = (ink_max_y - ink_min_y).max(12_700.0);

    if spec.preset.is_polar_single_guide() {
        warp_polar_single_guide_glyphs(
            glyphs,
            arena,
            &glyph_body_affines,
            ink_min_x,
            ink_min_y,
            ink_span_w,
            ink_span_h,
            spec,
            body_affine,
            frame_w,
            frame_h,
        );
        return;
    }

    if matches!(
        spec.preset,
        TextWarpPreset::TextDeflateInflate
            | TextWarpPreset::TextDeflateInflateDeflate
            | TextWarpPreset::TextRingInside
            | TextWarpPreset::TextRingOutside
    ) {
        warp_multiline_envelope_or_ring_glyphs(
            glyphs,
            arena,
            &glyph_body_affines,
            ink_min_x,
            ink_min_y,
            ink_span_w,
            ink_span_h,
            spec,
            body_affine,
            frame_w,
            frame_h,
        );
        return;
    }

    let target_w = frame_w.max(12_700.0);
    let target_h = frame_h.max(12_700.0);

    for (g, in_body) in glyphs.iter_mut().zip(glyph_body_affines.iter()) {
        let orig_ref = g.path_ref;
        if orig_ref.sub_len == 0 {
            continue;
        }
        let warped_ref = compile_warped_path_into_arena(
            arena,
            orig_ref,
            |px, py| in_body.apply(px, py),
            ink_min_x,
            ink_min_y,
            ink_span_w,
            ink_span_h,
            spec,
            target_w,
            target_h,
        );
        if warped_ref.sub_len > 0 {
            g.path_ref = warped_ref;
            g.local_affine_emu = *body_affine;
        }
    }
}

fn cluster_glyph_lines(
    glyphs: &[PositionedGlyph],
    arena: &PathArena,
    glyph_body_affines: &[Affine2D],
) -> Vec<(usize, f64, f64, f64, f64)> {
    // Returns per-glyph (line_idx, line_min_x, line_max_x, line_min_y, line_max_y)
    let mut boxes: Vec<(f64, f64, f64, f64)> = Vec::with_capacity(glyphs.len());
    for (g, in_body) in glyphs.iter().zip(glyph_body_affines.iter()) {
        let mut gx0 = f64::INFINITY;
        let mut gx1 = f64::NEG_INFINITY;
        let mut gy0 = f64::INFINITY;
        let mut gy1 = f64::NEG_INFINITY;
        for sp in arena.subpaths_of(g.path_ref) {
            for cmd in arena.cmds_of(*sp) {
                let n = match cmd.opcode {
                    CmdOpcode::MoveTo | CmdOpcode::LineTo => 2,
                    CmdOpcode::QuadTo => 4,
                    CmdOpcode::CubicTo => 6,
                    CmdOpcode::DmlArcTo => 8,
                    CmdOpcode::Close => 0,
                };
                if n >= 2 {
                    let c = arena.coords_at(cmd.coord_offset, n);
                    let (px, py) = if n == 8 {
                        (c[6], c[7])
                    } else {
                        (c[n - 2], c[n - 1])
                    };
                    let (bx, by) = in_body.apply(px, py);
                    if bx.is_finite() && by.is_finite() {
                        gx0 = gx0.min(bx);
                        gx1 = gx1.max(bx);
                        gy0 = gy0.min(by);
                        gy1 = gy1.max(by);
                    }
                }
            }
        }
        boxes.push((gx0, gx1, gy0, gy1));
    }

    let mut line_bands: Vec<(f64, f64, f64, f64)> = Vec::new();
    let mut assigned = vec![0usize; glyphs.len()];

    for (idx, &(gx0, gx1, gy0, gy1)) in boxes.iter().enumerate() {
        if !gy0.is_finite() || !gy1.is_finite() {
            continue;
        }
        let g_cy = 0.5 * (gy0 + gy1);
        let g_h = (gy1 - gy0).max(12_700.0);
        let mut found = None;
        for (li, band) in line_bands.iter_mut().enumerate() {
            let b_cy = 0.5 * (band.2 + band.3);
            let b_h = (band.3 - band.2).max(g_h);
            if (g_cy - b_cy).abs() <= b_h * 0.65 {
                band.0 = band.0.min(gx0);
                band.1 = band.1.max(gx1);
                band.2 = band.2.min(gy0);
                band.3 = band.3.max(gy1);
                found = Some(li);
                break;
            }
        }
        if let Some(li) = found {
            assigned[idx] = li;
        } else {
            let li = line_bands.len();
            line_bands.push((gx0, gx1, gy0, gy1));
            assigned[idx] = li;
        }
    }

    // Sort bands top-to-bottom
    let mut order: Vec<usize> = (0..line_bands.len()).collect();
    order.sort_by(|&a, &b| {
        line_bands[a]
            .2
            .partial_cmp(&line_bands[b].2)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut remap = vec![0usize; line_bands.len()];
    for (new_idx, &old_idx) in order.iter().enumerate() {
        remap[old_idx] = new_idx;
    }

    assigned
        .iter()
        .map(|&old_li| {
            let b = line_bands
                .get(old_li)
                .copied()
                .unwrap_or((0.0, 12_700.0, 0.0, 12_700.0));
            (remap.get(old_li).copied().unwrap_or(0), b.0, b.1, b.2, b.3)
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn warp_multiline_envelope_or_ring_glyphs(
    glyphs: &mut [PositionedGlyph],
    arena: &mut PathArena,
    glyph_body_affines: &[Affine2D],
    ink_min_x: f64,
    ink_min_y: f64,
    ink_span_w: f64,
    ink_span_h: f64,
    spec: TextWarpSpec,
    body_affine: &Affine2D,
    frame_w: f64,
    frame_h: f64,
) {
    let line_info = cluster_glyph_lines(glyphs, arena, glyph_body_affines);
    let line_count = line_info.iter().map(|t| t.0 + 1).max().unwrap_or(1);
    let (a1, _) = spec.resolved_adjustments();

    for ((g, in_body), &(li, lx0, lx1, ly0, ly1)) in glyphs
        .iter_mut()
        .zip(glyph_body_affines.iter())
        .zip(line_info.iter())
    {
        let orig_ref = g.path_ref;
        if orig_ref.sub_len == 0 {
            continue;
        }
        let lw = (lx1 - lx0).max(12_700.0);
        let lh = (ly1 - ly0).max(12_700.0);

        let warped_ref = match spec.preset {
            TextWarpPreset::TextRingInside | TextWarpPreset::TextRingOutside => {
                // True 3D perspective ring: map full text around an elliptical ring
                // front half (0..0.5) arches along bottom/front, back half (0.5..1.0) along top/back
                let inside = spec.preset == TextWarpPreset::TextRingInside;
                let cx = frame_w * 0.5;
                let cy = frame_h * 0.5;
                let rx = frame_w * 0.42;
                let ry = frame_h * 0.31;
                let band_h = frame_h * 0.38;
                compile_custom_mapped_path_into_arena(
                    arena,
                    orig_ref,
                    |px, py| in_body.apply(px, py),
                    ink_span_w,
                    |ix, iy| {
                        let u_raw = ((ix - ink_min_x) / ink_span_w).clamp(0.0, 1.0);
                        let v_raw = ((iy - ink_min_y) / ink_span_h).clamp(0.0, 1.0);
                        let theta = if inside {
                            PI + u_raw * 2.0 * PI
                        } else {
                            u_raw * 2.0 * PI
                        };
                        let x_pt = cx + rx * theta.cos();
                        // Depth factor: +1 in front, -1 in back
                        let depth = theta.sin();
                        let scale_h = 0.78 + 0.22 * depth;
                        let y_center = cy + ry * depth;
                        let y_pt = y_center + (v_raw - 0.5) * band_h * scale_h;
                        (x_pt.clamp(0.0, frame_w), y_pt.clamp(0.0, frame_h))
                    },
                )
            }
            TextWarpPreset::TextDeflateInflate => {
                // OOXML 2-line deflate-top / inflate-bottom envelope
                let amp = ((a1 as f64) / 100_000.0).clamp(0.10, 0.34);
                compile_custom_mapped_path_into_arena(
                    arena,
                    orig_ref,
                    |px, py| in_body.apply(px, py),
                    lw,
                    |ix, iy| {
                        let u = ((ix - lx0) / lw).clamp(0.0, 1.0);
                        let lv = ((iy - ly0) / lh).clamp(0.0, 1.0);
                        let arch = (u * PI).sin();
                        let mid = 0.48 - amp * arch;
                        let (yt, yb) = if line_count <= 1 {
                            (0.02, 0.98 - amp * 0.5 * (1.0 - arch))
                        } else if li == 0 {
                            (0.02, (mid - 0.03).max(0.16))
                        } else {
                            ((mid + 0.03).min(0.84), 0.98)
                        };
                        let x_pt = (0.04 + 0.92 * u) * frame_w;
                        let y_pt = (yt + (yb - yt) * lv) * frame_h;
                        (x_pt.clamp(0.0, frame_w), y_pt.clamp(0.0, frame_h))
                    },
                )
            }
            _ => compile_warped_path_into_arena(
                arena,
                orig_ref,
                |px, py| in_body.apply(px, py),
                ink_min_x,
                ink_min_y,
                ink_span_w,
                ink_span_h,
                spec,
                frame_w,
                frame_h,
            ),
        };
        if warped_ref.sub_len > 0 {
            g.path_ref = warped_ref;
            g.local_affine_emu = *body_affine;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn warp_polar_single_guide_glyphs(
    glyphs: &mut [PositionedGlyph],
    arena: &mut PathArena,
    glyph_body_affines: &[Affine2D],
    ink_min_x: f64,
    ink_min_y: f64,
    ink_span_w: f64,
    ink_span_h: f64,
    spec: TextWarpSpec,
    body_affine: &Affine2D,
    frame_w: f64,
    frame_h: f64,
) {
    let line_info = cluster_glyph_lines(glyphs, arena, glyph_body_affines);
    let line_count = line_info.iter().map(|t| t.0 + 1).max().unwrap_or(1);

    let cx = frame_w * 0.5;
    let cy = frame_h * 0.5;
    let single_line_h = (ink_span_h / (line_count as f64))
        .min(frame_h * 0.34)
        .max(12_700.0);
    let half_h = single_line_h * 0.5;
    // Strictly clamp radii inside the shape box so outer glyph edges NEVER escape y < 0 or collide with headings
    let rx_mid = (frame_w * 0.5 - half_h * 1.12).max(frame_w * 0.16);
    let ry_mid = (frame_h * 0.5 - half_h * 1.12).max(frame_h * 0.16);
    let r_eff = (0.5 * (rx_mid + ry_mid)).max(12_700.0);
    let (a1, _) = spec.resolved_adjustments();
    let adj_rad = (a1 as f64) * (PI / 10_800_000.0);

    // Multi-line TextButton: line 0 arches along top, middle lines stay straight centered, last line arches along bottom
    if spec.preset == TextWarpPreset::TextButton && line_count >= 2 {
        for ((g, in_body), &(li, lx0, lx1, ly0, ly1)) in glyphs
            .iter_mut()
            .zip(glyph_body_affines.iter())
            .zip(line_info.iter())
        {
            let orig_ref = g.path_ref;
            if orig_ref.sub_len == 0 {
                continue;
            }
            let lw = (lx1 - lx0).max(12_700.0);
            let lh = (ly1 - ly0).max(12_700.0);
            let line_half_h = (lh * 0.5).min(frame_h * 0.16);
            let btn_rx = (frame_w * 0.46 - line_half_h).max(frame_w * 0.20);
            let btn_ry = (frame_h * 0.48 - line_half_h).max(frame_h * 0.20);
            let arc_span = (lw / btn_rx.max(1.0)).clamp(0.45, PI * 0.68);

            let warped_ref = compile_custom_mapped_path_into_arena(
                arena,
                orig_ref,
                |px, py| in_body.apply(px, py),
                lw,
                |ix, iy| {
                    let u = ((ix - lx0) / lw).clamp(0.0, 1.0);
                    let v_centered = ((iy - ly0) / lh) - 0.5;
                    let off_n = v_centered * (line_half_h * 2.0);
                    if li == 0 {
                        let theta = -PI * 0.5 - arc_span * 0.5 + u * arc_span;
                        let bx = cx + btn_rx * theta.cos();
                        let by = cy + btn_ry * theta.sin();
                        let nx_r = theta.cos() / btn_rx.max(1.0);
                        let ny_r = theta.sin() / btn_ry.max(1.0);
                        let nl = nx_r.hypot(ny_r).max(1e-12);
                        let (nx, ny) = (-nx_r / nl, -ny_r / nl);
                        (
                            (bx + nx * off_n).clamp(0.0, frame_w),
                            (by + ny * off_n).clamp(0.0, frame_h),
                        )
                    } else if li + 1 == line_count {
                        let theta = PI * 0.5 + arc_span * 0.5 - u * arc_span;
                        let bx = cx + btn_rx * theta.cos();
                        let by = cy + btn_ry * theta.sin();
                        let nx_r = theta.cos() / btn_rx.max(1.0);
                        let ny_r = theta.sin() / btn_ry.max(1.0);
                        let nl = nx_r.hypot(ny_r).max(1e-12);
                        let (nx, ny) = (nx_r / nl, ny_r / nl);
                        (
                            (bx + nx * off_n).clamp(0.0, frame_w),
                            (by + ny * off_n).clamp(0.0, frame_h),
                        )
                    } else {
                        let mid_w = lw.min(frame_w * 0.72);
                        let mx = cx - mid_w * 0.5 + u * mid_w;
                        let my = cy + off_n;
                        (mx.clamp(0.0, frame_w), my.clamp(0.0, frame_h))
                    }
                },
            );
            if warped_ref.sub_len > 0 {
                g.path_ref = warped_ref;
                g.local_affine_emu = *body_affine;
            }
        }
        return;
    }

    let natural_delta = (ink_span_w / r_eff).clamp(0.45, 1.85 * PI);

    for (g, in_body) in glyphs.iter_mut().zip(glyph_body_affines.iter()) {
        let orig_ref = g.path_ref;
        if orig_ref.sub_len == 0 {
            continue;
        }
        let warped_ref = compile_custom_mapped_path_into_arena(
            arena,
            orig_ref,
            |px, py| in_body.apply(px, py),
            ink_span_w,
            |ix, iy| {
                let u = ((ix - ink_min_x) / ink_span_w).clamp(0.0, 1.0);
                let v_centered = ((iy - ink_min_y) / ink_span_h) - 0.5;
                let offset_n = v_centered * (half_h * 2.0);

                let (theta, outward_sign) = match spec.preset {
                    TextWarpPreset::TextArchUp => {
                        let span = natural_delta.min(PI * 0.92);
                        (-PI * 0.5 - span * 0.5 + u * span, -1.0)
                    }
                    TextWarpPreset::TextArchDown => {
                        let span = natural_delta.min(PI * 0.92);
                        (PI * 0.5 + span * 0.5 - u * span, 1.0)
                    }
                    TextWarpPreset::TextButton => {
                        let span = natural_delta.min(PI * 0.86);
                        (-PI * 0.5 - span * 0.5 + u * span, -1.0)
                    }
                    _ => {
                        let center = adj_rad;
                        let span = natural_delta.min(1.85 * PI);
                        (center - span * 0.5 + u * span, -1.0)
                    }
                };

                let base_x = cx + rx_mid * theta.cos();
                let base_y = cy + ry_mid * theta.sin();
                let nx_raw = theta.cos() / rx_mid.max(1.0);
                let ny_raw = theta.sin() / ry_mid.max(1.0);
                let n_len = nx_raw.hypot(ny_raw).max(1e-12);
                let nx = (nx_raw / n_len) * outward_sign;
                let ny = (ny_raw / n_len) * outward_sign;

                (
                    (base_x + nx * offset_n).clamp(0.0, frame_w),
                    (base_y + ny * offset_n).clamp(0.0, frame_h),
                )
            },
        );
        if warped_ref.sub_len > 0 {
            g.path_ref = warped_ref;
            g.local_affine_emu = *body_affine;
        }
    }
}

pub fn format_ooxml_field_value(
    field_type: &str,
    fallback_text: &str,
    slide_number: u32,
    custom_dt: Option<&str>,
    custom_hdr: Option<&str>,
    custom_ftr: Option<&str>,
) -> String {
    let ft = field_type.trim();
    if ft.eq_ignore_ascii_case("slidenum") || ft.eq_ignore_ascii_case("sldnum") {
        return slide_number.to_string();
    }
    if ft.eq_ignore_ascii_case("header") || ft.eq_ignore_ascii_case("hdr") {
        if let Some(h) = custom_hdr {
            if !h.is_empty() {
                return h.to_string();
            }
        }
        return fallback_text.to_string();
    }
    if ft.eq_ignore_ascii_case("footer") || ft.eq_ignore_ascii_case("ftr") {
        if let Some(f) = custom_ftr {
            if !f.is_empty() {
                return f.to_string();
            }
        }
        return fallback_text.to_string();
    }
    let ft_lower = ft.to_ascii_lowercase();
    if ft_lower.starts_with("datetime") {
        if !fallback_text.trim().is_empty() {
            return fallback_text.to_string();
        }
        if let Some(dt) = custom_dt {
            if !dt.is_empty() {
                return dt.to_string();
            }
        }
        return match ft_lower.as_str() {
            "datetime1" | "datetimefigureout" => "12/23/2026".to_string(),
            "datetime2" => "Wednesday, December 23, 2026".to_string(),
            "datetime3" => "23 December 2026".to_string(),
            "datetime4" => "December 23, 2026".to_string(),
            "datetime5" => "23-Dec-26".to_string(),
            "datetime6" => "December 2026".to_string(),
            "datetime7" => "Dec-26".to_string(),
            "datetime8" => "12/23/2026 4:42 PM".to_string(),
            "datetime9" => "12/23/2026 4:42:56 PM".to_string(),
            "datetime10" => "16:42".to_string(),
            "datetime11" => "16:42:56".to_string(),
            "datetime12" => "4:42 PM".to_string(),
            "datetime13" => "4:42:56 PM".to_string(),
            _ => "2026-12-23".to_string(),
        };
    }
    fallback_text.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_formatter_resolves_slidenum_and_all_13_datetime_codes() {
        assert_eq!(
            format_ooxml_field_value("slidenum", "<#>", 14, None, None, None),
            "14"
        );
        for idx in 1..=13 {
            let code = format!("datetime{}", idx);
            let out = format_ooxml_field_value(&code, "", 1, None, None, None);
            assert!(!out.is_empty());
        }
        assert_eq!(
            format_ooxml_field_value("datetime1", "2025-05-01", 1, None, None, None),
            "2025-05-01"
        );
        assert_eq!(
            format_ooxml_field_value("footer", "Draft", 2, None, None, Some("Confidential")),
            "Confidential"
        );
    }

    #[test]
    fn header_footer_visibility_cascade_and_placeholder_gating() {
        let master = HeaderFooterVisibility::from_optional_flags(
            Some(true),
            Some(true),
            Some(false),
            Some(true),
        );
        let layout = master.apply_override(None, Some(false), None, None);
        let slide = layout.apply_override(Some(false), None, None, Some(true));
        assert!(!slide.allows_placeholder_type(Some("sldNum")));
        assert!(!slide.allows_placeholder_type(Some("dt")));
        assert!(!slide.allows_placeholder_type(Some("hdr")));
        assert!(slide.allows_placeholder_type(Some("ftr")));
        assert!(slide.allows_placeholder_type(Some("title")));
    }

    #[test]
    fn vertical_inset_overflow_collapses_symmetrically() {
        let (t0, h0) =
            resolve_vertical_insets_for_overflow(1000.0, 100.0, 100.0, 600.0, TextAnchor::Top);
        assert!((t0 - 100.0).abs() < 1e-6 && (h0 - 800.0).abs() < 1e-6);

        let (t1, h1) =
            resolve_vertical_insets_for_overflow(1000.0, 100.0, 100.0, 900.0, TextAnchor::Top);
        assert!((t1 - 50.0).abs() < 1e-6 && (h1 - 900.0).abs() < 1e-6);

        let (t2, h2) =
            resolve_vertical_insets_for_overflow(1000.0, 100.0, 100.0, 1200.0, TextAnchor::Middle);
        assert!(t2.abs() < 1e-6 && (h2 - 1000.0).abs() < 1e-6);
    }
}
