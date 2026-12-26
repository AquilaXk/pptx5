//! Pure-Rust 2D Computational Geometry, Bezier Subdivision, Hit-Testing,
//! Stroke-to-Outline Expansion, Polygon Clipping & Simplification (`pptx5-geom`).
//!
//! Operates 100% in safe Rust (`#![forbid(unsafe_code)]`) with zero external crates.

use crate::{ArenaPathRef, CmdOpcode, PathArena};
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

#[allow(clippy::should_implement_trait)]
impl Vec2 {
    #[inline(always)]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    #[inline(always)]
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y)
    }

    #[inline(always)]
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y)
    }

    #[inline(always)]
    pub fn scale(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s)
    }

    #[inline(always)]
    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y
    }

    #[inline(always)]
    pub fn cross(self, o: Self) -> f64 {
        self.x * o.y - self.y * o.x
    }

    #[inline(always)]
    pub fn len(self) -> f64 {
        self.x.hypot(self.y)
    }

    #[inline(always)]
    pub fn normalized(self) -> Self {
        let l = self.len();
        if l <= 1e-12 {
            Self::new(0.0, 0.0)
        } else {
            Self::new(self.x / l, self.y / l)
        }
    }

    #[inline(always)]
    pub fn perp_left(self) -> Self {
        Self::new(-self.y, self.x)
    }

    #[inline(always)]
    pub fn lerp(self, o: Self, t: f64) -> Self {
        Self::new(self.x + (o.x - self.x) * t, self.y + (o.y - self.y) * t)
    }
}

/// Evaluates a quadratic Bezier at parameter `t in [0, 1]`.
#[inline]
pub(crate) fn eval_quad_bezier(p0: Vec2, p1: Vec2, p2: Vec2, t: f64) -> Vec2 {
    let mt = 1.0 - t;
    Vec2::new(
        mt * mt * p0.x + 2.0 * mt * t * p1.x + t * t * p2.x,
        mt * mt * p0.y + 2.0 * mt * t * p1.y + t * t * p2.y,
    )
}

/// Evaluates a cubic Bezier at parameter `t in [0, 1]`.
#[inline]
pub(crate) fn eval_cubic_bezier(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f64) -> Vec2 {
    let mt = 1.0 - t;
    let mt2 = mt * mt;
    let t2 = t * t;
    Vec2::new(
        mt2 * mt * p0.x + 3.0 * mt2 * t * p1.x + 3.0 * mt * t2 * p2.x + t2 * t * p3.x,
        mt2 * mt * p0.y + 3.0 * mt2 * t * p1.y + 3.0 * mt * t2 * p2.y + t2 * t * p3.y,
    )
}

/// Splits a cubic Bezier at parameter `t` via de Casteljau's algorithm into `(left, right)`.
#[inline]
pub fn split_cubic_de_casteljau(
    p0: Vec2,
    p1: Vec2,
    p2: Vec2,
    p3: Vec2,
    t: f64,
) -> ([Vec2; 4], [Vec2; 4]) {
    let q0 = p0.lerp(p1, t);
    let q1 = p1.lerp(p2, t);
    let q2 = p2.lerp(p3, t);
    let r0 = q0.lerp(q1, t);
    let r1 = q1.lerp(q2, t);
    let s = r0.lerp(r1, t);
    ([p0, q0, r0, s], [s, r1, q2, p3])
}

/// Adaptive flatness tessellation of a cubic Bezier into polyline vertices using Wang's flatness bound.
pub fn flatten_cubic_adaptive(
    p0: Vec2,
    p1: Vec2,
    p2: Vec2,
    p3: Vec2,
    tolerance: f64,
    out: &mut Vec<Vec2>,
) {
    let tol = tolerance.max(1e-3);
    // Wang's formula upper bound on subdivision segments
    let d1x = p0.x - 2.0 * p1.x + p2.x;
    let d1y = p0.y - 2.0 * p1.y + p2.y;
    let d2x = p1.x - 2.0 * p2.x + p3.x;
    let d2y = p1.y - 2.0 * p2.y + p3.y;
    let l_max = d1x.hypot(d1y).max(d2x.hypot(d2y));
    let n = ((0.75 * l_max / tol).sqrt().ceil() as usize).clamp(1, 64);
    for i in 1..=n {
        let t = (i as f64) / (n as f64);
        out.push(eval_cubic_bezier(p0, p1, p2, p3, t));
    }
}

