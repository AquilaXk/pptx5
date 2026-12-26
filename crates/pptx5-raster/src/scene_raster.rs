use crate::*;
use pptx5_geom::{FlattenedContour, PathArena, SubpathShade};
use pptx5_layout::{
    ChartPrimitive, CompiledChart, CompiledSceneNode, CompiledTable, CompiledTextLayout,
    DecorationKind, TextDecorationQuad,
};
use pptx5_model::{
    Affine2D, ArrowEndKind, ArrowShape, BlipColorEffects, BlipFillSpec, CompoundLineKind,
    DashPreset, Emu, FillStyle, PackedRgba, PixelScissor, RgbColor, StrokeStyle, UnderlineKind,
};
use shape3d_shader::render_3d_shape_subpath;
use std::collections::HashMap;
use std::f64::consts::PI;

fn arrow_retract_px(kind: ArrowEndKind, stroke_w: f64) -> f64 {
    match kind.unpack() {
        None => 0.0,
        Some((shape, _wm, lm)) => {
            let len_px = (stroke_w * lm).max(5.5);
            match shape {
                ArrowShape::Triangle => len_px * 0.82,
                ArrowShape::Stealth => len_px * 0.62,
                ArrowShape::Diamond | ArrowShape::Oval => len_px * 0.45,
                ArrowShape::OpenArrow => stroke_w * 0.35,
            }
        }
    }
}

pub(crate) fn extrude_stroke_edges(
    contours: &[FlattenedContour],
    affine_px: &Affine2D,
    stroke: &StrokeStyle,
    scale_emu_to_px: f64,
) -> Vec<DirectedEdge> {
    let width_px = (stroke.width.0 as f64 * scale_emu_to_px).max(1.0);
    let half_w = width_px * 0.5;
    let mut dash_buf = [0.0f64; 8];
    let dash_mults = stroke.dash.dynamic_multipliers(&mut dash_buf);
    let dash_lens: Vec<f64> = dash_mults.iter().map(|m| (m * width_px).max(1.0)).collect();

    let mut stroke_polys: Vec<FlattenedContour> = Vec::new();

    for c in contours {
        if c.points.len() < 2 {
            continue;
        }
        let orig_pts: Vec<(f64, f64)> = c
            .points
            .iter()
            .map(|&(x, y)| affine_px.apply(x, y))
            .collect();
        let mut world_pts = orig_pts.clone();

        if !c.closed && world_pts.len() >= 2 {
            let r_head = arrow_retract_px(stroke.head_end, width_px);
            if r_head > 0.0 {
                let dx = world_pts[1].0 - world_pts[0].0;
                let dy = world_pts[1].1 - world_pts[0].1;
                let d = dx.hypot(dy);
                if d > r_head + 0.5 {
                    world_pts[0].0 += (dx / d) * r_head;
                    world_pts[0].1 += (dy / d) * r_head;
                }
            }
            let r_tail = arrow_retract_px(stroke.tail_end, width_px);
            if r_tail > 0.0 {
                let n = world_pts.len();
                let dx = world_pts[n - 2].0 - world_pts[n - 1].0;
                let dy = world_pts[n - 2].1 - world_pts[n - 1].1;
                let d = dx.hypot(dy);
                if d > r_tail + 0.5 {
                    world_pts[n - 1].0 += (dx / d) * r_tail;
                    world_pts[n - 1].1 += (dy / d) * r_tail;
                }
            }
        }

        if let DashPreset::Compound(cmpd) = stroke.dash {
            let bands: &[(f64, f64)] = match cmpd {
                CompoundLineKind::Single => &[(0.0, 0.5)],
                CompoundLineKind::Double => &[(-0.33, 0.17), (0.33, 0.17)],
                CompoundLineKind::ThickThin => &[(-0.25, 0.25), (0.375, 0.125)],
                CompoundLineKind::ThinThick => &[(-0.375, 0.125), (0.25, 0.25)],
                CompoundLineKind::Triple => &[(-0.4, 0.1), (0.0, 0.1), (0.4, 0.1)],
            };
            for win in world_pts.windows(2) {
                let dx = win[1].0 - win[0].0;
                let dy = win[1].1 - win[0].1;
                let seg_len = dx.hypot(dy);
                if seg_len < 1e-5 {
                    continue;
                }
                let nx = -dy / seg_len;
                let ny = dx / seg_len;
                for &(off_ratio, hw_ratio) in bands {
                    let ox = nx * off_ratio * width_px;
                    let oy = ny * off_ratio * width_px;
                    let hw = (hw_ratio * width_px).max(0.5);
                    if let Some(quad) = segment_quad(
                        (win[0].0 + ox, win[0].1 + oy),
                        (win[1].0 + ox, win[1].1 + oy),
                        hw,
                    ) {
                        stroke_polys.push(quad);
                    }
                }
            }
        } else if dash_lens.is_empty() {
            for win in world_pts.windows(2) {
                if let Some(quad) = segment_quad(win[0], win[1], half_w) {
                    stroke_polys.push(quad);
                }
            }
        } else {
            let mut pat_idx = 0usize;
            let mut pat_rem = dash_lens[0];
            let mut draw_on = true;

            for win in world_pts.windows(2) {
                let (mut ax, mut ay) = win[0];
                let (bx, by) = win[1];
                let dx = bx - ax;
                let dy = by - ay;
                let mut seg_rem = dx.hypot(dy);
                if seg_rem < 1e-5 {
                    continue;
                }
                let ux = dx / seg_rem;
                let uy = dy / seg_rem;
                while seg_rem > 1e-5 {
                    let step = seg_rem.min(pat_rem);
                    let nx = ax + ux * step;
                    let ny = ay + uy * step;
                    if draw_on {
                        if let Some(quad) = segment_quad((ax, ay), (nx, ny), half_w) {
                            stroke_polys.push(quad);
                        }
                    }
                    ax = nx;
                    ay = ny;
                    seg_rem -= step;
                    pat_rem -= step;
                    if pat_rem <= 1e-5 {
                        pat_idx = (pat_idx + 1) % dash_lens.len();
                        pat_rem = dash_lens[pat_idx];
                        draw_on = !draw_on;
                    }
                }
            }
        }

        if !c.closed && orig_pts.len() >= 2 {
            if stroke.head_end != ArrowEndKind::None {
                append_arrowhead(
                    &mut stroke_polys,
                    orig_pts[0],
                    orig_pts[1],
                    true,
                    stroke.head_end,
                    width_px,
                );
            }
            if stroke.tail_end != ArrowEndKind::None {
                let n = orig_pts.len();
                append_arrowhead(
                    &mut stroke_polys,
                    orig_pts[n - 2],
                    orig_pts[n - 1],
                    false,
                    stroke.tail_end,
                    width_px,
                );
            }
        }
    }

    build_directed_edges(&stroke_polys, &Affine2D::IDENTITY)
}

