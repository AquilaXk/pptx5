//! Full Clean-Room DrawingML Effects Pipeline (`a:effectLst` & `a:blip`):
//! - Separable Q16 & float Gaussian blur engine
//! - Outer Shadow (`a:outerShdw`) & Inner Shadow (`a:innerShdw`)
//! - Glow Halo (`a:glow`) with radial falloff
//! - Soft Edge (`a:softEdge`) Euclidean chamfer distance-field alpha feathering
//! - Reflection (`a:reflection`) vertical flip + alpha fade + distance gap + blur
//! - 3D Bevel / Contour / LightRig (`a:bevelT`/`a:bevelB`/`a:lightRig`) heightfield Sobel normal-map Phong shading
//! - DrawingML Blip Pixel Filters: `duotone`, `biLevel`, `clrChange`, `grayscl`, `lum`, `tint`, `hsl`, `alphaModFix`

use crate::swar_blend::{blend_pixel_op, BlendOp};
use crate::RasterSurface;
use pptx5_model::{
    Bevel3DSpec, Emu, GlowSpec, InnerShadowSpec, OuterShadowSpec, PackedRgba, PixelScissor,
    ReflectionSpec, RgbColor,
};
use std::f64::consts::PI;

/// Unified DrawingML effect stack configuration for a single offscreen shape layer.
#[derive(Debug, Clone, Default)]
pub struct EffectStackConfig {
    pub outer_shadow: Option<OuterShadowSpec>,
    pub inner_shadow: Option<InnerShadowSpec>,
    pub glow: Option<GlowSpec>,
    pub soft_edge: Option<Emu>,
    pub reflection: Option<ReflectionSpec>,
    pub bevel_3d: Option<Bevel3DSpec>,
    pub light_azimuth_deg: f64,
    pub light_elevation_deg: f64,
}

impl EffectStackConfig {
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.outer_shadow.is_none()
            && self.inner_shadow.is_none()
            && self.glow.is_none()
            && self.soft_edge.is_none()
            && self.reflection.is_none()
            && self.bevel_3d.is_none()
    }

    /// Computes conservative pixel padding required around a shape bounding box for this effect stack.
    pub fn required_pad_px(&self, emu_to_px: f64) -> u32 {
        let mut pad = 0.0f64;
        if let Some(ref sh) = self.outer_shadow {
            let r = (sh.blur_rad.0 as f64) * emu_to_px * 1.5 + (sh.dist.0 as f64).abs() * emu_to_px;
            pad = pad.max(r + 2.0);
        }
        if let Some(ref gl) = self.glow {
            let r = (gl.rad.0 as f64) * emu_to_px * 1.8;
            pad = pad.max(r + 2.0);
        }
        if let Some(se) = self.soft_edge {
            pad = pad.max((se.0 as f64) * emu_to_px + 1.0);
        }
        if let Some(ref b) = self.bevel_3d {
            let ext = (b.extrusion_h.0.abs().max(b.top_w.0.abs()) as f64) * emu_to_px;
            pad = pad.max(ext + 2.0);
        }
        (pad.ceil() as u32).min(96)
    }
}

/// Builds a normalized 1D Q16 Gaussian kernel (`sum == 65536`) for radius `r` and standard deviation `sigma`.
pub fn build_gaussian_kernel_q16(radius: usize, sigma: f64) -> Vec<u32> {
    if radius == 0 || sigma <= 0.05 {
        return vec![65_536];
    }
    let len = radius * 2 + 1;
    let inv2s2 = 1.0 / (2.0 * sigma * sigma);
    let mut raw = vec![0.0f64; len];
    let mut sum = 0.0f64;
    for (i, slot) in raw.iter_mut().enumerate() {
        let d = (i as isize - radius as isize) as f64;
        let w = (-d * d * inv2s2).exp();
        *slot = w;
        sum += w;
    }
    let norm = if sum > 1e-12 {
        65_536.0 / sum
    } else {
        65_536.0
    };
    let mut q16: Vec<u32> = raw
        .iter()
        .map(|&w| (w * norm).round().max(0.0) as u32)
        .collect();
    let cur_sum: u32 = q16.iter().sum();
    if cur_sum != 65_536 {
        let center = radius;
        if cur_sum < 65_536 {
            q16[center] += 65_536 - cur_sum;
        } else {
            let diff = cur_sum - 65_536;
            q16[center] = q16[center].saturating_sub(diff);
        }
    }
    q16
}