/// Adaptive flatness tessellation of a quadratic Bezier into polyline vertices.
pub(crate) fn flatten_quad_adaptive(
    p0: Vec2,
    p1: Vec2,
    p2: Vec2,
    tolerance: f64,
    out: &mut Vec<Vec2>,
) {
    let tol = tolerance.max(1e-3);
    let dx = p0.x - 2.0 * p1.x + p2.x;
    let dy = p0.y - 2.0 * p1.y + p2.y;
    let l = dx.hypot(dy);
    let n = ((0.25 * l / tol).sqrt().ceil() as usize).clamp(1, 48);
    for i in 1..=n {
        let t = (i as f64) / (n as f64);
        out.push(eval_quad_bezier(p0, p1, p2, t));
    }
}

/// 2-panel composite 5-point Gauss-Legendre quadrature (10 evaluations) for high-accuracy cubic Bezier arc length.
pub fn cubic_bezier_arc_length(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2) -> f64 {
    const NODES: [f64; 5] = [
        -0.906179845938664,
        -0.5384693101056831,
        0.0,
        0.5384693101056831,
        0.906179845938664,
    ];
    const WEIGHTS: [f64; 5] = [
        0.2369268850561891,
        0.4786286704993665,
        0.5688888888888889,
        0.4786286704993665,
        0.2369268850561891,
    ];
    let eval_panel = |a: f64, b: f64| -> f64 {
        let half = 0.5 * (b - a);
        let mid = 0.5 * (a + b);
        let mut sum = 0.0f64;
        for i in 0..5 {
            let t = mid + half * NODES[i];
            let mt = 1.0 - t;
            let dx = 3.0 * mt * mt * (p1.x - p0.x)
                + 6.0 * mt * t * (p2.x - p1.x)
                + 3.0 * t * t * (p3.x - p2.x);
            let dy = 3.0 * mt * mt * (p1.y - p0.y)
                + 6.0 * mt * t * (p2.y - p1.y)
                + 3.0 * t * t * (p3.y - p2.y);
            sum += WEIGHTS[i] * dx.hypot(dy);
        }
        half * sum
    };
    eval_panel(0.0, 0.5) + eval_panel(0.5, 1.0)
}

/// Computes signed area of a closed polygon (positive for CCW in standard math coords, CW in screen Y-down).
pub fn polygon_signed_area(pts: &[Vec2]) -> f64 {
    if pts.len() < 3 {
        return 0.0;
    }
    let mut area2 = 0.0f64;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        area2 += a.x * b.y - b.x * a.y;
    }
    0.5 * area2
}

/// Computes exact winding number of point `p` with respect to closed polygon `pts`.
pub(crate) fn polygon_winding_number(p: Vec2, pts: &[Vec2]) -> i32 {
    if pts.len() < 3 {
        return 0;
    }
    let mut wn = 0i32;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        if a.y <= p.y {
            if b.y > p.y && (b.sub(a)).cross(p.sub(a)) > 0.0 {
                wn += 1;
            }
        } else if b.y <= p.y && (b.sub(a)).cross(p.sub(a)) < 0.0 {
            wn -= 1;
        }
    }
    wn
}

/// Exact non-zero winding-rule point-in-polygon hit test.
#[inline]
pub fn point_in_polygon_nonzero(p: Vec2, pts: &[Vec2]) -> bool {
    polygon_winding_number(p, pts) != 0
}

/// Exact even-odd rule point-in-polygon hit test.
#[inline]
pub fn point_in_polygon_evenodd(p: Vec2, pts: &[Vec2]) -> bool {
    (polygon_winding_number(p, pts) & 1) != 0
}