fn segment_quad(p0: (f64, f64), p1: (f64, f64), half_w: f64) -> Option<FlattenedContour> {
    let dx = p1.0 - p0.0;
    let dy = p1.1 - p0.1;
    let len = dx.hypot(dy);
    if len < 1e-5 {
        return None;
    }
    let nx = (-dy / len) * half_w;
    let ny = (dx / len) * half_w;
    Some(FlattenedContour {
        points: vec![
            (p0.0 + nx, p0.1 + ny),
            (p1.0 + nx, p1.1 + ny),
            (p1.0 - nx, p1.1 - ny),
            (p0.0 - nx, p0.1 - ny),
        ],
        closed: true,
    })
}

fn append_arrowhead(
    out: &mut Vec<FlattenedContour>,
    from: (f64, f64),
    to: (f64, f64),
    at_start: bool,
    kind: ArrowEndKind,
    stroke_w: f64,
) {
    let (shape, wm, lm) = match kind.unpack() {
        Some(v) => v,
        None => return,
    };
    let (tip, back) = if at_start { (from, to) } else { (to, from) };
    let dx = tip.0 - back.0;
    let dy = tip.1 - back.1;
    let len = dx.hypot(dy);
    if len < 1e-5 {
        return;
    }
    let ux = dx / len;
    let uy = dy / len;
    let nx = -uy;
    let ny = ux;
    let len_px = (stroke_w * lm).max(5.5);
    let half_wing = ((stroke_w * wm).max(5.5)) * 0.5;

    match shape {
        ArrowShape::Triangle => {
            out.push(FlattenedContour {
                points: vec![
                    tip,
                    (
                        tip.0 - ux * len_px + nx * half_wing,
                        tip.1 - uy * len_px + ny * half_wing,
                    ),
                    (
                        tip.0 - ux * len_px - nx * half_wing,
                        tip.1 - uy * len_px - ny * half_wing,
                    ),
                ],
                closed: true,
            });
        }
        ArrowShape::OpenArrow => {
            let leg_hw = (stroke_w * 0.5).max(0.75);
            let p_top = (
                tip.0 - ux * len_px + nx * half_wing,
                tip.1 - uy * len_px + ny * half_wing,
            );
            let p_bot = (
                tip.0 - ux * len_px - nx * half_wing,
                tip.1 - uy * len_px - ny * half_wing,
            );
            if let Some(q1) = segment_quad(p_top, tip, leg_hw) {
                out.push(q1);
            }
            if let Some(q2) = segment_quad(p_bot, tip, leg_hw) {
                out.push(q2);
            }
        }
        ArrowShape::Stealth => {
            out.push(FlattenedContour {
                points: vec![
                    tip,
                    (
                        tip.0 - ux * len_px + nx * half_wing,
                        tip.1 - uy * len_px + ny * half_wing,
                    ),
                    (tip.0 - ux * len_px * 0.65, tip.1 - uy * len_px * 0.65),
                    (
                        tip.0 - ux * len_px - nx * half_wing,
                        tip.1 - uy * len_px - ny * half_wing,
                    ),
                ],
                closed: true,
            });
        }
        ArrowShape::Diamond => {
            let hl = len_px * 0.5;
            out.push(FlattenedContour {
                points: vec![
                    (tip.0 + ux * hl * 0.4, tip.1 + uy * hl * 0.4),
                    (
                        tip.0 - ux * hl * 0.6 + nx * half_wing,
                        tip.1 - uy * hl * 0.6 + ny * half_wing,
                    ),
                    (tip.0 - ux * hl * 1.6, tip.1 - uy * hl * 1.6),
                    (
                        tip.0 - ux * hl * 0.6 - nx * half_wing,
                        tip.1 - uy * hl * 0.6 - ny * half_wing,
                    ),
                ],
                closed: true,
            });
        }
        ArrowShape::Oval => {
            let rx = len_px * 0.5;
            let ry = half_wing;
            let cx = tip.0 - ux * rx * 0.5;
            let cy = tip.1 - uy * rx * 0.5;
            let mut pts = Vec::with_capacity(16);
            for i in 0..16 {
                let ang = (i as f64) * (2.0 * PI / 16.0);
                let ca = ang.cos() * rx;
                let sa = ang.sin() * ry;
                pts.push((cx + ux * ca + nx * sa, cy + uy * ca + ny * sa));
            }
            out.push(FlattenedContour {
                points: pts,
                closed: true,
            });
        }
    }
}

