//! Bit-level primitives: SWAR PackedRgba blending, Q8 color lerp, zero-copy RGBA8 byte swap,
//! PropMask inheritance bitmasks, ShapeFlags, 2D Z-order Morton codes, and 64-bit 8x8 DirtyTileBitboard.

use crate::{AabbEmu, RgbColor};
use pptx5_geom::SubpathShade;

/// Packed 32-bit `0xAARRGGBB` pixel supporting SWAR blending, Q8 interpolation, and zero-copy RGBA8 swap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct PackedRgba(pub u32);

impl PackedRgba {
    /// Fully transparent black (`0x0000_0000`).
    pub const TRANSPARENT: Self = Self(0);
    /// Opaque white (`0xFFFF_FFFF`).
    pub const WHITE: Self = Self(0xFFFF_FFFF);
    /// Opaque black (`0xFF00_0000`).
    pub const BLACK: Self = Self(0xFF00_0000);

    /// Packs 8-bit `(r, g, b, a)` channels into a [`PackedRgba`] word.
    #[inline(always)]
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self(((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32))
    }

    /// Packs an [`RgbColor`] with an explicit 8-bit `alpha` value.
    #[inline(always)]
    pub const fn from_rgb(c: RgbColor, alpha: u8) -> Self {
        Self::new(c.r, c.g, c.b, alpha)
    }

    /// Extracts the 8-bit red channel.
    #[inline(always)]
    pub const fn r(self) -> u8 {
        ((self.0 >> 16) & 0xFF) as u8
    }

    /// Extracts the 8-bit green channel.
    #[inline(always)]
    pub const fn g(self) -> u8 {
        ((self.0 >> 8) & 0xFF) as u8
    }

    /// Extracts the 8-bit blue channel.
    #[inline(always)]
    pub const fn b(self) -> u8 {
        (self.0 & 0xFF) as u8
    }

    /// Extracts the 8-bit alpha channel.
    #[inline(always)]
    pub const fn a(self) -> u8 {
        ((self.0 >> 24) & 0xFF) as u8
    }

    /// Branchless 3-shift SWAR R/B channel swap producing little-endian `[R, G, B, A]` bytes for HTML5 `ImageData`.
    #[inline(always)]
    pub const fn to_rgba_le_u32(self) -> u32 {
        (self.0 & 0xFF00_FF00) | ((self.0 & 0x00FF_0000) >> 16) | ((self.0 & 0x0000_00FF) << 16)
    }

    /// Converts this pixel into little-endian `[R, G, B, A]` byte order.
    #[inline(always)]
    pub const fn to_rgba_bytes(self) -> [u8; 4] {
        self.to_rgba_le_u32().to_le_bytes()
    }

    /// Scales the alpha channel by a Q8 coverage factor in `0..=256`.
    #[inline(always)]
    pub const fn with_scaled_alpha(self, cov_0_256: u32) -> Self {
        let a = ((self.a() as u32) * cov_0_256) >> 8;
        Self((self.0 & 0x00FF_FFFF) | (a << 24))
    }

    /// SWAR source-over alpha blend processing R and B simultaneously in one u32 register.
    #[inline(always)]
    pub fn blend_over(src: Self, dst: Self) -> Self {
        let sa = src.a() as u32;
        if sa == 0 {
            return dst;
        }
        if sa == 255 {
            return src;
        }
        let a = sa + 1;
        let inv_a = 256 - a;

        let src_rb = src.0 & 0x00FF_00FF;
        let dst_rb = dst.0 & 0x00FF_00FF;
        let rb = ((src_rb * a + dst_rb * inv_a) >> 8) & 0x00FF_00FF;

        let src_g = (src.0 >> 8) & 0xFF;
        let dst_g = (dst.0 >> 8) & 0xFF;
        let g = ((src_g * a + dst_g * inv_a) >> 8) & 0xFF;

        let da = dst.a() as u32;
        let out_a = if da == 255 {
            255
        } else {
            (sa + ((da * (255 - sa) + 127) / 255)).min(255)
        };

        Self((out_a << 24) | rb | (g << 8))
    }