/// Separable horizontal + vertical Q16 Gaussian blur over an 8-bit alpha channel buffer (`w * h`).
pub fn blur_alpha_channel_q16(alpha: &mut [u8], w: usize, h: usize, sigma: f64) {
    if w == 0 || h == 0 || alpha.len() < w * h || sigma <= 0.15 {
        return;
    }
    let radius = ((sigma * 2.5).ceil() as usize).clamp(1, 32);
    let kernel = build_gaussian_kernel_q16(radius, sigma);
    let mut tmp = vec![0u8; w * h];

    // Horizontal pass
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let mut acc = 32_768u64;
            for (ki, &kw) in kernel.iter().enumerate() {
                let sx = (x as isize + ki as isize - radius as isize).clamp(0, (w - 1) as isize)
                    as usize;
                acc += (alpha[row + sx] as u64) * (kw as u64);
            }
            tmp[row + x] = (acc >> 16).min(255) as u8;
        }
    }

    // Vertical pass
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let mut acc = 32_768u64;
            for (ki, &kw) in kernel.iter().enumerate() {
                let sy = (y as isize + ki as isize - radius as isize).clamp(0, (h - 1) as isize)
                    as usize;
                acc += (tmp[sy * w + x] as u64) * (kw as u64);
            }
            alpha[row + x] = (acc >> 16).min(255) as u8;
        }
    }
}

/// Separable Gaussian blur over a full RGBA `PackedRgba` buffer (`w * h`).
pub fn blur_rgba_buffer_q16(buf: &mut [PackedRgba], w: usize, h: usize, sigma: f64) {
    if w == 0 || h == 0 || buf.len() < w * h || sigma <= 0.15 {
        return;
    }
    let radius = ((sigma * 2.5).ceil() as usize).clamp(1, 24);
    let kernel = build_gaussian_kernel_q16(radius, sigma);
    let mut tmp = vec![PackedRgba::TRANSPARENT; w * h];

    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let (mut ar, mut ag, mut ab, mut aa) = (32_768u64, 32_768u64, 32_768u64, 32_768u64);
            for (ki, &kw) in kernel.iter().enumerate() {
                let sx = (x as isize + ki as isize - radius as isize).clamp(0, (w - 1) as isize)
                    as usize;
                let p = buf[row + sx];
                let w64 = kw as u64;
                ar += (p.r() as u64) * w64;
                ag += (p.g() as u64) * w64;
                ab += (p.b() as u64) * w64;
                aa += (p.a() as u64) * w64;
            }
            tmp[row + x] = PackedRgba::new(
                (ar >> 16).min(255) as u8,
                (ag >> 16).min(255) as u8,
                (ab >> 16).min(255) as u8,
                (aa >> 16).min(255) as u8,
            );
        }
    }

    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let (mut ar, mut ag, mut ab, mut aa) = (32_768u64, 32_768u64, 32_768u64, 32_768u64);
            for (ki, &kw) in kernel.iter().enumerate() {
                let sy = (y as isize + ki as isize - radius as isize).clamp(0, (h - 1) as isize)
                    as usize;
                let p = tmp[sy * w + x];
                let w64 = kw as u64;
                ar += (p.r() as u64) * w64;
                ag += (p.g() as u64) * w64;
                ab += (p.b() as u64) * w64;
                aa += (p.a() as u64) * w64;
            }
            buf[row + x] = PackedRgba::new(
                (ar >> 16).min(255) as u8,
                (ag >> 16).min(255) as u8,
                (ab >> 16).min(255) as u8,
                (aa >> 16).min(255) as u8,
            );
        }
    }
}