/// Minimum Euclidean distance from point `p` to line segment `a..b`.
pub(crate) fn point_to_segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f64 {
    let ab = b.sub(a);
    let len2 = ab.dot(ab);
    if len2 <= 1e-12 {
        return p.sub(a).len();
    }
    let t = (p.sub(a).dot(ab) / len2).clamp(0.0, 1.0);
    let proj = a.add(ab.scale(t));
    p.sub(proj).len()
}

/// Douglas-Peucker polyline simplification preserving endpoints within `epsilon` tolerance.
pub fn simplify_polyline_dp(pts: &[Vec2], epsilon: f64) -> Vec<Vec2> {
    if pts.len() <= 2 || epsilon <= 0.0 {
        return pts.to_vec();
    }
    let mut keep = vec![false; pts.len()];
    keep[0] = true;
    keep[pts.len() - 1] = true;
    let mut stack = vec![(0usize, pts.len() - 1)];

    while let Some((lo, hi)) = stack.pop() {
        if hi <= lo + 1 {
            continue;
        }
        let a = pts[lo];
        let b = pts[hi];
        let mut best_d = -1.0f64;
        let mut best_i = lo;
        for (i, &pt) in pts.iter().enumerate().take(hi).skip(lo + 1) {
            let d = point_to_segment_distance(pt, a, b);
            if d > best_d {
                best_d = d;
                best_i = i;
            }
        }
        if best_d > epsilon {
            keep[best_i] = true;
            stack.push((lo, best_i));
            stack.push((best_i, hi));
        }
    }

    pts.iter()
        .enumerate()
        .filter_map(|(i, &p)| if keep[i] { Some(p) } else { None })
        .collect()
}

