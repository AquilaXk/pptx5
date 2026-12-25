#![forbid(unsafe_code)]
#![allow(
    unknown_lints,
    clippy::chunks_exact_to_as_chunks,
    clippy::collapsible_match,
    clippy::comparison_chain,
    clippy::derivable_impls,
    clippy::derive_partial_eq_without_eq,
    clippy::field_reassign_with_default,
    clippy::format_push_string,
    clippy::large_enum_variant,
    clippy::manual_contains,
    clippy::manual_div_ceil,
    clippy::manual_flatten,
    clippy::manual_ignore_case_cmp,
    clippy::manual_is_multiple_of,
    clippy::manual_range_patterns,
    clippy::manual_slice_fill,
    clippy::missing_const_for_thread_local,
    clippy::needless_lifetimes,
    clippy::needless_range_loop,
    clippy::or_fun_call,
    clippy::question_mark,
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::unnecessary_map_or,
    clippy::unnecessary_unwrap,
    clippy::vec_init_then_push
)]
//! Pure-Rust 4x4 Supersampled Subpixel Scanline Rasterizer with SWAR Alpha Blending,
//! Q16 Separable Gaussian Blur Outer Shadows, Gradients, 64-bit Pattern Bitboards,
//! Cropped Blip Sampling, Dashed Strokes, Arrowheads, and Phase 3 TrueType Vector Glyphs.

pub mod background_shader;
pub mod blip_filters;
pub mod canvas_svg_painter;
pub mod color_management;
pub mod effects_pipeline;

pub use color_management::{
    apply_bayer4x4_dither, compare_raster_surfaces, convert_working_space_to_srgb,
    parse_icc_profile_header, quantize_surface_median_cut, IccProfileHeader, QuantizedPaletteImage,
    RgbWorkingSpace, SurfaceParityMetrics,
};

pub use canvas_svg_painter::{
    draw_sdf_capsule_line, draw_sdf_ring_arc, draw_sdf_rounded_rect, fill_alpha_checkerboard,
    resample_rgba_image, sample_conic_gradient, sdf_capsule, sdf_rounded_rect, sdf_to_coverage_q8,
    ImageResampleFilter,
};
pub mod image_codecs;
pub mod png_codec;
pub mod shape3d_shader;
pub mod swar_blend;
pub mod vector_media;
pub mod webgpu_batch;

pub use background_shader::{evaluate_gradient_t, remap_gradient_tile_uv, SlideBackgroundShader};
pub use blip_filters::{apply_blip_filter_chain, compute_aspect_fitted_subrect};
pub use effects_pipeline::{
    apply_bevel_3d_shading_in_place, apply_blip_color_transforms, apply_glow_onto_surface,
    apply_inner_shadow_in_place, apply_reflection_onto_surface, apply_soft_edge_in_place,
    blur_alpha_channel_q16, blur_rgba_buffer_q16, build_gaussian_kernel_q16,
    composite_effect_layer_onto_surface, compute_interior_distance_field, BlipColorTransform,
    EffectStackConfig,
};
pub use image_codecs::decode_image_rgba_sized;
pub use image_codecs::{
    decode_bmp_rgba, decode_gif_rgba, decode_image_rgba, decode_jpeg_rgba, decode_tiff_rgba,
};
pub use png_codec::{decode_png_rgba, encode_png_rgba, DecodedImage};
use shape3d_shader::render_3d_shape_subpath;
pub use shape3d_shader::{build_camera_projector_for_shape, evaluate_blinn_phong_rgb};
pub use swar_blend::{
    blend_pixel_op, blend_premul_span_swar_2x, composite_msaa4x4_span, dilate_tile_bitboard_1,
    iter_dirty_tile_scissors, BlendOp, ClipMaskRow, Msaa4x4Mask, PremulRgba,
};
pub use vector_media::{
    decode_emf_rgba, decode_emf_rgba_sized, decode_svg_rgba, decode_svg_rgba_sized,
    decode_wmf_rgba, decode_wmf_rgba_sized,
};
pub use webgpu_batch::{compile_webgpu_batch, WebGpuBatchBuffer, WGSL_SLIDE_SHADER};

use pptx5_geom::{FlattenedContour, PathArena, SubpathShade};
use pptx5_layout::{CompiledTextLayout, DecorationKind, TextDecorationQuad};
use pptx5_model::{
    sample_pattern_bit, Affine2D, ArrowEndKind, ArrowShape, BlipColorEffects, BlipFillSpec,
    CompoundLineKind, DashPreset, Emu, FillStyle, GradientKind, GradientStop, OuterShadowSpec,
    PackedRgba, PixelScissor, RgbColor, StrokeStyle, TileFlipMode, UnderlineKind,
};
use pptx5_opc::OpcError;
use pptx5_query::{ChartPrimitive, CompiledChart, CompiledSceneNode, CompiledTable};
use std::collections::HashMap;
use std::f64::consts::PI;

const SS_Y: usize = 4;
const SS_X_OFFSETS: [f64; 4] = [0.125, 0.375, 0.625, 0.875];
const SS_Y_OFFSETS: [f64; 4] = [0.125, 0.625, 0.375, 0.875];

pub struct RasterSurface {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<PackedRgba>,
    pub scissor: PixelScissor,
}