    /// 2x-wide 64-bit SWAR source-over blend of solid `src` across `dst_span`.
    #[inline]
    pub fn blend_over_solid_span_swar(src: Self, dst_span: &mut [Self]) {
        let sa = src.a() as u32;
        if sa == 0 || dst_span.is_empty() {
            return;
        }
        if sa == 255 {
            dst_span.fill(src);
            return;
        }
        let a64 = (sa + 1) as u64;
        let inv64 = (256 - (sa + 1)) as u64;
        let src_pair = (src.0 as u64) | ((src.0 as u64) << 32);
        let rb_mask: u64 = 0x00FF_00FF_00FF_00FF;
        let g_mask: u64 = 0x0000_00FF_0000_00FF;
        let src_rb = (src_pair & rb_mask) * a64;
        let src_g = ((src_pair >> 8) & g_mask) * a64;

        let mut i = 0usize;
        let len = dst_span.len();
        while i + 1 < len {
            let d0 = dst_span[i].0;
            let d1 = dst_span[i + 1].0;
            if (d0 & d1 & 0xFF00_0000) == 0xFF00_0000 {
                let dst_pair = (d0 as u64) | ((d1 as u64) << 32);
                let rb = ((src_rb + (dst_pair & rb_mask) * inv64) >> 8) & rb_mask;
                let g = (src_g + ((dst_pair >> 8) & g_mask) * inv64) & 0x0000_FF00_0000_FF00;
                let out_pair = 0xFF00_0000_FF00_0000 | rb | g;
                dst_span[i] = Self((out_pair & 0xFFFF_FFFF) as u32);
                dst_span[i + 1] = Self((out_pair >> 32) as u32);
            } else {
                dst_span[i] = Self::blend_over(src, dst_span[i]);
                dst_span[i + 1] = Self::blend_over(src, dst_span[i + 1]);
            }
            i += 2;
        }
        if i < len {
            dst_span[i] = Self::blend_over(src, dst_span[i]);
        }
    }

    /// Fixed-point Q8 (0..=256) SWAR linear interpolation between two packed colors.
    #[inline(always)]
    pub fn lerp_q8(c0: Self, c1: Self, t_0_256: u32) -> Self {
        let t = t_0_256.min(256);
        let inv = 256 - t;

        let rb0 = c0.0 & 0x00FF_00FF;
        let rb1 = c1.0 & 0x00FF_00FF;
        let rb = ((rb0 * inv + rb1 * t) >> 8) & 0x00FF_00FF;

        let ag0 = (c0.0 >> 8) & 0x00FF_00FF;
        let ag1 = (c1.0 >> 8) & 0x00FF_00FF;
        let ag = (ag0 * inv + ag1 * t) & 0xFF00_FF00;

        Self(rb | ag)
    }

    /// Applies a DrawingML [`SubpathShade`] lighten/darken adjustment to this pixel.
    #[inline]
    pub fn apply_subpath_shade(self, shade: SubpathShade) -> Self {
        match shade {
            SubpathShade::Norm => self,
            SubpathShade::None => Self::TRANSPARENT,
            SubpathShade::Lighten => Self::lerp_q8(self, Self::new(255, 255, 255, self.a()), 102),
            SubpathShade::LightenLess => {
                Self::lerp_q8(self, Self::new(255, 255, 255, self.a()), 51)
            }
            SubpathShade::DarkenLess => Self::lerp_q8(self, Self::new(0, 0, 0, self.a()), 51),
            SubpathShade::Darken => Self::lerp_q8(self, Self::new(0, 0, 0, self.a()), 102),
        }
    }
}

/// Half-open pixel scissor clip rectangle `[min_x..max_x) x [min_y..max_y)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PixelScissor {
    pub min_x: u32,
    pub min_y: u32,
    pub max_x: u32,
    pub max_y: u32,
}