/// Sutherland-Hodgman polygon clipping against an axis-aligned rectangle `[min_x..max_x] x [min_y..max_y]`.
pub fn clip_polygon_to_rect(
    poly: &[Vec2],
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
) -> Vec<Vec2> {
    if poly.len() < 3 {
        return Vec::new();
    }
    fn clip_edge(
        input: &[Vec2],
        inside: impl Fn(Vec2) -> bool,
        intersect: impl Fn(Vec2, Vec2) -> Vec2,
    ) -> Vec<Vec2> {
        if input.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(input.len() + 2);
        let mut prev = input[input.len() - 1];
        let mut prev_in = inside(prev);
        for &cur in input {
            let cur_in = inside(cur);
            if cur_in {
                if !prev_in {
                    out.push(intersect(prev, cur));
                }
                out.push(cur);
            } else if prev_in {
                out.push(intersect(prev, cur));
            }
            prev = cur;
            prev_in = cur_in;
        }
        out
    }

    let safe_div = |num: f64, den: f64| -> f64 {
        if den.abs() < 1e-12 {
            0.0
        } else {
            (num / den).clamp(0.0, 1.0)
        }
    };
    let p = clip_edge(
        poly,
        |v| v.x >= min_x,
        |a, b| a.lerp(b, safe_div(min_x - a.x, b.x - a.x)),
    );
    let p = clip_edge(
        &p,
        |v| v.x <= max_x,
        |a, b| a.lerp(b, safe_div(max_x - a.x, b.x - a.x)),
    );
    let p = clip_edge(
        &p,
        |v| v.y >= min_y,
        |a, b| a.lerp(b, safe_div(min_y - a.y, b.y - a.y)),
    );
    clip_edge(
        &p,
        |v| v.y <= max_y,
        |a, b| a.lerp(b, safe_div(max_y - a.y, b.y - a.y)),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrokeCapStyle {
    Flat,
    Square,
    Round,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrokeJoinStyle {
    Miter,
    Bevel,
    Round,
}

/// Expands an open or closed polyline into a filled closed outline polygon of width `stroke_width`
/// supporting Flat/Square/Round line caps and Miter/Bevel/Round joins.
pub fn expand_polyline_stroke(
    pts: &[Vec2],
    closed: bool,
    stroke_width: f64,
    cap: StrokeCapStyle,
    join: StrokeJoinStyle,
    miter_limit: f64,
) -> Vec<Vec2> {
    if pts.len() < 2 || stroke_width <= 1e-6 {
        return Vec::new();
    }
    let hw = stroke_width * 0.5;
    let mut left_side = Vec::with_capacity(pts.len() * 2);
    let mut right_side = Vec::with_capacity(pts.len() * 2);
    let n = pts.len();

    let seg_normal = |a: Vec2, b: Vec2| -> Vec2 { b.sub(a).normalized().perp_left() };

    for i in 0..n {
        if !closed && i == 0 {
            let dir = pts[1].sub(pts[0]).normalized();
            let norm = dir.perp_left();
            let base = match cap {
                StrokeCapStyle::Square => pts[0].sub(dir.scale(hw)),
                _ => pts[0],
            };
            left_side.push(base.add(norm.scale(hw)));
            right_side.push(base.sub(norm.scale(hw)));
        } else if !closed && i + 1 == n {
            let dir = pts[n - 1].sub(pts[n - 2]).normalized();
            let norm = dir.perp_left();
            let base = match cap {
                StrokeCapStyle::Square => pts[n - 1].add(dir.scale(hw)),
                _ => pts[n - 1],
            };
            left_side.push(base.add(norm.scale(hw)));
            right_side.push(base.sub(norm.scale(hw)));
        } else {
            let prev = pts[(i + n - 1) % n];
            let cur = pts[i];
            let next = pts[(i + 1) % n];
            let n0 = seg_normal(prev, cur);
            let n1 = seg_normal(cur, next);
            let bisector = n0.add(n1);
            let blen = bisector.len();
            if blen <= 1e-6 {
                left_side.push(cur.add(n0.scale(hw)));
                right_side.push(cur.sub(n0.scale(hw)));
                continue;
            }
            let unit_b = bisector.scale(1.0 / blen);
            let cos_half = unit_b.dot(n0).abs().max(0.1);
            let miter_len = hw / cos_half;

            match join {
                StrokeJoinStyle::Miter if miter_len <= hw * miter_limit.max(1.0) => {
                    left_side.push(cur.add(unit_b.scale(miter_len)));
                    right_side.push(cur.sub(unit_b.scale(miter_len)));
                }
                StrokeJoinStyle::Round => {
                    let a0 = n0.y.atan2(n0.x);
                    let mut da = n1.y.atan2(n1.x) - a0;
                    while da > PI {
                        da -= 2.0 * PI;
                    }
                    while da < -PI {
                        da += 2.0 * PI;
                    }
                    let steps = ((da.abs() / (PI / 8.0)).ceil() as usize).clamp(2, 8);
                    for s in 0..=steps {
                        let ang = a0 + da * ((s as f64) / (steps as f64));
                        let nv = Vec2::new(ang.cos(), ang.sin());
                        left_side.push(cur.add(nv.scale(hw)));
                        right_side.push(cur.sub(nv.scale(hw)));
                    }
                }
                _ => {
                    left_side.push(cur.add(n0.scale(hw)));
                    left_side.push(cur.add(n1.scale(hw)));
                    right_side.push(cur.sub(n0.scale(hw)));
                    right_side.push(cur.sub(n1.scale(hw)));
                }
            }
        }
    }

    // Round end-caps for open paths
    if !closed && cap == StrokeCapStyle::Round {
        let dir_end = pts[n - 1].sub(pts[n - 2]).normalized();
        let base_ang = dir_end.perp_left().y.atan2(dir_end.perp_left().x);
        for s in 1..6 {
            let ang = base_ang - PI * ((s as f64) / 6.0);
            left_side.push(pts[n - 1].add(Vec2::new(ang.cos() * hw, ang.sin() * hw)));
        }
    }

    right_side.reverse();
    left_side.extend(right_side);

    if !closed && cap == StrokeCapStyle::Round {
        let dir_start = pts[1].sub(pts[0]).normalized();
        let base_ang = (-dir_start.perp_left().y).atan2(-dir_start.perp_left().x);
        for s in 1..6 {
            let ang = base_ang - PI * ((s as f64) / 6.0);
            left_side.push(pts[0].add(Vec2::new(ang.cos() * hw, ang.sin() * hw)));
        }
    }
    left_side
}

/// Computes precise bounding box, total arc length, and signed area of any compiled `ArenaPathRef`.
#[derive(Debug, Clone, Copy)]
pub struct PathGeometryMetrics {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub total_arc_length: f64,
    pub total_signed_area: f64,
    pub subpath_count: usize,
    pub closed_subpath_count: usize,
}

pub fn measure_arena_path_metrics(
    arena: &PathArena,
    path_ref: ArenaPathRef,
) -> PathGeometryMetrics {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut total_arc = 0.0f64;
    let mut total_area = 0.0f64;
    let mut closed_count = 0usize;

    let subpaths = arena.subpaths_of(path_ref);
    for sp in subpaths {
        let mut poly = Vec::new();
        let mut cur = Vec2::new(0.0, 0.0);
        let mut start = cur;
        let mut is_closed = false;

        for cmd in arena.cmds_of(*sp) {
            match cmd.opcode {
                CmdOpcode::MoveTo => {
                    let c = arena.coords_at(cmd.coord_offset, 2);
                    cur = Vec2::new(c[0], c[1]);
                    start = cur;
                    poly.push(cur);
                }
                CmdOpcode::LineTo => {
                    let c = arena.coords_at(cmd.coord_offset, 2);
                    let nxt = Vec2::new(c[0], c[1]);
                    total_arc += nxt.sub(cur).len();
                    cur = nxt;
                    poly.push(cur);
                }
                CmdOpcode::QuadTo => {
                    let c = arena.coords_at(cmd.coord_offset, 4);
                    let cp = Vec2::new(c[0], c[1]);
                    let end = Vec2::new(c[2], c[3]);
                    let mut seg = Vec::new();
                    flatten_quad_adaptive(cur, cp, end, 250.0, &mut seg);
                    for p in seg {
                        total_arc += p.sub(cur).len();
                        cur = p;
                        poly.push(cur);
                    }
                }
                CmdOpcode::CubicTo => {
                    let c = arena.coords_at(cmd.coord_offset, 6);
                    let c1 = Vec2::new(c[0], c[1]);
                    let c2 = Vec2::new(c[2], c[3]);
                    let end = Vec2::new(c[4], c[5]);
                    total_arc += cubic_bezier_arc_length(cur, c1, c2, end);
                    let mut seg = Vec::new();
                    flatten_cubic_adaptive(cur, c1, c2, end, 250.0, &mut seg);
                    for p in seg {
                        cur = p;
                        poly.push(cur);
                    }
                }
                CmdOpcode::DmlArcTo => {
                    let c = arena.coords_at(cmd.coord_offset, 8);
                    let (rx, ry, st_deg, sw_deg, cx, cy, nx, ny) =
                        (c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]);
                    let steps = ((sw_deg.abs() / 12.0).ceil() as usize).clamp(2, 32);
                    for s in 1..=steps {
                        let a = (st_deg + sw_deg * ((s as f64) / (steps as f64))).to_radians();
                        let p = Vec2::new(cx + rx * a.cos(), cy + ry * a.sin());
                        total_arc += p.sub(cur).len();
                        cur = p;
                        poly.push(cur);
                    }
                    cur = Vec2::new(nx, ny);
                }
                CmdOpcode::Close => {
                    total_arc += start.sub(cur).len();
                    cur = start;
                    is_closed = true;
                }
            }
        }
        for &p in &poly {
            if p.x.is_finite() && p.y.is_finite() {
                min_x = min_x.min(p.x);
                min_y = min_y.min(p.y);
                max_x = max_x.max(p.x);
                max_y = max_y.max(p.y);
            }
        }
        if is_closed {
            closed_count += 1;
            total_area += polygon_signed_area(&poly).abs();
        }
    }

    if !min_x.is_finite() {
        min_x = 0.0;
        min_y = 0.0;
        max_x = 0.0;
        max_y = 0.0;
    }
    PathGeometryMetrics {
        min_x,
        min_y,
        max_x,
        max_y,
        total_arc_length: total_arc,
        total_signed_area: total_area,
        subpath_count: subpaths.len(),
        closed_subpath_count: closed_count,
    }
}
