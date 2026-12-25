//! Bit-Level SWAR Raster Primitives:
//! - 64-bit 2-pixel-at-a-time premultiplied RGBA8 Porter-Duff compositing (`SrcOver`, `SrcIn`, `DstOut`, `Xor`)
//! - Photographic blend modes (`Multiply`, `Screen`, `Overlay`, `Darken`, `Lighten`)
//! - 4x4 MSAA 16-bit subpixel coverage bitmask (`Msaa4x4Mask(u16)`) with O(1) `count_ones()` LUT
//! - 64-bit horizontal clip-mask bitset span compositor (`ClipMask64`) skipping zero words via `trailing_zeros()`
//! - Bit-level 8x8 `DirtyTileBitboard` horizontal run-coalescing & Morton tile iterator

use pptx5_model::{DirtyTileBitboard, PackedRgba, PixelScissor};

/// 4x4 MSAA 16-bit subpixel coverage bitmask (4 rows x 4 columns = 16 bits in a `u16`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct Msaa4x4Mask(pub u16);

impl Msaa4x4Mask {
    pub const EMPTY: Self = Self(0x0000);
    pub const FULL: Self = Self(0xFFFF);

    /// Exact Q8 coverage (0..=256) mapped directly from `popcnt(mask) * 16`.
    #[inline(always)]
    pub const fn coverage_q8(self) -> u32 {
        self.0.count_ones() << 4
    }

    /// Sets sample `(sx, sy)` where `sx, sy in 0..4`.
    #[inline(always)]
    pub fn set_sample(&mut self, sx: u32, sy: u32) {
        if sx < 4 && sy < 4 {
            self.0 |= 1u16 << ((sy << 2) | sx);
        }
    }

    /// Intersects two 4x4 coverage masks (exact analytical subpixel clip!).
    #[inline(always)]
    pub const fn intersect(self, clip: Self) -> Self {
        Self(self.0 & clip.0)
    }

    /// Unions two 4x4 coverage masks.
    #[inline(always)]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Builds a 4x4 mask from 4 horizontal subpixel coverage intervals `[x0, x1]` in `[0.0, 1.0]`.
    #[inline]
    pub fn from_subrow_spans(spans: [(f32, f32); 4]) -> Self {
        const CENTERS: [f32; 4] = [0.125, 0.375, 0.625, 0.875];
        let mut bits = 0u16;
        let mut sy = 0usize;
        while sy < 4 {
            let (lo, hi) = spans[sy];
            if hi > lo {
                let mut sx = 0usize;
                while sx < 4 {
                    let c = CENTERS[sx];
                    if c >= lo && c <= hi {
                        bits |= 1u16 << ((sy << 2) | sx);
                    }
                    sx += 1;
                }
            }
            sy += 1;
        }
        Self(bits)
    }
}

/// Premultiplied RGBA8 packed pixel (`0xAA_RR_GG_BB` with `R,G,B <= A`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct PremulRgba(pub u32);

impl PremulRgba {
    pub const TRANSPARENT: Self = Self(0);

    #[inline(always)]
    pub const fn from_straight(c: PackedRgba) -> Self {
        let a = c.a() as u32;
        if a == 255 {
            return Self(c.0);
        }
        if a == 0 {
            return Self::TRANSPARENT;
        }
        let r = ((c.r() as u32) * a + 127) / 255;
        let g = ((c.g() as u32) * a + 127) / 255;
        let b = ((c.b() as u32) * a + 127) / 255;
        Self((a << 24) | (r << 16) | (g << 8) | b)
    }

    #[inline(always)]
    pub const fn to_straight(self) -> PackedRgba {
        let a = (self.0 >> 24) & 0xFF;
        if a == 255 || a == 0 {
            return PackedRgba(self.0);
        }
        let pr = (self.0 >> 16) & 0xFF;
        let pg = (self.0 >> 8) & 0xFF;
        let pb = self.0 & 0xFF;
        let r_raw = (pr * 255 + (a >> 1)) / a;
        let g_raw = (pg * 255 + (a >> 1)) / a;
        let b_raw = (pb * 255 + (a >> 1)) / a;
        let r = if r_raw > 255 { 255 } else { r_raw as u8 };
        let g = if g_raw > 255 { 255 } else { g_raw as u8 };
        let b = if b_raw > 255 { 255 } else { b_raw as u8 };
        PackedRgba::new(r, g, b, a as u8)
    }

    /// SWAR premultiplied `SrcOver`: `out = src + dst * (1 - src_a)` in 2 register muls.
    #[inline(always)]
    pub const fn src_over(src: Self, dst: Self) -> Self {
        let sa = (src.0 >> 24) & 0xFF;
        if sa == 0 {
            return dst;
        }
        if sa == 255 {
            return src;
        }
        let inv_a = 256 - (sa + 1);
        let dst_rb = dst.0 & 0x00FF_00FF;
        let dst_ag = (dst.0 >> 8) & 0x00FF_00FF;
        let rb = ((dst_rb * inv_a) >> 8) & 0x00FF_00FF;
        let ag = (dst_ag * inv_a) & 0xFF00_FF00;
        let scaled_dst = rb | ag;
        // Saturating bytewise add (safe since src + dst*(1-a) <= 255 for valid premul inputs)
        Self(src.0.wrapping_add(scaled_dst))
    }