pub(crate) enum PaintShader<'a> {
    Solid(PackedRgba),
    Gradient {
        stops: &'a [GradientStop],
        kind: GradientKind,
        shade: SubpathShade,
        inv_local: Affine2D,
        local_w: f64,
        local_h: f64,
    },
    Pattern {
        bitboard: u64,
        fg: PackedRgba,
        bg: PackedRgba,
    },
    Blip {
        image: &'a DecodedImage,
        spec: &'a BlipFillSpec,
        emu_to_px: f64,
        inv_local: Affine2D,
        local_w: f64,
        local_h: f64,
    },
}

impl<'a> PaintShader<'a> {
    #[inline]
    fn sample(&self, px: u32, py: u32) -> PackedRgba {
        match *self {
            Self::Solid(c) => c,
            Self::Pattern { bitboard, fg, bg } => {
                if sample_pattern_bit(bitboard, px, py) {
                    fg
                } else {
                    bg
                }
            }
            Self::Gradient {
                stops,
                kind,
                shade,
                ref inv_local,
                local_w,
                local_h,
            } => {
                let (lx, ly) = inv_local.apply(px as f64 + 0.5, py as f64 + 0.5);
                let u = lx / local_w.max(1e-6);
                let v = ly / local_h.max(1e-6);
                let t = evaluate_gradient_t(u, v, local_w, local_h, kind);
                sample_gradient_stops(stops, (t * 100_000.0).round() as i32)
                    .apply_subpath_shade(shade)
            }
            Self::Blip {
                image,
                spec,
                emu_to_px,
                ref inv_local,
                local_w,
                local_h,
            } => sample_blip_shader(image, spec, emu_to_px, inv_local, local_w, local_h, px, py),
        }
    }
}

pub(crate) fn apply_blip_color_effects(px: PackedRgba, eff: &BlipColorEffects) -> PackedRgba {
    if eff.is_identity() || px.a() == 0 {
        return px;
    }
    let mut rf = (px.r() as f64) / 255.0;
    let mut gf = (px.g() as f64) / 255.0;
    let mut bf = (px.b() as f64) / 255.0;

    if eff.lum_contrast_100k != 0 || eff.lum_bright_100k != 0 {
        let c = (eff.lum_contrast_100k as f64) / 100_000.0;
        let b = (eff.lum_bright_100k as f64) / 100_000.0;
        let factor = if c >= 0.0 {
            1.0 / (1.0 - c.min(0.999))
        } else {
            1.0 + c.max(-1.0)
        };
        rf = ((rf - 0.5) * factor + 0.5 + b).clamp(0.0, 1.0);
        gf = ((gf - 0.5) * factor + 0.5 + b).clamp(0.0, 1.0);
        bf = ((bf - 0.5) * factor + 0.5 + b).clamp(0.0, 1.0);
    }

    let luma = (0.2126 * rf + 0.7152 * gf + 0.0722 * bf).clamp(0.0, 1.0);
    if let Some((c0, c1)) = eff.duotone {
        rf = ((c0.r as f64) * (1.0 - luma) + (c1.r as f64) * luma) / 255.0;
        gf = ((c0.g as f64) * (1.0 - luma) + (c1.g as f64) * luma) / 255.0;
        bf = ((c0.b as f64) * (1.0 - luma) + (c1.b as f64) * luma) / 255.0;
    } else if let Some(thresh_100k) = eff.bi_level_100k {
        let t = ((thresh_100k as f64) / 100_000.0).clamp(0.0, 1.0);
        let bw = if luma >= t { 1.0 } else { 0.0 };
        rf = bw;
        gf = bw;
        bf = bw;
    } else if eff.grayscale {
        rf = luma;
        gf = luma;
        bf = luma;
    }

    PackedRgba::new(
        (rf * 255.0).round().clamp(0.0, 255.0) as u8,
        (gf * 255.0).round().clamp(0.0, 255.0) as u8,
        (bf * 255.0).round().clamp(0.0, 255.0) as u8,
        px.a(),
    )
}