fn render_decoration_quad(
    surface: &mut RasterSurface,
    q: &TextDecorationQuad,
    affine_px: &Affine2D,
    emu_to_px: f64,
) {
    let x0 = q.x_emu * emu_to_px;
    let y0 = q.y_emu * emu_to_px;
    let w = (q.w_emu * emu_to_px).max(0.8);
    let h = (q.h_emu * emu_to_px).max(0.8);
    let shader = PaintShader::Solid(PackedRgba::from_rgb(q.color, 255));

    match q.kind {
        DecorationKind::Underline(UnderlineKind::Dotted)
        | DecorationKind::Underline(UnderlineKind::Dash) => {
            let dash = if q.kind == DecorationKind::Underline(UnderlineKind::Dotted) {
                DashPreset::Dot
            } else {
                DashPreset::Dash
            };
            let line_contour = FlattenedContour {
                points: vec![(x0, y0 + h * 0.5), (x0 + w, y0 + h * 0.5)],
                closed: false,
            };
            let st = StrokeStyle {
                color: q.color,
                alpha: 255,
                width: Emu((q.h_emu as i64).max(9_525)),
                dash,
                head_end: ArrowEndKind::None,
                tail_end: ArrowEndKind::None,
            };
            let edges = extrude_stroke_edges(&[line_contour], affine_px, &st, emu_to_px);
            surface.fill_edges(&edges, false, &shader);
        }
        DecorationKind::Underline(UnderlineKind::Wavy) => {
            let steps = ((w / 2.2).ceil() as usize).clamp(2, 512);
            let mut pts = Vec::with_capacity(steps + 1);
            let amp = (h * 0.85).max(0.9);
            let mid_y = y0 + h * 0.5;
            for i in 0..=steps {
                let t = (i as f64) / (steps as f64);
                let wx = x0 + t * w;
                let wy = mid_y + (wx * 1.15).sin() * amp;
                pts.push((wx, wy));
            }
            let wave = FlattenedContour {
                points: pts,
                closed: false,
            };
            let st = StrokeStyle {
                color: q.color,
                alpha: 255,
                width: Emu((q.h_emu as i64).max(9_525)),
                dash: DashPreset::Solid,
                head_end: ArrowEndKind::None,
                tail_end: ArrowEndKind::None,
            };
            let edges = extrude_stroke_edges(&[wave], affine_px, &st, emu_to_px);
            surface.fill_edges(&edges, false, &shader);
        }
        _ => {
            let rect = FlattenedContour {
                points: vec![(x0, y0), (x0 + w, y0), (x0 + w, y0 + h), (x0, y0 + h)],
                closed: true,
            };
            let edges = build_directed_edges(&[rect], affine_px);
            surface.fill_edges(&edges, false, &shader);
        }
    }
}

fn render_compiled_text_layer(
    surface: &mut RasterSurface,
    tl: &CompiledTextLayout,
    arena: &PathArena,
    media_images: &HashMap<String, DecodedImage>,
    affine_px: &Affine2D,
    emu_to_px: f64,
    glyph_contour_cache: &mut HashMap<u32, Vec<FlattenedContour>>,
) {
    for pb in &tl.pic_bullets {
        if let Some(img) = media_images.get(&pb.rel_id) {
            let x0 = pb.x_emu * emu_to_px;
            let y0 = pb.y_emu * emu_to_px;
            let w = (pb.w_emu * emu_to_px).max(1.0);
            let h = (pb.h_emu * emu_to_px).max(1.0);
            let pb_aff = affine_px.compose(&Affine2D::translation(x0, y0));
            let inv_pb = pb_aff.invert().unwrap_or(Affine2D::IDENTITY);
            let spec = BlipFillSpec {
                rel_id: pb.rel_id.clone(),
                svg_rel_id: None,
                crop: pptx5_model::CropRectPct::default(),
                fill_rect: pptx5_model::CropRectPct::default(),
                tile: None,
                effects: pptx5_model::BlipColorEffects::default(),
                filter_chain: Vec::new(),
                alpha: 255,
                dpi: 96,
            };
            let shader = PaintShader::Blip {
                image: img,
                spec: &spec,
                emu_to_px,
                inv_local: inv_pb,
                local_w: w,
                local_h: h,
            };
            let rect = FlattenedContour {
                points: vec![(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)],
                closed: true,
            };
            let edges = build_directed_edges(&[rect], &pb_aff);
            surface.fill_edges(&edges, false, &shader);
        }
    }

    for q in &tl.quads {
        if q.kind == DecorationKind::Highlight {
            render_decoration_quad(surface, q, affine_px, emu_to_px);
        }
    }

    let scale_emu_px = Affine2D::scale(emu_to_px, emu_to_px);

    for g in &tl.glyphs {
        let local_px = scale_emu_px.compose(&g.local_affine_emu);
        let glyph_world_px = affine_px.compose(&local_px);
        let inv_glyph = glyph_world_px.invert().unwrap_or(Affine2D::IDENTITY);

        let maybe_shader: Option<PaintShader<'_>> = match &g.fill {
            FillStyle::None | FillStyle::GroupInherited => None,
            FillStyle::Solid { color, alpha } => {
                Some(PaintShader::Solid(PackedRgba::from_rgb(*color, *alpha)))
            }
            FillStyle::Pattern {
                bitboard_8x8,
                fg,
                bg,
                ..
            } => Some(PaintShader::Pattern {
                bitboard: *bitboard_8x8,
                fg: PackedRgba::from_rgb(*fg, 255),
                bg: PackedRgba::from_rgb(*bg, 255),
            }),
            FillStyle::Gradient { stops, kind } => Some(PaintShader::Gradient {
                stops,
                kind: *kind,
                shade: SubpathShade::Norm,
                inv_local: inv_glyph,
                local_w: 0.75,
                local_h: 0.85,
            }),
            FillStyle::Blip(_) => Some(PaintShader::Solid(PackedRgba::from_rgb(g.color, 255))),
        };

        for &span in arena.subpaths_of(g.path_ref) {
            let contours = glyph_contour_cache
                .entry(span.cmd_start)
                .or_insert_with(|| arena.flatten_subpath(span, 1.0, 0.0075));

            if let Some(ref shader) = maybe_shader {
                let edges = build_directed_edges(contours, &glyph_world_px);
                surface.fill_edges(&edges, false, shader);

                if g.faux_bold_stroke_emu > 0.0 {
                    let st = StrokeStyle {
                        color: g.color,
                        alpha: 255,
                        width: Emu((g.faux_bold_stroke_emu as i64).max(6_350)),
                        dash: DashPreset::Solid,
                        head_end: ArrowEndKind::None,
                        tail_end: ArrowEndKind::None,
                    };
                    let bold_edges =
                        extrude_stroke_edges(contours, &glyph_world_px, &st, emu_to_px);
                    surface.fill_edges(&bold_edges, false, shader);
                }
            }

            if let Some(ref tst) = g.stroke {
                let stroke_shader = PaintShader::Solid(PackedRgba::from_rgb(tst.color, tst.alpha));
                let outline_edges = extrude_stroke_edges(contours, &glyph_world_px, tst, emu_to_px);
                surface.fill_edges(&outline_edges, false, &stroke_shader);
            }
        }
    }

    for q in &tl.quads {
        if q.kind != DecorationKind::Highlight {
            render_decoration_quad(surface, q, affine_px, emu_to_px);
        }
    }
}

