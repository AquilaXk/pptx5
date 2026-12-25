//! Pure-Rust Color Management, Median-Cut Palette Quantization, and Dithering Engine (`pptx5-raster`):
//! - ICC v2/v4 minimal header & sRGB/Display-P3/AdobeRGB 3x3 chromatic adaptation matrix converter
//! - Floyd-Steinberg error-diffusion dithering and Bayer 4x4 ordered dithering
//! - Median-Cut 256-color palette quantizer for compact indexed-color image export
//! - Perceptual image diff metrics (MAE, PSNR, 8x8 luminance SSIM, foreground-only parity) in pure Rust!

use crate::RasterSurface;
use pptx5_model::{PackedRgba, RgbColor};

/// Standard RGB color working spaces with D65 white point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RgbWorkingSpace {
    SRgb,
    DisplayP3,
    AdobeRgb1998,
    Rec2020,
}

#[inline]
fn srgb_to_linear(c: u8) -> f64 {
    let v = (c as f64) / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_to_srgb(v: f64) -> u8 {
    let c = v.clamp(0.0, 1.0);
    let s = if c <= 0.0031308 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

/// Converts a color from `source_space` into canonical sRGB using exact 3x3 XYZ matrices.
pub fn convert_working_space_to_srgb(c: RgbColor, source_space: RgbWorkingSpace) -> RgbColor {
    if source_space == RgbWorkingSpace::SRgb {
        return c;
    }
    let (lr, lg, lb) = match source_space {
        RgbWorkingSpace::SRgb => return c,
        RgbWorkingSpace::DisplayP3 => (
            srgb_to_linear(c.r),
            srgb_to_linear(c.g),
            srgb_to_linear(c.b),
        ),
        RgbWorkingSpace::AdobeRgb1998 => (
            ((c.r as f64) / 255.0).powf(2.19921875),
            ((c.g as f64) / 255.0).powf(2.19921875),
            ((c.b as f64) / 255.0).powf(2.19921875),
        ),
        RgbWorkingSpace::Rec2020 => (
            ((c.r as f64) / 255.0).powf(2.4),
            ((c.g as f64) / 255.0).powf(2.4),
            ((c.b as f64) / 255.0).powf(2.4),
        ),
    };

    // Source Linear RGB -> CIE XYZ (D65)
    let (x, y, z) = match source_space {
        RgbWorkingSpace::DisplayP3 => (
            0.4865709 * lr + 0.2656677 * lg + 0.1982173 * lb,
            0.2289746 * lr + 0.6917385 * lg + 0.0792869 * lb,
            0.0000000 * lr + 0.0451134 * lg + 1.0439444 * lb,
        ),
        RgbWorkingSpace::AdobeRgb1998 => (
            0.5767309 * lr + 0.1855540 * lg + 0.1881852 * lb,
            0.2973769 * lr + 0.6273491 * lg + 0.0752741 * lb,
            0.0270343 * lr + 0.0706872 * lg + 0.9911085 * lb,
        ),
        RgbWorkingSpace::Rec2020 => (
            0.6369580 * lr + 0.1446169 * lg + 0.1688810 * lb,
            0.2627002 * lr + 0.6779981 * lg + 0.0593017 * lb,
            0.0000000 * lr + 0.0280727 * lg + 1.0609851 * lb,
        ),
        RgbWorkingSpace::SRgb => unreachable!(),
    };

    // CIE XYZ (D65) -> Linear sRGB
    let sr = 3.2404542 * x - 1.5371385 * y - 0.4985314 * z;
    let sg = -0.9692660 * x + 1.8760108 * y + 0.0415560 * z;
    let sb = 0.0556434 * x - 0.2040259 * y + 1.0572252 * z;

    RgbColor {
        r: linear_to_srgb(sr),
        g: linear_to_srgb(sg),
        b: linear_to_srgb(sb),
    }
}

/// Minimal ICC profile header inspector identifying color space & signature safely.
#[derive(Debug, Clone)]
pub struct IccProfileHeader {
    pub profile_size: u32,
    pub version_major: u8,
    pub device_class: [u8; 4],
    pub color_space: [u8; 4],
    pub pcs: [u8; 4],
}

pub fn parse_icc_profile_header(data: &[u8]) -> Option<IccProfileHeader> {
    if data.len() < 128 || &data[36..40] != b"acsp" {
        return None;
    }
    let profile_size = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
    Some(IccProfileHeader {
        profile_size,
        version_major: data[8],
        device_class: [data[12], data[13], data[14], data[15]],
        color_space: [data[16], data[17], data[18], data[19]],
        pcs: [data[20], data[21], data[22], data[23]],
    })
}

/// Quantized indexed image result from Median-Cut quantization.
#[derive(Debug, Clone)]
pub struct QuantizedPaletteImage {
    pub width: u32,
    pub height: u32,
    pub palette: Vec<RgbColor>,
    pub indices: Vec<u8>,
}

#[derive(Clone)]
struct ColorBox {
    colors: Vec<RgbColor>,
}

impl ColorBox {
    fn channel_ranges(&self) -> (u8, u8, u8) {
        let (mut r0, mut r1) = (255u8, 0u8);
        let (mut g0, mut g1) = (255u8, 0u8);
        let (mut b0, mut b1) = (255u8, 0u8);
        for &c in &self.colors {
            r0 = r0.min(c.r);
            r1 = r1.max(c.r);
            g0 = g0.min(c.g);
            g1 = g1.max(c.g);
            b0 = b0.min(c.b);
            b1 = b1.max(c.b);
        }
        (
            r1.saturating_sub(r0),
            g1.saturating_sub(g0),
            b1.saturating_sub(b0),
        )
    }

    fn max_range(&self) -> u8 {
        let (rr, gr, br) = self.channel_ranges();
        rr.max(gr).max(br)
    }

    fn average_color(&self) -> RgbColor {
        if self.colors.is_empty() {
            return RgbColor::BLACK;
        }
        let (mut sr, mut sg, mut sb) = (0u64, 0u64, 0u64);
        for &c in &self.colors {
            sr += c.r as u64;
            sg += c.g as u64;
            sb += c.b as u64;
        }
        let n = self.colors.len() as u64;
        RgbColor {
            r: (sr / n) as u8,
            g: (sg / n) as u8,
            b: (sb / n) as u8,
        }
    }
}

/// Builds a Median-Cut palette of up to `max_colors` (2..=256) and maps pixels with optional
/// Floyd-Steinberg error diffusion dithering.
pub fn quantize_surface_median_cut(
    surface: &RasterSurface,
    max_colors: usize,
    floyd_steinberg_dither: bool,
) -> QuantizedPaletteImage {
    let target = max_colors.clamp(2, 256);
    let w = surface.width as usize;
    let h = surface.height as usize;
    if w == 0 || h == 0 {
        return QuantizedPaletteImage {
            width: surface.width,
            height: surface.height,
            palette: vec![RgbColor::WHITE],
            indices: Vec::new(),
        };
    }

    // Subsample up to 16,384 pixels for fast deterministic box splitting
    let stride = (surface.pixels.len() / 16_384).max(1);
    let sample_colors: Vec<RgbColor> = surface
        .pixels
        .iter()
        .step_by(stride)
        .map(|p| RgbColor {
            r: p.r(),
            g: p.g(),
            b: p.b(),
        })
        .collect();

    let mut boxes = vec![ColorBox {
        colors: sample_colors,
    }];
    while boxes.len() < target {
        let split_idx = boxes
            .iter()
            .enumerate()
            .filter(|(_, b)| b.colors.len() >= 2 && b.max_range() > 0)
            .max_by_key(|(_, b)| (b.max_range() as usize) * b.colors.len())
            .map(|(i, _)| i);
        let idx = match split_idx {
            Some(i) => i,
            None => break,
        };
        let mut bx = boxes.swap_remove(idx);
        let (rr, gr, br) = bx.channel_ranges();
        if rr >= gr && rr >= br {
            bx.colors.sort_unstable_by_key(|c| c.r);
        } else if gr >= br {
            bx.colors.sort_unstable_by_key(|c| c.g);
        } else {
            bx.colors.sort_unstable_by_key(|c| c.b);
        }
        let mid = bx.colors.len() / 2;
        let right = bx.colors.split_off(mid);
        boxes.push(bx);
        boxes.push(ColorBox { colors: right });
    }

    let palette: Vec<RgbColor> = boxes.iter().map(|b| b.average_color()).collect();
    let nearest = |r: i32, g: i32, b: i32| -> usize {
        let mut best_i = 0usize;
        let mut best_d = i32::MAX;
        for (i, c) in palette.iter().enumerate() {
            let dr = r - c.r as i32;
            let dg = g - c.g as i32;
            let db = b - c.b as i32;
            let d = dr * dr + dg * dg + db * db;
            if d < best_d {
                best_d = d;
                best_i = i;
                if d == 0 {
                    break;
                }
            }
        }
        best_i
    };

    let mut indices = vec![0u8; w * h];
    if !floyd_steinberg_dither {
        for (i, p) in surface.pixels.iter().enumerate() {
            indices[i] = nearest(p.r() as i32, p.g() as i32, p.b() as i32) as u8;
        }
    } else {
        let mut buf: Vec<[i32; 3]> = surface
            .pixels
            .iter()
            .map(|p| [p.r() as i32, p.g() as i32, p.b() as i32])
            .collect();
        for y in 0..h {
            for x in 0..w {
                let idx = y * w + x;
                let [r, g, b] = [
                    buf[idx][0].clamp(0, 255),
                    buf[idx][1].clamp(0, 255),
                    buf[idx][2].clamp(0, 255),
                ];
                let pi = nearest(r, g, b);
                indices[idx] = pi as u8;
                let q = palette[pi];
                let er = r - q.r as i32;
                let eg = g - q.g as i32;
                let eb = b - q.b as i32;
                let diffuse = |buf: &mut [[i32; 3]], nx: usize, ny: usize, num: i32| {
                    let ni = ny * w + nx;
                    buf[ni][0] += (er * num) >> 4;
                    buf[ni][1] += (eg * num) >> 4;
                    buf[ni][2] += (eb * num) >> 4;
                };
                if x + 1 < w {
                    diffuse(&mut buf, x + 1, y, 7);
                }
                if y + 1 < h {
                    if x > 0 {
                        diffuse(&mut buf, x - 1, y + 1, 3);
                    }
                    diffuse(&mut buf, x, y + 1, 5);
                    if x + 1 < w {
                        diffuse(&mut buf, x + 1, y + 1, 1);
                    }
                }
            }
        }
    }

    QuantizedPaletteImage {
        width: surface.width,
        height: surface.height,
        palette,
        indices,
    }
}

/// Applies Bayer 4x4 ordered dithering to reduce an RGBA surface to `levels` per channel.
pub fn apply_bayer4x4_dither(surface: &mut RasterSurface, levels: u8) {
    const BAYER_4X4: [[i32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    let lv = levels.clamp(2, 64) as i32;
    let step = 255 / (lv - 1);
    for y in 0..surface.height {
        let row = (y as usize) * (surface.width as usize);
        let by = (y & 3) as usize;
        for x in 0..surface.width {
            let bx = (x & 3) as usize;
            let bias = ((BAYER_4X4[by][bx] - 8) * step) / 16;
            let p = surface.pixels[row + x as usize];
            let quant = |c: u8| -> u8 {
                let v = (c as i32 + bias).clamp(0, 255);
                (((v + step / 2) / step) * step).clamp(0, 255) as u8
            };
            surface.pixels[row + x as usize] =
                PackedRgba::new(quant(p.r()), quant(p.g()), quant(p.b()), p.a());
        }
    }
}

/// Pure-Rust surface comparison metrics (whole-image + foreground-only + PSNR + 8x8 luminance SSIM).
#[derive(Debug, Clone, Copy)]
pub struct SurfaceParityMetrics {
    pub width: u32,
    pub height: u32,
    pub exact_0lsb_pct: f64,
    pub within4_pct: f64,
    pub within16_pct: f64,
    pub fg_within16_pct: f64,
    pub mae: f64,
    pub psnr_db: f64,
    pub ssim: f64,
}

pub fn compare_raster_surfaces(a: &RasterSurface, b: &RasterSurface) -> SurfaceParityMetrics {
    let w = a.width.min(b.width) as usize;
    let h = a.height.min(b.height) as usize;
    let total = w * h;
    if total == 0 {
        return SurfaceParityMetrics {
            width: 0,
            height: 0,
            exact_0lsb_pct: 100.0,
            within4_pct: 100.0,
            within16_pct: 100.0,
            fg_within16_pct: 100.0,
            mae: 0.0,
            psnr_db: 99.0,
            ssim: 1.0,
        };
    }

    let mut exact = 0usize;
    let mut w4 = 0usize;
    let mut w16 = 0usize;
    let mut fg_tot = 0usize;
    let mut fg_w16 = 0usize;
    let mut sum_abs = 0u64;
    let mut sum_sq = 0u64;
    let mut luma_a = vec![0.0f64; total];
    let mut luma_b = vec![0.0f64; total];

    for y in 0..h {
        let ra = y * (a.width as usize);
        let rb = y * (b.width as usize);
        let ro = y * w;
        for x in 0..w {
            let pa = a.pixels[ra + x];
            let pb = b.pixels[rb + x];
            let dr = (pa.r() as i32 - pb.r() as i32).unsigned_abs();
            let dg = (pa.g() as i32 - pb.g() as i32).unsigned_abs();
            let db = (pa.b() as i32 - pb.b() as i32).unsigned_abs();
            let mx = dr.max(dg).max(db);
            sum_abs += (dr + dg + db) as u64;
            sum_sq += (dr * dr + dg * dg + db * db) as u64;
            if mx == 0 {
                exact += 1;
                w4 += 1;
                w16 += 1;
            } else if mx <= 4 {
                w4 += 1;
                w16 += 1;
            } else if mx <= 16 {
                w16 += 1;
            }
            if pa.r() < 250
                || pa.g() < 250
                || pa.b() < 250
                || pb.r() < 250
                || pb.g() < 250
                || pb.b() < 250
            {
                fg_tot += 1;
                if mx <= 16 {
                    fg_w16 += 1;
                }
            }
            luma_a[ro + x] =
                0.299 * (pa.r() as f64) + 0.587 * (pa.g() as f64) + 0.114 * (pa.b() as f64);
            luma_b[ro + x] =
                0.299 * (pb.r() as f64) + 0.587 * (pb.g() as f64) + 0.114 * (pb.b() as f64);
        }
    }

    let mse = (sum_sq as f64) / ((total * 3) as f64);
    let psnr_db = if mse <= 1e-12 {
        99.0
    } else {
        10.0 * (255.0 * 255.0 / mse).log10()
    };

    const C1: f64 = 6.5025;
    const C2: f64 = 58.5225;
    let bw = w / 8;
    let bh = h / 8;
    let mut ssim_sum = 0.0f64;
    let mut blocks = 0usize;
    for by in 0..bh {
        for bx in 0..bw {
            let (mut sx, mut sy, mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for dy in 0..8 {
                let row = (by * 8 + dy) * w + bx * 8;
                for dx in 0..8 {
                    let vx = luma_a[row + dx];
                    let vy = luma_b[row + dx];
                    sx += vx;
                    sy += vy;
                    sxx += vx * vx;
                    syy += vy * vy;
                    sxy += vx * vy;
                }
            }
            let mx = sx / 64.0;
            let my = sy / 64.0;
            let vx = (sxx / 64.0 - mx * mx).max(0.0);
            let vy = (syy / 64.0 - my * my).max(0.0);
            let cov = sxy / 64.0 - mx * my;
            let den = (mx * mx + my * my + C1) * (vx + vy + C2);
            ssim_sum += if den > 0.0 {
                (2.0 * mx * my + C1) * (2.0 * cov + C2) / den
            } else {
                1.0
            };
            blocks += 1;
        }
    }

    SurfaceParityMetrics {
        width: w as u32,
        height: h as u32,
        exact_0lsb_pct: 100.0 * (exact as f64) / (total as f64),
        within4_pct: 100.0 * (w4 as f64) / (total as f64),
        within16_pct: 100.0 * (w16 as f64) / (total as f64),
        fg_within16_pct: if fg_tot > 0 {
            100.0 * (fg_w16 as f64) / (fg_tot as f64)
        } else {
            100.0
        },
        mae: (sum_abs as f64) / ((total * 3) as f64),
        psnr_db,
        ssim: if blocks > 0 {
            ssim_sum / (blocks as f64)
        } else {
            1.0
        },
    }
}
