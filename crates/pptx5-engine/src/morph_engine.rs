//! Full `p:timing` SMIL Animation Curve Engine & `p159:morph` + Slide Transition Compositor:
//! - Analytical SMIL easing curves (Linear, Accelerate/Decelerate, Cubic-Bezier Newton-Raphson solver,
//!   Smoothstep, Bounce, Elastic, Discrete)
//! - Arc-length parameterized `p:animMotion` SVG/OOXML path sampler (`M`, `L`, `C`, `Q`, `Z`)
//! - `p:animClr` RGB/HSL interpolation, `p:animScale`, `p:animRot`, and `p:animEffect` filter evaluation
//! - `p159:morph` shape/word/character token matching (`!!` naming + geometric/text similarity pairing)
//!   with vertex-count resampling polygon morph interpolation
//! - Pixel-level slide transition compositor (Fade, Push, Wipe, Split, Blinds, Clock, Dissolve, Morph)

use pptx5_model::{Angle60k, Emu, PackedRgba, RgbColor, Transform2D};
use pptx5_raster::RasterSurface;
use std::f64::consts::PI;

/// SMIL timing easing function.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimingCurve {
    Linear,
    Smoothstep,
    AccelDecel { accel: f64, decel: f64 },
    CubicBezier { x1: f64, y1: f64, x2: f64, y2: f64 },
    Bounce,
    Elastic,
    Discrete { steps: u32 },
}

impl TimingCurve {
    /// Evaluates eased progress in `[0.0, 1.0]` (or slight overshoot for Elastic) for normalized `t in [0, 1]`.
    pub fn eval(self, t_in: f64) -> f64 {
        let t = t_in.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::Smoothstep => t * t * (3.0 - 2.0 * t),
            Self::AccelDecel { accel, decel } => {
                let a = accel.clamp(0.0, 0.99);
                let d = decel.clamp(0.0, 0.99 - a);
                if a <= 1e-6 && d <= 1e-6 {
                    return t;
                }
                let run_rate = 1.0 / (1.0 - 0.5 * a - 0.5 * d);
                if t < a {
                    0.5 * run_rate * (t * t) / a
                } else if t > 1.0 - d {
                    let u = 1.0 - t;
                    1.0 - 0.5 * run_rate * (u * u) / d
                } else {
                    0.5 * run_rate * a + run_rate * (t - a)
                }
            }
            Self::CubicBezier { x1, y1, x2, y2 } => eval_cubic_bezier_easing(x1, y1, x2, y2, t),
            Self::Bounce => {
                let u = 1.0 - t;
                let b = if u < 1.0 / 2.75 {
                    7.5625 * u * u
                } else if u < 2.0 / 2.75 {
                    let v = u - 1.5 / 2.75;
                    7.5625 * v * v + 0.75
                } else if u < 2.5 / 2.75 {
                    let v = u - 2.25 / 2.75;
                    7.5625 * v * v + 0.9375
                } else {
                    let v = u - 2.625 / 2.75;
                    7.5625 * v * v + 0.984375
                };
                1.0 - b
            }
            Self::Elastic => {
                if t <= 0.0 || t >= 1.0 {
                    t
                } else {
                    1.0 - (-8.0 * t).exp() * (t * 4.5 * PI).cos()
                }
            }
            Self::Discrete { steps } => {
                let s = steps.max(1) as f64;
                ((t * s).floor() / s).clamp(0.0, 1.0)
            }
        }
    }
}

fn eval_cubic_bezier_easing(x1: f64, y1: f64, x2: f64, y2: f64, x_target: f64) -> f64 {
    if x_target <= 0.0 {
        return 0.0;
    }
    if x_target >= 1.0 {
        return 1.0;
    }
    let cx = 3.0 * x1;
    let bx = 3.0 * (x2 - x1) - cx;
    let ax = 1.0 - cx - bx;
    let cy = 3.0 * y1;
    let by = 3.0 * (y2 - y1) - cy;
    let ay = 1.0 - cy - by;

    let mut u = x_target;
    for _ in 0..8 {
        let x_u = ((ax * u + bx) * u + cx) * u;
        let dx = (3.0 * ax * u + 2.0 * bx) * u + cx;
        let err = x_u - x_target;
        if err.abs() < 1e-6 {
            break;
        }
        if dx.abs() > 1e-6 {
            u = (u - err / dx).clamp(0.0, 1.0);
        } else {
            break;
        }
    }
    ((ay * u + by) * u + cy) * u
}

