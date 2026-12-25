#![forbid(unsafe_code)]
//! Pure-Rust Multi-Page Vector PDF 1.4 Exporter (`export_vector_pdf`).
//! Translates compiled `pptx5` slide scenes (`PathArena` contours, 3D shaded subpaths,
//! dashed strokes, tables, charts, vector glyph outlines, text decoration quads, and
//! `FlateDecode` RGBA `/XObject /Image` + `/SMask` streams) into ISO 32000-1 `%PDF-1.4` pages.

use crate::{EngineError, PresentationSession, SceneQuery};
use pptx5_geom::{ArenaPathRef, PathArena, SubpathShade, SubpathSpan};
use pptx5_layout::{CompiledTextLayout, DecorationKind};
use pptx5_model::{Affine2D, DashPreset, FillStyle, PackedRgba, RgbColor, StrokeStyle};
use pptx5_opc::zlib_compress;
use pptx5_query::{ChartPrimitive, CompiledChart, CompiledSceneNode, CompiledTable};
use pptx5_raster::DecodedImage;
use std::collections::HashMap;
use std::fmt::Write as _;

const EMU_PER_PT_F64: f64 = 12_700.0;

#[inline]
fn emu_to_pt(v: f64) -> f64 {
    v / EMU_PER_PT_F64
}

#[inline]
fn shaded_rgb_f64(c: RgbColor, alpha: u8, shade: SubpathShade) -> (f64, f64, f64) {
    let p = PackedRgba::from_rgb(c, alpha).apply_subpath_shade(shade);
    (
        (p.r() as f64) / 255.0,
        (p.g() as f64) / 255.0,
        (p.b() as f64) / 255.0,
    )
}

fn fill_representative_rgb(fill: &FillStyle, shade: SubpathShade) -> Option<(f64, f64, f64)> {
    match fill {
        FillStyle::None | FillStyle::GroupInherited | FillStyle::Blip(_) => None,
        FillStyle::Solid { color, alpha } => {
            (*alpha > 0).then(|| shaded_rgb_f64(*color, *alpha, shade))
        }
        FillStyle::Gradient { stops, .. } => stops
            .get(stops.len() / 2)
            .map(|s| shaded_rgb_f64(s.color, s.alpha, shade)),
        FillStyle::Pattern { fg, bg, .. } => {
            let mixed = RgbColor {
                r: (((fg.r as u16) + (bg.r as u16)) / 2) as u8,
                g: (((fg.g as u16) + (bg.g as u16)) / 2) as u8,
                b: (((fg.b as u16) + (bg.b as u16)) / 2) as u8,
            };
            Some(shaded_rgb_f64(mixed, 255, shade))
        }
    }
}

struct PdfImageResource {
    pdf_name: String,
    width: u32,
    height: u32,
    rgb_deflated: Vec<u8>,
    alpha_deflated: Option<Vec<u8>>,
}

fn register_pdf_image(
    key: &str,
    media: &HashMap<String, DecodedImage>,
    reg: &mut HashMap<String, usize>,
    images: &mut Vec<PdfImageResource>,
) -> Option<String> {
    if let Some(&idx) = reg.get(key) {
        return Some(images[idx].pdf_name.clone());
    }
    let img = media.get(key)?;
    if img.width == 0 || img.height == 0 {
        return None;
    }
    let npx = (img.width as usize).saturating_mul(img.height as usize);
    if img.pixels.len() < npx {
        return None;
    }
    let mut rgb = Vec::with_capacity(npx * 3);
    let mut alpha = Vec::with_capacity(npx);
    let mut has_non_opaque = false;
    for p in &img.pixels[..npx] {
        rgb.push(p.r());
        rgb.push(p.g());
        rgb.push(p.b());
        let a = p.a();
        if a < 255 {
            has_non_opaque = true;
        }
        alpha.push(a);
    }
    let rgb_deflated = zlib_compress(&rgb).ok()?;
    let alpha_deflated = if has_non_opaque {
        zlib_compress(&alpha).ok()
    } else {
        None
    };
    let idx = images.len();
    let pdf_name = format!("Im{}", idx + 1);
    images.push(PdfImageResource {
        pdf_name: pdf_name.clone(),
        width: img.width,
        height: img.height,
        rgb_deflated,
        alpha_deflated,
    });
    reg.insert(key.to_string(), idx);
    Some(pdf_name)
}

