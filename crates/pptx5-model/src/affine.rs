//! 2D Affine Transform Matrices, AABB Spatial Predicates, and Nested Group (p:grpSp) Composition.

use crate::bitpack::{morton_encode_2d, quantize_slide_coord};
use crate::{Angle60k, Emu, Transform2D};
use std::f64::consts::PI;

/// Axis-aligned bounding box in English Metric Units (EMU).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AabbEmu {
    pub min_x: i64,
    pub min_y: i64,
    pub max_x: i64,
    pub max_y: i64,
}

impl AabbEmu {
    /// Sentinel empty bounding box acting as the identity element for [`Self::union`].
    pub const EMPTY: Self = Self {
        min_x: i64::MAX,
        min_y: i64::MAX,
        max_x: i64::MIN,
        max_y: i64::MIN,
    };

    /// Constructs a normalized bounding box ensuring `min <= max` along both axes.
    #[inline(always)]
    pub fn new(min_x: i64, min_y: i64, max_x: i64, max_y: i64) -> Self {
        Self {
            min_x: min_x.min(max_x),
            min_y: min_y.min(max_y),
            max_x: min_x.max(max_x),
            max_y: min_y.max(max_y),
        }
    }

    /// Returns `true` if `self` overlaps or touches `other`.
    #[inline(always)]
    pub fn intersects(&self, other: &Self) -> bool {
        self.min_x <= other.max_x
            && self.max_x >= other.min_x
            && self.min_y <= other.max_y
            && self.max_y >= other.min_y
    }

    /// Returns `true` if the point `(x, y)` lies inside or on the boundary of `self`.
    #[inline(always)]
    pub fn contains_point(&self, x: i64, y: i64) -> bool {
        x >= self.min_x && x <= self.max_x && y >= self.min_y && y <= self.max_y
    }

    /// Returns the smallest bounding box enclosing both `self` and `other`.
    #[inline(always)]
    pub fn union(self, other: Self) -> Self {
        if self.min_x > self.max_x {
            return other;
        }
        if other.min_x > other.max_x {
            return self;
        }
        Self {
            min_x: self.min_x.min(other.min_x),
            min_y: self.min_y.min(other.min_y),
            max_x: self.max_x.max(other.max_x),
            max_y: self.max_y.max(other.max_y),
        }
    }

    /// Returns the non-negative box area in square EMU.
    #[inline(always)]
    pub fn area(&self) -> i128 {
        if self.max_x <= self.min_x || self.max_y <= self.min_y {
            return 0;
        }
        ((self.max_x - self.min_x) as i128) * ((self.max_y - self.min_y) as i128)
    }

    /// Expands all four edges outward by `margin_emu` using saturating arithmetic.
    #[inline]
    pub fn expand(&self, margin_emu: i64) -> Self {
        Self {
            min_x: self.min_x.saturating_sub(margin_emu),
            min_y: self.min_y.saturating_sub(margin_emu),
            max_x: self.max_x.saturating_add(margin_emu),
            max_y: self.max_y.saturating_add(margin_emu),
        }
    }

    /// Quantizes the bounding box corners into a `(min_code, max_code)` 2D Morton Z-order range.
    #[inline]
    pub fn morton_range(&self, slide_w: i64, slide_h: i64) -> (u32, u32) {
        let x0 = quantize_slide_coord(self.min_x, slide_w);
        let y0 = quantize_slide_coord(self.min_y, slide_h);
        let x1 = quantize_slide_coord(self.max_x, slide_w);
        let y1 = quantize_slide_coord(self.max_y, slide_h);
        (morton_encode_2d(x0, y0), morton_encode_2d(x1, y1))
    }

    /// Computes the 2D Morton Z-order code for the center of this bounding box.
    #[inline]
    pub fn center_morton(&self, slide_w: i64, slide_h: i64) -> u32 {
        let cx = (((self.min_x as i128) + (self.max_x as i128)) / 2) as i64;
        let cy = (((self.min_y as i128) + (self.max_y as i128)) / 2) as i64;
        morton_encode_2d(
            quantize_slide_coord(cx, slide_w),
            quantize_slide_coord(cy, slide_h),
        )
    }
}