impl PixelScissor {
    /// Empty zero-area pixel scissor rectangle.
    pub const EMPTY: Self = Self {
        min_x: 0,
        min_y: 0,
        max_x: 0,
        max_y: 0,
    };

    /// Full-canvas scissor rectangle covering `[0..width) x [0..height)`.
    #[inline(always)]
    pub const fn full(width: u32, height: u32) -> Self {
        Self {
            min_x: 0,
            min_y: 0,
            max_x: width,
            max_y: height,
        }
    }

    /// Returns the scissor width in pixels.
    #[inline(always)]
    pub const fn width(self) -> u32 {
        self.max_x.saturating_sub(self.min_x)
    }

    /// Returns the scissor height in pixels.
    #[inline(always)]
    pub const fn height(self) -> u32 {
        self.max_y.saturating_sub(self.min_y)
    }

    /// Returns `true` if the scissor rectangle has zero width or zero height.
    #[inline(always)]
    pub const fn is_empty(self) -> bool {
        self.min_x >= self.max_x || self.min_y >= self.max_y
    }

    /// Returns the total pixel count enclosed by this scissor rectangle.
    #[inline(always)]
    pub const fn pixel_area(self) -> u32 {
        self.width().saturating_mul(self.height())
    }

    /// Clamps this scissor rectangle strictly inside `[0..width) x [0..height)`.
    #[inline]
    pub fn clamp_to(self, width: u32, height: u32) -> Self {
        let min_x = self.min_x.min(width);
        let min_y = self.min_y.min(height);
        let max_x = self.max_x.min(width).max(min_x);
        let max_y = self.max_y.min(height).max(min_y);
        Self {
            min_x,
            min_y,
            max_x,
            max_y,
        }
    }

    /// Computes the bounding union of two pixel scissor rectangles.
    #[inline]
    pub fn union(self, other: Self) -> Self {
        if self.is_empty() {
            return other;
        }
        if other.is_empty() {
            return self;
        }
        Self {
            min_x: self.min_x.min(other.min_x),
            min_y: self.min_y.min(other.min_y),
            max_x: self.max_x.max(other.max_x),
            max_y: self.max_y.max(other.max_y),
        }
    }

    /// Computes the intersection of two pixel scissor rectangles, or [`Self::EMPTY`] if disjoint.
    #[inline]
    pub fn intersect(self, other: Self) -> Self {
        let min_x = self.min_x.max(other.min_x);
        let min_y = self.min_y.max(other.min_y);
        let max_x = self.max_x.min(other.max_x);
        let max_y = self.max_y.min(other.max_y);
        if min_x >= max_x || min_y >= max_y {
            Self::EMPTY
        } else {
            Self {
                min_x,
                min_y,
                max_x,
                max_y,
            }
        }
    }

    /// Returns `true` if `self` and `other` share at least one pixel.
    #[inline]
    pub fn overlaps(self, other: Self) -> bool {
        !self.intersect(other).is_empty()
    }

    /// Projects an EMU bounding box into a clamped pixel scissor rectangle at `dpi`.
    #[inline]
    pub fn from_emu_aabb(aabb: AabbEmu, dpi: f64, canvas_w: u32, canvas_h: u32) -> Self {
        if canvas_w == 0 || canvas_h == 0 {
            return Self::EMPTY;
        }
        let emu_to_px = dpi.max(1.0) / 914_400.0;
        let x0 = ((aabb.min_x as f64) * emu_to_px).floor() as i64;
        let y0 = ((aabb.min_y as f64) * emu_to_px).floor() as i64;
        let x1 = ((aabb.max_x as f64) * emu_to_px).ceil() as i64;
        let y1 = ((aabb.max_y as f64) * emu_to_px).ceil() as i64;
        let cx0 = x0.max(0).min(canvas_w as i64) as u32;
        let cy0 = y0.max(0).min(canvas_h as i64) as u32;
        let cx1 = x1.max(0).min(canvas_w as i64) as u32;
        let cy1 = y1.max(0).min(canvas_h as i64) as u32;
        if cx0 >= cx1 || cy0 >= cy1 {
            Self::EMPTY
        } else {
            Self {
                min_x: cx0,
                min_y: cy0,
                max_x: cx1,
                max_y: cy1,
            }
        }
    }