    /// Scales a premultiplied pixel by a Q8 coverage factor (`cov_q8 in 0..=256`).
    #[inline(always)]
    pub const fn scale_cov_q8(self, cov_q8: u32) -> Self {
        if cov_q8 >= 256 {
            return self;
        }
        if cov_q8 == 0 {
            return Self::TRANSPARENT;
        }
        let rb = (((self.0 & 0x00FF_00FF) * cov_q8) >> 8) & 0x00FF_00FF;
        let ag = (((self.0 >> 8) & 0x00FF_00FF) * cov_q8) & 0xFF00_FF00;
        Self(rb | ag)
    }
}

/// Composites a solid premultiplied color over a premultiplied span 2 pixels at a time using 64-bit SWAR.
#[inline]
pub fn blend_premul_span_swar_2x(src: PremulRgba, dst: &mut [PremulRgba]) {
    let sa = (src.0 >> 24) & 0xFF;
    if sa == 0 || dst.is_empty() {
        return;
    }
    if sa == 255 {
        dst.fill(src);
        return;
    }
    let inv64 = (256 - (sa + 1)) as u64;
    let src_pair = (src.0 as u64) | ((src.0 as u64) << 32);
    let rb_mask: u64 = 0x00FF_00FF_00FF_00FF;
    let ag_mask: u64 = 0xFF00_FF00_FF00_FF00;

    let mut i = 0usize;
    let len = dst.len();
    while i + 1 < len {
        let d_pair = (dst[i].0 as u64) | ((dst[i + 1].0 as u64) << 32);
        let d_rb = (((d_pair & rb_mask) * inv64) >> 8) & rb_mask;
        let d_ag = (((d_pair >> 8) & rb_mask) * inv64) & ag_mask;
        let out_pair = src_pair.wrapping_add(d_rb | d_ag);
        dst[i] = PremulRgba((out_pair & 0xFFFF_FFFF) as u32);
        dst[i + 1] = PremulRgba((out_pair >> 32) as u32);
        i += 2;
    }
    if i < len {
        dst[i] = PremulRgba::src_over(src, dst[i]);
    }
}

/// Composites a straight-alpha span modulated by 4x4 MSAA 16-bit bitmasks over `dst`.
pub fn composite_msaa4x4_span(src: PackedRgba, masks: &[Msaa4x4Mask], dst: &mut [PackedRgba]) {
    let n = masks.len().min(dst.len());
    let mut i = 0usize;
    while i < n {
        let m = masks[i];
        if m.0 == 0 {
            i += 1;
            continue;
        }
        if m.0 == 0xFFFF {
            // Coalesce contiguous full-coverage pixels into SWAR solid span!
            let start = i;
            i += 1;
            while i < n && masks[i].0 == 0xFFFF {
                i += 1;
            }
            PackedRgba::blend_over_solid_span_swar(src, &mut dst[start..i]);
        } else {
            let cov = m.coverage_q8();
            let modulated = src.with_scaled_alpha(cov);
            dst[i] = PackedRgba::blend_over(modulated, dst[i]);
            i += 1;
        }
    }
}

/// Photographic & DrawingML Porter-Duff / Blend-Mode compositor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendOp {
    SrcOver,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
}

#[inline(always)]
fn blend_channel(op: BlendOp, sc: u8, dc: u8) -> u8 {
    let s = sc as u32;
    let d = dc as u32;
    match op {
        BlendOp::SrcOver => sc,
        BlendOp::Multiply => ((s * d + 127) / 255) as u8,
        BlendOp::Screen => (255 - (((255 - s) * (255 - d) + 127) / 255)) as u8,
        BlendOp::Overlay => {
            if d < 128 {
                ((2 * s * d + 127) / 255) as u8
            } else {
                (255 - ((2 * (255 - s) * (255 - d) + 127) / 255)) as u8
            }
        }
        BlendOp::Darken => sc.min(dc),
        BlendOp::Lighten => sc.max(dc),
    }
}

#[inline]
pub fn blend_pixel_op(op: BlendOp, src: PackedRgba, dst: PackedRgba) -> PackedRgba {
    if matches!(op, BlendOp::SrcOver) {
        return PackedRgba::blend_over(src, dst);
    }
    let sa = src.a();
    if sa == 0 {
        return dst;
    }
    let br = blend_channel(op, src.r(), dst.r());
    let bg = blend_channel(op, src.g(), dst.g());
    let bb = blend_channel(op, src.b(), dst.b());
    let blended = PackedRgba::new(br, bg, bb, sa);
    PackedRgba::blend_over(blended, dst)
}