/// Two-pass chamfer 3-4 distance transform computing approximate Euclidean distance (in 1/3 px units)
/// from every opaque pixel (`alpha >= 128`) to the nearest transparent boundary (`alpha < 128`).
pub fn compute_interior_distance_field(alpha: &[u8], w: usize, h: usize) -> Vec<u16> {
    const INF: u16 = 30_000;
    let mut dist = vec![INF; w * h];
    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            if alpha[idx] < 128 || x == 0 || y == 0 || x + 1 == w || y + 1 == h {
                dist[idx] = if alpha[idx] < 128 { 0 } else { 3 };
            }
        }
    }
    // Forward pass (top-left to bottom-right)
    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            let mut d = dist[idx];
            if d == 0 {
                continue;
            }
            if x > 0 {
                d = d.min(dist[idx - 1].saturating_add(3));
            }
            if y > 0 {
                d = d.min(dist[idx - w].saturating_add(3));
                if x > 0 {
                    d = d.min(dist[idx - w - 1].saturating_add(4));
                }
                if x + 1 < w {
                    d = d.min(dist[idx - w + 1].saturating_add(4));
                }
            }
            dist[idx] = d;
        }
    }
    // Backward pass (bottom-right to top-left)
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let idx = y * w + x;
            let mut d = dist[idx];
            if d == 0 {
                continue;
            }
            if x + 1 < w {
                d = d.min(dist[idx + 1].saturating_add(3));
            }
            if y + 1 < h {
                d = d.min(dist[idx + w].saturating_add(3));
                if x > 0 {
                    d = d.min(dist[idx + w - 1].saturating_add(4));
                }
                if x + 1 < w {
                    d = d.min(dist[idx + w + 1].saturating_add(4));
                }
            }
            dist[idx] = d;
        }
    }
    dist
}

/// Applies `a:softEdge` alpha feathering to an offscreen RGBA layer using the chamfer distance field.
pub fn apply_soft_edge_in_place(layer: &mut [PackedRgba], w: usize, h: usize, radius_px: f64) {
    if w == 0 || h == 0 || radius_px <= 0.25 || layer.len() < w * h {
        return;
    }
    let alpha: Vec<u8> = layer.iter().map(|p| p.a()).collect();
    let dist = compute_interior_distance_field(&alpha, w, h);
    let max_d = (radius_px * 3.0).max(1.0);
    for (p, &d3) in layer.iter_mut().zip(dist.iter()) {
        let a = p.a();
        if a == 0 {
            continue;
        }
        let t = ((d3 as f64) / max_d).clamp(0.0, 1.0);
        // Smoothstep feathering for organic soft edges
        let smooth = t * t * (3.0 - 2.0 * t);
        let new_a = ((a as f64) * smooth).round().clamp(0.0, 255.0) as u8;
        *p = PackedRgba::new(p.r(), p.g(), p.b(), new_a);
    }
}

/// Applies `a:glow` halo around an offscreen shape layer and composites onto `dst` within `scissor`.
pub fn apply_glow_onto_surface(
    dst: &mut RasterSurface,
    layer: &[PackedRgba],
    layer_rect: (i32, i32, usize, usize),
    glow: &GlowSpec,
    emu_to_px: f64,
    scissor: PixelScissor,
) {
    let (layer_x, layer_y, w, h) = layer_rect;
    if w == 0 || h == 0 || layer.len() < w * h {
        return;
    }
    let sigma = ((glow.rad.0 as f64) * emu_to_px * 0.45).clamp(0.6, 28.0);
    let mut mask: Vec<u8> = layer.iter().map(|p| p.a()).collect();
    blur_alpha_channel_q16(&mut mask, w, h, sigma);

    let sc = scissor.clamp_to(dst.width, dst.height);
    let ga = glow.alpha as u32;
    for ly in 0..h {
        let dy = layer_y + ly as i32;
        if dy < sc.min_y as i32 || dy >= sc.max_y as i32 {
            continue;
        }
        let dst_row = (dy as usize) * (dst.width as usize);
        let src_row = ly * w;
        for lx in 0..w {
            let dx = layer_x + lx as i32;
            if dx < sc.min_x as i32 || dx >= sc.max_x as i32 {
                continue;
            }
            let ma = mask[src_row + lx] as u32;
            if ma == 0 {
                continue;
            }
            // Boost halo luminance softly at the outer rim
            let boosted = ((ma * 5) >> 2).min(255);
            let out_a = ((boosted * ga + 127) / 255) as u8;
            if out_a == 0 {
                continue;
            }
            let gp = PackedRgba::from_rgb(glow.color, out_a);
            let di = dst_row + dx as usize;
            dst.pixels[di] = PackedRgba::blend_over(gp, dst.pixels[di]);
        }
    }
}