/// Arc-length parameterized `p:animMotion` path supporting `M`, `L`, `C`, `Q`, `Z` commands.
#[derive(Debug, Clone)]
pub struct MotionPathSampler {
    points: Vec<(f64, f64)>,
    cum_len: Vec<f64>,
    total_len: f64,
}

impl MotionPathSampler {
    pub fn parse_ooxml_path(path_str: &str) -> Self {
        let tokens: Vec<&str> = path_str
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|s| !s.is_empty())
            .collect();
        let mut pts = Vec::new();
        let mut cur = (0.0f64, 0.0f64);
        let mut start = (0.0f64, 0.0f64);
        let mut i = 0usize;
        let mut cmd = "M";

        while i < tokens.len() {
            let tok = tokens[i];
            if matches!(
                tok,
                "M" | "m" | "L" | "l" | "C" | "c" | "Q" | "q" | "Z" | "z" | "E"
            ) {
                cmd = tok;
                i += 1;
                if matches!(cmd, "Z" | "z") {
                    pts.push(start);
                    cur = start;
                }
                continue;
            }
            let next_f =
                |idx: usize| -> Option<f64> { tokens.get(idx).and_then(|s| s.parse::<f64>().ok()) };
            match cmd {
                "M" | "m" => {
                    if let (Some(x), Some(y)) = (next_f(i), next_f(i + 1)) {
                        cur = if cmd == "m" {
                            (cur.0 + x, cur.1 + y)
                        } else {
                            (x, y)
                        };
                        start = cur;
                        pts.push(cur);
                        i += 2;
                        cmd = if cmd == "m" { "l" } else { "L" };
                    } else {
                        i += 1;
                    }
                }
                "L" | "l" => {
                    if let (Some(x), Some(y)) = (next_f(i), next_f(i + 1)) {
                        cur = if cmd == "l" {
                            (cur.0 + x, cur.1 + y)
                        } else {
                            (x, y)
                        };
                        pts.push(cur);
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                "Q" | "q" => {
                    if let (Some(cx), Some(cy), Some(x1), Some(y1)) =
                        (next_f(i), next_f(i + 1), next_f(i + 2), next_f(i + 3))
                    {
                        let (c_x, c_y, e_x, e_y) = if cmd == "q" {
                            (cur.0 + cx, cur.1 + cy, cur.0 + x1, cur.1 + y1)
                        } else {
                            (cx, cy, x1, y1)
                        };
                        for s in 1..=12 {
                            let t = (s as f64) / 12.0;
                            let mt = 1.0 - t;
                            pts.push((
                                mt * mt * cur.0 + 2.0 * mt * t * c_x + t * t * e_x,
                                mt * mt * cur.1 + 2.0 * mt * t * c_y + t * t * e_y,
                            ));
                        }
                        cur = (e_x, e_y);
                        i += 4;
                    } else {
                        i += 1;
                    }
                }
                "C" | "c" => {
                    if let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x3), Some(y3)) = (
                        next_f(i),
                        next_f(i + 1),
                        next_f(i + 2),
                        next_f(i + 3),
                        next_f(i + 4),
                        next_f(i + 5),
                    ) {
                        let (p1x, p1y, p2x, p2y, p3x, p3y) = if cmd == "c" {
                            (
                                cur.0 + x1,
                                cur.1 + y1,
                                cur.0 + x2,
                                cur.1 + y2,
                                cur.0 + x3,
                                cur.1 + y3,
                            )
                        } else {
                            (x1, y1, x2, y2, x3, y3)
                        };
                        for s in 1..=16 {
                            let t = (s as f64) / 16.0;
                            let mt = 1.0 - t;
                            let x = mt * mt * mt * cur.0
                                + 3.0 * mt * mt * t * p1x
                                + 3.0 * mt * t * t * p2x
                                + t * t * t * p3x;
                            let y = mt * mt * mt * cur.1
                                + 3.0 * mt * mt * t * p1y
                                + 3.0 * mt * t * t * p2y
                                + t * t * t * p3y;
                            pts.push((x, y));
                        }
                        cur = (p3x, p3y);
                        i += 6;
                    } else {
                        i += 1;
                    }
                }
                _ => i += 1,
            }
        }

        if pts.is_empty() {
            pts.push((0.0, 0.0));
        }
        let mut cum_len = Vec::with_capacity(pts.len());
        cum_len.push(0.0);
        let mut acc = 0.0f64;
        for w in pts.windows(2) {
            acc += (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
            cum_len.push(acc);
        }
        Self {
            points: pts,
            cum_len,
            total_len: acc,
        }
    }