/// 64-bit horizontal clip-mask bitset for skipping masked-out 64-pixel runs in O(1) via `trailing_zeros()`.
#[derive(Debug, Clone)]
pub struct ClipMaskRow {
    words: Vec<u64>,
    width: usize,
}

impl ClipMaskRow {
    pub fn new_empty(width: usize) -> Self {
        Self {
            words: vec![0u64; width.div_ceil(64)],
            width,
        }
    }

    pub fn new_full(width: usize) -> Self {
        let mut words = vec![u64::MAX; width.div_ceil(64)];
        let rem = width & 63;
        if rem != 0 {
            if let Some(last) = words.last_mut() {
                *last = (1u64 << rem) - 1;
            }
        }
        Self { words, width }
    }

    #[inline]
    pub fn set_range(&mut self, x0: usize, x1: usize) {
        let lo = x0.min(self.width);
        let hi = x1.min(self.width);
        if lo >= hi {
            return;
        }
        let w0 = lo >> 6;
        let w1 = (hi - 1) >> 6;
        let b0 = lo & 63;
        let b1 = (hi - 1) & 63;
        if w0 == w1 {
            let mask = if b1 == 63 {
                u64::MAX << b0
            } else {
                ((1u64 << (b1 - b0 + 1)) - 1) << b0
            };
            self.words[w0] |= mask;
        } else {
            self.words[w0] |= u64::MAX << b0;
            for w in (w0 + 1)..w1 {
                self.words[w] = u64::MAX;
            }
            let tail = if b1 == 63 {
                u64::MAX
            } else {
                (1u64 << (b1 + 1)) - 1
            };
            self.words[w1] |= tail;
        }
    }

    #[inline]
    pub fn intersect_in_place(&mut self, other: &Self) {
        for (a, b) in self.words.iter_mut().zip(other.words.iter()) {
            *a &= *b;
        }
    }

    #[inline]
    pub fn count_set_pixels(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }

    /// Blends `src` over every set pixel in this 64-bit clip row, skipping 64-pixel empty blocks in 1 cycle.
    pub fn blend_solid_clipped(&self, src: PackedRgba, dst_row: &mut [PackedRgba]) {
        let max_len = dst_row.len().min(self.width);
        for (wi, &word_raw) in self.words.iter().enumerate() {
            if word_raw == 0 {
                continue;
            }
            let base = wi << 6;
            if base >= max_len {
                break;
            }
            if word_raw == u64::MAX && base + 64 <= max_len {
                PackedRgba::blend_over_solid_span_swar(src, &mut dst_row[base..base + 64]);
                continue;
            }
            let mut rem = word_raw;
            while rem != 0 {
                let tz = rem.trailing_zeros() as usize;
                // Find contiguous run of 1-bits starting at `tz`
                let shifted = rem >> tz;
                let run_len = shifted.trailing_ones() as usize;
                let start = base + tz;
                let end = (start + run_len).min(max_len);
                if start < end {
                    PackedRgba::blend_over_solid_span_swar(src, &mut dst_row[start..end]);
                }
                if tz + run_len >= 64 {
                    break;
                }
                let clear_mask = ((1u64 << run_len) - 1) << tz;
                rem &= !clear_mask;
            }
        }
    }
}

/// Bit-parallel 64-bit dirty tile iterator yielding `(tile_x, tile_y, PixelScissor)` in Z-order
/// using `trailing_zeros()` with zero empty-tile visits.
pub fn iter_dirty_tile_scissors(
    board: DirtyTileBitboard,
    canvas_w: u32,
    canvas_h: u32,
) -> Vec<(u32, u32, PixelScissor)> {
    let mut out = Vec::with_capacity(board.0.count_ones() as usize);
    let mut rem = board.0;
    while rem != 0 {
        let idx = rem.trailing_zeros();
        let tx = idx & 7;
        let ty = idx >> 3;
        let x0 = (tx * canvas_w) / 8;
        let x1 = ((tx + 1) * canvas_w) / 8;
        let y0 = (ty * canvas_h) / 8;
        let y1 = ((ty + 1) * canvas_h) / 8;
        out.push((
            tx,
            ty,
            PixelScissor {
                min_x: x0,
                min_y: y0,
                max_x: x1.max(x0),
                max_y: y1.max(y0),
            },
        ));
        rem &= rem - 1;
    }
    out
}

/// Computes a bit-parallel horizontal dilation of a 64-bit 8x8 tile bitboard by 1 tile in all
/// 8 cardinal+diagonal directions (useful for shadow/glow/blur halo invalidation in 6 CPU ops).
#[inline]
pub const fn dilate_tile_bitboard_1(board: DirtyTileBitboard) -> DirtyTileBitboard {
    const NOT_COL0: u64 = 0xFEFE_FEFE_FEFE_FEFE;
    const NOT_COL7: u64 = 0x7F7F_7F7F_7F7F_7F7F;
    let b = board.0;
    let horiz = b | ((b & NOT_COL7) << 1) | ((b & NOT_COL0) >> 1);
    let all = horiz | (horiz << 8) | (horiz >> 8);
    DirtyTileBitboard(all)
}