    /// Converts this pixel scissor rectangle back into an [`AabbEmu`] at `dpi`.
    #[inline]
    pub fn to_emu_aabb(self, dpi: f64) -> AabbEmu {
        let px_to_emu = 914_400.0 / dpi.max(1.0);
        AabbEmu::new(
            ((self.min_x as f64) * px_to_emu).floor() as i64,
            ((self.min_y as f64) * px_to_emu).floor() as i64,
            ((self.max_x as f64) * px_to_emu).ceil() as i64,
            ((self.max_y as f64) * px_to_emu).ceil() as i64,
        )
    }
}

/// 64-bit `8x8` screen-space dirty tile bitboard supporting branchless SWAR 2D range marking
/// and pairwise-disjoint scanline run coalescing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct DirtyTileBitboard(pub u64);

impl DirtyTileBitboard {
    /// Bitboard with no dirty tiles set.
    pub const EMPTY: Self = Self(0);
    /// Bitboard with all 64 screen tiles marked dirty.
    pub const FULL: Self = Self(u64::MAX);

    /// Returns `true` if no tiles are marked dirty.
    #[inline(always)]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Returns the number of dirty tiles set via hardware popcount.
    #[inline(always)]
    pub const fn tile_count(self) -> u32 {
        self.0.count_ones()
    }

    /// Returns the bitwise union of two dirty tile bitboards.
    #[inline(always)]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Marks all `8x8` grid tiles overlapped by pixel rectangle `[min_x..max_x) x [min_y..max_y)`.
    pub fn from_pixel_rect(
        min_x: i32,
        min_y: i32,
        max_x: i32,
        max_y: i32,
        canvas_w: u32,
        canvas_h: u32,
    ) -> Self {
        if canvas_w == 0 || canvas_h == 0 {
            return Self::EMPTY;
        }
        let cx0 = min_x.max(0).min(canvas_w as i32);
        let cy0 = min_y.max(0).min(canvas_h as i32);
        let cx1 = max_x.max(0).min(canvas_w as i32);
        let cy1 = max_y.max(0).min(canvas_h as i32);
        if cx0 >= cx1 || cy0 >= cy1 {
            return Self::EMPTY;
        }

        let w64 = canvas_w as u64;
        let h64 = canvas_h as u64;
        let tx0 = (((cx0 as u64) * 8) / w64).min(7) as u32;
        let tx1 = ((((cx1 - 1) as u64) * 8) / w64).min(7) as u32;
        let ty0 = (((cy0 as u64) * 8) / h64).min(7) as u32;
        let ty1 = ((((cy1 - 1) as u64) * 8) / h64).min(7) as u32;

        let col_width = tx1 - tx0 + 1;
        let row_mask = (((1u64 << col_width) - 1) << tx0) & 0xFF;
        let replicated = row_mask.wrapping_mul(0x0101_0101_0101_0101);
        let row_bits = (ty1 - ty0 + 1) * 8;
        let band_mask = if row_bits >= 64 {
            u64::MAX
        } else {
            ((1u64 << row_bits) - 1) << (ty0 * 8)
        };
        Self(replicated & band_mask)
    }

    pub fn from_emu_aabb(aabb: AabbEmu, dpi: f64, canvas_w: u32, canvas_h: u32) -> Self {
        let emu_to_px = dpi / 914_400.0;
        let min_x = ((aabb.min_x as f64) * emu_to_px).floor() as i32;
        let min_y = ((aabb.min_y as f64) * emu_to_px).floor() as i32;
        let max_x = ((aabb.max_x as f64) * emu_to_px).ceil() as i32;
        let max_y = ((aabb.max_y as f64) * emu_to_px).ceil() as i32;
        Self::from_pixel_rect(min_x, min_y, max_x, max_y, canvas_w, canvas_h)
    }