/// 2D homogeneous affine transform matrix (`[m00 m01 tx; m10 m11 ty; 0 0 1]`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine2D {
    pub m00: f64,
    pub m01: f64,
    pub m10: f64,
    pub m11: f64,
    pub tx: f64,
    pub ty: f64,
}

impl Default for Affine2D {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Affine2D {
    /// Identity affine transform leaving coordinates unchanged.
    pub const IDENTITY: Self = Self {
        m00: 1.0,
        m01: 0.0,
        m10: 0.0,
        m11: 1.0,
        tx: 0.0,
        ty: 0.0,
    };

    /// Creates a pure translation matrix by `(tx, ty)`.
    pub fn translation(tx: f64, ty: f64) -> Self {
        Self {
            m00: 1.0,
            m01: 0.0,
            m10: 0.0,
            m11: 1.0,
            tx,
            ty,
        }
    }

    /// Creates a pure scale matrix with factors `(sx, sy)`.
    pub fn scale(sx: f64, sy: f64) -> Self {
        Self {
            m00: sx,
            m01: 0.0,
            m10: 0.0,
            m11: sy,
            tx: 0.0,
            ty: 0.0,
        }
    }

    /// Creates a clockwise 2D rotation matrix for `rad` radians.
    pub fn rotation_rad(rad: f64) -> Self {
        let (s, c) = rad.sin_cos();
        Self {
            m00: c,
            m01: -s,
            m10: s,
            m11: c,
            tx: 0.0,
            ty: 0.0,
        }
    }

    /// Multiply `self * rhs` (apply `rhs` first, then `self`).
    #[inline]
    pub fn then(&self, parent: &Self) -> Self {
        parent.compose(self)
    }

    /// Composes `self` after `child`, equivalent to matrix multiplication `self * child`.
    #[inline]
    pub fn compose(&self, child: &Self) -> Self {
        Self {
            m00: self.m00 * child.m00 + self.m01 * child.m10,
            m01: self.m00 * child.m01 + self.m01 * child.m11,
            m10: self.m10 * child.m00 + self.m11 * child.m10,
            m11: self.m10 * child.m01 + self.m11 * child.m11,
            tx: self.m00 * child.tx + self.m01 * child.ty + self.tx,
            ty: self.m10 * child.tx + self.m11 * child.ty + self.ty,
        }
    }

    /// Converts a DrawingML [`Transform2D`] (offset, extent, rotation, flip) into an [`Affine2D`].
    pub fn from_shape_xfrm(xfrm: &Transform2D) -> Self {
        let w = xfrm.cx.0 as f64;
        let h = xfrm.cy.0 as f64;
        let cx = xfrm.x.0 as f64 + w * 0.5;
        let cy = xfrm.y.0 as f64 + h * 0.5;
        let sx = if xfrm.flip_h { -1.0 } else { 1.0 };
        let sy = if xfrm.flip_v { -1.0 } else { 1.0 };
        let rad = xfrm.rot.to_degrees() * (PI / 180.0);

        let to_origin = Self::translation(-w * 0.5, -h * 0.5);
        let flip = Self::scale(sx, sy);
        let rot = Self::rotation_rad(rad);
        let to_world = Self::translation(cx, cy);

        to_world.compose(&rot.compose(&flip.compose(&to_origin)))
    }

    /// Maps group child space `[ch_x..ch_x+ch_cx, ch_y..ch_y+ch_cy]` into parent world space.
    pub fn from_group_xfrm(xfrm: &Transform2D, ch_off: (Emu, Emu), ch_ext: (Emu, Emu)) -> Self {
        let gw = xfrm.cx.0 as f64;
        let gh = xfrm.cy.0 as f64;
        let scale_x = if ch_ext.0 .0 <= 0 {
            if gw == 0.0 {
                1.0
            } else {
                0.0
            }
        } else {
            gw / (ch_ext.0 .0 as f64)
        };
        let scale_y = if ch_ext.1 .0 <= 0 {
            if gh == 0.0 {
                1.0
            } else {
                0.0
            }
        } else {
            gh / (ch_ext.1 .0 as f64)
        };

        let unoffset = Self::translation(-(ch_off.0 .0 as f64), -(ch_off.1 .0 as f64));
        let rescale = Self::scale(scale_x, scale_y);
        let box_xfrm = Self::from_shape_xfrm(xfrm);
        box_xfrm.compose(&rescale.compose(&unoffset))
    }

