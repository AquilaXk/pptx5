use crate::{apply_blip_color_effects, sample_gradient_stops, DecodedImage, RasterSurface};
use pptx5_model::{
    sample_pattern_bit, Affine2D, BlipFillSpec, CropRectPct, Emu, FillStyle, GradientKind,
    GradientStop, PackedRgba, PixelScissor, RgbColor, TileFlipMode, EMU_PER_PX_96DPI,
};
use std::collections::HashMap;
use std::f64::consts::PI;

#[derive(Debug, Clone)]
pub struct SlideBackgroundShader {
    pub fill: FillStyle,
    pub fallback_color: RgbColor,
    pub slide_width: Emu,
    pub slide_height: Emu,
}

impl SlideBackgroundShader {
    pub fn new(
        fill: FillStyle,
        fallback_color: RgbColor,
        slide_width: Emu,
        slide_height: Emu,
    ) -> Self {
        Self {
            fill,
            fallback_color,
            slide_width,
            slide_height,
        }
    }

    pub fn solid(color: RgbColor, slide_width: Emu, slide_height: Emu) -> Self {
        Self {
            fill: FillStyle::solid_opaque(color),
            fallback_color: color,
            slide_width,
            slide_height,
        }
    }

    #[inline]
    pub fn flat_color_or_fallback(&self) -> RgbColor {
        match self.fill {
            FillStyle::Solid { color, alpha: 255 } => color,
            FillStyle::Solid { color, alpha } => {
                let bg = PackedRgba::from_rgb(self.fallback_color, 255);
                let fg = PackedRgba::from_rgb(color, alpha);
                let out = PackedRgba::blend_over(fg, bg);
                RgbColor {
                    r: out.r(),
                    g: out.g(),
                    b: out.b(),
                }
            }
            _ => self.fallback_color,
        }
    }

    pub fn shade_surface(
        &self,
        surface: &mut RasterSurface,
        rect: PixelScissor,
        media: &HashMap<String, DecodedImage>,
        dpi: f64,
    ) {
        let sc = rect.clamp_to(surface.width, surface.height);
        if sc.is_empty() {
            return;
        }
        let base_px = PackedRgba::from_rgb(self.fallback_color, 255);
        match self.fill {
            FillStyle::None | FillStyle::GroupInherited => {
                surface.clear_scissor(sc, base_px);
            }
            FillStyle::Solid { color, alpha: 255 } => {
                surface.clear_scissor(sc, PackedRgba::from_rgb(color, 255));
            }
            FillStyle::Solid { color, alpha } => {
                let fg = PackedRgba::from_rgb(color, alpha);
                let merged = PackedRgba::blend_over(fg, base_px);
                surface.clear_scissor(sc, merged);
            }
            FillStyle::Pattern {
                bitboard_8x8,
                fg,
                bg,
                ..
            } => {
                let fg_p = PackedRgba::from_rgb(fg, 255);
                let bg_p = PackedRgba::from_rgb(bg, 255);
                shade_pattern_rect(surface, sc, bitboard_8x8, fg_p, bg_p, dpi);
            }
            FillStyle::Gradient { ref stops, kind } => {
                shade_gradient_rect(surface, sc, base_px, stops, kind);
            }
            FillStyle::Blip(ref spec) => {
                let key = if !spec.rel_id.is_empty() {
                    spec.rel_id.as_str()
                } else if let Some(ref sr) = spec.svg_rel_id {
                    sr.as_str()
                } else {
                    ""
                };
                if let Some(img) = media.get(key) {
                    let emu_to_px = (dpi / 96.0) / (EMU_PER_PX_96DPI as f64);
                    shade_blip_rect(surface, sc, base_px, img, spec, emu_to_px);
                } else {
                    surface.clear_scissor(sc, base_px);
                }
            }
        }
    }
}

pub fn remap_gradient_tile_uv(
    u: f64,
    v: f64,
    tile_rect: CropRectPct,
    flip: TileFlipMode,
) -> (f64, f64) {
    if tile_rect.is_identity() && flip == TileFlipMode::None {
        return (u.clamp(0.0, 1.0), v.clamp(0.0, 1.0));
    }
    let tx0 = (tile_rect.left_100k as f64) / 100_000.0;
    let ty0 = (tile_rect.top_100k as f64) / 100_000.0;
    let tx1 = 1.0 - (tile_rect.right_100k as f64) / 100_000.0;
    let ty1 = 1.0 - (tile_rect.bottom_100k as f64) / 100_000.0;
    let tw = (tx1 - tx0).abs().max(1e-6);
    let th = (ty1 - ty0).abs().max(1e-6);

    let rx = (u - tx0) / tw;
    let ry = (v - ty0) / th;
    if flip == TileFlipMode::None {
        return (rx.clamp(0.0, 1.0), ry.clamp(0.0, 1.0));
    }
    let col = rx.floor() as i64;
    let row = ry.floor() as i64;
    let mut fu = rx - (col as f64);
    let mut fv = ry - (row as f64);
    if matches!(flip, TileFlipMode::X | TileFlipMode::XY) && (col & 1) != 0 {
        fu = 1.0 - fu;
    }
    if matches!(flip, TileFlipMode::Y | TileFlipMode::XY) && (row & 1) != 0 {
        fv = 1.0 - fv;
    }
    (fu.clamp(0.0, 1.0), fv.clamp(0.0, 1.0))
}