/// Applies `a:innerShdw` directly onto an offscreen shape layer (masked strictly inside the shape alpha).
pub fn apply_inner_shadow_in_place(
    layer: &mut [PackedRgba],
    w: usize,
    h: usize,
    inner: &InnerShadowSpec,
    emu_to_px: f64,
) {
    if w == 0 || h == 0 || layer.len() < w * h {
        return;
    }
    let dir_rad = ((inner.dir_60k as f64) / 60_000.0) * (PI / 180.0);
    let dist_px = (inner.dist.0 as f64) * emu_to_px;
    let dx = (dist_px * dir_rad.cos()).round() as isize;
    let dy = (dist_px * dir_rad.sin()).round() as isize;
    let sigma = ((inner.blur_rad.0 as f64) * emu_to_px * 0.45).clamp(0.5, 24.0);

    // Build inverted alpha mask shifted by (dx, dy)
    let mut inv_mask = vec![255u8; w * h];
    for y in 0..h {
        let sy = y as isize - dy;
        for x in 0..w {
            let sx = x as isize - dx;
            if sx >= 0 && sx < w as isize && sy >= 0 && sy < h as isize {
                let a = layer[(sy as usize) * w + (sx as usize)].a();
                inv_mask[y * w + x] = 255 - a;
            }
        }
    }
    blur_alpha_channel_q16(&mut inv_mask, w, h, sigma);

    let sa_base = inner.alpha as u32;
    for i in 0..(w * h) {
        let shape_a = layer[i].a();
        if shape_a == 0 {
            continue;
        }
        let sh_a = (((inv_mask[i] as u32) * sa_base + 127) / 255) as u8;
        if sh_a == 0 {
            continue;
        }
        let shadow_px = PackedRgba::from_rgb(inner.color, sh_a);
        let blended = PackedRgba::blend_over(shadow_px, layer[i]);
        layer[i] = PackedRgba::new(blended.r(), blended.g(), blended.b(), shape_a);
    }
}

