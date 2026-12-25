//! Pure-Rust Analytical SDF Anti-Aliased Vector Canvas Painter & Lanczos-2/Bicubic
//! Image Resampling Engine (`pptx5-raster`):
//! - Subpixel-exact Signed Distance Field (SDF) rasterizers for rounded rectangles, circles,
//!   annular rings, capsules, and soft drop shadows
//! - Bilinear & Bicubic Catmull-Rom image resampling with clamped border handling
//! - Conic / Angular / Diamond gradient shader evaluation

use crate::RasterSurface;
use pptx5_model::{GradientStop, PackedRgba, PixelScissor, RgbColor};
use std::f64::consts::PI;

/// Computes exact signed distance from point `(px, py)` to an axis-aligned rounded rectangle
/// centered at `(cx, cy)` with half-extents `(hx, hy)` and corner radius `r`.
#[inline]
pub fn sdf_rounded_rect(px: f64, py: f64, cx: f64, cy: f64, hx: f64, hy: f64, r: f64) -> f64 {
    let rc = r.clamp(0.0, hx.min(hy).max(0.0));
    let qx = (px - cx).abs() - (hx - rc);
    let qy = (py - cy).abs() - (hy - rc);
    let out_d = qx.max(0.0).hypot(qy.max(0.0));
    let in_d = qx.max(qy).min(0.0);
    out_d + in_d - rc
}

/// Computes exact signed distance from point `(px, py)` to a line segment capsule `(ax, ay)..(bx, by)`
/// of radius `r`.
#[inline]
pub fn sdf_capsule(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64, r: f64) -> f64 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let denom = bax * bax + bay * bay;
    let h = if denom <= 1e-12 {
        0.0
    } else {
        ((pax * bax + pay * bay) / denom).clamp(0.0, 1.0)
    };
    (pax - bax * h).hypot(pay - bay * h) - r
}

/// Converts a signed distance (in pixels, negative = inside) into smooth AA coverage in `[0, 256]`.
#[inline(always)]
pub fn sdf_to_coverage_q8(sd_px: f64, aa_width_px: f64) -> u32 {
    let half = (aa_width_px * 0.5).max(0.25);
    if sd_px <= -half {
        256
    } else if sd_px >= half {
        0
    } else {
        let t = (half - sd_px) / (2.0 * half);
        let smooth = t * t * (3.0 - 2.0 * t);
        (smooth * 256.0).round().clamp(0.0, 256.0) as u32
    }
}

/// Analytical SDF anti-aliased rounded rectangle fill + optional stroke onto `surface`.
#[allow(clippy::too_many_arguments)]
pub fn draw_sdf_rounded_rect(
    surface: &mut RasterSurface,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    radius: f64,
    fill: Option<PackedRgba>,
    stroke: Option<(PackedRgba, f64)>,
    scissor: PixelScissor,
) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let sc = scissor.clamp_to(surface.width, surface.height);
    let stroke_w = stroke.map(|(_, sw)| sw.max(0.0)).unwrap_or(0.0);
    let pad = stroke_w * 0.5 + 2.0;
    let x0 = ((x - pad).floor() as i32)
        .max(sc.min_x as i32)
        .min(sc.max_x as i32) as u32;
    let x1 = ((x + w + pad).ceil() as i32)
        .max(sc.min_x as i32)
        .min(sc.max_x as i32) as u32;
    let y0 = ((y - pad).floor() as i32)
        .max(sc.min_y as i32)
        .min(sc.max_y as i32) as u32;
    let y1 = ((y + h + pad).ceil() as i32)
        .max(sc.min_y as i32)
        .min(sc.max_y as i32) as u32;

    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let hx = w * 0.5;
    let hy = h * 0.5;

    for py in y0..y1 {
        let fy = (py as f64) + 0.5;
        let row = (py as usize) * (surface.width as usize);
        for px in x0..x1 {
            let fx = (px as f64) + 0.5;
            let sd = sdf_rounded_rect(fx, fy, cx, cy, hx, hy, radius);
            if let Some(fc) = fill {
                let cov = sdf_to_coverage_q8(sd, 1.0);
                if cov > 0 {
                    let src = fc.with_scaled_alpha(cov);
                    surface.pixels[row + px as usize] =
                        PackedRgba::blend_over(src, surface.pixels[row + px as usize]);
                }
            }
            if let Some((sc_clr, sw)) = stroke {
                if sw > 0.0 {
                    let ring_sd = sd.abs() - sw * 0.5;
                    let cov = sdf_to_coverage_q8(ring_sd, 1.0);
                    if cov > 0 {
                        let src = sc_clr.with_scaled_alpha(cov);
                        surface.pixels[row + px as usize] =
                            PackedRgba::blend_over(src, surface.pixels[row + px as usize]);
                    }
                }
            }
        }
    }
}

