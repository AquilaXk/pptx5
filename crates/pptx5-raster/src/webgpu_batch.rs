//! Phase 6 Flat Zero-Copy WebGPU Triangle-Batch Compiler and WGSL Pipeline Shader:
//! Packs NDC `[x, y, r, g, b, a]` `f32` vertex buffers, `u32` ear-clipped triangle indices,
//! and `[first_index, index_count, shape_id, flags]` draw descriptors in contiguous linear memory.

use pptx5_geom::{FlattenedContour, PathArena, SubpathShade};
use pptx5_layout::{CompiledTextLayout, DecorationKind};
use pptx5_model::{Affine2D, Emu, FillStyle, PackedRgba, RgbColor, StrokeStyle};
use pptx5_query::{ChartPrimitive, CompiledSceneNode};

pub const WGSL_SLIDE_SHADER: &str = "
struct VsIn {
    @location(0) pos: vec2<f32>,
    @location(1) color: vec4<f32>,
};

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    var out: VsOut;
    out.clip_pos = vec4<f32>(in.pos.x, in.pos.y, 0.0, 1.0);
    out.color = in.color;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    return in.color;
}
";

#[derive(Debug, Clone, Default)]
pub struct WebGpuBatchBuffer {
    pub width: u32,
    pub height: u32,
    pub vertices_f32: Vec<f32>,
    pub indices_u32: Vec<u32>,
    pub draw_cmds_u32: Vec<u32>,
}

impl WebGpuBatchBuffer {
    #[inline]
    pub fn vertex_count(&self) -> usize {
        self.vertices_f32.len() / 6
    }

    #[inline]
    pub fn triangle_count(&self) -> usize {
        self.indices_u32.len() / 3
    }

    #[inline]
    pub fn draw_call_count(&self) -> usize {
        self.draw_cmds_u32.len() / 4
    }

    fn push_vertex(&mut self, px: f64, py: f64, rgba: [f32; 4]) -> u32 {
        let idx = (self.vertices_f32.len() / 6) as u32;
        let wf = (self.width.max(1)) as f64;
        let hf = (self.height.max(1)) as f64;
        let x_ndc = ((px / wf) * 2.0 - 1.0) as f32;
        let y_ndc = (1.0 - (py / hf) * 2.0) as f32;
        self.vertices_f32
            .extend_from_slice(&[x_ndc, y_ndc, rgba[0], rgba[1], rgba[2], rgba[3]]);
        idx
    }

    fn record_draw(&mut self, first_idx: u32, shape_id: u32, flags: u32) {
        let cur = self.indices_u32.len() as u32;
        if cur > first_idx {
            self.draw_cmds_u32
                .extend_from_slice(&[first_idx, cur - first_idx, shape_id, flags]);
        }
    }

    fn push_quad_px(
        &mut self,
        p0: (f64, f64),
        p1: (f64, f64),
        p2: (f64, f64),
        p3: (f64, f64),
        rgba: [f32; 4],
    ) {
        let v0 = self.push_vertex(p0.0, p0.1, rgba);
        let v1 = self.push_vertex(p1.0, p1.1, rgba);
        let v2 = self.push_vertex(p2.0, p2.1, rgba);
        let v3 = self.push_vertex(p3.0, p3.1, rgba);
        self.indices_u32
            .extend_from_slice(&[v0, v1, v2, v0, v2, v3]);
    }

    fn push_polygon_px(&mut self, poly: &[(f64, f64)], rgba: [f32; 4]) {
        if poly.len() < 3 {
            return;
        }
        let mut clean: Vec<(f64, f64)> = Vec::with_capacity(poly.len());
        for &pt in poly {
            if let Some(&last) = clean.last() {
                if (pt.0 - last.0).abs() < 1e-4 && (pt.1 - last.1).abs() < 1e-4 {
                    continue;
                }
            }
            clean.push(pt);
        }
        if clean.len() >= 2 {
            let f = clean[0];
            let l = clean[clean.len() - 1];
            if (f.0 - l.0).abs() < 1e-4 && (f.1 - l.1).abs() < 1e-4 {
                clean.pop();
            }
        }
        if clean.len() < 3 {
            return;
        }

        let base_v = (self.vertices_f32.len() / 6) as u32;
        for &(x, y) in &clean {
            self.push_vertex(x, y, rgba);
        }

        if clean.len() == 3 {
            self.indices_u32
                .extend_from_slice(&[base_v, base_v + 1, base_v + 2]);
            return;
        }
        if clean.len() == 4 {
            self.indices_u32.extend_from_slice(&[
                base_v,
                base_v + 1,
                base_v + 2,
                base_v,
                base_v + 2,
                base_v + 3,
            ]);
            return;
        }

        let tris = ear_clip_polygon(&clean);
        for (a, b, c) in tris {
            self.indices_u32
                .extend_from_slice(&[base_v + a, base_v + b, base_v + c]);
        }
    }