/// Applies 3D bevel heightfield shading (`a:bevelT` + `a:lightRig`) onto an offscreen shape layer
/// via Sobel normal estimation and Blinn-Phong diffuse + specular highlights.
pub fn apply_bevel_3d_shading_in_place(
    layer: &mut [PackedRgba],
    w: usize,
    h: usize,
    bevel: &Bevel3DSpec,
    emu_to_px: f64,
    light_azimuth_deg: f64,
    light_elevation_deg: f64,
) {
    if w < 3 || h < 3 || layer.len() < w * h {
        return;
    }
    let bevel_w_px = ((bevel.top_w.0.max(bevel.bot_w.0) as f64) * emu_to_px).clamp(2.0, 28.0);
    let bevel_h_scale =
        ((bevel.top_h.0.max(bevel.bot_h.0) as f64) * emu_to_px / bevel_w_px).clamp(0.25, 2.5);

    let alpha: Vec<u8> = layer.iter().map(|p| p.a()).collect();
    let dist = compute_interior_distance_field(&alpha, w, h);
    let max_d = bevel_w_px * 3.0;

    // Heightfield h(x, y) in [0, 1] using circular quarter-profile on the bevel rim
    let mut height = vec![0.0f32; w * h];
    for i in 0..(w * h) {
        let t = ((dist[i] as f64) / max_d).clamp(0.0, 1.0);
        // Smooth convex dome profile: sqrt(1 - (1 - t)^2)
        let inv = 1.0 - t;
        height[i] = ((1.0 - inv * inv).max(0.0).sqrt() * bevel_h_scale) as f32;
    }

    let az = light_azimuth_deg.to_radians();
    let el = light_elevation_deg.clamp(10.0, 85.0).to_radians();
    let lx = (el.cos() * az.cos()) as f32;
    let ly = (-el.cos() * az.sin()) as f32;
    let lz = el.sin() as f32;
    // Halfway vector for Blinn-Phong specular (viewer along +Z)
    let hx = lx;
    let hy = ly;
    let hz = lz + 1.0;
    let h_len = (hx * hx + hy * hy + hz * hz).sqrt().max(1e-6);
    let (hx, hy, hz) = (hx / h_len, hy / h_len, hz / h_len);

    for y in 1..(h - 1) {
        for x in 1..(w - 1) {
            let idx = y * w + x;
            let px = layer[idx];
            if px.a() == 0 {
                continue;
            }
            // Sobel 3x3 gradient
            let gx = -height[idx - w - 1] + height[idx - w + 1] - 2.0 * height[idx - 1]
                + 2.0 * height[idx + 1]
                - height[idx + w - 1]
                + height[idx + w + 1];
            let gy = -height[idx - w - 1] - 2.0 * height[idx - w] - height[idx - w + 1]
                + height[idx + w - 1]
                + 2.0 * height[idx + w]
                + height[idx + w + 1];

            if gx.abs() < 1e-4 && gy.abs() < 1e-4 {
                continue;
            }
            let nx = -gx * 1.4;
            let ny = -gy * 1.4;
            let nz = 1.0f32;
            let n_len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-6);
            let (nx, ny, nz) = (nx / n_len, ny / n_len, nz / n_len);

            let ndotl = (nx * lx + ny * ly + nz * lz).max(0.0);
            let ndoth = (nx * hx + ny * hy + nz * hz).max(0.0);
            let spec = ndoth.powf(18.0) * 0.42;
            let shade = 0.58 + 0.55 * ndotl;

            let r = ((px.r() as f32) * shade + 255.0 * spec)
                .round()
                .clamp(0.0, 255.0) as u8;
            let g = ((px.g() as f32) * shade + 255.0 * spec)
                .round()
                .clamp(0.0, 255.0) as u8;
            let b = ((px.b() as f32) * shade + 255.0 * spec)
                .round()
                .clamp(0.0, 255.0) as u8;
            layer[idx] = PackedRgba::new(r, g, b, px.a());
        }
    }
}

/// Applies `a:reflection` (vertical mirror + linear alpha ramp + optional Gaussian blur) onto `dst`.
pub fn apply_reflection_onto_surface(
    dst: &mut RasterSurface,
    layer: &[PackedRgba],
    layer_rect: (i32, i32, usize, usize),
    refl: &ReflectionSpec,
    emu_to_px: f64,
    scissor: PixelScissor,
) {
    let (layer_x, layer_y, w, h) = layer_rect;
    if w == 0 || h == 0 || layer.len() < w * h {
        return;
    }
    let gap_px = ((refl.dist.0 as f64) * emu_to_px).round().max(0.0) as i32;
    let frac = ((refl.end_pos_100k as f64) / 100_000.0).clamp(0.05, 1.0);
    let refl_h = (((h as f64) * frac).round() as usize).clamp(1, h);
    let start_a = ((refl.start_alpha_100k as f64) / 100_000.0).clamp(0.0, 1.0);
    let end_a = ((refl.end_alpha_100k as f64) / 100_000.0).clamp(0.0, 1.0);

    let mut flipped = vec![PackedRgba::TRANSPARENT; w * refl_h];
    for ry in 0..refl_h {
        let src_y = h - 1 - ry;
        let t = (ry as f64) / (refl_h.max(1) as f64);
        let fade = (start_a + (end_a - start_a) * t).clamp(0.0, 1.0);
        for x in 0..w {
            let p = layer[src_y * w + x];
            if p.a() == 0 {
                continue;
            }
            let out_a = ((p.a() as f64) * fade).round().clamp(0.0, 255.0) as u8;
            flipped[ry * w + x] = PackedRgba::new(p.r(), p.g(), p.b(), out_a);
        }
    }
    let sigma = ((refl.blur_rad.0 as f64) * emu_to_px * 0.45).clamp(0.0, 16.0);
    if sigma >= 0.4 {
        blur_rgba_buffer_q16(&mut flipped, w, refl_h, sigma);
    }

    let sc = scissor.clamp_to(dst.width, dst.height);
    let base_y = layer_y + (h as i32) + gap_px;
    for ry in 0..refl_h {
        let dy = base_y + ry as i32;
        if dy < sc.min_y as i32 || dy >= sc.max_y as i32 {
            continue;
        }
        let dst_row = (dy as usize) * (dst.width as usize);
        let src_row = ry * w;
        for x in 0..w {
            let dx = layer_x + x as i32;
            if dx < sc.min_x as i32 || dx >= sc.max_x as i32 {
                continue;
            }
            let sp = flipped[src_row + x];
            if sp.a() > 0 {
                let di = dst_row + dx as usize;
                dst.pixels[di] = PackedRgba::blend_over(sp, dst.pixels[di]);
            }
        }
    }
}