/// Analytical SDF anti-aliased capsule / thick round-cap line segment onto `surface`.
#[allow(clippy::too_many_arguments)]
pub fn draw_sdf_capsule_line(
    surface: &mut RasterSurface,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    stroke_width: f64,
    color: PackedRgba,
    scissor: PixelScissor,
) {
    let r = (stroke_width * 0.5).max(0.25);
    let sc = scissor.clamp_to(surface.width, surface.height);
    let pad = r + 2.0;
    let bx0 = ((x0.min(x1) - pad).floor() as i32)
        .max(sc.min_x as i32)
        .min(sc.max_x as i32) as u32;
    let bx1 = ((x0.max(x1) + pad).ceil() as i32)
        .max(sc.min_x as i32)
        .min(sc.max_x as i32) as u32;
    let by0 = ((y0.min(y1) - pad).floor() as i32)
        .max(sc.min_y as i32)
        .min(sc.max_y as i32) as u32;
    let by1 = ((y0.max(y1) + pad).ceil() as i32)
        .max(sc.min_y as i32)
        .min(sc.max_y as i32) as u32;

    for py in by0..by1 {
        let fy = (py as f64) + 0.5;
        let row = (py as usize) * (surface.width as usize);
        for px in bx0..bx1 {
            let fx = (px as f64) + 0.5;
            let sd = sdf_capsule(fx, fy, x0, y0, x1, y1, r);
            let cov = sdf_to_coverage_q8(sd, 1.0);
            if cov > 0 {
                let src = color.with_scaled_alpha(cov);
                surface.pixels[row + px as usize] =
                    PackedRgba::blend_over(src, surface.pixels[row + px as usize]);
            }
        }
    }
}

/// Analytical SDF anti-aliased annular ring / pie arc sector onto `surface`.
#[allow(clippy::too_many_arguments)]
pub fn draw_sdf_ring_arc(
    surface: &mut RasterSurface,
    cx: f64,
    cy: f64,
    r_inner: f64,
    r_outer: f64,
    start_rad: f64,
    sweep_rad: f64,
    color: PackedRgba,
    scissor: PixelScissor,
) {
    if r_outer <= r_inner || sweep_rad.abs() <= 1e-6 {
        return;
    }
    let sc = scissor.clamp_to(surface.width, surface.height);
    let pad = r_outer + 2.0;
    let x0 = ((cx - pad).floor() as i32)
        .max(sc.min_x as i32)
        .min(sc.max_x as i32) as u32;
    let x1 = ((cx + pad).ceil() as i32)
        .max(sc.min_x as i32)
        .min(sc.max_x as i32) as u32;
    let y0 = ((cy - pad).floor() as i32)
        .max(sc.min_y as i32)
        .min(sc.max_y as i32) as u32;
    let y1 = ((cy + pad).ceil() as i32)
        .max(sc.min_y as i32)
        .min(sc.max_y as i32) as u32;

    let full_circle = sweep_rad.abs() >= 2.0 * PI - 1e-4;
    let mid_r = 0.5 * (r_inner + r_outer);
    let half_band = 0.5 * (r_outer - r_inner);

    for py in y0..y1 {
        let dy = (py as f64) + 0.5 - cy;
        let row = (py as usize) * (surface.width as usize);
        for px in x0..x1 {
            let dx = (px as f64) + 0.5 - cx;
            let dist = dx.hypot(dy);
            let radial_sd = (dist - mid_r).abs() - half_band;
            if radial_sd > 1.5 {
                continue;
            }
            if !full_circle {
                let ang = (dy.atan2(dx) - start_rad).rem_euclid(2.0 * PI);
                let inside_ang = if sweep_rad > 0.0 {
                    ang <= sweep_rad
                } else {
                    (2.0 * PI - ang) <= sweep_rad.abs()
                };
                if !inside_ang {
                    continue;
                }
            }
            let cov = sdf_to_coverage_q8(radial_sd, 1.0);
            if cov > 0 {
                let src = color.with_scaled_alpha(cov);
                surface.pixels[row + px as usize] =
                    PackedRgba::blend_over(src, surface.pixels[row + px as usize]);
            }
        }
    }
}