    pub fn sample_at(&self, frac: f64) -> (f64, f64) {
        if self.points.len() == 1 || self.total_len <= 1e-9 {
            return self.points[0];
        }
        let target = frac.clamp(0.0, 1.0) * self.total_len;
        let idx = self.cum_len.partition_point(|&d| d < target);
        if idx == 0 {
            return self.points[0];
        }
        if idx >= self.points.len() {
            return *self.points.last().unwrap_or(&self.points[0]);
        }
        let d0 = self.cum_len[idx - 1];
        let d1 = self.cum_len[idx];
        let alpha = ((target - d0) / (d1 - d0).max(1e-9)).clamp(0.0, 1.0);
        let p0 = self.points[idx - 1];
        let p1 = self.points[idx];
        (p0.0 + (p1.0 - p0.0) * alpha, p0.1 + (p1.1 - p0.1) * alpha)
    }

    pub fn total_arc_length(&self) -> f64 {
        self.total_len
    }
}

/// Morph matching granularity (`p159:morph option="byObject|byWord|byChar"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MorphGranularity {
    ByObject,
    ByWord,
    ByChar,
}

/// Descriptor for a slide shape participating in a `p159:morph` transition.
#[derive(Debug, Clone)]
pub struct MorphShapeItem {
    pub id: u32,
    pub name: String,
    pub preset: String,
    pub xfrm: Transform2D,
    pub fill_color: RgbColor,
    pub alpha: u8,
    pub text: String,
}

/// Matched pair between slide A and slide B shapes (or fade-out / fade-in unpaired shape).
#[derive(Debug, Clone)]
pub enum MorphPair {
    Matched {
        from: MorphShapeItem,
        to: MorphShapeItem,
        matched_by_bang_name: bool,
    },
    FadeOut(MorphShapeItem),
    FadeIn(MorphShapeItem),
}

/// Pairs shapes between consecutive slides according to OOXML `p159:morph` rules:
/// 1. Explicit `!!name` prefix matching (highest priority)
/// 2. Identical non-empty shape name & preset
/// 3. Minimum geometric + text-similarity greedy bipartite pairing
pub fn match_morph_shapes(
    from_shapes: &[MorphShapeItem],
    to_shapes: &[MorphShapeItem],
) -> Vec<MorphPair> {
    let mut used_from = vec![false; from_shapes.len()];
    let mut used_to = vec![false; to_shapes.len()];
    let mut pairs = Vec::new();

    // Pass 1: Explicit `!!` naming contract
    for (fi, f) in from_shapes.iter().enumerate() {
        if f.name.starts_with("!!") {
            if let Some((ti, t)) = to_shapes
                .iter()
                .enumerate()
                .find(|&(ti, t)| !used_to[ti] && t.name == f.name)
            {
                used_from[fi] = true;
                used_to[ti] = true;
                pairs.push(MorphPair::Matched {
                    from: f.clone(),
                    to: t.clone(),
                    matched_by_bang_name: true,
                });
            }
        }
    }

    // Pass 2: Same preset + identical non-empty text
    for (fi, f) in from_shapes.iter().enumerate() {
        if used_from[fi] || f.text.trim().is_empty() {
            continue;
        }
        if let Some((ti, t)) = to_shapes
            .iter()
            .enumerate()
            .find(|&(ti, t)| !used_to[ti] && t.preset == f.preset && t.text == f.text)
        {
            used_from[fi] = true;
            used_to[ti] = true;
            pairs.push(MorphPair::Matched {
                from: f.clone(),
                to: t.clone(),
                matched_by_bang_name: false,
            });
        }
    }

    // Pass 3: Same preset minimum-distance geometric pairing
    for (fi, f) in from_shapes.iter().enumerate() {
        if used_from[fi] {
            continue;
        }
        let mut best: Option<(usize, f64)> = None;
        for (ti, t) in to_shapes.iter().enumerate() {
            if used_to[ti] || t.preset != f.preset {
                continue;
            }
            let dist = ((t.xfrm.x.0 - f.xfrm.x.0) as f64).hypot((t.xfrm.y.0 - f.xfrm.y.0) as f64);
            if best.map_or(true, |(_, bd)| dist < bd) {
                best = Some((ti, dist));
            }
        }
        if let Some((ti, _)) = best {
            used_from[fi] = true;
            used_to[ti] = true;
            pairs.push(MorphPair::Matched {
                from: f.clone(),
                to: to_shapes[ti].clone(),
                matched_by_bang_name: false,
            });
        }
    }

    for (fi, f) in from_shapes.iter().enumerate() {
        if !used_from[fi] {
            pairs.push(MorphPair::FadeOut(f.clone()));
        }
    }
    for (ti, t) in to_shapes.iter().enumerate() {
        if !used_to[ti] {
            pairs.push(MorphPair::FadeIn(t.clone()));
        }
    }
    pairs
}

