//! ECMA-376 Rectangles, Frames, Tabs, Polygons, Stars, Seals, and Math/Chart Presets.

use crate::arena::{PathArena, SubpathFlags, SubpathShade};
use crate::GuideTable;
use std::f64::consts::PI;

#[inline]
fn adj_pinned(env: &GuideTable, key: &str, default_val: i64, lo: i64, hi: i64) -> i64 {
    let raw = env.resolve(key).unwrap_or(default_val);
    raw.max(lo).min(hi)
}

pub fn emit_corners_rect(
    arena: &mut PathArena,
    w: f64,
    h: f64,
    ss: f64,
    tl: (bool, f64),
    tr: (bool, f64),
    br: (bool, f64),
    bl: (bool, f64),
) {
    let r_tl = (tl.1 * ss).min(w * 0.5).min(h * 0.5).max(0.0);
    let r_tr = (tr.1 * ss).min(w * 0.5).min(h * 0.5).max(0.0);
    let r_br = (br.1 * ss).min(w * 0.5).min(h * 0.5).max(0.0);
    let r_bl = (bl.1 * ss).min(w * 0.5).min(h * 0.5).max(0.0);

    let mut sb = arena.begin_subpath(SubpathFlags::norm());
    sb.move_to(r_tl, 0.0);
    sb.line_to(w - r_tr, 0.0);
    if r_tr > 0.5 {
        if tr.0 {
            sb.dml_arc_to(r_tr, r_tr, 270.0, 90.0);
        } else {
            sb.line_to(w, r_tr);
        }
    }
    sb.line_to(w, h - r_br);
    if r_br > 0.5 {
        if br.0 {
            sb.dml_arc_to(r_br, r_br, 0.0, 90.0);
        } else {
            sb.line_to(w - r_br, h);
        }
    }
    sb.line_to(r_bl, h);
    if r_bl > 0.5 {
        if bl.0 {
            sb.dml_arc_to(r_bl, r_bl, 90.0, 90.0);
        } else {
            sb.line_to(0.0, h - r_bl);
        }
    }
    sb.line_to(0.0, r_tl);
    if r_tl > 0.5 {
        if tl.0 {
            sb.dml_arc_to(r_tl, r_tl, 180.0, 90.0);
        } else {
            sb.line_to(r_tl, 0.0);
        }
    }
    sb.close();
    sb.finish();
}

pub fn emit_regular_ngon(arena: &mut PathArena, w: f64, h: f64, sides: usize, phase_deg: f64) {
    let cx = w * 0.5;
    let cy = h * 0.5;
    let mut pts = Vec::with_capacity(sides);
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for i in 0..sides {
        let a = (phase_deg + (360.0 * (i as f64) / (sides as f64))) * (PI / 180.0);
        let px = a.cos();
        let py = a.sin();
        min_x = min_x.min(px);
        max_x = max_x.max(px);
        min_y = min_y.min(py);
        max_y = max_y.max(py);
        pts.push((px, py));
    }
    let sx = if (max_x - min_x).abs() > 1e-9 {
        w / (max_x - min_x)
    } else {
        cx
    };
    let sy = if (max_y - min_y).abs() > 1e-9 {
        h / (max_y - min_y)
    } else {
        cy
    };
    let mut sb = arena.begin_subpath(SubpathFlags::norm());
    for (idx, &(px, py)) in pts.iter().enumerate() {
        let x = (px - min_x) * sx;
        let y = (py - min_y) * sy;
        if idx == 0 {
            sb.move_to(x, y);
        } else {
            sb.line_to(x, y);
        }
    }
    sb.close();
    sb.finish();
}

pub fn emit_star(arena: &mut PathArena, w: f64, h: f64, points: usize, inner_ratio: f64) {
    let cx = w * 0.5;
    let cy = h * 0.5;
    let rx = w * 0.5;
    let ry = h * 0.5;
    let ir = inner_ratio.clamp(0.0, 1.0);
    let total = points * 2;
    let mut sb = arena.begin_subpath(SubpathFlags::norm());
    for i in 0..total {
        let a = (-90.0 + (360.0 * (i as f64) / (total as f64))) * (PI / 180.0);
        let r_scale = if i % 2 == 0 { 1.0 } else { ir };
        let x = cx + rx * r_scale * a.cos();
        let y = cy + ry * r_scale * a.sin();
        if i == 0 {
            sb.move_to(x, y);
        } else {
            sb.line_to(x, y);
        }
    }
    sb.close();
    sb.finish();
}