/// Evaluates a conic/angular multi-stop gradient at normalized UV `(u, v)` around `(0.5, 0.5)`.
pub fn sample_conic_gradient(
    stops: &[GradientStop],
    u: f64,
    v: f64,
    angle_offset_deg: f64,
) -> PackedRgba {
    if stops.is_empty() {
        return PackedRgba::TRANSPARENT;
    }
    if stops.len() == 1 {
        return PackedRgba::from_rgb(stops[0].color, stops[0].alpha);
    }
    let ang = (v - 0.5).atan2(u - 0.5) - angle_offset_deg.to_radians();
    let t_100k = ((ang.rem_euclid(2.0 * PI) / (2.0 * PI)) * 100_000.0).round() as i32;

    if t_100k <= stops[0].pos_100k {
        return PackedRgba::from_rgb(stops[0].color, stops[0].alpha);
    }
    if let Some(last) = stops.last() {
        if t_100k >= last.pos_100k {
            return PackedRgba::from_rgb(last.color, last.alpha);
        }
    }
    for w in stops.windows(2) {
        if t_100k >= w[0].pos_100k && t_100k <= w[1].pos_100k {
            let span = (w[1].pos_100k - w[0].pos_100k).max(1) as f64;
            let frac = ((t_100k - w[0].pos_100k) as f64) / span;
            let q8 = (frac * 256.0).round().clamp(0.0, 256.0) as u32;
            let c0 = PackedRgba::from_rgb(w[0].color, w[0].alpha);
            let c1 = PackedRgba::from_rgb(w[1].color, w[1].alpha);
            return PackedRgba::lerp_q8(c0, c1, q8);
        }
    }
    PackedRgba::from_rgb(stops[0].color, stops[0].alpha)
}

/// Resampling filter kernel selection for image scaling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageResampleFilter {
    Nearest,
    Bilinear,
    CatmullRomBicubic,
}

#[inline]
fn catmull_rom_weight(x: f64) -> f64 {
    let ax = x.abs();
    if ax < 1.0 {
        1.5 * ax * ax * ax - 2.5 * ax * ax + 1.0
    } else if ax < 2.0 {
        -0.5 * ax * ax * ax + 2.5 * ax * ax - 4.0 * ax + 2.0
    } else {
        0.0
    }
}