#[allow(clippy::too_many_arguments)]
fn sample_blip_shader(
    image: &DecodedImage,
    spec: &BlipFillSpec,
    emu_to_px: f64,
    inv_local: &Affine2D,
    local_w: f64,
    local_h: f64,
    px: u32,
    py: u32,
) -> PackedRgba {
    let (lx, ly) = inv_local.apply(px as f64 + 0.5, py as f64 + 0.5);
    let cl = (spec.crop.left_100k as f64) / 100_000.0;
    let cr = 1.0 - (spec.crop.right_100k as f64) / 100_000.0;
    let ct = (spec.crop.top_100k as f64) / 100_000.0;
    let cb = 1.0 - (spec.crop.bottom_100k as f64) / 100_000.0;

    let (u_norm, v_norm) = if let Some(ref tl) = spec.tile {
        let sx = ((tl.sx_100k as f64) / 100_000.0).abs().max(0.01);
        let sy = ((tl.sy_100k as f64) / 100_000.0).abs().max(0.01);
        let crop_w = (cr - cl).abs().max(0.01);
        let crop_h = (cb - ct).abs().max(0.01);
        let dpi_scale = if spec.dpi > 0 {
            96.0 / (spec.dpi as f64)
        } else {
            1.0
        };
        let tile_w = ((image.width as f64) * crop_w * sx * dpi_scale).max(1.0);
        let tile_h = ((image.height as f64) * crop_h * sy * dpi_scale).max(1.0);
        let (ax, ay) = tl.algn.anchor_factors();
        let ox = ax * (local_w - tile_w) + (tl.tx.0 as f64) * emu_to_px;
        let oy = ay * (local_h - tile_h) + (tl.ty.0 as f64) * emu_to_px;
        let rx = (lx - ox) / tile_w;
        let ry = (ly - oy) / tile_h;
        let col_idx = rx.floor() as i64;
        let row_idx = ry.floor() as i64;
        let mut fu = rx - (col_idx as f64);
        let mut fv = ry - (row_idx as f64);
        if matches!(tl.flip, TileFlipMode::X | TileFlipMode::XY) && (col_idx & 1) != 0 {
            fu = 1.0 - fu;
        }
        if matches!(tl.flip, TileFlipMode::Y | TileFlipMode::XY) && (row_idx & 1) != 0 {
            fv = 1.0 - fv;
        }
        (fu, fv)
    } else {
        let fl = (spec.fill_rect.left_100k as f64) / 100_000.0;
        let fr = (spec.fill_rect.right_100k as f64) / 100_000.0;
        let ft = (spec.fill_rect.top_100k as f64) / 100_000.0;
        let fb = (spec.fill_rect.bottom_100k as f64) / 100_000.0;
        let x0 = fl * local_w;
        let y0 = ft * local_h;
        let fw = ((1.0 - fl - fr) * local_w).max(1e-6);
        let fh = ((1.0 - ft - fb) * local_h).max(1e-6);
        let u_box = (lx - x0) / fw;
        let v_box = (ly - y0) / fh;
        if !(0.0..=1.0).contains(&u_box) || !(0.0..=1.0).contains(&v_box) {
            return PackedRgba::TRANSPARENT;
        }
        (u_box, v_box)
    };

    let u = (cl + u_norm * (cr - cl)).clamp(0.0, 1.0);
    let v = (ct + v_norm * (cb - ct)).clamp(0.0, 1.0);
    let sampled = image.sample_bilinear(u, v, spec.alpha);
    apply_blip_color_effects(sampled, &spec.effects)
}

pub(crate) fn sample_gradient_stops(stops: &[GradientStop], pos_100k: i32) -> PackedRgba {
    if stops.is_empty() {
        return PackedRgba::TRANSPARENT;
    }
    if pos_100k <= stops[0].pos_100k {
        return PackedRgba::from_rgb(stops[0].color, stops[0].alpha);
    }
    let last = &stops[stops.len() - 1];
    if pos_100k >= last.pos_100k {
        return PackedRgba::from_rgb(last.color, last.alpha);
    }
    for pair in stops.windows(2) {
        let s0 = &pair[0];
        let s1 = &pair[1];
        if pos_100k >= s0.pos_100k && pos_100k <= s1.pos_100k {
            let span = (s1.pos_100k - s0.pos_100k).max(1);
            let t256 = (((pos_100k - s0.pos_100k) as i64 * 256) / (span as i64)) as u32;
            return PackedRgba::lerp_q8(
                PackedRgba::from_rgb(s0.color, s0.alpha),
                PackedRgba::from_rgb(s1.color, s1.alpha),
                t256,
            );
        }
    }
    PackedRgba::from_rgb(last.color, last.alpha)
}

#[derive(Clone, Copy)]
pub(crate) struct DirectedEdge {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    inv_dy: f64,
    dir: i32,
}

impl RasterSurface {
    pub const MAX_SURFACE_PIXELS: usize = 50_000_000;

    pub fn new(width: u32, height: u32, clear: PackedRgba) -> Self {
        let (safe_w, safe_h) = clamp_surface_dims(width, height);
        Self {
            width: safe_w,
            height: safe_h,
            pixels: vec![clear; (safe_w as usize) * (safe_h as usize)],
            scissor: PixelScissor::full(safe_w, safe_h),
        }
    }

    pub fn clear_scissor(&mut self, rect: PixelScissor, clear: PackedRgba) {
        let sc = rect.clamp_to(self.width, self.height);
        if sc.is_empty() {
            return;
        }
        let stride = self.width as usize;
        let x0 = sc.min_x as usize;
        let x1 = sc.max_x as usize;
        for py in (sc.min_y as usize)..(sc.max_y as usize) {
            let row = py * stride;
            for px in &mut self.pixels[row + x0..row + x1] {
                *px = clear;
            }
        }
    }

    pub fn to_png_bytes(&self) -> Result<Vec<u8>, OpcError> {
        encode_png_rgba(self.width, self.height, &self.pixels)
    }