/// DrawingML `a:blip` color/pixel transform pipeline operations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BlipColorTransform {
    Grayscale,
    BiLevel {
        threshold_pct: f64,
    },
    Duotone {
        dark: RgbColor,
        light: RgbColor,
    },
    ColorChange {
        from: RgbColor,
        to: RgbColor,
        to_alpha: u8,
        tolerance: u8,
    },
    Luminance {
        bright_pct: f64,
        contrast_pct: f64,
    },
    HslShift {
        hue_deg: f64,
        sat_pct: f64,
        lum_pct: f64,
    },
    AlphaModFix {
        alpha_pct: f64,
    },
    Tint {
        color: RgbColor,
        amount: f64,
    },
}

/// Applies an ordered list of DrawingML `a:blip` color transforms in-place to an RGBA pixel buffer.
pub fn apply_blip_color_transforms(pixels: &mut [PackedRgba], transforms: &[BlipColorTransform]) {
    if pixels.is_empty() || transforms.is_empty() {
        return;
    }
    for &tf in transforms {
        match tf {
            BlipColorTransform::Grayscale => {
                for p in pixels.iter_mut() {
                    let y = ((77 * (p.r() as u32) + 150 * (p.g() as u32) + 29 * (p.b() as u32))
                        >> 8) as u8;
                    *p = PackedRgba::new(y, y, y, p.a());
                }
            }
            BlipColorTransform::BiLevel { threshold_pct } => {
                let thresh = ((threshold_pct.clamp(0.0, 100.0) / 100.0) * 255.0).round() as u32;
                for p in pixels.iter_mut() {
                    let y = (77 * (p.r() as u32) + 150 * (p.g() as u32) + 29 * (p.b() as u32)) >> 8;
                    let v = if y >= thresh { 255u8 } else { 0u8 };
                    *p = PackedRgba::new(v, v, v, p.a());
                }
            }
            BlipColorTransform::Duotone { dark, light } => {
                for p in pixels.iter_mut() {
                    let t = ((77 * (p.r() as u32) + 150 * (p.g() as u32) + 29 * (p.b() as u32))
                        >> 8) as f64
                        / 255.0;
                    let r = ((dark.r as f64) + ((light.r as f64) - (dark.r as f64)) * t)
                        .round()
                        .clamp(0.0, 255.0) as u8;
                    let g = ((dark.g as f64) + ((light.g as f64) - (dark.g as f64)) * t)
                        .round()
                        .clamp(0.0, 255.0) as u8;
                    let b = ((dark.b as f64) + ((light.b as f64) - (dark.b as f64)) * t)
                        .round()
                        .clamp(0.0, 255.0) as u8;
                    *p = PackedRgba::new(r, g, b, p.a());
                }
            }
            BlipColorTransform::ColorChange {
                from,
                to,
                to_alpha,
                tolerance,
            } => {
                let tol = tolerance as i32;
                for p in pixels.iter_mut() {
                    if (p.r() as i32 - from.r as i32).abs() <= tol
                        && (p.g() as i32 - from.g as i32).abs() <= tol
                        && (p.b() as i32 - from.b as i32).abs() <= tol
                    {
                        let a = ((p.a() as u32 * to_alpha as u32 + 127) / 255) as u8;
                        *p = PackedRgba::new(to.r, to.g, to.b, a);
                    }
                }
            }
            BlipColorTransform::Luminance {
                bright_pct,
                contrast_pct,
            } => {
                let br = (bright_pct / 100.0).clamp(-1.0, 1.0);
                let ct = (contrast_pct / 100.0).clamp(-1.0, 1.0);
                let slope = if ct >= 0.0 {
                    1.0 / (1.0 - ct.min(0.95))
                } else {
                    1.0 + ct
                };
                for p in pixels.iter_mut() {
                    let adj = |c: u8| -> u8 {
                        let v = (c as f64) / 255.0 + br;
                        let c_out = (v - 0.5) * slope + 0.5;
                        (c_out * 255.0).round().clamp(0.0, 255.0) as u8
                    };
                    *p = PackedRgba::new(adj(p.r()), adj(p.g()), adj(p.b()), p.a());
                }
            }
            BlipColorTransform::HslShift {
                hue_deg,
                sat_pct,
                lum_pct,
            } => {
                let h_shift = (hue_deg / 360.0).rem_euclid(1.0);
                let s_delta = (sat_pct / 100.0).clamp(-1.0, 1.0);
                let l_delta = (lum_pct / 100.0).clamp(-1.0, 1.0);
                for p in pixels.iter_mut() {
                    let (h, s, l) = rgb_to_hsl(p.r(), p.g(), p.b());
                    let nh = (h + h_shift).rem_euclid(1.0);
                    let ns = (s + s_delta).clamp(0.0, 1.0);
                    let nl = (l + l_delta).clamp(0.0, 1.0);
                    let (r, g, b) = hsl_to_rgb(nh, ns, nl);
                    *p = PackedRgba::new(r, g, b, p.a());
                }
            }
            BlipColorTransform::AlphaModFix { alpha_pct } => {
                let fac = (alpha_pct / 100.0).clamp(0.0, 1.0);
                for p in pixels.iter_mut() {
                    let na = ((p.a() as f64) * fac).round().clamp(0.0, 255.0) as u8;
                    *p = PackedRgba::new(p.r(), p.g(), p.b(), na);
                }
            }
            BlipColorTransform::Tint { color, amount } => {
                let amt = amount.clamp(0.0, 1.0);
                let tint_px = PackedRgba::from_rgb(color, (amt * 255.0).round() as u8);
                for p in pixels.iter_mut() {
                    let out = blend_pixel_op(BlendOp::SrcOver, tint_px, *p);
                    *p = PackedRgba::new(out.r(), out.g(), out.b(), p.a());
                }
            }
        }
    }
}