fn build_rect_fill_shader<'a>(
    fill: &'a FillStyle,
    affine_px: &Affine2D,
    local_w: f64,
    local_h: f64,
    emu_to_px: f64,
    media_images: &'a HashMap<String, DecodedImage>,
) -> Option<PaintShader<'a>> {
    let inv_local = affine_px.invert().unwrap_or(Affine2D::IDENTITY);
    match fill {
        FillStyle::None | FillStyle::GroupInherited => None,
        FillStyle::Solid { color, alpha } => {
            Some(PaintShader::Solid(PackedRgba::from_rgb(*color, *alpha)))
        }
        FillStyle::Gradient { stops, kind } => Some(PaintShader::Gradient {
            stops,
            kind: *kind,
            shade: SubpathShade::Norm,
            inv_local,
            local_w,
            local_h,
        }),
        FillStyle::Pattern {
            bitboard_8x8,
            fg,
            bg,
            ..
        } => Some(PaintShader::Pattern {
            bitboard: *bitboard_8x8,
            fg: PackedRgba::from_rgb(*fg, 255),
            bg: PackedRgba::from_rgb(*bg, 255),
        }),
        FillStyle::Blip(blip) => media_images.get(&blip.rel_id).map(|img| PaintShader::Blip {
            image: img,
            spec: blip,
            emu_to_px,
            inv_local,
            local_w,
            local_h,
        }),
    }
}

fn render_compiled_table(
    surface: &mut RasterSurface,
    node: &CompiledSceneNode,
    tbl: &CompiledTable,
    arena: &PathArena,
    media_images: &HashMap<String, DecodedImage>,
    emu_to_px: f64,
    glyph_contour_cache: &mut HashMap<u32, Vec<FlattenedContour>>,
) {
    let tbl_affine_px = node.world_affine.scaled_to_pixels(emu_to_px);
    let total_w_px = (tbl.total_w_emu as f64) * emu_to_px;
    let total_h_px = (tbl.total_h_emu as f64) * emu_to_px;

    if let Some(bg_shader) = build_rect_fill_shader(
        &tbl.table_bg,
        &tbl_affine_px,
        total_w_px,
        total_h_px,
        emu_to_px,
        media_images,
    ) {
        let rect = FlattenedContour {
            points: vec![
                (0.0, 0.0),
                (total_w_px, 0.0),
                (total_w_px, total_h_px),
                (0.0, total_h_px),
            ],
            closed: true,
        };
        let edges = build_directed_edges(&[rect], &tbl_affine_px);
        surface.fill_edges(&edges, false, &bg_shader);
    }

    for cell in &tbl.cells {
        let cell_world_emu = node
            .world_affine
            .compose(&Affine2D::translation(cell.x_emu as f64, cell.y_emu as f64));
        let cell_affine_px = cell_world_emu.scaled_to_pixels(emu_to_px);
        let cw_px = (cell.w_emu as f64) * emu_to_px;
        let ch_px = (cell.h_emu as f64) * emu_to_px;

        if let Some(cell_shader) = build_rect_fill_shader(
            &cell.fill,
            &cell_affine_px,
            cw_px,
            ch_px,
            emu_to_px,
            media_images,
        ) {
            let rect = FlattenedContour {
                points: vec![(0.0, 0.0), (cw_px, 0.0), (cw_px, ch_px), (0.0, ch_px)],
                closed: true,
            };
            let edges = build_directed_edges(&[rect], &cell_affine_px);
            surface.fill_edges(&edges, false, &cell_shader);
        }

        if let Some(ref st) = cell.diag_tl_to_br {
            let line = FlattenedContour {
                points: vec![(0.0, 0.0), (cw_px, ch_px)],
                closed: false,
            };
            let edges = extrude_stroke_edges(&[line], &cell_affine_px, st, emu_to_px);
            let shader = PaintShader::Solid(PackedRgba::from_rgb(st.color, st.alpha));
            surface.fill_edges(&edges, false, &shader);
        }

        if let Some(ref st) = cell.diag_bl_to_tr {
            let line = FlattenedContour {
                points: vec![(0.0, ch_px), (cw_px, 0.0)],
                closed: false,
            };
            let edges = extrude_stroke_edges(&[line], &cell_affine_px, st, emu_to_px);
            let shader = PaintShader::Solid(PackedRgba::from_rgb(st.color, st.alpha));
            surface.fill_edges(&edges, false, &shader);
        }

        if let Some(ref tl) = cell.text_layout {
            render_compiled_text_layer(
                surface,
                tl,
                arena,
                media_images,
                &cell_affine_px,
                emu_to_px,
                glyph_contour_cache,
            );
        }
    }

    for seg in &tbl.border_segments {
        let mut x0 = (seg.x0_emu as f64) * emu_to_px;
        let mut y0 = (seg.y0_emu as f64) * emu_to_px;
        let mut x1 = (seg.x1_emu as f64) * emu_to_px;
        let mut y1 = (seg.y1_emu as f64) * emu_to_px;

        if seg.stroke.dash == DashPreset::Solid {
            let dx = x1 - x0;
            let dy = y1 - y0;
            let len = dx.hypot(dy);
            if len > 1e-5 {
                let pad = (((seg.stroke.width.0 as f64) * emu_to_px).max(0.95)) * 0.5;
                let ux = dx / len;
                let uy = dy / len;
                x0 -= ux * pad;
                y0 -= uy * pad;
                x1 += ux * pad;
                y1 += uy * pad;
            }
        }

        let line = FlattenedContour {
            points: vec![(x0, y0), (x1, y1)],
            closed: false,
        };
        let edges = extrude_stroke_edges(&[line], &tbl_affine_px, &seg.stroke, emu_to_px);
        let shader = PaintShader::Solid(PackedRgba::from_rgb(seg.stroke.color, seg.stroke.alpha));
        surface.fill_edges(&edges, false, &shader);
    }
}