    pub(crate) fn fill_edges(
        &mut self,
        edges: &[DirectedEdge],
        even_odd: bool,
        shader: &PaintShader<'_>,
    ) {
        if edges.is_empty() || self.width == 0 || self.height == 0 {
            return;
        }
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        for e in edges {
            min_y = min_y.min(e.y0);
            max_y = max_y.max(e.y1);
            min_x = min_x.min(e.x0.min(e.x1));
            max_x = max_x.max(e.x0.max(e.x1));
        }
        let sc = self.scissor.clamp_to(self.width, self.height);
        if sc.is_empty() {
            return;
        }
        let y_start = (min_y.floor() as i32).max(sc.min_y as i32) as u32;
        let y_end = (max_y.ceil() as i32)
            .min(sc.max_y as i32)
            .max(sc.min_y as i32) as u32;
        let x_lo = (min_x.floor() as i32).max(sc.min_x as i32) as usize;
        let x_hi = (max_x.ceil() as i32)
            .min(sc.max_x as i32)
            .max(sc.min_x as i32) as usize;
        if y_start >= y_end || x_lo >= x_hi {
            return;
        }

        let span_w = x_hi - x_lo;
        let mut cov_buf = vec![0u8; span_w];
        let mut crossings: Vec<(f64, i32)> = Vec::with_capacity(edges.len());
        let w_stride = self.width as usize;

        for py in y_start..y_end {
            for c in &mut cov_buf {
                *c = 0;
            }
            let py_f = py as f64;

            for sy in 0..SS_Y {
                let sample_y = py_f + SS_Y_OFFSETS[sy];
                crossings.clear();
                for e in edges {
                    if sample_y >= e.y0 && sample_y < e.y1 {
                        let ix = e.x0 + (sample_y - e.y0) * (e.x1 - e.x0) * e.inv_dy;
                        crossings.push((ix, e.dir));
                    }
                }
                if crossings.len() < 2 {
                    continue;
                }
                crossings
                    .sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

                if even_odd {
                    let mut idx = 0;
                    while idx + 1 < crossings.len() {
                        accumulate_subspan(
                            &mut cov_buf,
                            x_lo,
                            x_hi,
                            crossings[idx].0,
                            crossings[idx + 1].0,
                        );
                        idx += 2;
                    }
                } else {
                    let mut winding = 0i32;
                    let mut seg_start = 0.0f64;
                    for &(ix, dir) in &crossings {
                        let prev = winding;
                        winding += dir;
                        if prev == 0 && winding != 0 {
                            seg_start = ix;
                        } else if prev != 0 && winding == 0 {
                            accumulate_subspan(&mut cov_buf, x_lo, x_hi, seg_start, ix);
                        }
                    }
                }
            }

            let row_offset = (py as usize) * w_stride;
            let uniform_solid = match *shader {
                PaintShader::Solid(c) => Some(c),
                _ => None,
            };
            let mut dx = 0usize;
            let cov_len = cov_buf.len();
            while dx < cov_len {
                let cov = cov_buf[dx];
                if cov == 0 {
                    dx += 1;
                    continue;
                }
                if cov == 16 {
                    if let Some(solid) = uniform_solid {
                        let mut run_end = dx + 1;
                        while run_end < cov_len && cov_buf[run_end] == 16 {
                            run_end += 1;
                        }
                        let start_idx = row_offset + x_lo + dx;
                        let end_idx = row_offset + x_lo + run_end;
                        if solid.a() == 255 {
                            self.pixels[start_idx..end_idx].fill(solid);
                        } else if solid.a() > 0 {
                            PackedRgba::blend_over_solid_span_swar(
                                solid,
                                &mut self.pixels[start_idx..end_idx],
                            );
                        }
                        dx = run_end;
                        continue;
                    }
                    let px = x_lo + dx;
                    let src = shader.sample(px as u32, py);
                    self.pixels[row_offset + px] =
                        PackedRgba::blend_over(src, self.pixels[row_offset + px]);
                } else {
                    let px = x_lo + dx;
                    let src = shader
                        .sample(px as u32, py)
                        .with_scaled_alpha((cov as u32) << 4);
                    self.pixels[row_offset + px] =
                        PackedRgba::blend_over(src, self.pixels[row_offset + px]);
                }
                dx += 1;
            }
        }
    }