#[inline]
fn eval_linear_uv(u: f64, v: f64, local_w: f64, local_h: f64, angle_60k: i32, scaled: bool) -> f64 {
    let rad = ((angle_60k as f64) / 60_000.0) * (PI / 180.0);
    let (dx, dy) = if scaled {
        (rad.cos(), rad.sin())
    } else {
        let wx = rad.cos() * local_h.max(1.0);
        let wy = rad.sin() * local_w.max(1.0);
        let n = wx.hypot(wy).max(1e-6);
        (wx / n, wy / n)
    };
    let proj = (u - 0.5) * dx + (v - 0.5) * dy;
    let max_ext = 0.5 * (dx.abs() + dy.abs()).max(1e-6);
    ((proj / (2.0 * max_ext)) + 0.5).clamp(0.0, 1.0)
}

#[inline]
fn eval_path_rect_uv(u: f64, v: f64, l_100k: i32, t_100k: i32, r_100k: i32, b_100k: i32) -> f64 {
    let l0 = (l_100k as f64) / 100_000.0;
    let t0 = (t_100k as f64) / 100_000.0;
    let r0 = 1.0 - (r_100k as f64) / 100_000.0;
    let b0 = 1.0 - (b_100k as f64) / 100_000.0;
    let tx = if u < l0 {
        (l0 - u) / l0.max(1e-6)
    } else if u > r0 {
        (u - r0) / (1.0 - r0).max(1e-6)
    } else {
        0.0
    };
    let ty = if v < t0 {
        (t0 - v) / t0.max(1e-6)
    } else if v > b0 {
        (v - b0) / (1.0 - b0).max(1e-6)
    } else {
        0.0
    };
    tx.max(ty).clamp(0.0, 1.0)
}

pub fn evaluate_gradient_t(
    u_raw: f64,
    v_raw: f64,
    local_w: f64,
    local_h: f64,
    kind: GradientKind,
) -> f64 {
    match kind {
        GradientKind::Linear { angle_60k, scaled } => eval_linear_uv(
            u_raw.clamp(0.0, 1.0),
            v_raw.clamp(0.0, 1.0),
            local_w,
            local_h,
            angle_60k,
            scaled,
        ),
        GradientKind::TiledLinear {
            angle_60k,
            scaled,
            tile_rect,
            flip,
        } => {
            let (u, v) = remap_gradient_tile_uv(u_raw, v_raw, tile_rect, flip);
            eval_linear_uv(u, v, local_w, local_h, angle_60k, scaled)
        }
        GradientKind::Radial {
            center_x_100k,
            center_y_100k,
        } => {
            let u = u_raw.clamp(0.0, 1.0);
            let v = v_raw.clamp(0.0, 1.0);
            let cx = (center_x_100k as f64) / 100_000.0;
            let cy = (center_y_100k as f64) / 100_000.0;
            let span_x = cx.max(1.0 - cx).max(1e-6);
            let span_y = cy.max(1.0 - cy).max(1e-6);
            (((u - cx) / span_x).hypot((v - cy) / span_y) / std::f64::consts::SQRT_2)
                .clamp(0.0, 1.0)
        }
        GradientKind::FocalCircle {
            fill_to_rect,
            tile_rect,
            flip: _,
        } => {
            let l0 = (fill_to_rect.left_100k as f64) / 100_000.0;
            let t0 = (fill_to_rect.top_100k as f64) / 100_000.0;
            let r0 = 1.0 - (fill_to_rect.right_100k as f64) / 100_000.0;
            let b0 = 1.0 - (fill_to_rect.bottom_100k as f64) / 100_000.0;
            let cx = 0.5 * (l0 + r0);
            let cy = 0.5 * (t0 + b0);
            let tx0 = (tile_rect.left_100k as f64) / 100_000.0;
            let ty0 = (tile_rect.top_100k as f64) / 100_000.0;
            let tx1 = 1.0 - (tile_rect.right_100k as f64) / 100_000.0;
            let ty1 = 1.0 - (tile_rect.bottom_100k as f64) / 100_000.0;
            // In ECMA-376 radial path gradients, tileRect defines the full bounding diameter
            // (width/height) of the gradient ellipse centered at fillToRect; half-axes give the radius.
            let rx = (0.5 * (tx1 - tx0).abs()).max(0.5);
            let ry = (0.5 * (ty1 - ty0).abs()).max(0.5);
            (((u_raw - cx) / rx).hypot((v_raw - cy) / ry)).clamp(0.0, 1.0)
        }
        GradientKind::PathRect {
            left_100k,
            top_100k,
            right_100k,
            bottom_100k,
        } => eval_path_rect_uv(
            u_raw.clamp(0.0, 1.0),
            v_raw.clamp(0.0, 1.0),
            left_100k,
            top_100k,
            right_100k,
            bottom_100k,
        ),
        GradientKind::TiledPathRect {
            fill_to_rect,
            tile_rect,
            flip,
        } => {
            let (u, v) = remap_gradient_tile_uv(u_raw, v_raw, tile_rect, flip);
            eval_path_rect_uv(
                u,
                v,
                fill_to_rect.left_100k,
                fill_to_rect.top_100k,
                fill_to_rect.right_100k,
                fill_to_rect.bottom_100k,
            )
        }
    }
}