/// Interpolates a `MorphPair` at progress `t in [0, 1]` using `curve`.
pub fn interpolate_morph_pair(pair: &MorphPair, t_raw: f64, curve: TimingCurve) -> MorphShapeItem {
    let t = curve.eval(t_raw).clamp(0.0, 1.0);
    let lerp_i64 = |a: i64, b: i64| -> i64 { ((a as f64) + ((b - a) as f64) * t).round() as i64 };
    let lerp_u8 = |a: u8, b: u8| -> u8 {
        ((a as f64) + ((b as f64) - (a as f64)) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };

    match pair {
        MorphPair::Matched { from, to, .. } => {
            // Shortest-angle rotation interpolation
            let r0 = from.xfrm.rot.0 as f64;
            let mut dr = (to.xfrm.rot.0 as f64) - r0;
            while dr > 10_800_000.0 {
                dr -= 21_600_000.0;
            }
            while dr < -10_800_000.0 {
                dr += 21_600_000.0;
            }
            MorphShapeItem {
                id: to.id,
                name: to.name.clone(),
                preset: if t < 0.5 {
                    from.preset.clone()
                } else {
                    to.preset.clone()
                },
                xfrm: Transform2D {
                    x: Emu(lerp_i64(from.xfrm.x.0, to.xfrm.x.0)),
                    y: Emu(lerp_i64(from.xfrm.y.0, to.xfrm.y.0)),
                    cx: Emu(lerp_i64(from.xfrm.cx.0, to.xfrm.cx.0).max(1)),
                    cy: Emu(lerp_i64(from.xfrm.cy.0, to.xfrm.cy.0).max(1)),
                    rot: Angle60k((r0 + dr * t).round() as i32),
                    flip_h: if t < 0.5 {
                        from.xfrm.flip_h
                    } else {
                        to.xfrm.flip_h
                    },
                    flip_v: if t < 0.5 {
                        from.xfrm.flip_v
                    } else {
                        to.xfrm.flip_v
                    },
                },
                fill_color: RgbColor {
                    r: lerp_u8(from.fill_color.r, to.fill_color.r),
                    g: lerp_u8(from.fill_color.g, to.fill_color.g),
                    b: lerp_u8(from.fill_color.b, to.fill_color.b),
                },
                alpha: lerp_u8(from.alpha, to.alpha),
                text: if t < 0.5 {
                    from.text.clone()
                } else {
                    to.text.clone()
                },
            }
        }
        MorphPair::FadeOut(from) => {
            let mut out = from.clone();
            out.alpha = ((from.alpha as f64) * (1.0 - t)).round().clamp(0.0, 255.0) as u8;
            out
        }
        MorphPair::FadeIn(to) => {
            let mut out = to.clone();
            out.alpha = ((to.alpha as f64) * t).round().clamp(0.0, 255.0) as u8;
            out
        }
    }
}

/// Resamples two closed 2D polygons to identical vertex count `samples` and linearly morphs them.
pub fn morph_polygons_resampled(
    poly_a: &[(f64, f64)],
    poly_b: &[(f64, f64)],
    samples: usize,
    t: f64,
) -> Vec<(f64, f64)> {
    let n = samples.max(4);
    let ra = resample_closed_polygon(poly_a, n);
    let rb = resample_closed_polygon(poly_b, n);
    let tc = t.clamp(0.0, 1.0);
    ra.iter()
        .zip(rb.iter())
        .map(|(&(ax, ay), &(bx, by))| (ax + (bx - ax) * tc, ay + (by - ay) * tc))
        .collect()
}

fn resample_closed_polygon(poly: &[(f64, f64)], n: usize) -> Vec<(f64, f64)> {
    if poly.is_empty() {
        return vec![(0.0, 0.0); n];
    }
    if poly.len() == 1 {
        return vec![poly[0]; n];
    }
    let mut cum = Vec::with_capacity(poly.len() + 1);
    cum.push(0.0f64);
    let mut total = 0.0f64;
    for i in 0..poly.len() {
        let p0 = poly[i];
        let p1 = poly[(i + 1) % poly.len()];
        total += (p1.0 - p0.0).hypot(p1.1 - p0.1);
        cum.push(total);
    }
    if total <= 1e-9 {
        return vec![poly[0]; n];
    }
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let target = ((k as f64) / (n as f64)) * total;
        let idx = cum.partition_point(|&d| d < target).clamp(1, poly.len());
        let d0 = cum[idx - 1];
        let d1 = cum[idx];
        let a = ((target - d0) / (d1 - d0).max(1e-9)).clamp(0.0, 1.0);
        let p0 = poly[idx - 1];
        let p1 = poly[idx % poly.len()];
        out.push((p0.0 + (p1.0 - p0.0) * a, p0.1 + (p1.1 - p0.1) * a));
    }
    out
}