    fn render_outer_shadow(
        &mut self,
        edges: &[DirectedEdge],
        even_odd: bool,
        shdw: &OuterShadowSpec,
        emu_to_px: f64,
    ) {
        if edges.is_empty() || shdw.alpha == 0 {
            return;
        }
        let dir_rad = ((shdw.dir_60k as f64) / 60_000.0) * (PI / 180.0);
        let dist_px = (shdw.dist.0 as f64) * emu_to_px;
        let dx = dist_px * dir_rad.cos();
        let dy = dist_px * dir_rad.sin();
        let blur_px = (shdw.blur_rad.0 as f64) * emu_to_px;
        let sigma = blur_px * 0.52;
        let radius = ((sigma * 2.6).ceil() as usize).clamp(0, 32);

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

        if radius == 0 {
            let shader = PaintShader::Solid(PackedRgba::from_rgb(shdw.color, shdw.alpha));
            self.fill_edges(&shifted, even_odd, &shader);
            return;
        }

        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        for e in &shifted {
            min_y = min_y.min(e.y0);
            max_y = max_y.max(e.y1);
            min_x = min_x.min(e.x0.min(e.x1));
            max_x = max_x.max(e.x0.max(e.x1));
        }
        let sc = self.scissor.clamp_to(self.width, self.height);
        if sc.is_empty() {
            return;
        }
        let pad = (radius * 3 + 2) as i32;
        let halo = (radius as i32) + 1;
        let orig_rx0 = (min_x.floor() as i32 - pad).max(0);
        let orig_ry0 = (min_y.floor() as i32 - pad).max(0);
        let orig_rx1 = (max_x.ceil() as i32 + pad).min(self.width as i32).max(0);
        let orig_ry1 = (max_y.ceil() as i32 + pad).min(self.height as i32).max(0);
        if orig_rx1 <= (sc.min_x as i32)
            || orig_rx0 >= (sc.max_x as i32)
            || orig_ry1 <= (sc.min_y as i32)
            || orig_ry0 >= (sc.max_y as i32)
        {
            return;
        }
        let rx0 = orig_rx0.max((sc.min_x as i32) - halo).max(0) as usize;
        let ry0 = orig_ry0.max((sc.min_y as i32) - halo).max(0) as usize;
        let rx1 = orig_rx1
            .min((sc.max_x as i32) + halo)
            .min(self.width as i32)
            .max(0) as usize;
        let ry1 = orig_ry1
            .min((sc.max_y as i32) + halo)
            .min(self.height as i32)
            .max(0) as usize;
        if rx0 >= rx1 || ry0 >= ry1 {
            return;
        }

        let rw = rx1 - rx0;
        let rh = ry1 - ry0;
        let mut alpha_grid = vec![0u16; rw * rh];
        let mut crossings: Vec<(f64, i32)> = Vec::with_capacity(shifted.len());

        for ly in 0..rh {
            let py_f = (ry0 + ly) as f64;
            let row_slice = &mut alpha_grid[ly * rw..(ly + 1) * rw];
            let mut row_cov = vec![0u8; rw];

            for sy in 0..SS_Y {
                let sample_y = py_f + SS_Y_OFFSETS[sy];
                crossings.clear();
                for e in &shifted {
                    if sample_y >= e.y0 && sample_y < e.y1 {
                        let ix = e.x0 + (sample_y - e.y0) * (e.x1 - e.x0) * e.inv_dy;
                        crossings.push((ix, e.dir));
                    }
                }
                if crossings.len() < 2 {
                    continue;
                }
                crossings
                    .sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
                if even_odd {
                    let mut idx = 0;
                    while idx + 1 < crossings.len() {
                        accumulate_subspan(
                            &mut row_cov,
                            rx0,
                            rx1,
                            crossings[idx].0,
                            crossings[idx + 1].0,
                        );
                        idx += 2;
                    }
                } else {
                    let mut winding = 0i32;
                    let mut seg_start = 0.0f64;
                    for &(ix, dir) in &crossings {
                        let prev = winding;
                        winding += dir;
                        if prev == 0 && winding != 0 {
                            seg_start = ix;
                        } else if prev != 0 && winding == 0 {
                            accumulate_subspan(&mut row_cov, rx0, rx1, seg_start, ix);
                        }
                    }
                }
            }

            for lx in 0..rw {
                row_slice[lx] = ((row_cov[lx] as u16) * (shdw.alpha as u16)) >> 4;
            }
        }

        let weights = build_gaussian_q16(sigma, radius);
        let mut scratch = vec![0u16; rw * rh];
        gaussian_blur_h_q16(&alpha_grid, &mut scratch, rw, rh, radius, &weights);
        gaussian_blur_v_q16(&scratch, &mut alpha_grid, rw, rh, radius, &weights);

        let w_stride = self.width as usize;
        let sc_x0 = sc.min_x as usize;
        let sc_x1 = sc.max_x as usize;
        let sc_y0 = sc.min_y as usize;
        let sc_y1 = sc.max_y as usize;
        for ly in 0..rh {
            let py = ry0 + ly;
            if py < sc_y0 || py >= sc_y1 {
                continue;
            }
            let dst_row = py * w_stride;
            let src_row = ly * rw;
            for lx in 0..rw {
                let px = rx0 + lx;
                if px < sc_x0 || px >= sc_x1 {
                    continue;
                }
                let a = alpha_grid[src_row + lx].min(255) as u8;
                if a > 0 {
                    let src = PackedRgba::from_rgb(shdw.color, a);
                    let dst_idx = dst_row + px;
                    self.pixels[dst_idx] = PackedRgba::blend_over(src, self.pixels[dst_idx]);
                }
            }
        }
    }