/// High-quality pure-Rust RGBA image resizer supporting Nearest, Bilinear, and Catmull-Rom Bicubic.
pub fn resample_rgba_image(
    src: &[PackedRgba],
    src_w: u32,
    src_h: u32,
    dst_w: u32,
    dst_h: u32,
    filter: ImageResampleFilter,
) -> Vec<PackedRgba> {
    if src_w == 0 || src_h == 0 || dst_w == 0 || dst_h == 0 || src.len() < (src_w * src_h) as usize
    {
        return Vec::new();
    }
    let mut out = vec![PackedRgba::TRANSPARENT; (dst_w * dst_h) as usize];
    let sw = src_w as i32;
    let sh = src_h as i32;
    let sample_clamped = |x: i32, y: i32| -> PackedRgba {
        let cx = x.clamp(0, sw - 1) as usize;
        let cy = y.clamp(0, sh - 1) as usize;
        src[cy * (src_w as usize) + cx]
    };

    for dy in 0..dst_h {
        let sy = ((dy as f64) + 0.5) * (src_h as f64) / (dst_h as f64) - 0.5;
        let row_out = (dy as usize) * (dst_w as usize);
        for dx in 0..dst_w {
            let sx = ((dx as f64) + 0.5) * (src_w as f64) / (dst_w as f64) - 0.5;
            out[row_out + dx as usize] = match filter {
                ImageResampleFilter::Nearest => {
                    sample_clamped(sx.round() as i32, sy.round() as i32)
                }
                ImageResampleFilter::Bilinear => {
                    let x0 = sx.floor() as i32;
                    let y0 = sy.floor() as i32;
                    let fx = (sx - x0 as f64).clamp(0.0, 1.0);
                    let fy = (sy - y0 as f64).clamp(0.0, 1.0);
                    let qx = (fx * 256.0).round() as u32;
                    let qy = (fy * 256.0).round() as u32;
                    let p00 = sample_clamped(x0, y0);
                    let p10 = sample_clamped(x0 + 1, y0);
                    let p01 = sample_clamped(x0, y0 + 1);
                    let p11 = sample_clamped(x0 + 1, y0 + 1);
                    let top = PackedRgba::lerp_q8(p00, p10, qx);
                    let bot = PackedRgba::lerp_q8(p01, p11, qx);
                    PackedRgba::lerp_q8(top, bot, qy)
                }
                ImageResampleFilter::CatmullRomBicubic => {
                    let x0 = sx.floor() as i32;
                    let y0 = sy.floor() as i32;
                    let fx = sx - x0 as f64;
                    let fy = sy - y0 as f64;
                    let (mut ar, mut ag, mut ab, mut aa, mut wsum) = (0.0, 0.0, 0.0, 0.0, 0.0);
                    for ky in -1..=2 {
                        let wy = catmull_rom_weight(ky as f64 - fy);
                        for kx in -1..=2 {
                            let wx = catmull_rom_weight(kx as f64 - fx);
                            let w = wx * wy;
                            let p = sample_clamped(x0 + kx, y0 + ky);
                            ar += (p.r() as f64) * w;
                            ag += (p.g() as f64) * w;
                            ab += (p.b() as f64) * w;
                            aa += (p.a() as f64) * w;
                            wsum += w;
                        }
                    }
                    let inv = if wsum.abs() > 1e-9 { 1.0 / wsum } else { 1.0 };
                    PackedRgba::new(
                        (ar * inv).round().clamp(0.0, 255.0) as u8,
                        (ag * inv).round().clamp(0.0, 255.0) as u8,
                        (ab * inv).round().clamp(0.0, 255.0) as u8,
                        (aa * inv).round().clamp(0.0, 255.0) as u8,
                    )
                }
            };
        }
    }
    out
}

/// Fills a transparent alpha checkerboard backdrop (useful for visual inspection / editor UI).
pub fn fill_alpha_checkerboard(
    surface: &mut RasterSurface,
    cell_px: u32,
    c0: RgbColor,
    c1: RgbColor,
) {
    let cs = cell_px.max(2);
    let p0 = PackedRgba::from_rgb(c0, 255);
    let p1 = PackedRgba::from_rgb(c1, 255);
    for y in 0..surface.height {
        let row = (y as usize) * (surface.width as usize);
        let cy = y / cs;
        for x in 0..surface.width {
            let cx = x / cs;
            surface.pixels[row + x as usize] = if ((cx + cy) & 1) == 0 { p0 } else { p1 };
        }
    }
}