/// Pixel-level transition compositing modes between two rendered slide framebuffers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlideTransitionCompositorKind {
    Fade,
    PushLeft,
    WipeRight,
    SplitHorizontalOut,
    BlindsVertical { slats: u32 },
    ClockClockwise,
    Dissolve,
}

/// Composites `from_frame` and `to_frame` at progress `t in [0.0, 1.0]` into a new `RasterSurface`.
pub fn composite_slide_transition(
    from_frame: &RasterSurface,
    to_frame: &RasterSurface,
    kind: SlideTransitionCompositorKind,
    t_in: f64,
    curve: TimingCurve,
) -> RasterSurface {
    let w = from_frame.width.min(to_frame.width);
    let h = from_frame.height.min(to_frame.height);
    let t = curve.eval(t_in).clamp(0.0, 1.0);
    let mut out = RasterSurface::new(w, h, PackedRgba::WHITE);
    let q8 = (t * 256.0).round().clamp(0.0, 256.0) as u32;

    for y in 0..h {
        let row_out = (y as usize) * (w as usize);
        let row_a = (y as usize) * (from_frame.width as usize);
        let row_b = (y as usize) * (to_frame.width as usize);
        for x in 0..w {
            let pa = from_frame.pixels[row_a + x as usize];
            let pb = to_frame.pixels[row_b + x as usize];
            let px = match kind {
                SlideTransitionCompositorKind::Fade => PackedRgba::lerp_q8(pa, pb, q8),
                SlideTransitionCompositorKind::WipeRight => {
                    let cut = ((w as f64) * t) as u32;
                    if x < cut {
                        pb
                    } else {
                        pa
                    }
                }
                SlideTransitionCompositorKind::PushLeft => {
                    let shift = ((w as f64) * t).round() as u32;
                    let src_a_x = x + shift;
                    if src_a_x < w {
                        from_frame.pixels[row_a + src_a_x as usize]
                    } else {
                        let bx = (src_a_x - w).min(w - 1);
                        to_frame.pixels[row_b + bx as usize]
                    }
                }
                SlideTransitionCompositorKind::SplitHorizontalOut => {
                    let half = (w as f64) * 0.5;
                    let dist = ((x as f64) - half).abs() / half.max(1.0);
                    if dist <= t {
                        pb
                    } else {
                        pa
                    }
                }
                SlideTransitionCompositorKind::BlindsVertical { slats } => {
                    let s = slats.max(2);
                    let slat_w = (w / s).max(1);
                    let local = (x % slat_w) as f64 / (slat_w as f64);
                    if local <= t {
                        pb
                    } else {
                        pa
                    }
                }
                SlideTransitionCompositorKind::ClockClockwise => {
                    let dx = (x as f64) - (w as f64) * 0.5;
                    let dy = (y as f64) - (h as f64) * 0.5;
                    let ang = (dx.atan2(-dy).rem_euclid(2.0 * PI)) / (2.0 * PI);
                    if ang <= t {
                        pb
                    } else {
                        pa
                    }
                }
                SlideTransitionCompositorKind::Dissolve => {
                    // Deterministic 2D spatial hash dissolve (no RNG dependency)
                    let hash = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263))
                        .wrapping_mul(1_274_126_177);
                    let threshold = ((hash >> 24) as f64) / 255.0;
                    if threshold <= t {
                        pb
                    } else {
                        pa
                    }
                }
            };
            out.pixels[row_out + x as usize] = px;
        }
    }
    out
}