fn emit_pdf_dash(out: &mut String, dash: DashPreset, width_pt: f64) {
    let w = width_pt.max(0.5);
    match dash {
        DashPreset::Solid => {
            let _ = writeln!(out, "[] 0 d");
        }
        DashPreset::Dot | DashPreset::SysDot => {
            let _ = writeln!(out, "[{:.2} {:.2}] 0 d", w, w * 2.0);
        }
        DashPreset::Dash | DashPreset::SysDash => {
            let _ = writeln!(out, "[{:.2} {:.2}] 0 d", w * 4.0, w * 3.0);
        }
        DashPreset::LgDash => {
            let _ = writeln!(out, "[{:.2} {:.2}] 0 d", w * 8.0, w * 3.0);
        }
        DashPreset::DashDot | DashPreset::SysDashDot => {
            let _ = writeln!(
                out,
                "[{:.2} {:.2} {:.2} {:.2}] 0 d",
                w * 4.0,
                w * 2.5,
                w,
                w * 2.5
            );
        }
        DashPreset::LgDashDot => {
            let _ = writeln!(
                out,
                "[{:.2} {:.2} {:.2} {:.2}] 0 d",
                w * 8.0,
                w * 2.5,
                w,
                w * 2.5
            );
        }
        DashPreset::LgDashDotDot | DashPreset::SysDashDotDot => {
            let _ = writeln!(
                out,
                "[{:.2} {:.2} {:.2} {:.2} {:.2} {:.2}] 0 d",
                w * 8.0,
                w * 2.5,
                w,
                w * 2.0,
                w,
                w * 2.5
            );
        }
        DashPreset::Custom(segs, cnt) => {
            let n = (cnt as usize).min(segs.len());
            if n == 0 {
                let _ = writeln!(out, "[] 0 d");
            } else {
                let mut arr = String::from("[");
                for (i, &(d_pct, sp_pct)) in segs[..n].iter().enumerate() {
                    if i > 0 {
                        arr.push(' ');
                    }
                    let d_len = (w * (d_pct as f64) / 100.0).max(0.25);
                    let sp_len = (w * (sp_pct as f64) / 100.0).max(0.25);
                    let _ = write!(arr, "{:.2} {:.2}", d_len, sp_len);
                }
                arr.push_str("] 0 d");
                let _ = writeln!(out, "{}", arr);
            }
        }
        DashPreset::Compound(_) => {
            let _ = writeln!(out, "[] 0 d");
        }
    }
}

fn emit_arena_subpath_commands(
    out: &mut String,
    arena: &PathArena,
    span: SubpathSpan,
    xf: &Affine2D,
    page_h_pt: f64,
) -> bool {
    let contours = arena.flatten_subpath(span, 1.0, 635.0);
    let mut emitted = false;
    for contour in &contours {
        if contour.points.len() < 2 {
            continue;
        }
        let (wx0, wy0) = xf.apply(contour.points[0].0, contour.points[0].1);
        let _ = writeln!(
            out,
            "{:.3} {:.3} m",
            emu_to_pt(wx0),
            page_h_pt - emu_to_pt(wy0)
        );
        for &(lx, ly) in &contour.points[1..] {
            let (wx, wy) = xf.apply(lx, ly);
            let _ = writeln!(
                out,
                "{:.3} {:.3} l",
                emu_to_pt(wx),
                page_h_pt - emu_to_pt(wy)
            );
        }
        if contour.closed {
            let _ = writeln!(out, "h");
        }
        emitted = true;
    }
    emitted
}