fn render_compiled_chart(
    surface: &mut RasterSurface,
    node: &CompiledSceneNode,
    chart: &CompiledChart,
    arena: &PathArena,
    media_images: &HashMap<String, DecodedImage>,
    emu_to_px: f64,
    glyph_contour_cache: &mut HashMap<u32, Vec<FlattenedContour>>,
) {
    let chart_affine_px = node.world_affine.scaled_to_pixels(emu_to_px);
    let total_w_px = (chart.total_w_emu as f64) * emu_to_px;
    let total_h_px = (chart.total_h_emu as f64) * emu_to_px;

    for prim in &chart.primitives {
        match prim {
            ChartPrimitive::Path {
                path_ref,
                ref fill,
                ref stroke,
            } => {
                for &span in arena.subpaths_of(*path_ref) {
                    let contours = arena.flatten_subpath(span, emu_to_px, 0.18);
                    let shade = span.flags.shade();
                    if shade != SubpathShade::None {
                        if let Some(shader) = build_rect_fill_shader(
                            fill,
                            &chart_affine_px,
                            total_w_px,
                            total_h_px,
                            emu_to_px,
                            media_images,
                        ) {
                            let edges = build_directed_edges(&contours, &chart_affine_px);
                            surface.fill_edges(&edges, span.flags.is_even_odd(), &shader);
                        }
                    }
                    if span.flags.is_stroked() {
                        if let Some(ref st) = stroke {
                            let stroke_edges =
                                extrude_stroke_edges(&contours, &chart_affine_px, st, emu_to_px);
                            let stroke_shader =
                                PaintShader::Solid(PackedRgba::from_rgb(st.color, st.alpha));
                            surface.fill_edges(&stroke_edges, false, &stroke_shader);
                        }
                    }
                }
            }
            ChartPrimitive::Text {
                x_emu,
                y_emu,
                ref layout,
            } => {
                let txt_world_emu = node
                    .world_affine
                    .compose(&Affine2D::translation(*x_emu as f64, *y_emu as f64));
                let txt_affine_px = txt_world_emu.scaled_to_pixels(emu_to_px);
                render_compiled_text_layer(
                    surface,
                    layout,
                    arena,
                    media_images,
                    &txt_affine_px,
                    emu_to_px,
                    glyph_contour_cache,
                );
            }
        }
    }
}

/// Rounding strategy for mapping EMU slide dimensions to pixel canvas dimensions.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CanvasRoundingMode {
    /// Exact OOXML EMU-to-pixel rounding (`round(emu * dpi / 914400.0)`), matching ECMA-376 PresentationML (`1280x720` at 96 DPI).
    #[default]
    ExactOoxml,
    /// Headless reference renderer PDF-path rounding: EMU -> 1/100 mm (`round(emu / 360.0)`) -> points -> `ceil(pt * dpi / 72.0)`.
    PdfCeil100thMm,
}

#[inline]
pub fn compute_canvas_dimensions(
    slide_size: (Emu, Emu),
    dpi: f64,
    mode: CanvasRoundingMode,
) -> (u32, u32) {
    let safe_dpi = sanitize_render_dpi(dpi);
    let (raw_w, raw_h) = match mode {
        CanvasRoundingMode::ExactOoxml => {
            let emu_to_px = safe_dpi / 914_400.0;
            (
                ((slide_size.0 .0.max(1) as f64) * emu_to_px)
                    .round()
                    .clamp(1.0, 16_384.0) as u32,
                ((slide_size.1 .0.max(1) as f64) * emu_to_px)
                    .round()
                    .clamp(1.0, 16_384.0) as u32,
            )
        }
        CanvasRoundingMode::PdfCeil100thMm => {
            let mm100_to_px = |emu: i64| -> u32 {
                let mm100 = ((emu.max(1) as f64) / 360.0).round();
                let pt = mm100 * (72.0 / 2540.0);
                (pt * (safe_dpi / 72.0)).ceil().clamp(1.0, 16_384.0) as u32
            };
            (mm100_to_px(slide_size.0 .0), mm100_to_px(slide_size.1 .0))
        }
    };
    clamp_surface_dims(raw_w, raw_h)
}

pub fn rasterize_compiled_scene(
    slide_size: (Emu, Emu),
    background: RgbColor,
    nodes: &[CompiledSceneNode],
    arena: &PathArena,
    media_images: &HashMap<String, DecodedImage>,
    dpi: f64,
) -> RasterSurface {
    let safe_dpi = sanitize_render_dpi(dpi);
    let (width, height) =
        compute_canvas_dimensions(slide_size, safe_dpi, CanvasRoundingMode::ExactOoxml);
    let mut surface = RasterSurface::new(width, height, PackedRgba::from_rgb(background, 255));
    let full_sc = PixelScissor::full(width, height);
    rasterize_compiled_scene_into_scissor(
        &mut surface,
        background,
        nodes,
        arena,
        media_images,
        safe_dpi,
        full_sc,
    );
    surface
}

pub fn rasterize_compiled_scene_with_bg_shader(
    slide_size: (Emu, Emu),
    bg_shader: &SlideBackgroundShader,
    nodes: &[CompiledSceneNode],
    arena: &PathArena,
    media_images: &HashMap<String, DecodedImage>,
    dpi: f64,
) -> RasterSurface {
    let safe_dpi = sanitize_render_dpi(dpi);
    let (width, height) =
        compute_canvas_dimensions(slide_size, safe_dpi, CanvasRoundingMode::ExactOoxml);
    let fallback = bg_shader.flat_color_or_fallback();
    let mut surface = RasterSurface::new(width, height, PackedRgba::from_rgb(fallback, 255));
    let full_sc = PixelScissor::full(width, height);
    rasterize_compiled_scene_into_scissor_with_bg(
        &mut surface,
        bg_shader,
        nodes,
        arena,
        media_images,
        safe_dpi,
        full_sc,
    );
    surface
}