    fn push_stroke_contours_px(
        &mut self,
        contours: &[FlattenedContour],
        affine_px: &Affine2D,
        st: &StrokeStyle,
        emu_to_px: f64,
    ) {
        let half_w = ((st.width.0 as f64) * emu_to_px).max(1.0) * 0.5;
        let rgba = packed_to_f32(PackedRgba::from_rgb(st.color, st.alpha));
        for c in contours {
            if c.points.len() < 2 {
                continue;
            }
            let n = c.points.len();
            let segs = if c.closed { n } else { n - 1 };
            for i in 0..segs {
                let p0 = affine_px.apply(c.points[i].0, c.points[i].1);
                let p1 = affine_px.apply(c.points[(i + 1) % n].0, c.points[(i + 1) % n].1);
                let dx = p1.0 - p0.0;
                let dy = p1.1 - p0.1;
                let len = dx.hypot(dy);
                if len < 1e-4 {
                    continue;
                }
                let nx = (-dy / len) * half_w;
                let ny = (dx / len) * half_w;
                self.push_quad_px(
                    (p0.0 + nx, p0.1 + ny),
                    (p1.0 + nx, p1.1 + ny),
                    (p1.0 - nx, p1.1 - ny),
                    (p0.0 - nx, p0.1 - ny),
                    rgba,
                );
            }
        }
    }
}

#[inline]
fn packed_to_f32(c: PackedRgba) -> [f32; 4] {
    [
        (c.r() as f32) / 255.0,
        (c.g() as f32) / 255.0,
        (c.b() as f32) / 255.0,
        (c.a() as f32) / 255.0,
    ]
}

fn fill_representative_color(fill: &FillStyle, shade: SubpathShade) -> Option<[f32; 4]> {
    let packed = match fill {
        FillStyle::None | FillStyle::GroupInherited => return None,
        FillStyle::Solid { color, alpha } => PackedRgba::from_rgb(*color, *alpha),
        FillStyle::Gradient { stops, .. } => {
            if stops.is_empty() {
                return None;
            }
            let mid = &stops[stops.len() / 2];
            PackedRgba::from_rgb(mid.color, mid.alpha)
        }
        FillStyle::Pattern { fg, bg, .. } => PackedRgba::lerp_q8(
            PackedRgba::from_rgb(*bg, 255),
            PackedRgba::from_rgb(*fg, 255),
            128,
        ),
        FillStyle::Blip(_) => PackedRgba::new(210, 218, 226, 255),
    };
    let shaded = packed.apply_subpath_shade(shade);
    if shaded.a() == 0 {
        None
    } else {
        Some(packed_to_f32(shaded))
    }
}