#[allow(clippy::too_many_arguments)]
fn emit_path_ref_vector(
    out: &mut String,
    arena: &PathArena,
    pref: ArenaPathRef,
    xf: &Affine2D,
    fill: &FillStyle,
    stroke: Option<StrokeStyle>,
    page_h_pt: f64,
    media: &HashMap<String, DecodedImage>,
    img_reg: &mut HashMap<String, usize>,
    images: &mut Vec<PdfImageResource>,
    local_size_emu: (i64, i64),
) {
    if let FillStyle::Blip(ref b) = fill {
        let key = if !b.rel_id.is_empty() {
            b.rel_id.as_str()
        } else if let Some(ref sr) = b.svg_rel_id {
            sr.as_str()
        } else {
            ""
        };
        if let Some(im_name) = register_pdf_image(key, media, img_reg, images) {
            let (x0, y0) = xf.apply(0.0, 0.0);
            let (x1, y1) = xf.apply(local_size_emu.0 as f64, 0.0);
            let (x3, y3) = xf.apply(0.0, local_size_emu.1 as f64);
            let p0 = (emu_to_pt(x0), page_h_pt - emu_to_pt(y0));
            let p1 = (emu_to_pt(x1), page_h_pt - emu_to_pt(y1));
            let p3 = (emu_to_pt(x3), page_h_pt - emu_to_pt(y3));
            let _ = writeln!(out, "q");
            let mut has_clip = false;
            for &span in arena.subpaths_of(pref) {
                if span.flags.shade() != SubpathShade::None
                    && emit_arena_subpath_commands(out, arena, span, xf, page_h_pt)
                {
                    has_clip = true;
                }
            }
            if has_clip {
                let _ = writeln!(out, "W n");
            }
            let _ = writeln!(
                out,
                "{:.4} {:.4} {:.4} {:.4} {:.4} {:.4} cm /{} Do Q",
                p1.0 - p0.0,
                p1.1 - p0.1,
                p0.0 - p3.0,
                p0.1 - p3.1,
                p3.0,
                p3.1,
                im_name
            );
        }
    }

    for &span in arena.subpaths_of(pref) {
        let shade = span.flags.shade();
        let want_fill = if shade != SubpathShade::None {
            fill_representative_rgb(fill, shade)
        } else {
            None
        };
        let want_stroke = if span.flags.is_stroked() {
            stroke
        } else {
            None
        };
        if want_fill.is_none() && want_stroke.is_none() {
            continue;
        }
        let _ = writeln!(out, "q");
        if let Some((r, g, b)) = want_fill {
            let _ = writeln!(out, "{:.4} {:.4} {:.4} rg", r, g, b);
        }
        if let Some(st) = want_stroke {
            let w_pt = emu_to_pt(st.width.0 as f64).max(0.25);
            let _ = writeln!(
                out,
                "{:.4} {:.4} {:.4} RG {:.3} w",
                (st.color.r as f64) / 255.0,
                (st.color.g as f64) / 255.0,
                (st.color.b as f64) / 255.0,
                w_pt
            );
            emit_pdf_dash(out, st.dash, w_pt);
        }
        if emit_arena_subpath_commands(out, arena, span, xf, page_h_pt) {
            let eo = span.flags.is_even_odd();
            match (want_fill.is_some(), want_stroke.is_some(), eo) {
                (true, true, true) => {
                    let _ = writeln!(out, "B*");
                }
                (true, true, false) => {
                    let _ = writeln!(out, "B");
                }
                (true, false, true) => {
                    let _ = writeln!(out, "f*");
                }
                (true, false, false) => {
                    let _ = writeln!(out, "f");
                }
                (false, true, _) => {
                    let _ = writeln!(out, "S");
                }
                (false, false, _) => {}
            }
        }
        let _ = writeln!(out, "Q");
    }
}