pub fn try_compile_rect_poly_family(
    name: &str,
    env: &GuideTable,
    w: f64,
    h: f64,
    arena: &mut PathArena,
) -> bool {
    let ss = w.min(h);
    match name {
        "rect" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.rect_loop(0.0, 0.0, w, h, true);
            sb.finish();
        }
        "roundRect" => {
            let a = (adj_pinned(env, "adj", 16_667, 0, 50_000) as f64) / 100_000.0;
            emit_corners_rect(arena, w, h, ss, (true, a), (true, a), (true, a), (true, a));
        }
        "round1Rect" => {
            let a = (adj_pinned(env, "adj", 16_667, 0, 50_000) as f64) / 100_000.0;
            emit_corners_rect(
                arena,
                w,
                h,
                ss,
                (true, 0.0),
                (true, a),
                (true, 0.0),
                (true, 0.0),
            );
        }
        "round2SameRect" => {
            let a1 = (adj_pinned(env, "adj1", 16_667, 0, 50_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 0, 0, 50_000) as f64) / 100_000.0;
            emit_corners_rect(
                arena,
                w,
                h,
                ss,
                (true, a1),
                (true, a1),
                (true, a2),
                (true, a2),
            );
        }
        "round2DiagRect" => {
            let a1 = (adj_pinned(env, "adj1", 16_667, 0, 50_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 0, 0, 50_000) as f64) / 100_000.0;
            emit_corners_rect(
                arena,
                w,
                h,
                ss,
                (true, a1),
                (true, a2),
                (true, a1),
                (true, a2),
            );
        }
        "snip1Rect" => {
            let a = (adj_pinned(env, "adj", 16_667, 0, 50_000) as f64) / 100_000.0;
            emit_corners_rect(
                arena,
                w,
                h,
                ss,
                (false, 0.0),
                (false, a),
                (false, 0.0),
                (false, 0.0),
            );
        }
        "snip2SameRect" => {
            let a1 = (adj_pinned(env, "adj1", 16_667, 0, 50_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 0, 0, 50_000) as f64) / 100_000.0;
            emit_corners_rect(
                arena,
                w,
                h,
                ss,
                (false, a1),
                (false, a1),
                (false, a2),
                (false, a2),
            );
        }
        "snip2DiagRect" => {
            let a1 = (adj_pinned(env, "adj1", 0, 0, 50_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 16_667, 0, 50_000) as f64) / 100_000.0;
            emit_corners_rect(
                arena,
                w,
                h,
                ss,
                (false, a1),
                (false, a2),
                (false, a1),
                (false, a2),
            );
        }
        "snipRoundRect" => {
            let a1 = (adj_pinned(env, "adj1", 16_667, 0, 50_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 16_667, 0, 50_000) as f64) / 100_000.0;
            emit_corners_rect(
                arena,
                w,
                h,
                ss,
                (true, a1),
                (false, a2),
                (true, 0.0),
                (true, 0.0),
            );
        }
        "plaque" => {
            let a = (adj_pinned(env, "adj", 16_667, 0, 50_000) as f64) / 100_000.0;
            let r = (a * ss).min(w * 0.5).min(h * 0.5);
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(r, 0.0).line_to(w - r, 0.0);
            if r > 0.5 {
                sb.dml_arc_to(r, r, 180.0, -90.0);
            }
            sb.line_to(w, h - r);
            if r > 0.5 {
                sb.dml_arc_to(r, r, 270.0, -90.0);
            }
            sb.line_to(r, h);
            if r > 0.5 {
                sb.dml_arc_to(r, r, 0.0, -90.0);
            }
            sb.line_to(0.0, r);
            if r > 0.5 {
                sb.dml_arc_to(r, r, 90.0, -90.0);
            }
            sb.close();
            sb.finish();
        }
        "frame" => {
            let a = (adj_pinned(env, "adj1", 12_500, 0, 50_000) as f64) / 100_000.0;
            let t = (a * ss).min(w * 0.49).min(h * 0.49);
            let mut sb = arena.begin_subpath(SubpathFlags::even_odd_norm());
            sb.rect_loop(0.0, 0.0, w, h, true);
            if w > 2.0 * t && h > 2.0 * t {
                sb.rect_loop(t, t, w - 2.0 * t, h - 2.0 * t, false);
            }
            sb.finish();
        }
        "halfFrame" => {
            let a1 = (adj_pinned(env, "adj1", 33_333, 0, 100_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 33_333, 0, 100_000) as f64) / 100_000.0;
            let ty = (a1 * ss).min(h * 0.9);
            let tx = (a2 * ss).min(w * 0.9);
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0)
                .line_to(w, 0.0)
                .line_to(w - tx, ty)
                .line_to(tx, ty)
                .line_to(tx, h - ty)
                .line_to(0.0, h)
                .close();
            sb.finish();
        }
        "corner" => {
            let a1 = (adj_pinned(env, "adj1", 50_000, 0, 100_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 50_000, 0, 100_000) as f64) / 100_000.0;
            let ty = (a1 * h).clamp(1.0, h);
            let tx = (a2 * w).clamp(1.0, w);
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0)
                .line_to(tx, 0.0)
                .line_to(tx, h - ty)
                .line_to(w, h - ty)
                .line_to(w, h)
                .line_to(0.0, h)
                .close();
            sb.finish();
        }
        "diagStripe" => {
            let a = (adj_pinned(env, "adj", 50_000, 0, 100_000) as f64) / 100_000.0;
            let y1 = h * a;
            let x1 = w * a;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, y1)
                .line_to(x1, 0.0)
                .line_to(w, 0.0)
                .line_to(0.0, h)
                .close();
            sb.finish();
        }
        "cornerTabs" => {
            let d = ss * 0.28;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0).line_to(d, 0.0).line_to(0.0, d).close();
            sb.move_to(w - d, 0.0).line_to(w, 0.0).line_to(w, d).close();
            sb.move_to(w, h - d).line_to(w, h).line_to(w - d, h).close();
            sb.move_to(0.0, h - d).line_to(d, h).line_to(0.0, h).close();
            sb.finish();
        }
        "squareTabs" => {
            let d = ss * 0.22;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.rect_loop(0.0, 0.0, d, d, true);
            sb.rect_loop(w - d, 0.0, d, d, true);
            sb.rect_loop(w - d, h - d, d, d, true);
            sb.rect_loop(0.0, h - d, d, d, true);
            sb.finish();
        }
        "plaqueTabs" => {
            let d = ss * 0.25;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0)
                .line_to(d, 0.0)
                .dml_arc_to(d, d, 0.0, 90.0)
                .close();
            sb.move_to(w - d, 0.0)
                .line_to(w, 0.0)
                .line_to(w, d)
                .dml_arc_to(d, d, 90.0, 90.0)
                .close();
            sb.move_to(w, h - d)
                .line_to(w, h)
                .line_to(w - d, h)
                .dml_arc_to(d, d, 180.0, 90.0)
                .close();
            sb.move_to(d, h)
                .line_to(0.0, h)
                .line_to(0.0, h - d)
                .dml_arc_to(d, d, 270.0, 90.0)
                .close();
            sb.finish();
        }
        "triangle" => {
            let a = (adj_pinned(env, "adj", 50_000, 0, 100_000) as f64) / 100_000.0;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(w * a, 0.0).line_to(w, h).line_to(0.0, h).close();
            sb.finish();
        }
        "rtTriangle" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0).line_to(w, h).line_to(0.0, h).close();
            sb.finish();
        }
        "diamond" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(w * 0.5, 0.0)
                .line_to(w, h * 0.5)
                .line_to(w * 0.5, h)
                .line_to(0.0, h * 0.5)
                .close();
            sb.finish();
        }
        "parallelogram" => {
            let a = (adj_pinned(env, "adj", 25_000, 0, 100_000) as f64) / 100_000.0;
            let dx = (ss * a).min(w);
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(dx, 0.0)
                .line_to(w, 0.0)
                .line_to(w - dx, h)
                .line_to(0.0, h)
                .close();
            sb.finish();
        }
        "trapezoid" => {
            let a = (adj_pinned(env, "adj", 25_000, 0, 50_000) as f64) / 100_000.0;
            let dx = (ss * a).min(w * 0.5);
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(dx, 0.0)
                .line_to(w - dx, 0.0)
                .line_to(w, h)
                .line_to(0.0, h)
                .close();
            sb.finish();
        }
        "nonIsoscelesTrapezoid" => {
            let a1 = (adj_pinned(env, "adj1", 25_000, 0, 50_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 25_000, 0, 50_000) as f64) / 100_000.0;
            let dx1 = (ss * a1).min(w * 0.49);
            let dx2 = (ss * a2).min(w * 0.49);
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(dx1, 0.0)
                .line_to(w - dx2, 0.0)
                .line_to(w, h)
                .line_to(0.0, h)
                .close();
            sb.finish();
        }
        "pentagon" => emit_regular_ngon(arena, w, h, 5, -90.0),
        "hexagon" => {
            let a = (adj_pinned(env, "adj", 25_000, 0, 50_000) as f64) / 100_000.0;
            let dx = (ss * a).min(w * 0.5);
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(dx, 0.0)
                .line_to(w - dx, 0.0)
                .line_to(w, h * 0.5)
                .line_to(w - dx, h)
                .line_to(dx, h)
                .line_to(0.0, h * 0.5)
                .close();
            sb.finish();
        }
        "heptagon" => emit_regular_ngon(arena, w, h, 7, -90.0),
        "octagon" => {
            let a = (adj_pinned(env, "adj", 29_289, 0, 50_000) as f64) / 100_000.0;
            let d = (ss * a).min(w * 0.5).min(h * 0.5);
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(d, 0.0)
                .line_to(w - d, 0.0)
                .line_to(w, d)
                .line_to(w, h - d)
                .line_to(w - d, h)
                .line_to(d, h)
                .line_to(0.0, h - d)
                .line_to(0.0, d)
                .close();
            sb.finish();
        }
        "decagon" => emit_regular_ngon(arena, w, h, 10, -90.0),
        "dodecagon" => emit_regular_ngon(arena, w, h, 12, -75.0),
        "star4" => {
            let a = (adj_pinned(env, "adj", 12_500, 0, 50_000) as f64) / 50_000.0;
            emit_star(arena, w, h, 4, a);
        }
        "star5" => {
            let a = (adj_pinned(env, "adj", 19_098, 0, 50_000) as f64) / 50_000.0;
            emit_star(arena, w, h, 5, a);
        }
        "star6" => {
            let a = (adj_pinned(env, "adj", 28_868, 0, 50_000) as f64) / 50_000.0;
            emit_star(arena, w, h, 6, a);
        }
        "star7" => {
            let a = (adj_pinned(env, "adj", 34_601, 0, 50_000) as f64) / 50_000.0;
            emit_star(arena, w, h, 7, a);
        }
        "star8" => {
            let a = (adj_pinned(env, "adj", 37_500, 0, 50_000) as f64) / 50_000.0;
            emit_star(arena, w, h, 8, a);
        }
        "star10" => {
            let a = (adj_pinned(env, "adj", 42_533, 0, 50_000) as f64) / 50_000.0;
            emit_star(arena, w, h, 10, a);
        }
        "star12" => {
            let a = (adj_pinned(env, "adj", 37_500, 0, 50_000) as f64) / 50_000.0;
            emit_star(arena, w, h, 12, a);
        }
        "star16" => {
            let a = (adj_pinned(env, "adj", 37_500, 0, 50_000) as f64) / 50_000.0;
            emit_star(arena, w, h, 16, a);
        }
        "star24" => {
            let a = (adj_pinned(env, "adj", 37_500, 0, 50_000) as f64) / 50_000.0;
            emit_star(arena, w, h, 24, a);
        }
        "star32" => {
            let a = (adj_pinned(env, "adj", 37_500, 0, 50_000) as f64) / 50_000.0;
            emit_star(arena, w, h, 32, a);
        }
        "irregularSeal1" => {
            let pts: [(f64, f64); 24] = [
                (0.50, 0.21),
                (0.63, 0.04),
                (0.62, 0.26),
                (0.78, 0.14),
                (0.72, 0.30),
                (0.95, 0.28),
                (0.76, 0.42),
                (0.98, 0.51),
                (0.75, 0.57),
                (0.92, 0.76),
                (0.70, 0.67),
                (0.74, 0.92),
                (0.57, 0.72),
                (0.48, 1.00),
                (0.43, 0.74),
                (0.27, 0.90),
                (0.32, 0.68),
                (0.06, 0.74),
                (0.26, 0.56),
                (0.02, 0.44),
                (0.27, 0.40),
                (0.10, 0.17),
                (0.37, 0.29),
                (0.39, 0.02),
            ];
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            for (i, &(px, py)) in pts.iter().enumerate() {
                if i == 0 {
                    sb.move_to(px * w, py * h);
                } else {
                    sb.line_to(px * w, py * h);
                }
            }
            sb.close();
            sb.finish();
        }
        "irregularSeal2" => {
            let pts: [(f64, f64); 28] = [
                (0.53, 0.18),
                (0.64, 0.00),
                (0.66, 0.22),
                (0.83, 0.08),
                (0.77, 0.27),
                (1.00, 0.24),
                (0.81, 0.39),
                (0.99, 0.47),
                (0.80, 0.55),
                (0.97, 0.71),
                (0.75, 0.66),
                (0.82, 0.89),
                (0.64, 0.73),
                (0.60, 0.98),
                (0.50, 0.76),
                (0.37, 1.00),
                (0.36, 0.74),
                (0.17, 0.91),
                (0.26, 0.67),
                (0.03, 0.73),
                (0.21, 0.55),
                (0.00, 0.46),
                (0.21, 0.39),
                (0.05, 0.21),
                (0.28, 0.29),
                (0.22, 0.06),
                (0.41, 0.23),
                (0.44, 0.03),
            ];
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            for (i, &(px, py)) in pts.iter().enumerate() {
                if i == 0 {
                    sb.move_to(px * w, py * h);
                } else {
                    sb.line_to(px * w, py * h);
                }
            }
            sb.close();
            sb.finish();
        }
        "plus" => {
            let a = (adj_pinned(env, "adj", 25_000, 0, 50_000) as f64) / 100_000.0;
            let d = (ss * a).min(w * 0.5).min(h * 0.5);
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(d, 0.0)
                .line_to(w - d, 0.0)
                .line_to(w - d, d)
                .line_to(w, d)
                .line_to(w, h - d)
                .line_to(w - d, h - d)
                .line_to(w - d, h)
                .line_to(d, h)
                .line_to(d, h - d)
                .line_to(0.0, h - d)
                .line_to(0.0, d)
                .line_to(d, d)
                .close();
            sb.finish();
        }
        "mathPlus" => {
            let a = (adj_pinned(env, "adj1", 23_520, 0, 50_000) as f64) / 100_000.0;
            let arm = ss * 0.36;
            let t = (ss * a * 0.5).max(1.0);
            let cx = w * 0.5;
            let cy = h * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(cx - t, cy - arm)
                .line_to(cx + t, cy - arm)
                .line_to(cx + t, cy - t)
                .line_to(cx + arm, cy - t)
                .line_to(cx + arm, cy + t)
                .line_to(cx + t, cy + t)
                .line_to(cx + t, cy + arm)
                .line_to(cx - t, cy + arm)
                .line_to(cx - t, cy + t)
                .line_to(cx - arm, cy + t)
                .line_to(cx - arm, cy - t)
                .line_to(cx - t, cy - t)
                .close();
            sb.finish();
        }
        "mathMinus" => {
            let a = (adj_pinned(env, "adj1", 23_520, 0, 100_000) as f64) / 100_000.0;
            let hh = (h * a * 0.5).max(1.0);
            let pad = w * 0.14;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.rect_loop(pad, h * 0.5 - hh, w - 2.0 * pad, 2.0 * hh, true);
            sb.finish();
        }
        "mathEqual" => {
            let a1 = (adj_pinned(env, "adj1", 23_520, 0, 40_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 11_760, 0, 40_000) as f64) / 100_000.0;
            let bar_h = (h * a1).max(1.0);
            let gap = h * a2 * 0.5;
            let pad = w * 0.14;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.rect_loop(pad, h * 0.5 - gap - bar_h, w - 2.0 * pad, bar_h, true);
            sb.rect_loop(pad, h * 0.5 + gap, w - 2.0 * pad, bar_h, true);
            sb.finish();
        }
        "mathDivide" => {
            let bar_h = (h * 0.18).max(1.0);
            let r = ss * 0.11;
            let pad = w * 0.14;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.rect_loop(pad, h * 0.5 - bar_h * 0.5, w - 2.0 * pad, bar_h, true);
            sb.ellipse_loop(w * 0.5, h * 0.20, r, r, true);
            sb.ellipse_loop(w * 0.5, h * 0.80, r, r, true);
            sb.finish();
        }
        "mathMultiply" => {
            let cx = w * 0.5;
            let cy = h * 0.5;
            let arm = ss * 0.34;
            let t = ss * 0.11;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(cx, cy - t * 1.414)
                .line_to(cx + arm - t, cy - arm)
                .line_to(cx + arm, cy - arm + t)
                .line_to(cx + t * 1.414, cy)
                .line_to(cx + arm, cy + arm - t)
                .line_to(cx + arm - t, cy + arm)
                .line_to(cx, cy + t * 1.414)
                .line_to(cx - arm + t, cy + arm)
                .line_to(cx - arm, cy + arm - t)
                .line_to(cx - t * 1.414, cy)
                .line_to(cx - arm, cy - arm + t)
                .line_to(cx - arm + t, cy - arm)
                .close();
            sb.finish();
        }
        "mathNotEqual" => {
            let bar_h = (h * 0.16).max(1.0);
            let pad = w * 0.14;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.rect_loop(pad, h * 0.30, w - 2.0 * pad, bar_h, true);
            sb.rect_loop(pad, h * 0.54, w - 2.0 * pad, bar_h, true);
            sb.move_to(w * 0.62, h * 0.10)
                .line_to(w * 0.74, h * 0.15)
                .line_to(w * 0.38, h * 0.90)
                .line_to(w * 0.26, h * 0.85)
                .close();
            sb.finish();
        }
        "chartPlus" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.rect_loop(0.0, 0.0, w, h, true);
            sb.finish();
            let mut cross = arena.begin_subpath(SubpathFlags::stroke_only());
            cross
                .move_to(w * 0.5, 0.0)
                .line_to(w * 0.5, h)
                .move_to(0.0, h * 0.5)
                .line_to(w, h * 0.5);
            cross.finish();
        }
        "chartX" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.rect_loop(0.0, 0.0, w, h, true);
            sb.finish();
            let mut diag = arena.begin_subpath(SubpathFlags::stroke_only());
            diag.move_to(0.0, 0.0)
                .line_to(w, h)
                .move_to(w, 0.0)
                .line_to(0.0, h);
            diag.finish();
        }
        "chartStar" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.rect_loop(0.0, 0.0, w, h, true);
            sb.finish();
            let mut lines = arena.begin_subpath(SubpathFlags::stroke_only());
            lines
                .move_to(w * 0.5, 0.0)
                .line_to(w * 0.5, h)
                .move_to(0.0, h * 0.5)
                .line_to(w, h * 0.5)
                .move_to(0.0, 0.0)
                .line_to(w, h)
                .move_to(w, 0.0)
                .line_to(0.0, h);
            lines.finish();
        }
        "bevel" => {
            let a = (adj_pinned(env, "adj", 12_500, 0, 50_000) as f64) / 100_000.0;
            let b = (ss * a).min(w * 0.49).min(h * 0.49);
            let mut center = arena.begin_subpath(SubpathFlags::norm());
            center.rect_loop(b, b, w - 2.0 * b, h - 2.0 * b, true);
            center.finish();

            let mut top = arena.begin_subpath(SubpathFlags::new(SubpathShade::Lighten, true));
            top.move_to(0.0, 0.0)
                .line_to(w, 0.0)
                .line_to(w - b, b)
                .line_to(b, b)
                .close();
            top.finish();

            let mut left = arena.begin_subpath(SubpathFlags::new(SubpathShade::LightenLess, true));
            left.move_to(0.0, 0.0)
                .line_to(b, b)
                .line_to(b, h - b)
                .line_to(0.0, h)
                .close();
            left.finish();

            let mut right = arena.begin_subpath(SubpathFlags::new(SubpathShade::DarkenLess, true));
            right
                .move_to(w, 0.0)
                .line_to(w, h)
                .line_to(w - b, h - b)
                .line_to(w - b, b)
                .close();
            right.finish();

            let mut bottom = arena.begin_subpath(SubpathFlags::new(SubpathShade::Darken, true));
            bottom
                .move_to(0.0, h)
                .line_to(b, h - b)
                .line_to(w - b, h - b)
                .line_to(w, h)
                .close();
            bottom.finish();
        }
        _ => return false,
    }
    true
}