    /// Returns the tightest single [`PixelScissor`] enclosing all dirty tiles, or `None` if empty.
    #[inline]
    pub fn bounding_scissor(self, canvas_w: u32, canvas_h: u32) -> Option<PixelScissor> {
        if self.0 == 0 || canvas_w == 0 || canvas_h == 0 {
            return None;
        }
        let min_ty = self.0.trailing_zeros() >> 3;
        let max_ty = (63 - self.0.leading_zeros()) >> 3;
        let mut o = self.0;
        o |= o >> 32;
        o |= o >> 16;
        o |= o >> 8;
        let col_bits = (o & 0xFF) as u8;
        let min_tx = col_bits.trailing_zeros();
        let max_tx = 7 - col_bits.leading_zeros();
        Some(PixelScissor {
            min_x: (min_tx * canvas_w) / 8,
            min_y: (min_ty * canvas_h) / 8,
            max_x: ((max_tx + 1) * canvas_w) / 8,
            max_y: ((max_ty + 1) * canvas_h) / 8,
        })
    }

    /// Partitions active tiles into pairwise-disjoint horizontal runs and merges vertically matching runs.
    pub fn coalesce_disjoint_scissors(self, canvas_w: u32, canvas_h: u32) -> Vec<PixelScissor> {
        if self.0 == 0 || canvas_w == 0 || canvas_h == 0 {
            return Vec::new();
        }
        if self.0 == u64::MAX {
            return vec![PixelScissor::full(canvas_w, canvas_h)];
        }
        let mut open_spans: Vec<(u32, u32, u32, u32)> = Vec::new();
        let mut closed_spans: Vec<(u32, u32, u32, u32)> = Vec::new();

        for ty in 0..8u32 {
            let mut row_byte = ((self.0 >> (ty * 8)) & 0xFF) as u8;
            let mut row_runs: Vec<(u32, u32)> = Vec::new();
            let mut offset = 0u32;
            while row_byte != 0 {
                let tz = row_byte.trailing_zeros();
                let shifted = row_byte >> tz;
                let ones = (!shifted).trailing_zeros().min(8 - tz);
                let tx0 = offset + tz;
                let tx1 = tx0 + ones;
                row_runs.push((tx0, tx1));
                offset = tx1;
                if tz + ones >= 8 {
                    break;
                }
                row_byte = shifted >> ones;
            }

            let mut next_open = Vec::with_capacity(row_runs.len());
            for (tx0, tx1) in row_runs {
                if let Some(pos) = open_spans
                    .iter()
                    .position(|&(ox0, ox1, _, oty1)| ox0 == tx0 && ox1 == tx1 && oty1 == ty)
                {
                    let (ox0, ox1, oty0, _) = open_spans.swap_remove(pos);
                    next_open.push((ox0, ox1, oty0, ty + 1));
                } else {
                    next_open.push((tx0, tx1, ty, ty + 1));
                }
            }
            closed_spans.extend(open_spans);
            open_spans = next_open;
        }
        closed_spans.extend(open_spans);

        closed_spans
            .into_iter()
            .map(|(tx0, tx1, ty0, ty1)| PixelScissor {
                min_x: (tx0 * canvas_w) / 8,
                min_y: (ty0 * canvas_h) / 8,
                max_x: (tx1 * canvas_w) / 8,
                max_y: (ty1 * canvas_h) / 8,
            })
            .collect()
    }
}

/// Bitmask tracking which shape properties are explicitly specified for fast inheritance short-circuiting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct PropMask(pub u16);

impl PropMask {
    /// Explicit 2D transform (`a:xfrm`) bit.
    pub const XFRM: u16 = 1 << 0;
    /// Explicit preset or custom geometry bit.
    pub const GEOM: u16 = 1 << 1;
    /// Explicit interior fill bit.
    pub const FILL: u16 = 1 << 2;
    /// Explicit outline stroke bit.
    pub const STROKE: u16 = 1 << 3;
    /// Explicit text body (`p:txBody`) bit.
    pub const TEXT: u16 = 1 << 4;
    /// Combined mask covering transform, geometry, fill, and stroke.
    pub const CORE_VISUAL: u16 = Self::XFRM | Self::GEOM | Self::FILL | Self::STROKE;