#[inline]
fn cross_2d(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

#[inline]
fn point_in_tri(p: (f64, f64), a: (f64, f64), b: (f64, f64), c: (f64, f64), sign: f64) -> bool {
    let c1 = cross_2d(a, b, p) * sign;
    let c2 = cross_2d(b, c, p) * sign;
    let c3 = cross_2d(c, a, p) * sign;
    c1 >= -1e-7 && c2 >= -1e-7 && c3 >= -1e-7
}

fn ear_clip_polygon(pts: &[(f64, f64)]) -> Vec<(u32, u32, u32)> {
    let n = pts.len();
    if n < 3 {
        return Vec::new();
    }
    if n > 192 {
        let mut fan = Vec::with_capacity(n - 2);
        for i in 1..(n - 1) {
            fan.push((0, i as u32, (i + 1) as u32));
        }
        return fan;
    }

    let mut area2 = 0.0f64;
    for i in 0..n {
        let p = pts[i];
        let q = pts[(i + 1) % n];
        area2 += p.0 * q.1 - q.0 * p.1;
    }
    let sign = if area2 >= 0.0 { 1.0 } else { -1.0 };

    let mut avail: Vec<usize> = (0..n).collect();
    let mut tris = Vec::with_capacity(n - 2);
    let mut guard = n * n + 8;

    while avail.len() > 3 && guard > 0 {
        guard -= 1;
        let m = avail.len();
        let mut clipped = false;
        for i in 0..m {
            let prev = avail[(i + m - 1) % m];
            let curr = avail[i];
            let next = avail[(i + 1) % m];
            let a = pts[prev];
            let b = pts[curr];
            let c = pts[next];
            if cross_2d(a, b, c) * sign <= 1e-7 {
                continue;
            }
            let mut has_inside = false;
            for &other in &avail {
                if other == prev || other == curr || other == next {
                    continue;
                }
                if point_in_tri(pts[other], a, b, c, sign) {
                    has_inside = true;
                    break;
                }
            }
            if !has_inside {
                tris.push((prev as u32, curr as u32, next as u32));
                avail.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            let prev = avail[0];
            let curr = avail[1];
            let next = avail[2];
            tris.push((prev as u32, curr as u32, next as u32));
            avail.remove(1);
        }
    }
    if avail.len() == 3 {
        tris.push((avail[0] as u32, avail[1] as u32, avail[2] as u32));
    }
    tris
}

fn emit_text_to_webgpu(
    batch: &mut WebGpuBatchBuffer,
    tl: &CompiledTextLayout,
    arena: &PathArena,
    parent_affine_px: &Affine2D,
    emu_to_px: f64,
) {
    let scale_emu_px = Affine2D::scale(emu_to_px, emu_to_px);
    let body_px = parent_affine_px.compose(&tl.body_affine_emu.scaled_to_pixels(emu_to_px));
    for q in &tl.quads {
        let rgba = packed_to_f32(PackedRgba::from_rgb(
            q.color,
            match q.kind {
                DecorationKind::Highlight => 180,
                _ => 255,
            },
        ));
        let q_px = body_px;
        let x0 = q.x_emu * emu_to_px;
        let y0 = q.y_emu * emu_to_px;
        let x1 = (q.x_emu + q.w_emu) * emu_to_px;
        let y1 = (q.y_emu + q.h_emu) * emu_to_px;
        batch.push_quad_px(
            q_px.apply(x0, y0),
            q_px.apply(x1, y0),
            q_px.apply(x1, y1),
            q_px.apply(x0, y1),
            rgba,
        );
    }

    for g in &tl.glyphs {
        if let Some(rgba) = fill_representative_color(&g.fill, SubpathShade::Norm) {
            let g_px = parent_affine_px.compose(&scale_emu_px.compose(&g.local_affine_emu));
            for &span in arena.subpaths_of(g.path_ref) {
                let contours = arena.flatten_subpath(span, 1.0, 0.035);
                for c in &contours {
                    let mapped: Vec<(f64, f64)> =
                        c.points.iter().map(|&(x, y)| g_px.apply(x, y)).collect();
                    batch.push_polygon_px(&mapped, rgba);
                }
            }
        }
    }
}

pub fn compile_webgpu_batch(
    slide_size: (Emu, Emu),
    background: RgbColor,
    nodes: &[CompiledSceneNode],
    arena: &PathArena,
    dpi: f64,
) -> WebGpuBatchBuffer {
    let emu_to_px = dpi / 914_400.0;
    let width = ((slide_size.0 .0 as f64) * emu_to_px).round().max(1.0) as u32;
    let height = ((slide_size.1 .0 as f64) * emu_to_px).round().max(1.0) as u32;
    let mut batch = WebGpuBatchBuffer {
        width,
        height,
        vertices_f32: Vec::with_capacity(nodes.len() * 48 + 24),
        indices_u32: Vec::with_capacity(nodes.len() * 24 + 6),
        draw_cmds_u32: Vec::with_capacity((nodes.len() + 1) * 4),
    };

    let bg_rgba = packed_to_f32(PackedRgba::from_rgb(background, 255));
    batch.push_quad_px(
        (0.0, 0.0),
        (width as f64, 0.0),
        (width as f64, height as f64),
        (0.0, height as f64),
        bg_rgba,
    );
    batch.record_draw(0, 0, 0);

    for node in nodes {
        let first_idx = batch.indices_u32.len() as u32;
        let affine_px = node.world_affine.scaled_to_pixels(emu_to_px);

        if let Some(ref tbl) = node.table {
            for cell in &tbl.cells {
                if let Some(rgba) = fill_representative_color(&cell.fill, SubpathShade::Norm) {
                    let x0 = (cell.x_emu as f64) * emu_to_px;
                    let y0 = (cell.y_emu as f64) * emu_to_px;
                    let x1 = ((cell.x_emu + cell.w_emu) as f64) * emu_to_px;
                    let y1 = ((cell.y_emu + cell.h_emu) as f64) * emu_to_px;
                    batch.push_quad_px(
                        affine_px.apply(x0, y0),
                        affine_px.apply(x1, y0),
                        affine_px.apply(x1, y1),
                        affine_px.apply(x0, y1),
                        rgba,
                    );
                }
                if let Some(ref tl) = cell.text_layout {
                    let cell_px = node
                        .world_affine
                        .compose(&Affine2D::translation(cell.x_emu as f64, cell.y_emu as f64))
                        .scaled_to_pixels(emu_to_px);
                    emit_text_to_webgpu(&mut batch, tl, arena, &cell_px, emu_to_px);
                }
            }
            for seg in &tbl.border_segments {
                let single = FlattenedContour {
                    points: vec![
                        (
                            (seg.x0_emu as f64) * emu_to_px,
                            (seg.y0_emu as f64) * emu_to_px,
                        ),
                        (
                            (seg.x1_emu as f64) * emu_to_px,
                            (seg.y1_emu as f64) * emu_to_px,
                        ),
                    ],
                    closed: false,
                };
                batch.push_stroke_contours_px(&[single], &affine_px, &seg.stroke, emu_to_px);
            }
            batch.record_draw(first_idx, node.id, 1);
            continue;
        }

        if let Some(ref cht) = node.chart {
            for prim in &cht.primitives {
                match prim {
                    ChartPrimitive::Path {
                        path_ref,
                        fill,
                        stroke,
                    } => {
                        for &span in arena.subpaths_of(*path_ref) {
                            let contours = arena.flatten_subpath(span, emu_to_px, 0.35);
                            if let Some(rgba) = fill_representative_color(fill, span.flags.shade())
                            {
                                for c in &contours {
                                    let mapped: Vec<(f64, f64)> = c
                                        .points
                                        .iter()
                                        .map(|&(x, y)| affine_px.apply(x, y))
                                        .collect();
                                    batch.push_polygon_px(&mapped, rgba);
                                }
                            }
                            if span.flags.is_stroked() {
                                if let Some(ref st) = stroke {
                                    batch.push_stroke_contours_px(
                                        &contours, &affine_px, st, emu_to_px,
                                    );
                                }
                            }
                        }
                    }
                    ChartPrimitive::Text {
                        x_emu,
                        y_emu,
                        layout,
                    } => {
                        let txt_px = node
                            .world_affine
                            .compose(&Affine2D::translation(*x_emu as f64, *y_emu as f64))
                            .scaled_to_pixels(emu_to_px);
                        emit_text_to_webgpu(&mut batch, layout, arena, &txt_px, emu_to_px);
                    }
                }
            }
            batch.record_draw(first_idx, node.id, 2);
            continue;
        }

        if let Some(pref) = node.path_ref {
            for &span in arena.subpaths_of(pref) {
                let contours = arena.flatten_subpath(span, emu_to_px, 0.30);
                if let Some(rgba) = fill_representative_color(&node.fill, span.flags.shade()) {
                    for c in &contours {
                        let mapped: Vec<(f64, f64)> = c
                            .points
                            .iter()
                            .map(|&(x, y)| affine_px.apply(x, y))
                            .collect();
                        batch.push_polygon_px(&mapped, rgba);
                    }
                }
                if span.flags.is_stroked() {
                    if let Some(ref st) = node.stroke {
                        batch.push_stroke_contours_px(&contours, &affine_px, st, emu_to_px);
                    }
                }
            }
        }
        if let Some(ref tl) = node.text_layout {
            emit_text_to_webgpu(&mut batch, tl, arena, &affine_px, emu_to_px);
        }
        batch.record_draw(first_idx, node.id, 0);
    }

    batch
}