pub fn rasterize_compiled_scene_into_scissor_with_bg(
    surface: &mut RasterSurface,
    bg_shader: &SlideBackgroundShader,
    nodes: &[CompiledSceneNode],
    arena: &PathArena,
    media_images: &HashMap<String, DecodedImage>,
    dpi: f64,
    scissor: PixelScissor,
) {
    let clamped = scissor.clamp_to(surface.width, surface.height);
    if clamped.is_empty() {
        return;
    }
    let safe_dpi = sanitize_render_dpi(dpi);
    bg_shader.shade_surface(surface, clamped, media_images, safe_dpi);
    rasterize_compiled_scene_overlay(
        surface,
        bg_shader.flat_color_or_fallback(),
        nodes,
        arena,
        media_images,
        safe_dpi,
        clamped,
    );
}

pub fn rasterize_compiled_scene_into_scissor(
    surface: &mut RasterSurface,
    background: RgbColor,
    nodes: &[CompiledSceneNode],
    arena: &PathArena,
    media_images: &HashMap<String, DecodedImage>,
    dpi: f64,
    scissor: PixelScissor,
) {
    let clamped = scissor.clamp_to(surface.width, surface.height);
    if clamped.is_empty() {
        return;
    }
    surface.clear_scissor(clamped, PackedRgba::from_rgb(background, 255));
    rasterize_compiled_scene_overlay(
        surface,
        background,
        nodes,
        arena,
        media_images,
        dpi,
        clamped,
    );
}