    fn fill_edges_soft_edge(
        &mut self,
        edges: &[DirectedEdge],
        even_odd: bool,
        shader: &PaintShader<'_>,
        rad_emu: Emu,
        emu_to_px: f64,
    ) {
        let blur_px = (rad_emu.0 as f64) * emu_to_px;
        let sigma = blur_px * 0.48;
        let radius = (sigma * 2.2).ceil() as usize;
        if radius == 0 || edges.is_empty() {
            self.fill_edges(edges, even_odd, shader);
            return;
        }
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        for e in edges {
            min_y = min_y.min(e.y0);
            max_y = max_y.max(e.y1);
            min_x = min_x.min(e.x0.min(e.x1));
            max_x = max_x.max(e.x0.max(e.x1));
        }
        let sc = self.scissor.clamp_to(self.width, self.height);
        if sc.is_empty() {
            return;
        }
        let pad = (radius * 2 + 2) as i32;
        let rx0 = (min_x.floor() as i32 - pad).max(0) as usize;
        let ry0 = (min_y.floor() as i32 - pad).max(0) as usize;
        let rx1 = (max_x.ceil() as i32 + pad).min(self.width as i32).max(0) as usize;
        let ry1 = (max_y.ceil() as i32 + pad).min(self.height as i32).max(0) as usize;
        if rx0 >= rx1 || ry0 >= ry1 {
            return;
        }
        let rw = rx1 - rx0;
        let rh = ry1 - ry0;
        let mut cov_orig = vec![0u8; rw * rh];
        let mut alpha_grid = vec![0u16; rw * rh];
        let mut crossings: Vec<(f64, i32)> = Vec::with_capacity(edges.len());

        for ly in 0..rh {
            let py_f = (ry0 + ly) as f64;
            let row_cov = &mut cov_orig[ly * rw..(ly + 1) * rw];
            for sy in 0..SS_Y {
                let sample_y = py_f + SS_Y_OFFSETS[sy];
                crossings.clear();
                for e in edges {
                    if sample_y >= e.y0 && sample_y < e.y1 {
                        let ix = e.x0 + (sample_y - e.y0) * (e.x1 - e.x0) * e.inv_dy;
                        crossings.push((ix, e.dir));
                    }
                }
                if crossings.len() < 2 {
                    continue;
                }
                crossings
                    .sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
                if even_odd {
                    let mut idx = 0;
                    while idx + 1 < crossings.len() {
                        accumulate_subspan(
                            row_cov,
                            rx0,
                            rx1,
                            crossings[idx].0,
                            crossings[idx + 1].0,
                        );
                        idx += 2;
                    }
                } else {
                    let mut winding = 0i32;
                    let mut seg_start = 0.0f64;
                    for &(ix, dir) in &crossings {
                        let prev = winding;
                        winding += dir;
                        if prev == 0 && winding != 0 {
                            seg_start = ix;
                        } else if prev != 0 && winding == 0 {
                            accumulate_subspan(row_cov, rx0, rx1, seg_start, ix);
                        }
                    }
                }
            }
            for lx in 0..rw {
                alpha_grid[ly * rw + lx] = ((row_cov[lx] as u16) * 255) >> 4;
            }
        }

        let r_cap = radius.min(28);
        let weights = build_gaussian_q16(sigma.min(13.0), r_cap);
        let mut scratch = vec![0u16; rw * rh];
        gaussian_blur_h_q16(&alpha_grid, &mut scratch, rw, rh, r_cap, &weights);
        gaussian_blur_v_q16(&scratch, &mut alpha_grid, rw, rh, r_cap, &weights);

        let stride = self.width as usize;
        for ly in 0..rh {
            let py = ry0 + ly;
            if py < (sc.min_y as usize) || py >= (sc.max_y as usize) {
                continue;
            }
            for lx in 0..rw {
                let px = rx0 + lx;
                if px < (sc.min_x as usize) || px >= (sc.max_x as usize) {
                    continue;
                }
                let orig_c = cov_orig[ly * rw + lx] as u32;
                if orig_c == 0 {
                    continue;
                }
                let blurred_a = alpha_grid[ly * rw + lx].min(255) as u32;
                let eroded_a = ((blurred_a * blurred_a) / 255).min((orig_c * 255) >> 4);
                if eroded_a == 0 {
                    continue;
                }
                let base = shader.sample(px as u32, py as u32);
                let final_a = (((base.a() as u32) * eroded_a) / 255) as u8;
                if final_a > 0 {
                    let src = PackedRgba::new(base.r(), base.g(), base.b(), final_a);
                    let dst_idx = py * stride + px;
                    self.pixels[dst_idx] = PackedRgba::blend_over(src, self.pixels[dst_idx]);
                }
            }
        }
    }

