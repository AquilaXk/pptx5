use crate::png_codec::DecodedImage;
use pptx5_model::{BlipFilter, CropRectPct, OverlayBlendMode, PackedRgba};

pub fn apply_blip_filter_chain(
    src: &DecodedImage,
    chain: &[BlipFilter],
    emu_to_px: f64,
) -> DecodedImage {
    if chain.is_empty() || src.width == 0 || src.height == 0 {
        return src.clone();
    }
    let mut current = src.clone();
    for filter in chain {
        apply_single_blip_filter(&mut current, *filter, emu_to_px);
    }
    current
}

fn apply_single_blip_filter(img: &mut DecodedImage, filter: BlipFilter, emu_to_px: f64) {
    match filter {
        BlipFilter::AlphaModFix { amt_100k } => {
            let scale = amt_100k.clamp(0, 100_000) as u64;
            for px in &mut img.pixels {
                let na = (((px.a() as u64) * scale + 50_000) / 100_000).min(255) as u8;
                *px = PackedRgba::new(px.r(), px.g(), px.b(), na);
            }
        }
        BlipFilter::AlphaBiLevel { thresh_100k } => {
            let th = (((thresh_100k.clamp(0, 100_000) as i64) * 255) / 100_000) as u8;
            for px in &mut img.pixels {
                let na = if px.a() >= th { 255 } else { 0 };
                *px = PackedRgba::new(px.r(), px.g(), px.b(), na);
            }
        }
        BlipFilter::AlphaCeiling => {
            for px in &mut img.pixels {
                let na = if px.a() > 0 { 255 } else { 0 };
                *px = PackedRgba::new(px.r(), px.g(), px.b(), na);
            }
        }
        BlipFilter::AlphaFloor => {
            for px in &mut img.pixels {
                let na = if px.a() == 255 { 255 } else { 0 };
                *px = PackedRgba::new(px.r(), px.g(), px.b(), na);
            }
        }
        BlipFilter::AlphaInv => {
            for px in &mut img.pixels {
                *px = PackedRgba::new(px.r(), px.g(), px.b(), 255u8.saturating_sub(px.a()));
            }
        }
        BlipFilter::BiLevel { thresh_100k } => {
            let th = (((thresh_100k.clamp(0, 100_000) as i64) * 255) / 100_000) as u32;
            for px in &mut img.pixels {
                let luma =
                    ((px.r() as u32) * 77 + (px.g() as u32) * 150 + (px.b() as u32) * 29) >> 8;
                let v = if luma >= th { 255 } else { 0 };
                *px = PackedRgba::new(v, v, v, px.a());
            }
        }
        BlipFilter::Grayscale => {
            for px in &mut img.pixels {
                let luma = (((px.r() as u32) * 54 + (px.g() as u32) * 183 + (px.b() as u32) * 19)
                    >> 8) as u8;
                *px = PackedRgba::new(luma, luma, luma, px.a());
            }
        }
        BlipFilter::ClrRepl { rgb, alpha } => {
            for px in &mut img.pixels {
                let na = (((px.a() as u32) * (alpha as u32) + 127) / 255) as u8;
                *px = PackedRgba::new(rgb.r, rgb.g, rgb.b, na);
            }
        }
        BlipFilter::ClrChange {
            from_rgb,
            from_alpha,
            to_rgb,
            to_alpha,
            use_alpha,
        } => {
            let tol_sq: i32 = 34 * 34 * 3;
            for px in &mut img.pixels {
                let dr = (px.r() as i32) - (from_rgb.r as i32);
                let dg = (px.g() as i32) - (from_rgb.g as i32);
                let db = (px.b() as i32) - (from_rgb.b as i32);
                let da = (px.a() as i32) - (from_alpha as i32);
                let dist_sq = dr * dr + dg * dg + db * db;
                if dist_sq <= tol_sq && (!use_alpha || da.abs() <= 40) {
                    let na = if use_alpha { to_alpha } else { px.a() };
                    *px = PackedRgba::new(to_rgb.r, to_rgb.g, to_rgb.b, na);
                }
            }
        }
        BlipFilter::Duotone { dark, light } => {
            for px in &mut img.pixels {
                let luma =
                    ((px.r() as u32) * 54 + (px.g() as u32) * 183 + (px.b() as u32) * 19) >> 8;
                let nr =
                    ((((dark.r as u32) * (255 - luma)) + ((light.r as u32) * luma)) / 255) as u8;
                let ng =
                    ((((dark.g as u32) * (255 - luma)) + ((light.g as u32) * luma)) / 255) as u8;
                let nb =
                    ((((dark.b as u32) * (255 - luma)) + ((light.b as u32) * luma)) / 255) as u8;
                *px = PackedRgba::new(nr, ng, nb, px.a());
            }
        }
        BlipFilter::Luminance {
            bright_100k,
            contrast_100k,
        } => {
            let b = (bright_100k as f64) / 100_000.0;
            let c = (contrast_100k as f64) / 100_000.0;
            let slope = if c >= 0.0 {
                1.0 / (1.0 - c.min(0.999))
            } else {
                1.0 + c.max(-1.0)
            };
            for px in &mut img.pixels {
                let mr = eval_lum_channel(px.r(), b, slope);
                let mg = eval_lum_channel(px.g(), b, slope);
                let mb = eval_lum_channel(px.b(), b, slope);
                *px = PackedRgba::new(mr, mg, mb, px.a());
            }
        }
        BlipFilter::Hsl {
            hue_60k,
            sat_100k,
            lum_100k,
        } => {
            let dh = (hue_60k as f64) / 60_000.0;
            let sat_mul = ((sat_100k as f64) / 100_000.0).max(0.0);
            let lum_shift = (lum_100k as f64) / 100_000.0;
            let apply_sat = sat_100k != 0;
            for px in &mut img.pixels {
                let (mut h, mut s, mut l) = rgb_to_hsl(px.r(), px.g(), px.b());
                h = (h + dh).rem_euclid(360.0);
                if apply_sat {
                    s = (s * sat_mul).clamp(0.0, 1.0);
                }
                if lum_shift > 0.0 {
                    l = (l + (1.0 - l) * lum_shift).clamp(0.0, 1.0);
                } else if lum_shift < 0.0 {
                    l = (l * (1.0 + lum_shift)).clamp(0.0, 1.0);
                }
                let (nr, ng, nb) = hsl_to_rgb(h, s, l);
                *px = PackedRgba::new(nr, ng, nb, px.a());
            }
        }
        BlipFilter::Tint { hue_60k, amt_100k } => {
            let target_h = ((hue_60k as f64) / 60_000.0).rem_euclid(360.0);
            let amt = ((amt_100k as f64) / 100_000.0).clamp(-1.0, 1.0);
            for px in &mut img.pixels {
                let (h, s, l) = rgb_to_hsl(px.r(), px.g(), px.b());
                let mut diff = target_h - h;
                if diff > 180.0 {
                    diff -= 360.0;
                } else if diff < -180.0 {
                    diff += 360.0;
                }
                let nh = (h + diff * amt.abs()).rem_euclid(360.0);
                let ns = if amt >= 0.0 {
                    (s + (1.0 - s) * amt * 0.35).clamp(0.0, 1.0)
                } else {
                    (s * (1.0 + amt)).clamp(0.0, 1.0)
                };
                let (nr, ng, nb) = hsl_to_rgb(nh, ns, l);
                *px = PackedRgba::new(nr, ng, nb, px.a());
            }
        }
        BlipFilter::FillOverlay { rgb, alpha, blend } => {
            let oa = (alpha as f64) / 255.0;
            for px in &mut img.pixels {
                let br = blend_channel(px.r(), rgb.r, blend);
                let bg = blend_channel(px.g(), rgb.g, blend);
                let bb = blend_channel(px.b(), rgb.b, blend);
                let nr = ((px.r() as f64) * (1.0 - oa) + (br as f64) * oa)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                let ng = ((px.g() as f64) * (1.0 - oa) + (bg as f64) * oa)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                let nb = ((px.b() as f64) * (1.0 - oa) + (bb as f64) * oa)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                *px = PackedRgba::new(nr, ng, nb, px.a());
            }
        }
        BlipFilter::Blur { rad_emu, .. } => {
            let rad_px = (((rad_emu as f64) * emu_to_px * 0.5).round() as usize).clamp(1, 24);
            box_blur_rgba_in_place(img, rad_px);
        }
    }
}