fn shade_pattern_rect(
    surface: &mut RasterSurface,
    sc: PixelScissor,
    bitboard: u64,
    fg: PackedRgba,
    bg: PackedRgba,
    dpi: f64,
) {
    let stride = surface.width as usize;
    let x0 = sc.min_x as usize;
    let x1 = sc.max_x as usize;
    let scale = (dpi / 96.0).max(0.25);
    let inv_scale = 1.0 / scale;
    for py in sc.min_y..sc.max_y {
        let row = (py as usize) * stride;
        let ty = ((py as f64) * inv_scale).floor() as u32;
        for px in x0..x1 {
            let tx = ((px as f64) * inv_scale).floor() as u32;
            surface.pixels[row + px] = if sample_pattern_bit(bitboard, tx, ty) {
                fg
            } else {
                bg
            };
        }
    }
}

fn shade_gradient_rect(
    surface: &mut RasterSurface,
    sc: PixelScissor,
    base_px: PackedRgba,
    stops: &[GradientStop],
    kind: GradientKind,
) {
    let w = (surface.width as f64).max(1.0);
    let h = (surface.height as f64).max(1.0);
    let stride = surface.width as usize;
    let x0 = sc.min_x as usize;
    let x1 = sc.max_x as usize;
    for py in sc.min_y..sc.max_y {
        let v = ((py as f64) + 0.5) / h;
        let row = (py as usize) * stride;
        for px in x0..x1 {
            let u = ((px as f64) + 0.5) / w;
            let t = evaluate_gradient_t(u, v, w, h, kind);
            let sample = sample_gradient_stops(stops, (t * 100_000.0).round() as i32);
            surface.pixels[row + px] = if sample.a() == 255 {
                sample
            } else {
                PackedRgba::blend_over(sample, base_px)
            };
        }
    }
}

fn shade_blip_rect(
    surface: &mut RasterSurface,
    sc: PixelScissor,
    base_px: PackedRgba,
    image: &DecodedImage,
    spec: &BlipFillSpec,
    emu_to_px: f64,
) {
    let w = (surface.width as f64).max(1.0);
    let h = (surface.height as f64).max(1.0);
    let inv_id = Affine2D::IDENTITY;
    let stride = surface.width as usize;
    let x0 = sc.min_x as usize;
    let x1 = sc.max_x as usize;
    for py in sc.min_y..sc.max_y {
        let row = (py as usize) * stride;
        for px in x0..x1 {
            let s = sample_slide_blip_pixel(image, spec, emu_to_px, &inv_id, w, h, px as u32, py);
            surface.pixels[row + px] = if s.a() == 255 {
                s
            } else if s.a() == 0 {
                base_px
            } else {
                PackedRgba::blend_over(s, base_px)
            };
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn sample_slide_blip_pixel(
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
        let render_dpi = (emu_to_px * 914_400.0).max(1.0);
        let dpi_scale = if spec.dpi > 0 {
            render_dpi / (spec.dpi as f64)
        } else {
            render_dpi / 96.0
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focal_circle_and_pattern_background_shader_shade_scissor_deterministically() {
        let stops = vec![
            GradientStop {
                pos_100k: 28_000,
                color: RgbColor::WHITE,
                alpha: 255,
            },
            GradientStop {
                pos_100k: 52_000,
                color: RgbColor {
                    r: 224,
                    g: 237,
                    b: 236,
                },
                alpha: 255,
            },
        ];
        let kind = GradientKind::FocalCircle {
            fill_to_rect: CropRectPct {
                left_100k: 100_000,
                top_100k: 100_000,
                right_100k: 0,
                bottom_100k: 0,
            },
            tile_rect: CropRectPct {
                left_100k: 0,
                top_100k: 0,
                right_100k: -100_000,
                bottom_100k: -100_000,
            },
            flip: TileFlipMode::None,
        };
        let shader = SlideBackgroundShader::new(
            FillStyle::Gradient { stops, kind },
            RgbColor::WHITE,
            Emu(9_144_000),
            Emu(6_858_000),
        );
        let mut surf = RasterSurface::new(96, 72, PackedRgba::BLACK);
        shader.shade_surface(&mut surf, PixelScissor::full(96, 72), &HashMap::new(), 96.0);
        let br = surf.pixels[71 * 96 + 95];
        let mid = surf.pixels[36 * 96 + 48];
        let tl = surf.pixels[0];
        assert_eq!((br.r(), br.g(), br.b()), (255, 255, 255));
        assert_eq!((mid.r(), mid.g(), mid.b()), (224, 237, 236));
        assert_eq!((tl.r(), tl.g(), tl.b()), (224, 237, 236));
    }
}