    /// Returns `true` if `bit` is present in this property mask.
    #[inline(always)]
    pub const fn has(self, bit: u16) -> bool {
        (self.0 & bit) != 0
    }

    /// Sets `bit` in this property mask.
    #[inline(always)]
    pub fn set(&mut self, bit: u16) {
        self.0 |= bit;
    }

    /// Returns the subset of `required` property bits still missing from `self`.
    #[inline(always)]
    pub const fn missing_from(self, required: u16) -> u16 {
        required & !self.0
    }
}

/// Bit-packed shape capability, visibility, and template flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct ShapeFlags(pub u16);

impl ShapeFlags {
    /// Shape is hidden (`p:cNvPr/@hidden="1"`).
    pub const HIDDEN: u16 = 1 << 0;
    /// Shape is flipped horizontally (`a:xfrm/@flipH="1"`).
    pub const FLIP_H: u16 = 1 << 1;
    /// Shape is flipped vertically (`a:xfrm/@flipV="1"`).
    pub const FLIP_V: u16 = 1 << 2;
    /// Node originated from a group (`p:grpSp`).
    pub const IS_GROUP: u16 = 1 << 3;
    /// Node is a picture shape (`p:pic`).
    pub const IS_PIC: u16 = 1 << 4;
    /// Node is a connector shape (`p:cxnSp`).
    pub const IS_CONNECTOR: u16 = 1 << 5;
    /// Shape defines custom DrawingML geometry (`a:custGeom`).
    pub const HAS_CUST_GEOM: u16 = 1 << 6;
    /// Shape explicitly disables interior fill (`a:noFill`).
    pub const NO_FILL: u16 = 1 << 7;
    /// Shape explicitly disables outline stroke (`a:ln/a:noFill`).
    pub const NO_STROKE: u16 = 1 << 8;
    /// Node was inherited as non-placeholder slide master/layout background chrome.
    pub const IS_TEMPLATE_BG: u16 = 1 << 9;
    /// Picture shape serves as an embedded audio/video poster frame.
    pub const IS_MEDIA_POSTER: u16 = 1 << 10;

    /// Returns `true` if flag `bit` is enabled.
    #[inline(always)]
    pub const fn has(self, bit: u16) -> bool {
        (self.0 & bit) != 0
    }

    /// Sets or clears flag `bit`.
    #[inline(always)]
    pub fn set(&mut self, bit: u16, on: bool) {
        if on {
            self.0 |= bit;
        } else {
            self.0 &= !bit;
        }
    }
}

/// Dilates the lower 16 bits of `x` into even bit positions of a `u32` for Morton interleaving.
#[inline(always)]
pub(crate) const fn dilate_u16_to_u32(mut x: u32) -> u32 {
    x &= 0x0000_FFFF;
    x = (x | (x << 8)) & 0x00FF_00FF;
    x = (x | (x << 4)) & 0x0F0F_0F0F;
    x = (x | (x << 2)) & 0x3333_3333;
    x = (x | (x << 1)) & 0x5555_5555;
    x
}

/// Encodes quantized 16-bit `(qx, qy)` coordinates into a 32-bit 2D Z-order Morton code.
#[inline(always)]
pub const fn morton_encode_2d(qx: u16, qy: u16) -> u32 {
    dilate_u16_to_u32(qx as u32) | (dilate_u16_to_u32(qy as u32) << 1)
}

/// Quantizes a signed EMU coordinate along `0..=span_emu` into `0..=u16::MAX`.
#[inline]
pub(crate) fn quantize_slide_coord(coord_emu: i64, span_emu: i64) -> u16 {
    if span_emu <= 0 || coord_emu <= 0 {
        return 0;
    }
    if coord_emu >= span_emu {
        return u16::MAX;
    }
    (((coord_emu as i128) * (u16::MAX as i128)) / (span_emu as i128)) as u16
}