    fn render_inner_shadow(
        &mut self,
        edges: &[DirectedEdge],
        even_odd: bool,
        ishdw: &pptx5_model::InnerShadowSpec,
        emu_to_px: f64,
    ) {
        if edges.is_empty() || ishdw.alpha == 0 {
            return;
        }
        let dir_rad = ((ishdw.dir_60k as f64) / 60_000.0) * (PI / 180.0);
        let dist_px = (ishdw.dist.0 as f64) * emu_to_px;
        let dx = (dist_px * dir_rad.cos()).round() as isize;
        let dy = (dist_px * dir_rad.sin()).round() as isize;
        let blur_px = (ishdw.blur_rad.0 as f64) * emu_to_px;
        let sigma = (blur_px * 0.45).max(0.5);
        let radius = ((sigma * 2.2).ceil() as usize).clamp(1, 24);

        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        for e in edges {
            min_y = min_y.min(e.y0);
            max_y = max_y.max(e.y1);
            min_x = min_x.min(e.x0.min(e.x1));
            max_x = max_x.max(e.x0.max(e.x1));
        }
        let sc = self.scissor.clamp_to(self.width, self.height);
        if sc.is_empty() {
            return;
        }
        let pad = (radius as i32) + (dx.abs().max(dy.abs()) as i32) + 3;
        let rx0 = (min_x.floor() as i32 - pad).max(0) as usize;
        let ry0 = (min_y.floor() as i32 - pad).max(0) as usize;
        let rx1 = (max_x.ceil() as i32 + pad).min(self.width as i32).max(0) as usize;
        let ry1 = (max_y.ceil() as i32 + pad).min(self.height as i32).max(0) as usize;
        if rx0 >= rx1 || ry0 >= ry1 {
            return;
        }
        let rw = rx1 - rx0;
        let rh = ry1 - ry0;
        let mut inside_cov = vec![0u8; rw * rh];
        let mut crossings: Vec<(f64, i32)> = Vec::with_capacity(edges.len());

        for ly in 0..rh {
            let py_f = (ry0 + ly) as f64;
            let row_cov = &mut inside_cov[ly * rw..(ly + 1) * rw];
            for sy in 0..SS_Y {
                let sample_y = py_f + SS_Y_OFFSETS[sy];
                crossings.clear();
                for e in edges {
                    if sample_y >= e.y0 && sample_y < e.y1 {
                        let ix = e.x0 + (sample_y - e.y0) * (e.x1 - e.x0) * e.inv_dy;
                        crossings.push((ix, e.dir));
                    }
                }
                if crossings.len() < 2 {
                    continue;
                }
                crossings
                    .sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
                if even_odd {
                    let mut idx = 0;
                    while idx + 1 < crossings.len() {
                        accumulate_subspan(
                            row_cov,
                            rx0,
                            rx1,
                            crossings[idx].0,
                            crossings[idx + 1].0,
                        );
                        idx += 2;
                    }
                } else {
                    let mut winding = 0i32;
                    let mut seg_start = 0.0f64;
                    for &(ix, dir) in &crossings {
                        let prev = winding;
                        winding += dir;
                        if prev == 0 && winding != 0 {
                            seg_start = ix;
                        } else if prev != 0 && winding == 0 {
                            accumulate_subspan(row_cov, rx0, rx1, seg_start, ix);
                        }
                    }
                }
            }
        }

        let mut ext_alpha = vec![255u16; rw * rh];
        for ly in 0..rh {
            let src_y = (ly as isize) - dy;
            for lx in 0..rw {
                let src_x = (lx as isize) - dx;
                let cov =
                    if src_x >= 0 && src_x < (rw as isize) && src_y >= 0 && src_y < (rh as isize) {
                        inside_cov[(src_y as usize) * rw + (src_x as usize)]
                    } else {
                        0
                    };
                ext_alpha[ly * rw + lx] = (((16 - cov.min(16)) as u16) * (ishdw.alpha as u16)) >> 4;
            }
        }

        let weights = build_gaussian_q16(sigma, radius);
        let mut scratch = vec![0u16; rw * rh];
        gaussian_blur_h_q16(&ext_alpha, &mut scratch, rw, rh, radius, &weights);
        gaussian_blur_v_q16(&scratch, &mut ext_alpha, rw, rh, radius, &weights);

        let stride = self.width as usize;
        for ly in 0..rh {
            let py = ry0 + ly;
            if py < (sc.min_y as usize) || py >= (sc.max_y as usize) {
                continue;
            }
            for lx in 0..rw {
                let px = rx0 + lx;
                if px < (sc.min_x as usize) || px >= (sc.max_x as usize) {
                    continue;
                }
                let ic = inside_cov[ly * rw + lx] as u32;
                if ic == 0 {
                    continue;
                }
                let a = (((ext_alpha[ly * rw + lx].min(255) as u32) * ic) >> 4) as u8;
                if a > 0 {
                    let src = PackedRgba::from_rgb(ishdw.color, a);
                    let dst_idx = py * stride + px;
                    self.pixels[dst_idx] = PackedRgba::blend_over(src, self.pixels[dst_idx]);
                }
            }
        }
    }

    fn render_reflection_from_bbox(
        &mut self,
        x0_f: f64,
        y0_f: f64,
        x1_f: f64,
        y1_f: f64,
        bg: RgbColor,
        refl: &pptx5_model::ReflectionSpec,
        emu_to_px: f64,
    ) {
        let sx0 = (x0_f.floor() as i32).clamp(0, self.width as i32) as usize;
        let sx1 = (x1_f.ceil() as i32).clamp(0, self.width as i32) as usize;
        let sy0 = (y0_f.floor() as i32).clamp(0, self.height as i32) as usize;
        let sy1 = (y1_f.ceil() as i32).clamp(0, self.height as i32) as usize;
        if sx0 >= sx1 || sy0 >= sy1 {
            return;
        }
        let sh = sy1 - sy0;
        let refl_h = (((sh as f64) * ((refl.end_pos_100k as f64) / 100_000.0)).round() as usize)
            .clamp(1, sh);
        let gap = (((refl.dist.0 as f64) * emu_to_px).round().max(0.0)) as usize;
        let start_a = ((refl.start_alpha_100k as f64) / 100_000.0).clamp(0.0, 1.0);
        let end_a = ((refl.end_alpha_100k as f64) / 100_000.0).clamp(0.0, 1.0);
        let bg_px = PackedRgba::from_rgb(bg, 255);
        let sc = self.scissor.clamp_to(self.width, self.height);
        let stride = self.width as usize;

        for dy in 0..refl_h {
            let dst_y = sy1 + gap + dy;
            if dst_y >= (sc.max_y as usize) || dst_y < (sc.min_y as usize) {
                continue;
            }
            let src_y = sy1 - 1 - dy;
            let t = (dy as f64) / (refl_h.max(1) as f64);
            let alpha_u8 = ((start_a + (end_a - start_a) * t) * 255.0)
                .round()
                .clamp(0.0, 255.0) as u8;
            if alpha_u8 == 0 {
                continue;
            }
            for px in sx0.max(sc.min_x as usize)..sx1.min(sc.max_x as usize) {
                let sampled = self.pixels[src_y * stride + px];
                if sampled == bg_px {
                    continue;
                }
                let refl_px = PackedRgba::new(sampled.r(), sampled.g(), sampled.b(), alpha_u8);
                let dst_idx = dst_y * stride + px;
                self.pixels[dst_idx] = PackedRgba::blend_over(refl_px, self.pixels[dst_idx]);
            }
        }
    }
}