fn emit_text_layout_vector(
    out: &mut String,
    tl: &CompiledTextLayout,
    arena: &PathArena,
    parent_xf: &Affine2D,
    page_h_pt: f64,
    media: &HashMap<String, DecodedImage>,
    img_sink: (&mut HashMap<String, usize>, &mut Vec<PdfImageResource>),
) {
    let (img_reg, images) = img_sink;
    for q in &tl.quads {
        if q.kind == DecorationKind::Highlight {
            let (x0, y0) = parent_xf.apply(q.x_emu, q.y_emu);
            let (x1, y1) = parent_xf.apply(q.x_emu + q.w_emu, q.y_emu);
            let (x2, y2) = parent_xf.apply(q.x_emu + q.w_emu, q.y_emu + q.h_emu);
            let (x3, y3) = parent_xf.apply(q.x_emu, q.y_emu + q.h_emu);
            let _ = writeln!(
                out,
                "q {:.4} {:.4} {:.4} rg {:.3} {:.3} m {:.3} {:.3} l {:.3} {:.3} l {:.3} {:.3} l h f Q",
                (q.color.r as f64) / 255.0,
                (q.color.g as f64) / 255.0,
                (q.color.b as f64) / 255.0,
                emu_to_pt(x0),
                page_h_pt - emu_to_pt(y0),
                emu_to_pt(x1),
                page_h_pt - emu_to_pt(y1),
                emu_to_pt(x2),
                page_h_pt - emu_to_pt(y2),
                emu_to_pt(x3),
                page_h_pt - emu_to_pt(y3),
            );
        }
    }

    for pb in &tl.pic_bullets {
        if let Some(im_name) = register_pdf_image(&pb.rel_id, media, img_reg, images) {
            let (wx0, wy0) = parent_xf.apply(pb.x_emu, pb.y_emu);
            let (wx1, wy1) = parent_xf.apply(pb.x_emu + pb.w_emu, pb.y_emu);
            let (wx3, wy3) = parent_xf.apply(pb.x_emu, pb.y_emu + pb.h_emu);
            let p0 = (emu_to_pt(wx0), page_h_pt - emu_to_pt(wy0));
            let p1 = (emu_to_pt(wx1), page_h_pt - emu_to_pt(wy1));
            let p3 = (emu_to_pt(wx3), page_h_pt - emu_to_pt(wy3));
            let _ = writeln!(
                out,
                "q {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} cm /{} Do Q",
                p1.0 - p0.0,
                p1.1 - p0.1,
                p0.0 - p3.0,
                p0.1 - p3.1,
                p3.0,
                p3.1,
                im_name
            );
        }
    }

    for g in &tl.glyphs {
        let full_xf = parent_xf.compose(&g.local_affine_emu);
        let _ = writeln!(
            out,
            "q {:.4} {:.4} {:.4} rg",
            (g.color.r as f64) / 255.0,
            (g.color.g as f64) / 255.0,
            (g.color.b as f64) / 255.0
        );
        let mut any = false;
        for &span in arena.subpaths_of(g.path_ref) {
            if emit_arena_subpath_commands(out, arena, span, &full_xf, page_h_pt) {
                any = true;
            }
        }
        if any {
            if g.faux_bold_stroke_emu > 0.0 {
                let sw = emu_to_pt(g.faux_bold_stroke_emu).max(0.2);
                let _ = writeln!(
                    out,
                    "{:.4} {:.4} {:.4} RG {:.3} w B",
                    (g.color.r as f64) / 255.0,
                    (g.color.g as f64) / 255.0,
                    (g.color.b as f64) / 255.0,
                    sw
                );
            } else {
                let _ = writeln!(out, "f");
            }
        }
        let _ = writeln!(out, "Q");
    }

    for q in &tl.quads {
        if q.kind != DecorationKind::Highlight {
            let (x0, y0) = parent_xf.apply(q.x_emu, q.y_emu);
            let (x1, y1) = parent_xf.apply(q.x_emu + q.w_emu, q.y_emu);
            let (x2, y2) = parent_xf.apply(q.x_emu + q.w_emu, q.y_emu + q.h_emu);
            let (x3, y3) = parent_xf.apply(q.x_emu, q.y_emu + q.h_emu);
            let _ = writeln!(
                out,
                "q {:.4} {:.4} {:.4} rg {:.3} {:.3} m {:.3} {:.3} l {:.3} {:.3} l {:.3} {:.3} l h f Q",
                (q.color.r as f64) / 255.0,
                (q.color.g as f64) / 255.0,
                (q.color.b as f64) / 255.0,
                emu_to_pt(x0),
                page_h_pt - emu_to_pt(y0),
                emu_to_pt(x1),
                page_h_pt - emu_to_pt(y1),
                emu_to_pt(x2),
                page_h_pt - emu_to_pt(y2),
                emu_to_pt(x3),
                page_h_pt - emu_to_pt(y3),
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_table_vector(
    out: &mut String,
    node: &CompiledSceneNode,
    tbl: &CompiledTable,
    arena: &PathArena,
    page_h_pt: f64,
    media: &HashMap<String, DecodedImage>,
    img_reg: &mut HashMap<String, usize>,
    images: &mut Vec<PdfImageResource>,
) {
    let xf = &node.world_affine;
    if let Some((r, g, b)) = fill_representative_rgb(&tbl.table_bg, SubpathShade::Norm) {
        let (x0, y0) = xf.apply(0.0, 0.0);
        let (x1, y1) = xf.apply(tbl.total_w_emu as f64, 0.0);
        let (x2, y2) = xf.apply(tbl.total_w_emu as f64, tbl.total_h_emu as f64);
        let (x3, y3) = xf.apply(0.0, tbl.total_h_emu as f64);
        let _ = writeln!(
            out,
            "q {:.4} {:.4} {:.4} rg {:.3} {:.3} m {:.3} {:.3} l {:.3} {:.3} l {:.3} {:.3} l h f Q",
            r,
            g,
            b,
            emu_to_pt(x0),
            page_h_pt - emu_to_pt(y0),
            emu_to_pt(x1),
            page_h_pt - emu_to_pt(y1),
            emu_to_pt(x2),
            page_h_pt - emu_to_pt(y2),
            emu_to_pt(x3),
            page_h_pt - emu_to_pt(y3),
        );
    }

    for cell in &tbl.cells {
        let cx0 = cell.x_emu as f64;
        let cy0 = cell.y_emu as f64;
        let cw = cell.w_emu as f64;
        let ch = cell.h_emu as f64;
        if let FillStyle::Blip(ref b) = cell.fill {
            let key = if !b.rel_id.is_empty() {
                b.rel_id.as_str()
            } else if let Some(ref sr) = b.svg_rel_id {
                sr.as_str()
            } else {
                ""
            };
            if let Some(im_name) = register_pdf_image(key, media, img_reg, images) {
                let (wx0, wy0) = xf.apply(cx0, cy0);
                let (wx1, wy1) = xf.apply(cx0 + cw, cy0);
                let (wx3, wy3) = xf.apply(cx0, cy0 + ch);
                let p0 = (emu_to_pt(wx0), page_h_pt - emu_to_pt(wy0));
                let p1 = (emu_to_pt(wx1), page_h_pt - emu_to_pt(wy1));
                let p3 = (emu_to_pt(wx3), page_h_pt - emu_to_pt(wy3));
                let _ = writeln!(
                    out,
                    "q {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} cm /{} Do Q",
                    p1.0 - p0.0,
                    p1.1 - p0.1,
                    p0.0 - p3.0,
                    p0.1 - p3.1,
                    p3.0,
                    p3.1,
                    im_name
                );
            }
        } else if let Some((r, g, b)) = fill_representative_rgb(&cell.fill, SubpathShade::Norm) {
            let (x0, y0) = xf.apply(cx0, cy0);
            let (x1, y1) = xf.apply(cx0 + cw, cy0);
            let (x2, y2) = xf.apply(cx0 + cw, cy0 + ch);
            let (x3, y3) = xf.apply(cx0, cy0 + ch);
            let _ = writeln!(
                out,
                "q {:.4} {:.4} {:.4} rg {:.3} {:.3} m {:.3} {:.3} l {:.3} {:.3} l {:.3} {:.3} l h f Q",
                r,
                g,
                b,
                emu_to_pt(x0),
                page_h_pt - emu_to_pt(y0),
                emu_to_pt(x1),
                page_h_pt - emu_to_pt(y1),
                emu_to_pt(x2),
                page_h_pt - emu_to_pt(y2),
                emu_to_pt(x3),
                page_h_pt - emu_to_pt(y3),
            );
        }
        if let Some(ref tl) = cell.text_layout {
            let cell_xf = xf.compose(&Affine2D::translation(cx0, cy0));
            emit_text_layout_vector(
                out,
                tl,
                arena,
                &cell_xf,
                page_h_pt,
                media,
                (img_reg, images),
            );
        }
    }

    for seg in &tbl.border_segments {
        let (x0, y0) = xf.apply(seg.x0_emu as f64, seg.y0_emu as f64);
        let (x1, y1) = xf.apply(seg.x1_emu as f64, seg.y1_emu as f64);
        let w_pt = emu_to_pt(seg.stroke.width.0 as f64).max(0.25);
        let _ = writeln!(
            out,
            "q {:.4} {:.4} {:.4} RG {:.3} w",
            (seg.stroke.color.r as f64) / 255.0,
            (seg.stroke.color.g as f64) / 255.0,
            (seg.stroke.color.b as f64) / 255.0,
            w_pt
        );
        emit_pdf_dash(out, seg.stroke.dash, w_pt);
        let _ = writeln!(
            out,
            "{:.3} {:.3} m {:.3} {:.3} l S Q",
            emu_to_pt(x0),
            page_h_pt - emu_to_pt(y0),
            emu_to_pt(x1),
            page_h_pt - emu_to_pt(y1)
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_chart_vector(
    out: &mut String,
    node: &CompiledSceneNode,
    chart: &CompiledChart,
    arena: &PathArena,
    page_h_pt: f64,
    media: &HashMap<String, DecodedImage>,
    img_reg: &mut HashMap<String, usize>,
    images: &mut Vec<PdfImageResource>,
) {
    let xf = &node.world_affine;
    for prim in &chart.primitives {
        match prim {
            ChartPrimitive::Path {
                path_ref,
                fill,
                stroke,
            } => {
                emit_path_ref_vector(
                    out,
                    arena,
                    *path_ref,
                    xf,
                    fill,
                    *stroke,
                    page_h_pt,
                    media,
                    img_reg,
                    images,
                    (chart.total_w_emu, chart.total_h_emu),
                );
            }
            ChartPrimitive::Text {
                x_emu,
                y_emu,
                layout,
            } => {
                let t_xf = xf.compose(&Affine2D::translation(*x_emu as f64, *y_emu as f64));
                emit_text_layout_vector(
                    out,
                    layout,
                    arena,
                    &t_xf,
                    page_h_pt,
                    media,
                    (img_reg, images),
                );
            }
        }
    }
}

impl PresentationSession {
    /// Exports all slides in the presentation to a pure-Rust multi-page vector `%PDF-1.4` document.
    pub fn export_vector_pdf(&self) -> Result<Vec<u8>, EngineError> {
        let slide_count = self.slide_count();
        let page_w_pt = emu_to_pt(self.slide_width.0.max(12_700) as f64);
        let page_h_pt = emu_to_pt(self.slide_height.0.max(12_700) as f64);
        let mut images: Vec<PdfImageResource> = Vec::new();
        let mut page_streams: Vec<(Vec<u8>, Vec<usize>)> = Vec::with_capacity(slide_count);

        for s_idx in 0..slide_count {
            let ctx = self.get_cached_slide_context(s_idx)?;
            let out = self.execute_render_query(s_idx, &SceneQuery::full_render())?;
            let media = self.decode_slide_media_map_at_dpi(s_idx, 150.0)?;
            let mut img_reg: HashMap<String, usize> = HashMap::new();
            let mut stream = String::with_capacity(16_384);

            match ctx.background_fill {
                FillStyle::Gradient { ref stops, .. } if !stops.is_empty() => {
                    let bands = 32usize;
                    for bi in 0..bands {
                        let t_100k = ((bi * 100_000) / (bands - 1).max(1)) as i32;
                        let mut c = stops[0].color;
                        for w in stops.windows(2) {
                            if t_100k >= w[0].pos_100k && t_100k <= w[1].pos_100k {
                                let span = (w[1].pos_100k - w[0].pos_100k).max(1) as f64;
                                let f = ((t_100k - w[0].pos_100k) as f64 / span).clamp(0.0, 1.0);
                                c = RgbColor {
                                    r: ((w[0].color.r as f64)
                                        + ((w[1].color.r as f64) - (w[0].color.r as f64)) * f)
                                        .round() as u8,
                                    g: ((w[0].color.g as f64)
                                        + ((w[1].color.g as f64) - (w[0].color.g as f64)) * f)
                                        .round() as u8,
                                    b: ((w[0].color.b as f64)
                                        + ((w[1].color.b as f64) - (w[0].color.b as f64)) * f)
                                        .round() as u8,
                                };
                                break;
                            } else if t_100k > w[1].pos_100k {
                                c = w[1].color;
                            }
                        }
                        let bh = page_h_pt / (bands as f64);
                        let y_bot = page_h_pt - ((bi + 1) as f64) * bh;
                        let _ = writeln!(
                            stream,
                            "{:.4} {:.4} {:.4} rg 0 {:.3} {:.3} {:.3} re f",
                            (c.r as f64) / 255.0,
                            (c.g as f64) / 255.0,
                            (c.b as f64) / 255.0,
                            y_bot,
                            page_w_pt,
                            bh + 0.5
                        );
                    }
                }
                FillStyle::Blip(ref b) => {
                    let key = if !b.rel_id.is_empty() {
                        b.rel_id.as_str()
                    } else if let Some(ref sr) = b.svg_rel_id {
                        sr.as_str()
                    } else {
                        ""
                    };
                    if let Some(im_name) =
                        register_pdf_image(key, &media, &mut img_reg, &mut images)
                    {
                        let _ = writeln!(
                            stream,
                            "q {:.3} 0 0 {:.3} 0 0 cm /{} Do Q",
                            page_w_pt, page_h_pt, im_name
                        );
                    } else {
                        let _ = writeln!(
                            stream,
                            "{:.4} {:.4} {:.4} rg 0 0 {:.3} {:.3} re f",
                            (ctx.background.r as f64) / 255.0,
                            (ctx.background.g as f64) / 255.0,
                            (ctx.background.b as f64) / 255.0,
                            page_w_pt,
                            page_h_pt
                        );
                    }
                }
                _ => {
                    let _ = writeln!(
                        stream,
                        "{:.4} {:.4} {:.4} rg 0 0 {:.3} {:.3} re f",
                        (ctx.background.r as f64) / 255.0,
                        (ctx.background.g as f64) / 255.0,
                        (ctx.background.b as f64) / 255.0,
                        page_w_pt,
                        page_h_pt
                    );
                }
            }

            for node in &out.nodes {
                if let Some(ref tbl) = node.table {
                    emit_table_vector(
                        &mut stream,
                        node,
                        tbl,
                        &out.arena,
                        page_h_pt,
                        &media,
                        &mut img_reg,
                        &mut images,
                    );
                    continue;
                }
                if let Some(ref chart) = node.chart {
                    emit_chart_vector(
                        &mut stream,
                        node,
                        chart,
                        &out.arena,
                        page_h_pt,
                        &media,
                        &mut img_reg,
                        &mut images,
                    );
                    continue;
                }
                if let Some(pref) = node.path_ref {
                    emit_path_ref_vector(
                        &mut stream,
                        &out.arena,
                        pref,
                        &node.world_affine,
                        &node.fill,
                        node.stroke,
                        page_h_pt,
                        &media,
                        &mut img_reg,
                        &mut images,
                        (node.local_size.0 .0, node.local_size.1 .0),
                    );
                }
                if let Some(ref tl) = node.text_layout {
                    emit_text_layout_vector(
                        &mut stream,
                        tl,
                        &out.arena,
                        &node.world_affine,
                        page_h_pt,
                        &media,
                        (&mut img_reg, &mut images),
                    );
                }
            }

            let compressed = zlib_compress(stream.as_bytes())?;
            let mut used_indices: Vec<usize> = img_reg.values().copied().collect();
            used_indices.sort_unstable();
            used_indices.dedup();
            page_streams.push((compressed, used_indices));
        }

        let mut objects: Vec<Vec<u8>> = Vec::new();
        objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
        objects.push(Vec::new());
        objects.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec());

        let mut img_obj_ids = Vec::with_capacity(images.len());
        for img in &images {
            let smask_obj_id = if let Some(ref alpha_z) = img.alpha_deflated {
                let sid = objects.len() + 1;
                let mut sm = format!(
                    "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",
                    img.width,
                    img.height,
                    alpha_z.len()
                )
                .into_bytes();
                sm.extend_from_slice(alpha_z);
                sm.extend_from_slice(b"\nendstream");
                objects.push(sm);
                Some(sid)
            } else {
                None
            };

            let iid = objects.len() + 1;
            let smask_entry =
                smask_obj_id.map_or_else(String::new, |sid| format!(" /SMask {} 0 R", sid));
            let mut im_obj = format!(
                "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8{} /Filter /FlateDecode /Length {} >>\nstream\n",
                img.width,
                img.height,
                smask_entry,
                img.rgb_deflated.len()
            )
            .into_bytes();
            im_obj.extend_from_slice(&img.rgb_deflated);
            im_obj.extend_from_slice(b"\nendstream");
            objects.push(im_obj);
            img_obj_ids.push(iid);
        }

        let mut kids_refs = String::new();
        for (compressed_content, used_imgs) in &page_streams {
            let content_id = objects.len() + 1;
            let mut c_obj = format!(
                "<< /Filter /FlateDecode /Length {} >>\nstream\n",
                compressed_content.len()
            )
            .into_bytes();
            c_obj.extend_from_slice(compressed_content);
            c_obj.extend_from_slice(b"\nendstream");
            objects.push(c_obj);

            let mut xobj_dict = String::new();
            if !used_imgs.is_empty() {
                xobj_dict.push_str(" /XObject <<");
                for &idx in used_imgs {
                    let _ = write!(
                        xobj_dict,
                        " /{} {} 0 R",
                        images[idx].pdf_name, img_obj_ids[idx]
                    );
                }
                xobj_dict.push_str(" >>");
            }

            let page_id = objects.len() + 1;
            let p_obj = format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.3} {:.3}] /Resources << /Font << /F1 3 0 R >>{} >> /Contents {} 0 R >>",
                page_w_pt, page_h_pt, xobj_dict, content_id
            )
            .into_bytes();
            objects.push(p_obj);
            let _ = write!(kids_refs, "{} 0 R ", page_id);
        }

        objects[1] = format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids_refs.trim_end(),
            slide_count
        )
        .into_bytes();

        let mut pdf = Vec::with_capacity(32_768);
        pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
        let mut offsets = Vec::with_capacity(objects.len() + 1);
        offsets.push(0usize);
        for (i, obj_body) in objects.iter().enumerate() {
            offsets.push(pdf.len());
            pdf.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
            pdf.extend_from_slice(obj_body);
            pdf.extend_from_slice(b"\nendobj\n");
        }
        let xref_offset = pdf.len();
        let total_entries = objects.len() + 1;
        pdf.extend_from_slice(
            format!("xref\n0 {}\n0000000000 65535 f \n", total_entries).as_bytes(),
        );
        for &off in &offsets[1..] {
            pdf.extend_from_slice(format!("{:010} 00000 n \n", off).as_bytes());
        }
        pdf.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
                total_entries, xref_offset
            )
            .as_bytes(),
        );
        Ok(pdf)
    }
}