/// Runs the complete DrawingML offscreen effect pipeline (outer shadow -> glow -> softEdge ->
/// inner shadow -> 3D bevel -> composite layer -> reflection) into `dst`.
#[allow(clippy::too_many_arguments)]
pub fn composite_effect_layer_onto_surface(
    dst: &mut RasterSurface,
    layer: &mut [PackedRgba],
    layer_x: i32,
    layer_y: i32,
    w: usize,
    h: usize,
    cfg: &EffectStackConfig,
    emu_to_px: f64,
    scissor: PixelScissor,
) {
    if w == 0 || h == 0 || layer.len() < w * h {
        return;
    }

    // 1. Soft edge modifies layer alpha prior to downstream shadows/glows
    if let Some(se) = cfg.soft_edge {
        let r_px = (se.0 as f64) * emu_to_px;
        apply_soft_edge_in_place(layer, w, h, r_px);
    }

    // 2. Outer shadow rendered behind the shape
    if let Some(ref sh) = cfg.outer_shadow {
        let dir_rad = ((sh.dir_60k as f64) / 60_000.0) * (PI / 180.0);
        let dist_px = (sh.dist.0 as f64) * emu_to_px;
        let dx = (dist_px * dir_rad.cos()).round() as i32;
        let dy = (dist_px * dir_rad.sin()).round() as i32;
        let sigma = ((sh.blur_rad.0 as f64) * emu_to_px * 0.45).clamp(0.4, 28.0);
        let mut mask: Vec<u8> = layer.iter().map(|p| p.a()).collect();
        blur_alpha_channel_q16(&mut mask, w, h, sigma);
        let sc = scissor.clamp_to(dst.width, dst.height);
        let sa = sh.alpha as u32;
        for ly in 0..h {
            let py = layer_y + ly as i32 + dy;
            if py < sc.min_y as i32 || py >= sc.max_y as i32 {
                continue;
            }
            let drow = (py as usize) * (dst.width as usize);
            let srow = ly * w;
            for lx in 0..w {
                let px = layer_x + lx as i32 + dx;
                if px < sc.min_x as i32 || px >= sc.max_x as i32 {
                    continue;
                }
                let ma = ((mask[srow + lx] as u32) * sa + 127) / 255;
                if ma > 0 {
                    let sp = PackedRgba::from_rgb(sh.color, ma as u8);
                    dst.pixels[drow + px as usize] =
                        PackedRgba::blend_over(sp, dst.pixels[drow + px as usize]);
                }
            }
        }
    }

    // 3. Glow halo behind shape
    if let Some(ref gl) = cfg.glow {
        apply_glow_onto_surface(dst, layer, (layer_x, layer_y, w, h), gl, emu_to_px, scissor);
    }

    // 4. Inner shadow & 3D bevel shaded onto the shape interior
    if let Some(ref inner) = cfg.inner_shadow {
        apply_inner_shadow_in_place(layer, w, h, inner, emu_to_px);
    }
    if let Some(ref bev) = cfg.bevel_3d {
        apply_bevel_3d_shading_in_place(
            layer,
            w,
            h,
            bev,
            emu_to_px,
            cfg.light_azimuth_deg,
            cfg.light_elevation_deg,
        );
    }

    // 5. Composite foreground shape layer onto destination surface
    let sc = scissor.clamp_to(dst.width, dst.height);
    for ly in 0..h {
        let py = layer_y + ly as i32;
        if py < sc.min_y as i32 || py >= sc.max_y as i32 {
            continue;
        }
        let drow = (py as usize) * (dst.width as usize);
        let srow = ly * w;
        for lx in 0..w {
            let px = layer_x + lx as i32;
            if px < sc.min_x as i32 || px >= sc.max_x as i32 {
                continue;
            }
            let sp = layer[srow + lx];
            if sp.a() > 0 {
                let di = drow + px as usize;
                dst.pixels[di] = PackedRgba::blend_over(sp, dst.pixels[di]);
            }
        }
    }

    // 6. Reflection below shape
    if let Some(ref refl) = cfg.reflection {
        apply_reflection_onto_surface(
            dst,
            layer,
            (layer_x, layer_y, w, h),
            refl,
            emu_to_px,
            scissor,
        );
    }
}

fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f64, f64, f64) {
    let rf = (r as f64) / 255.0;
    let gf = (g as f64) / 255.0;
    let bf = (b as f64) / 255.0;
    let max_c = rf.max(gf).max(bf);
    let min_c = rf.min(gf).min(bf);
    let l = 0.5 * (max_c + min_c);
    if (max_c - min_c).abs() < 1e-9 {
        return (0.0, 0.0, l);
    }
    let d = max_c - min_c;
    let s = if l > 0.5 {
        d / (2.0 - max_c - min_c)
    } else {
        d / (max_c + min_c)
    };
    let h = if (max_c - rf).abs() < 1e-9 {
        ((gf - bf) / d + if gf < bf { 6.0 } else { 0.0 }) / 6.0
    } else if (max_c - gf).abs() < 1e-9 {
        ((bf - rf) / d + 2.0) / 6.0
    } else {
        ((rf - gf) / d + 4.0) / 6.0
    };
    (h, s, l)
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
    if s <= 1e-9 {
        let v = (l * 255.0).round().clamp(0.0, 255.0) as u8;
        return (v, v, v);
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let hue2rgb = |t_in: f64| -> f64 {
        let mut t = t_in;
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    (
        (hue2rgb(h + 1.0 / 3.0) * 255.0).round().clamp(0.0, 255.0) as u8,
        (hue2rgb(h) * 255.0).round().clamp(0.0, 255.0) as u8,
        (hue2rgb(h - 1.0 / 3.0) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}