#[inline]
fn eval_lum_channel(v: u8, bright: f64, slope: f64) -> u8 {
    let mut f = (v as f64) / 255.0;
    if bright > 0.0 {
        f = f * (1.0 - bright) + bright;
    } else if bright < 0.0 {
        f *= 1.0 + bright;
    }
    f = (f - 0.5) * slope + 0.5;
    (f * 255.0).round().clamp(0.0, 255.0) as u8
}

#[inline]
fn blend_channel(base: u8, over: u8, mode: OverlayBlendMode) -> u8 {
    let b = base as u32;
    let o = over as u32;
    match mode {
        OverlayBlendMode::Over => over,
        OverlayBlendMode::Mult => ((b * o + 127) / 255) as u8,
        OverlayBlendMode::Screen => (255 - (((255 - b) * (255 - o) + 127) / 255)) as u8,
        OverlayBlendMode::Darken => base.min(over),
        OverlayBlendMode::Lighten => base.max(over),
    }
}

fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f64, f64, f64) {
    let rf = (r as f64) / 255.0;
    let gf = (g as f64) / 255.0;
    let bf = (b as f64) / 255.0;
    let max_c = rf.max(gf).max(bf);
    let min_c = rf.min(gf).min(bf);
    let l = 0.5 * (max_c + min_c);
    let d = max_c - min_c;
    if d < 1e-7 {
        return (0.0, 0.0, l);
    }
    let s = if l > 0.5 {
        d / (2.0 - max_c - min_c).max(1e-7)
    } else {
        d / (max_c + min_c).max(1e-7)
    };
    let h = if (max_c - rf).abs() < 1e-7 {
        60.0 * (((gf - bf) / d).rem_euclid(6.0))
    } else if (max_c - gf).abs() < 1e-7 {
        60.0 * (((bf - rf) / d) + 2.0)
    } else {
        60.0 * (((rf - gf) / d) + 4.0)
    };
    (h.rem_euclid(360.0), s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
    if s <= 1e-7 {
        let v = (l * 255.0).round().clamp(0.0, 255.0) as u8;
        return (v, v, v);
    }
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = (h.rem_euclid(360.0)) / 60.0;
    let x = c * (1.0 - (hp.rem_euclid(2.0) - 1.0).abs());
    let (r1, g1, b1) = if hp < 1.0 {
        (c, x, 0.0)
    } else if hp < 2.0 {
        (x, c, 0.0)
    } else if hp < 3.0 {
        (0.0, c, x)
    } else if hp < 4.0 {
        (0.0, x, c)
    } else if hp < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    let m = l - 0.5 * c;
    (
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

fn box_blur_rgba_in_place(img: &mut DecodedImage, rad: usize) {
    let w = img.width as usize;
    let h = img.height as usize;
    if w <= 1 || h <= 1 || rad == 0 {
        return;
    }
    let mut temp = vec![PackedRgba::TRANSPARENT; w * h];
    let win = (2 * rad + 1) as u32;

    for _pass in 0..2 {
        for y in 0..h {
            let row = y * w;
            for x in 0..w {
                let mut sr = 0u32;
                let mut sg = 0u32;
                let mut sb = 0u32;
                let mut sa = 0u32;
                for k in 0..=(2 * rad) {
                    let sx = ((x as isize) + (k as isize) - (rad as isize))
                        .clamp(0, (w - 1) as isize) as usize;
                    let p = img.pixels[row + sx];
                    sr += p.r() as u32;
                    sg += p.g() as u32;
                    sb += p.b() as u32;
                    sa += p.a() as u32;
                }
                temp[row + x] = PackedRgba::new(
                    (sr / win) as u8,
                    (sg / win) as u8,
                    (sb / win) as u8,
                    (sa / win) as u8,
                );
            }
        }
        for x in 0..w {
            for y in 0..h {
                let mut sr = 0u32;
                let mut sg = 0u32;
                let mut sb = 0u32;
                let mut sa = 0u32;
                for k in 0..=(2 * rad) {
                    let sy = ((y as isize) + (k as isize) - (rad as isize))
                        .clamp(0, (h - 1) as isize) as usize;
                    let p = temp[sy * w + x];
                    sr += p.r() as u32;
                    sg += p.g() as u32;
                    sb += p.b() as u32;
                    sa += p.a() as u32;
                }
                img.pixels[y * w + x] = PackedRgba::new(
                    (sr / win) as u8,
                    (sg / win) as u8,
                    (sb / win) as u8,
                    (sa / win) as u8,
                );
            }
        }
    }
}

pub fn compute_aspect_fitted_subrect(
    box_w: f64,
    box_h: f64,
    img_w: u32,
    img_h: u32,
    crop: CropRectPct,
    preserve_aspect: bool,
) -> (f64, f64, f64, f64) {
    if !preserve_aspect || img_w == 0 || img_h == 0 || box_w <= 0.0 || box_h <= 0.0 {
        return (0.0, 0.0, box_w, box_h);
    }
    let crop_w_frac = (1.0 - ((crop.left_100k + crop.right_100k) as f64) / 100_000.0).max(0.01);
    let crop_h_frac = (1.0 - ((crop.top_100k + crop.bottom_100k) as f64) / 100_000.0).max(0.01);
    let eff_img_w = (img_w as f64) * crop_w_frac;
    let eff_img_h = (img_h as f64) * crop_h_frac;
    let img_aspect = eff_img_w / eff_img_h.max(1e-6);
    let box_aspect = box_w / box_h.max(1e-6);

    if (img_aspect - box_aspect).abs() <= 1e-3 {
        return (0.0, 0.0, box_w, box_h);
    }
    if img_aspect > box_aspect {
        let fit_h = box_w / img_aspect;
        (0.0, (box_h - fit_h) * 0.5, box_w, fit_h)
    } else {
        let fit_w = box_h * img_aspect;
        ((box_w - fit_w) * 0.5, 0.0, fit_w, box_h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pptx5_model::RgbColor;

    #[test]
    fn blip_filters_transform_pixels_deterministically() {
        let src = DecodedImage {
            width: 2,
            height: 2,
            pixels: vec![
                PackedRgba::new(250, 250, 250, 255),
                PackedRgba::new(40, 120, 200, 200),
                PackedRgba::new(10, 10, 10, 128),
                PackedRgba::new(200, 60, 40, 0),
            ],
        };
        let chain = vec![
            BlipFilter::ClrChange {
                from_rgb: RgbColor {
                    r: 255,
                    g: 255,
                    b: 255,
                },
                from_alpha: 255,
                to_rgb: RgbColor { r: 0, g: 0, b: 0 },
                to_alpha: 0,
                use_alpha: true,
            },
            BlipFilter::AlphaModFix { amt_100k: 50_000 },
            BlipFilter::Grayscale,
        ];
        let out = apply_blip_filter_chain(&src, &chain, 96.0 / 914_400.0);
        assert_eq!(out.pixels[0].a(), 0);
        assert_eq!(out.pixels[1].r(), out.pixels[1].g());
        assert_eq!(out.pixels[1].a(), 100);
    }
}