pub fn rasterize_compiled_scene_overlay(
    surface: &mut RasterSurface,
    background: RgbColor,
    nodes: &[CompiledSceneNode],
    arena: &PathArena,
    media_images: &HashMap<String, DecodedImage>,
    dpi: f64,
    clamped: PixelScissor,
) {
    if clamped.is_empty() || !dpi.is_finite() || dpi <= 0.0 {
        return;
    }
    let emu_to_px = sanitize_render_dpi(dpi) / 914_400.0;
    let prev_scissor = surface.scissor;
    surface.scissor = clamped;
    let mut glyph_contour_cache: HashMap<u32, Vec<FlattenedContour>> = HashMap::new();

    for node in nodes {
        if let Some(ref tbl) = node.table {
            render_compiled_table(
                surface,
                node,
                tbl,
                arena,
                media_images,
                emu_to_px,
                &mut glyph_contour_cache,
            );
            continue;
        }
        if let Some(ref chart) = node.chart {
            render_compiled_chart(
                surface,
                node,
                chart,
                arena,
                media_images,
                emu_to_px,
                &mut glyph_contour_cache,
            );
            continue;
        }
        let affine_px = node.world_affine.scaled_to_pixels(emu_to_px);

        if let Some(pref) = node.path_ref {
            let (inv_local, local_w, local_h) =
                if let Some((ref ovr_aff, ovr_sz)) = node.fill_space_override {
                    let ovr_px = ovr_aff.scaled_to_pixels(emu_to_px);
                    (
                        ovr_px.invert().unwrap_or(Affine2D::IDENTITY),
                        (ovr_sz.0 .0 as f64) * emu_to_px,
                        (ovr_sz.1 .0 as f64) * emu_to_px,
                    )
                } else {
                    (
                        affine_px.invert().unwrap_or(Affine2D::IDENTITY),
                        (node.local_size.0 .0 as f64) * emu_to_px,
                        (node.local_size.1 .0 as f64) * emu_to_px,
                    )
                };

            if let Some(ref shdw) = node.shadow {
                let fill_alpha: u8 = match &node.fill {
                    FillStyle::None | FillStyle::GroupInherited => 0,
                    FillStyle::Solid { alpha, .. } => *alpha,
                    FillStyle::Blip(b) => b.alpha,
                    FillStyle::Gradient { stops, .. } => {
                        stops.first().map(|s| s.alpha).unwrap_or(255)
                    }
                    FillStyle::Pattern { .. } => 255,
                };
                if fill_alpha > 0 {
                    let mut eff_shdw = *shdw;
                    if fill_alpha < 255 {
                        eff_shdw.alpha = (((shdw.alpha as u32) * (fill_alpha as u32)) / 255) as u8;
                    }
                    for &span in arena.subpaths_of(pref) {
                        if span.flags.shade() != SubpathShade::None {
                            let contours = arena.flatten_subpath(span, emu_to_px, 0.25);
                            let edges = build_directed_edges(&contours, &affine_px);
                            surface.render_outer_shadow(
                                &edges,
                                span.flags.is_even_odd(),
                                &eff_shdw,
                                emu_to_px,
                            );
                        }
                    }
                }
            }

            if let Some(ref glow) = node.extra_effects.glow {
                let mut g_edges: Vec<(Vec<DirectedEdge>, bool)> = Vec::new();
                let mut gmin_x = f64::INFINITY;
                let mut gmin_y = f64::INFINITY;
                let mut gmax_x = f64::NEG_INFINITY;
                let mut gmax_y = f64::NEG_INFINITY;
                for &span in arena.subpaths_of(pref) {
                    if span.flags.shade() != SubpathShade::None {
                        let contours = arena.flatten_subpath(span, emu_to_px, 0.25);
                        let edges = build_directed_edges(&contours, &affine_px);
                        for e in &edges {
                            gmin_x = gmin_x.min(e.x0.min(e.x1));
                            gmax_x = gmax_x.max(e.x0.max(e.x1));
                            gmin_y = gmin_y.min(e.y0);
                            gmax_y = gmax_y.max(e.y1);
                        }
                        if !edges.is_empty() {
                            g_edges.push((edges, span.flags.is_even_odd()));
                        }
                    }
                }
                if !g_edges.is_empty() && gmin_x < gmax_x && gmin_y < gmax_y {
                    let sigma = ((glow.rad.0 as f64) * emu_to_px * 0.45).clamp(0.6, 28.0);
                    let pad = ((sigma * 2.5).ceil() as i32 + 2).clamp(2, 80);
                    let sc = surface.scissor.clamp_to(surface.width, surface.height);
                    let lx0 = (gmin_x.floor() as i32 - pad).max(sc.min_x as i32 - pad);
                    let ly0 = (gmin_y.floor() as i32 - pad).max(sc.min_y as i32 - pad);
                    let lx1 = (gmax_x.ceil() as i32 + pad).min(sc.max_x as i32 + pad);
                    let ly1 = (gmax_y.ceil() as i32 + pad).min(sc.max_y as i32 + pad);
                    if lx1 > lx0 && ly1 > ly0 {
                        let lw = (lx1 - lx0) as usize;
                        let lh = (ly1 - ly0) as usize;
                        if lw.saturating_mul(lh) <= 4_000_000 {
                            let mut glow_layer =
                                RasterSurface::new(lw as u32, lh as u32, PackedRgba::TRANSPARENT);
                            let mask_shader = PaintShader::Solid(PackedRgba::WHITE);
                            let dx = -(lx0 as f64);
                            let dy = -(ly0 as f64);
                            for (edges, even_odd) in &g_edges {
                                let shifted: Vec<DirectedEdge> = edges
                                    .iter()
                                    .map(|e| DirectedEdge {
                                        x0: e.x0 + dx,
                                        y0: e.y0 + dy,
                                        x1: e.x1 + dx,
                                        y1: e.y1 + dy,
                                        inv_dy: e.inv_dy,
                                        dir: e.dir,
                                    })
                                    .collect();
                                glow_layer.fill_edges(&shifted, *even_odd, &mask_shader);
                            }
                            apply_glow_onto_surface(
                                surface,
                                &glow_layer.pixels,
                                (lx0, ly0, lw, lh),
                                glow,
                                emu_to_px,
                                surface.scissor,
                            );
                        }
                    }
                }
            }

            let mut shape_min_x = f64::INFINITY;
            let mut shape_min_y = f64::INFINITY;
            let mut shape_max_x = f64::NEG_INFINITY;
            let mut shape_max_y = f64::NEG_INFINITY;

            for &span in arena.subpaths_of(pref) {
                let contours = arena.flatten_subpath(span, emu_to_px, 0.18);
                let shade = span.flags.shade();

                if shade != SubpathShade::None {
                    let filtered_blip_storage: Option<(DecodedImage, BlipFillSpec)> =
                        match &node.fill {
                            FillStyle::Blip(blip) if !blip.filter_chain.is_empty() => {
                                media_images.get(&blip.rel_id).map(|img| {
                                    let filtered =
                                        apply_blip_filter_chain(img, &blip.filter_chain, emu_to_px);
                                    let mut clean_spec = blip.clone();
                                    clean_spec.effects = BlipColorEffects::default();
                                    clean_spec.filter_chain = Vec::new();
                                    (filtered, clean_spec)
                                })
                            }
                            _ => None,
                        };

                    let rep_rgb: RgbColor = match &node.fill {
                        FillStyle::Solid { color, .. } => *color,
                        FillStyle::Gradient { stops, .. } => {
                            stops.first().map(|s| s.color).unwrap_or(RgbColor {
                                r: 128,
                                g: 128,
                                b: 128,
                            })
                        }
                        FillStyle::Pattern { fg, .. } => *fg,
                        _ => RgbColor {
                            r: 140,
                            g: 140,
                            b: 140,
                        },
                    };

                    let maybe_shader: Option<PaintShader<'_>> = match &node.fill {
                        FillStyle::None | FillStyle::GroupInherited => None,
                        FillStyle::Solid { color, alpha } => Some(PaintShader::Solid(
                            PackedRgba::from_rgb(*color, *alpha).apply_subpath_shade(shade),
                        )),
                        FillStyle::Gradient { stops, kind } => Some(PaintShader::Gradient {
                            stops,
                            kind: *kind,
                            shade,
                            inv_local,
                            local_w,
                            local_h,
                        }),
                        FillStyle::Pattern {
                            bitboard_8x8,
                            fg,
                            bg,
                            ..
                        } => Some(PaintShader::Pattern {
                            bitboard: *bitboard_8x8,
                            fg: PackedRgba::from_rgb(*fg, 255).apply_subpath_shade(shade),
                            bg: PackedRgba::from_rgb(*bg, 255).apply_subpath_shade(shade),
                        }),
                        FillStyle::Blip(blip) => {
                            if let Some((ref f_img, ref f_spec)) = filtered_blip_storage {
                                Some(PaintShader::Blip {
                                    image: f_img,
                                    spec: f_spec,
                                    emu_to_px,
                                    inv_local,
                                    local_w,
                                    local_h,
                                })
                            } else {
                                media_images.get(&blip.rel_id).map(|img| PaintShader::Blip {
                                    image: img,
                                    spec: blip,
                                    emu_to_px,
                                    inv_local,
                                    local_w,
                                    local_h,
                                })
                            }
                        }
                    };

                    if let Some(shader) = maybe_shader {
                        if let Some(ref td) = node.extra_effects.three_d {
                            let (proj_front, mesh) = render_3d_shape_subpath(
                                surface,
                                &contours,
                                span.flags.is_even_odd(),
                                &affine_px,
                                &shader,
                                rep_rgb,
                                td,
                                local_w,
                                local_h,
                                emu_to_px,
                            );
                            let f_edges = build_directed_edges(&proj_front, &affine_px);
                            for e in &f_edges {
                                shape_min_x = shape_min_x.min(e.x0.min(e.x1));
                                shape_max_x = shape_max_x.max(e.x0.max(e.x1));
                                shape_min_y = shape_min_y.min(e.y0);
                                shape_max_y = shape_max_y.max(e.y1);
                            }
                            let _ = mesh;
                            if let Some(ref ishdw) = node.extra_effects.inner_shadow {
                                surface.render_inner_shadow(
                                    &f_edges,
                                    span.flags.is_even_odd(),
                                    ishdw,
                                    emu_to_px,
                                );
                            }
                        } else {
                            let edges = build_directed_edges(&contours, &affine_px);
                            for e in &edges {
                                shape_min_x = shape_min_x.min(e.x0.min(e.x1));
                                shape_max_x = shape_max_x.max(e.x0.max(e.x1));
                                shape_min_y = shape_min_y.min(e.y0);
                                shape_max_y = shape_max_y.max(e.y1);
                            }
                            if let Some(se_rad) = node.extra_effects.soft_edge_rad {
                                surface.fill_edges_soft_edge(
                                    &edges,
                                    span.flags.is_even_odd(),
                                    &shader,
                                    se_rad,
                                    emu_to_px,
                                );
                            } else {
                                surface.fill_edges(&edges, span.flags.is_even_odd(), &shader);
                            }
                            if let Some(ref ishdw) = node.extra_effects.inner_shadow {
                                surface.render_inner_shadow(
                                    &edges,
                                    span.flags.is_even_odd(),
                                    ishdw,
                                    emu_to_px,
                                );
                            }
                        }
                    }
                }

                if span.flags.is_stroked() {
                    if let Some(ref st) = node.stroke {
                        let stroke_edges =
                            extrude_stroke_edges(&contours, &affine_px, st, emu_to_px);
                        let stroke_shader =
                            PaintShader::Solid(PackedRgba::from_rgb(st.color, st.alpha));
                        surface.fill_edges(&stroke_edges, false, &stroke_shader);
                    }
                }
            }

            if let Some(ref refl) = node.extra_effects.reflection {
                if shape_min_x < shape_max_x && shape_min_y < shape_max_y {
                    surface.render_reflection_from_bbox(
                        [shape_min_x, shape_min_y, shape_max_x, shape_max_y],
                        background,
                        refl,
                        emu_to_px,
                    );
                }
            }
        }

        if let Some(ref tl) = node.text_layout {
            render_compiled_text_layer(
                surface,
                tl,
                arena,
                media_images,
                &affine_px,
                emu_to_px,
                &mut glyph_contour_cache,
            );
        }
    }
    surface.scissor = prev_scissor;
}

