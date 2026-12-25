#![forbid(unsafe_code)]
//! Pure-Rust 4x4 Supersampled Subpixel Scanline Rasterizer with SWAR Alpha Blending,
//! Q16 Separable Gaussian Blur Outer Shadows, Gradients, 64-bit Pattern Bitboards,
//! Cropped Blip Sampling, Dashed Strokes, Arrowheads, and Phase 3 TrueType Vector Glyphs.
//!
//! ## Example
//!
//! ```
//! use pptx5_model::PackedRgba;
//! use pptx5_opc::OpcError;
//! use pptx5_raster::{decode_png_rgba, RasterSurface};
//!
//! let surf = RasterSurface::new(16, 16, PackedRgba::WHITE);
//! let png = surf.to_png_bytes()?;
//! let decoded = decode_png_rgba(&png).expect("valid png");
//! assert_eq!((decoded.width, decoded.height), (16, 16));
//! # Ok::<(), OpcError>(())
//! ```

/// Slide background solid, gradient, pattern, and picture shaders.
pub mod background_shader;
/// Image color transforms (bi-level, grayscale, duotone, luminance, recolor).
pub mod blip_filters;
/// SVG canvas painter bridge for vector media rendering.
pub mod canvas_svg_painter;
/// sRGB/linear color space and alpha compositing utilities.
pub mod color_management;
/// DrawingML outer/inner shadow, glow, soft-edge, reflection, and bevel effect pipelines.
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
/// Pure-Rust JPEG, BMP, GIF/LZW, and image format decoders.
pub mod image_codecs;
/// Pure-Rust PNG encoder and decoder supporting all color types and Adam7 interlacing.
pub mod png_codec;
mod scene_raster;
/// Blinn-Phong 3D bevel and extruded shape surface shader.
pub mod shape3d_shader;
/// 2x-wide 64-bit SWAR premultiplied alpha span compositor.
pub mod swar_blend;
/// Pure-Rust SVG, EMF, and WMF vector media rasterizers.
pub mod vector_media;
/// Zero-copy WebGPU flat NDC triangle batch compiler and WGSL shader.
pub mod webgpu_batch;
pub(crate) use scene_raster::extrude_stroke_edges;
pub use scene_raster::{
    clamp_surface_dims, compute_canvas_dimensions, rasterize_compiled_scene,
    rasterize_compiled_scene_into_scissor, rasterize_compiled_scene_into_scissor_with_bg,
    rasterize_compiled_scene_overlay, rasterize_compiled_scene_with_bg_shader, sanitize_render_dpi,
    CanvasRoundingMode,
};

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

use pptx5_geom::{FlattenedContour, SubpathShade};
use pptx5_model::{
    sample_pattern_bit, Affine2D, BlipColorEffects, BlipFillSpec, Emu, GradientKind, GradientStop,
    OuterShadowSpec, PackedRgba, PixelScissor, RgbColor, TileFlipMode,
};
use pptx5_opc::OpcError;
use std::f64::consts::PI;

const SS_X_OFFSETS: [f64; 4] = [0.125, 0.375, 0.625, 0.875];
const SS_Y_OFFSETS: [f64; 4] = [0.125, 0.625, 0.375, 0.875];

/// RGBA framebuffer supporting 4x4 MSAA scanline fills, scissor clipping, and PNG export.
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
    /// Fail-Closed upper bound on raster surface pixel count (`50_000_000` pixels).
    pub const MAX_SURFACE_PIXELS: usize = 50_000_000;

    /// Allocates a new `width x height` [`RasterSurface`] filled with `clear`.
    pub fn new(width: u32, height: u32, clear: PackedRgba) -> Self {
        let (safe_w, safe_h) = clamp_surface_dims(width, height);
        Self {
            width: safe_w,
            height: safe_h,
            pixels: vec![clear; (safe_w as usize) * (safe_h as usize)],
            scissor: PixelScissor::full(safe_w, safe_h),
        }
    }

    /// Clears only pixels within `rect` to `clear` and updates the active scissor box.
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

    /// Encodes the framebuffer as an RGBA8 PNG byte stream.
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
            cov_buf.fill(0);
            let py_f = py as f64;

            for &y_off in &SS_Y_OFFSETS {
                let sample_y = py_f + y_off;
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

            for &y_off in &SS_Y_OFFSETS {
                let sample_y = py_f + y_off;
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
            for &y_off in &SS_Y_OFFSETS {
                let sample_y = py_f + y_off;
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
            for &y_off in &SS_Y_OFFSETS {
                let sample_y = py_f + y_off;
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
        bbox: [f64; 4],
        bg: RgbColor,
        refl: &pptx5_model::ReflectionSpec,
        emu_to_px: f64,
    ) {
        let [x0_f, y0_f, x1_f, y1_f] = bbox;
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
        for (x, out_px) in out.iter_mut().enumerate().take(w) {
            let mut acc: u32 = 32768;
            let xi = x as isize;
            for (t, &wt) in k.iter().enumerate() {
                let sx = (xi + (t as isize) - ri).clamp(0, wi - 1) as usize;
                acc += (row[sx] as u32) * wt;
            }
            *out_px = (acc >> 16) as u16;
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