fn build_gaussian_q16(sigma: f64, r: usize) -> Vec<u32> {
    let s2 = 2.0 * sigma.max(0.25) * sigma.max(0.25);
    let mut raw = Vec::with_capacity(2 * r + 1);
    let mut sum = 0.0;
    for i in 0..=(2 * r) {
        let d = (i as isize - r as isize) as f64;
        let w = (-d * d / s2).exp();
        raw.push(w);
        sum += w;
    }
    raw.into_iter()
        .map(|w| ((w / sum) * 65536.0).round() as u32)
        .collect()
}

fn gaussian_blur_h_q16(src: &[u16], dst: &mut [u16], w: usize, h: usize, r: usize, k: &[u32]) {
    let ri = r as isize;
    let wi = w as isize;
    for y in 0..h {
        let row = &src[y * w..(y + 1) * w];
        let out = &mut dst[y * w..(y + 1) * w];
        for x in 0..w {
            let mut acc: u32 = 32768;
            let xi = x as isize;
            for (t, &wt) in k.iter().enumerate() {
                let sx = (xi + (t as isize) - ri).clamp(0, wi - 1) as usize;
                acc += (row[sx] as u32) * wt;
            }
            out[x] = (acc >> 16) as u16;
        }
    }
}

fn gaussian_blur_v_q16(src: &[u16], dst: &mut [u16], w: usize, h: usize, r: usize, k: &[u32]) {
    let ri = r as isize;
    let hi = h as isize;
    for y in 0..h {
        let yi = y as isize;
        for x in 0..w {
            let mut acc: u32 = 32768;
            for (t, &wt) in k.iter().enumerate() {
                let sy = (yi + (t as isize) - ri).clamp(0, hi - 1) as usize;
                acc += (src[sy * w + x] as u32) * wt;
            }
            dst[y * w + x] = (acc >> 16) as u16;
        }
    }
}

#[inline]
fn accumulate_subspan(cov_buf: &mut [u8], x_lo: usize, x_hi: usize, xl: f64, xr: f64) {
    if xr <= xl {
        return;
    }
    let first_px = (xl.floor() as i32).max(x_lo as i32) as usize;
    let last_px = (xr.ceil() as i32).min(x_hi as i32).max(x_lo as i32) as usize;
    if first_px >= last_px {
        return;
    }
    for px in first_px..last_px {
        let px_f = px as f64;
        let mut hits = 0u8;
        for &ox in &SS_X_OFFSETS {
            let sx = px_f + ox;
            if sx >= xl && sx < xr {
                hits += 1;
            }
        }
        cov_buf[px - x_lo] += hits;
    }
}

pub(crate) fn build_directed_edges(
    contours: &[FlattenedContour],
    affine_px: &Affine2D,
) -> Vec<DirectedEdge> {
    let mut edges = Vec::new();
    for c in contours {
        if c.points.len() < 2 {
            continue;
        }
        let n = c.points.len();
        for i in 0..n {
            let p0_raw = c.points[i];
            let p1_raw = if i + 1 < n {
                c.points[i + 1]
            } else if c.closed {
                c.points[0]
            } else {
                continue;
            };
            let p0 = affine_px.apply(p0_raw.0, p0_raw.1);
            let p1 = affine_px.apply(p1_raw.0, p1_raw.1);
            let dy = p1.1 - p0.1;
            if dy.abs() < 1e-7 {
                continue;
            }
            if dy > 0.0 {
                edges.push(DirectedEdge {
                    x0: p0.0,
                    y0: p0.1,
                    x1: p1.0,
                    y1: p1.1,
                    inv_dy: 1.0 / dy,
                    dir: 1,
                });
            } else {
                edges.push(DirectedEdge {
                    x0: p1.0,
                    y0: p1.1,
                    x1: p0.0,
                    y1: p0.1,
                    inv_dy: 1.0 / (-dy),
                    dir: -1,
                });
            }
        }
    }
    edges
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CanvasRoundingMode {
    /// Exact OOXML EMU-to-pixel rounding (`round(emu * dpi / 914400.0)`), matching PowerPoint (`1280x720` at 96 DPI).
    #[default]
    ExactOoxml,
    /// LibreOffice PDF-path rounding: EMU -> 1/100 mm (`round(emu / 360.0)`) -> points -> `ceil(pt * dpi / 72.0)`.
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
                let glow_shdw = OuterShadowSpec {
                    color: glow.color,
                    alpha: (glow.alpha as u16 * 3 / 2).min(255) as u8,
                    blur_rad: Emu(glow.rad.0 * 3 / 2),
                    dist: Emu(0),
                    dir_60k: 0,
                    rot_with_shape: false,
                };
                for &span in arena.subpaths_of(pref) {
                    if span.flags.shade() != SubpathShade::None {
                        let contours = arena.flatten_subpath(span, emu_to_px, 0.25);
                        let edges = build_directed_edges(&contours, &affine_px);
                        surface.render_outer_shadow(
                            &edges,
                            span.flags.is_even_odd(),
                            &glow_shdw,
                            emu_to_px,
                        );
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
                        shape_min_x,
                        shape_min_y,
                        shape_max_x,
                        shape_max_y,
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
}