#[inline]
pub fn sanitize_render_dpi(dpi: f64) -> f64 {
    if !dpi.is_finite() || dpi <= 0.0 {
        96.0
    } else {
        dpi.clamp(1.0, 2_400.0)
    }
}

#[inline]
pub fn clamp_surface_dims(width: u32, height: u32) -> (u32, u32) {
    let w = width.clamp(1, 16_384);
    let h = height.clamp(1, 16_384);
    let px = (w as u64) * (h as u64);
    if px <= (RasterSurface::MAX_SURFACE_PIXELS as u64) {
        (w, h)
    } else {
        let scale = ((RasterSurface::MAX_SURFACE_PIXELS as f64) / (px as f64)).sqrt();
        let sw = ((w as f64) * scale).floor().max(1.0) as u32;
        let sh = ((h as f64) * scale).floor().max(1.0) as u32;
        (sw, sh)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_roundtrip_preserves_exact_rgba_pixels() {
        let pixels = vec![
            PackedRgba::new(30, 136, 229, 255),
            PackedRgba::new(255, 255, 255, 255),
            PackedRgba::new(0, 0, 0, 128),
            PackedRgba::new(220, 50, 47, 255),
        ];
        let encoded = encode_png_rgba(2, 2, &pixels).unwrap();
        let decoded = decode_png_rgba(&encoded).unwrap();
        assert_eq!(decoded.width, 2);
        assert_eq!(decoded.height, 2);
        assert_eq!(decoded.pixels, pixels);
    }

    #[test]
    fn glow_effect_renders_colored_halo_outside_shape_bounds() {
        use pptx5_geom::{compile_preset_into_arena, PresetId};
        use pptx5_model::{
            AabbEmu, Angle60k, ExtraShapeEffects, GlowSpec, ShapeFlags, TextBodyProps, Transform2D,
        };

        let mut arena = PathArena::default();
        let w_emu = 381_000;
        let h_emu = 381_000;
        let pref = compile_preset_into_arena(PresetId::RECT, w_emu, h_emu, &[], &mut arena);
        let node = CompiledSceneNode {
            id: 1,
            z_order: 0,
            name: "glow_rect".to_string(),
            flags: ShapeFlags::default(),
            local_size: (Emu(w_emu), Emu(h_emu)),
            local_xfrm: Transform2D {
                x: Emu(285_750),
                y: Emu(285_750),
                cx: Emu(w_emu),
                cy: Emu(h_emu),
                rot: Angle60k(0),
                flip_h: false,
                flip_v: false,
            },
            world_affine: Affine2D::translation(285_750.0, 285_750.0),
            world_aabb: AabbEmu {
                min_x: 285_750,
                min_y: 285_750,
                max_x: 285_750 + w_emu,
                max_y: 285_750 + h_emu,
            },
            preset_name: "rect".to_string(),
            path_ref: Some(pref),
            fill: FillStyle::solid_opaque(RgbColor {
                r: 20,
                g: 40,
                b: 80,
            }),
            fill_space_override: None,
            stroke: None,
            shadow: None,
            extra_effects: ExtraShapeEffects {
                glow: Some(GlowSpec {
                    rad: Emu(76_200),
                    color: RgbColor {
                        r: 255,
                        g: 160,
                        b: 0,
                    },
                    alpha: 200,
                }),
                ..Default::default()
            },
            body_props: TextBodyProps::default(),
            paragraphs: Vec::new(),
            text_layout: None,
            table: None,
            chart: None,
        };
        let surf = rasterize_compiled_scene(
            (Emu(952_500), Emu(952_500)),
            RgbColor::WHITE,
            &[node],
            &arena,
            &HashMap::new(),
            96.0,
        );
        // Shape sits at pixels [30..70, 30..70]; check halo pixel at (26, 50) outside shape.
        let halo = surf.pixels[(50 * surf.width + 26) as usize];
        assert!(
            halo.r() >= halo.b() + 10 && halo != PackedRgba::WHITE,
            "expected warm glow halo outside shape rect, got {:?}",
            halo
        );
    }
}