    /// Computes the inverse affine matrix, returning `None` if singular.
    #[inline(always)]
    pub fn inverse(&self) -> Option<Self> {
        let det = self.m00 * self.m11 - self.m01 * self.m10;
        if det.abs() < 1e-12 {
            return None;
        }
        let inv = 1.0 / det;
        let m00 = self.m11 * inv;
        let m01 = -self.m01 * inv;
        let m10 = -self.m10 * inv;
        let m11 = self.m00 * inv;
        Some(Self {
            m00,
            m01,
            m10,
            m11,
            tx: -(m00 * self.tx + m01 * self.ty),
            ty: -(m10 * self.tx + m11 * self.ty),
        })
    }

    /// Applies this affine transform to point `(x, y)`.
    pub fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        (
            self.m00 * x + self.m01 * y + self.tx,
            self.m10 * x + self.m11 * y + self.ty,
        )
    }

    /// Computes the inverse affine matrix, returning `None` for degenerate determinants.
    pub fn invert(&self) -> Option<Self> {
        let det = self.m00 * self.m11 - self.m01 * self.m10;
        if det.abs() < 1e-12 {
            return None;
        }
        let inv = 1.0 / det;
        let m00 = self.m11 * inv;
        let m01 = -self.m01 * inv;
        let m10 = -self.m10 * inv;
        let m11 = self.m00 * inv;
        let tx = -(m00 * self.tx + m01 * self.ty);
        let ty = -(m10 * self.tx + m11 * self.ty);
        Some(Self {
            m00,
            m01,
            m10,
            m11,
            tx,
            ty,
        })
    }

    /// Scales only the translation components from EMU into pixel coordinates.
    pub fn scaled_to_pixels(&self, emu_to_px: f64) -> Self {
        Self {
            m00: self.m00,
            m01: self.m01,
            m10: self.m10,
            m11: self.m11,
            tx: self.tx * emu_to_px,
            ty: self.ty * emu_to_px,
        }
    }

    /// Computes the slide-space [`AabbEmu`] enclosing a local rectangle `(local_w_emu, local_h_emu)`.
    pub fn world_aabb(&self, local_w_emu: i64, local_h_emu: i64) -> AabbEmu {
        let w = local_w_emu as f64;
        let h = local_h_emu as f64;
        let corners = [
            self.apply(0.0, 0.0),
            self.apply(w, 0.0),
            self.apply(w, h),
            self.apply(0.0, h),
        ];
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for &(x, y) in &corners {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
        AabbEmu {
            min_x: min_x.floor() as i64,
            min_y: min_y.floor() as i64,
            max_x: max_x.ceil() as i64,
            max_y: max_y.ceil() as i64,
        }
    }

    /// Formats this transform as an SVG `matrix(a b c d e f)` attribute string scaled to pixels.
    pub fn to_svg_matrix(&self, emu_to_px: f64) -> String {
        format!(
            "matrix({:.5} {:.5} {:.5} {:.5} {:.2} {:.2})",
            self.m00,
            self.m10,
            self.m01,
            self.m11,
            self.tx * emu_to_px,
            self.ty * emu_to_px
        )
    }

    /// Returns `Some((tx, ty, Angle60k(0)))` if this transform is a pure translation without scale or rotation.
    pub fn is_axis_aligned_identity_scale(&self) -> Option<(f64, f64, Angle60k)> {
        if (self.m00 - 1.0).abs() < 1e-6
            && (self.m11 - 1.0).abs() < 1e-6
            && self.m01.abs() < 1e-6
            && self.m10.abs() < 1e-6
        {
            Some((self.tx, self.ty, Angle60k(0)))
        } else {
            None
        }
    }
}
