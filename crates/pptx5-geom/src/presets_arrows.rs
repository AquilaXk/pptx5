//! ECMA-376 Block Arrows, Curved/Circular Arrows, and Arrow Callout Presets.

use crate::arena::{PathArena, SubpathFlags, SubpathShade};
use crate::GuideTable;

#[inline]
fn adj_pinned(env: &GuideTable, key: &str, default_val: i64, lo: i64, hi: i64) -> i64 {
    env.resolve(key).unwrap_or(default_val).max(lo).min(hi)
}

pub fn try_compile_arrow_family(
    name: &str,
    env: &GuideTable,
    w: f64,
    h: f64,
    arena: &mut PathArena,
) -> bool {
    let ss = w.min(h);
    match name {
        "rightArrow" => {
            let a1 = (adj_pinned(env, "adj1", 50_000, 0, 100_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 50_000, 0, 100_000) as f64) / 100_000.0;
            let head = (ss * a2).min(w);
            let sh = (h * 0.5) * a1;
            let xn = (w - head).max(0.0);
            let yt = h * 0.5 - sh;
            let yb = h * 0.5 + sh;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, yt)
                .line_to(xn, yt)
                .line_to(xn, 0.0)
                .line_to(w, h * 0.5)
                .line_to(xn, h)
                .line_to(xn, yb)
                .line_to(0.0, yb)
                .close();
            sb.finish();
        }
        "leftArrow" => {
            let a1 = (adj_pinned(env, "adj1", 50_000, 0, 100_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 50_000, 0, 100_000) as f64) / 100_000.0;
            let head = (ss * a2).min(w);
            let sh = (h * 0.5) * a1;
            let yt = h * 0.5 - sh;
            let yb = h * 0.5 + sh;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, h * 0.5)
                .line_to(head, 0.0)
                .line_to(head, yt)
                .line_to(w, yt)
                .line_to(w, yb)
                .line_to(head, yb)
                .line_to(head, h)
                .close();
            sb.finish();
        }
        "upArrow" => {
            let a1 = (adj_pinned(env, "adj1", 50_000, 0, 100_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 50_000, 0, 100_000) as f64) / 100_000.0;
            let head = (ss * a2).min(h);
            let sw = (w * 0.5) * a1;
            let xl = w * 0.5 - sw;
            let xr = w * 0.5 + sw;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(w * 0.5, 0.0)
                .line_to(w, head)
                .line_to(xr, head)
                .line_to(xr, h)
                .line_to(xl, h)
                .line_to(xl, head)
                .line_to(0.0, head)
                .close();
            sb.finish();
        }
        "downArrow" => {
            let a1 = (adj_pinned(env, "adj1", 50_000, 0, 100_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 50_000, 0, 100_000) as f64) / 100_000.0;
            let head = (ss * a2).min(h);
            let sw = (w * 0.5) * a1;
            let xl = w * 0.5 - sw;
            let xr = w * 0.5 + sw;
            let yn = (h - head).max(0.0);
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(xl, 0.0)
                .line_to(xr, 0.0)
                .line_to(xr, yn)
                .line_to(w, yn)
                .line_to(w * 0.5, h)
                .line_to(0.0, yn)
                .line_to(xl, yn)
                .close();
            sb.finish();
        }
        "leftRightArrow" => {
            let a1 = (adj_pinned(env, "adj1", 50_000, 0, 100_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 50_000, 0, 100_000) as f64) / 100_000.0;
            let head = (ss * a2).min(w * 0.5);
            let sh = (h * 0.5) * a1;
            let yt = h * 0.5 - sh;
            let yb = h * 0.5 + sh;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, h * 0.5)
                .line_to(head, 0.0)
                .line_to(head, yt)
                .line_to(w - head, yt)
                .line_to(w - head, 0.0)
                .line_to(w, h * 0.5)
                .line_to(w - head, h)
                .line_to(w - head, yb)
                .line_to(head, yb)
                .line_to(head, h)
                .close();
            sb.finish();
        }
        "upDownArrow" => {
            let a1 = (adj_pinned(env, "adj1", 50_000, 0, 100_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 50_000, 0, 100_000) as f64) / 100_000.0;
            let head = (ss * a2).min(h * 0.5);
            let sw = (w * 0.5) * a1;
            let xl = w * 0.5 - sw;
            let xr = w * 0.5 + sw;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(w * 0.5, 0.0)
                .line_to(w, head)
                .line_to(xr, head)
                .line_to(xr, h - head)
                .line_to(w, h - head)
                .line_to(w * 0.5, h)
                .line_to(0.0, h - head)
                .line_to(xl, h - head)
                .line_to(xl, head)
                .line_to(0.0, head)
                .close();
            sb.finish();
        }
        "quadArrow" => {
            let head = ss * 0.22;
            let sh = ss * 0.11;
            let hw = ss * 0.22;
            let cx = w * 0.5;
            let cy = h * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(cx, 0.0)
                .line_to(cx + hw, head)
                .line_to(cx + sh, head)
                .line_to(cx + sh, cy - sh)
                .line_to(w - head, cy - sh)
                .line_to(w - head, cy - hw)
                .line_to(w, cy)
                .line_to(w - head, cy + hw)
                .line_to(w - head, cy + sh)
                .line_to(cx + sh, cy + sh)
                .line_to(cx + sh, h - head)
                .line_to(cx + hw, h - head)
                .line_to(cx, h)
                .line_to(cx - hw, h - head)
                .line_to(cx - sh, h - head)
                .line_to(cx - sh, cy + sh)
                .line_to(head, cy + sh)
                .line_to(head, cy + hw)
                .line_to(0.0, cy)
                .line_to(head, cy - hw)
                .line_to(head, cy - sh)
                .line_to(cx - sh, cy - sh)
                .line_to(cx - sh, head)
                .line_to(cx - hw, head)
                .close();
            sb.finish();
        }
        "leftRightUpArrow" => {
            let head = ss * 0.24;
            let sh = ss * 0.12;
            let hw = ss * 0.24;
            let cx = w * 0.5;
            let yb = h - (hw - sh).max(0.0);
            let yt = yb - 2.0 * sh;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(cx, 0.0)
                .line_to(cx + hw, head)
                .line_to(cx + sh, head)
                .line_to(cx + sh, yt)
                .line_to(w - head, yt)
                .line_to(w - head, yt - (hw - sh))
                .line_to(w, yt + sh)
                .line_to(w - head, yb + (hw - sh))
                .line_to(w - head, yb)
                .line_to(head, yb)
                .line_to(head, yb + (hw - sh))
                .line_to(0.0, yt + sh)
                .line_to(head, yt - (hw - sh))
                .line_to(head, yt)
                .line_to(cx - sh, yt)
                .line_to(cx - sh, head)
                .line_to(cx - hw, head)
                .close();
            sb.finish();
        }
        "leftUpArrow" => {
            let head = ss * 0.28;
            let sh = ss * 0.14;
            let hw = ss * 0.28;
            let xr = w - (hw - sh);
            let xl = xr - 2.0 * sh;
            let yb = h - (hw - sh);
            let yt = yb - 2.0 * sh;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(xl + sh, 0.0)
                .line_to(w, head)
                .line_to(xr, head)
                .line_to(xr, yb)
                .line_to(head, yb)
                .line_to(head, h)
                .line_to(0.0, yt + sh)
                .line_to(head, yt - (hw - sh))
                .line_to(head, yt)
                .line_to(xl, yt)
                .line_to(xl, head)
                .line_to(xl - (hw - sh), head)
                .close();
            sb.finish();
        }
        "bentUpArrow" => {
            let head = ss * 0.28;
            let sh = ss * 0.22;
            let xr = w - head * 0.45;
            let xl = (xr - sh).max(0.0);
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to((xl + xr) * 0.5, 0.0)
                .line_to(w, head)
                .line_to(xr, head)
                .line_to(xr, h)
                .line_to(0.0, h)
                .line_to(0.0, h - sh)
                .line_to(xl, h - sh)
                .line_to(xl, head)
                .line_to(xl - head * 0.45, head)
                .close();
            sb.finish();
        }
        "bentArrow" => {
            let sh = ss * 0.22;
            let head = ss * 0.28;
            let r_out = ss * 0.35;
            let r_in = (r_out - sh).max(1.0);
            let yt = head * 0.4;
            let yb = yt + sh;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, h)
                .line_to(0.0, yt + r_out)
                .dml_arc_to(r_out, r_out, 180.0, 90.0)
                .line_to(w - head, yt)
                .line_to(w - head, 0.0)
                .line_to(w, yt + sh * 0.5)
                .line_to(w - head, yt + sh + yt)
                .line_to(w - head, yb)
                .line_to(sh + r_in, yb)
                .dml_arc_to(r_in, r_in, 270.0, -90.0)
                .line_to(sh, h)
                .close();
            sb.finish();
        }
        "uturnArrow" => {
            let sh = w * 0.22;
            let head = w * 0.38;
            let ro = w * 0.36;
            let ri = (ro - sh).max(2.0);
            let h_neck = h * 0.58;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, h)
                .line_to(0.0, ro)
                .dml_arc_to(ro, ro, 180.0, 180.0)
                .line_to(2.0 * ro, h_neck)
                .line_to(w, h_neck)
                .line_to(2.0 * ro - sh * 0.5, h_neck + head * 0.7)
                .line_to(2.0 * ro - sh - (w - 2.0 * ro), h_neck)
                .line_to(2.0 * ro - sh, h_neck)
                .line_to(2.0 * ro - sh, ro)
                .dml_arc_to(ri, ri, 0.0, -180.0)
                .line_to(sh, h)
                .close();
            sb.finish();
        }
        "chevron" => {
            let a = (adj_pinned(env, "adj", 50_000, 0, 100_000) as f64) / 100_000.0;
            let d = (ss * a).min(w * 0.75);
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0)
                .line_to(w - d, 0.0)
                .line_to(w, h * 0.5)
                .line_to(w - d, h)
                .line_to(0.0, h)
                .line_to(d, h * 0.5)
                .close();
            sb.finish();
        }
        "homePlate" => {
            let a = (adj_pinned(env, "adj", 50_000, 0, 100_000) as f64) / 100_000.0;
            let d = (ss * a).min(w);
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0)
                .line_to(w - d, 0.0)
                .line_to(w, h * 0.5)
                .line_to(w - d, h)
                .line_to(0.0, h)
                .close();
            sb.finish();
        }
        "notchedRightArrow" => {
            let a1 = (adj_pinned(env, "adj1", 50_000, 0, 100_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 50_000, 0, 100_000) as f64) / 100_000.0;
            let head = (ss * a2).min(w * 0.7);
            let sh = (h * 0.5) * a1;
            let notch = head * 0.5;
            let yt = h * 0.5 - sh;
            let yb = h * 0.5 + sh;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, yt)
                .line_to(w - head, yt)
                .line_to(w - head, 0.0)
                .line_to(w, h * 0.5)
                .line_to(w - head, h)
                .line_to(w - head, yb)
                .line_to(0.0, yb)
                .line_to(notch, h * 0.5)
                .close();
            sb.finish();
        }
        "stripedRightArrow" => {
            let a1 = (adj_pinned(env, "adj1", 50_000, 0, 100_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 50_000, 0, 100_000) as f64) / 100_000.0;
            let head = (ss * a2).min(w * 0.65);
            let sh = (h * 0.5) * a1;
            let yt = h * 0.5 - sh;
            let yb = h * 0.5 + sh;
            let s1 = w * 0.04;
            let g1 = w * 0.03;
            let s2 = w * 0.08;
            let x_body = s1 + g1 + s2 + g1;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.rect_loop(0.0, yt, s1, yb - yt, true);
            sb.rect_loop(s1 + g1, yt, s2, yb - yt, true);
            sb.move_to(x_body, yt)
                .line_to(w - head, yt)
                .line_to(w - head, 0.0)
                .line_to(w, h * 0.5)
                .line_to(w - head, h)
                .line_to(w - head, yb)
                .line_to(x_body, yb)
                .close();
            sb.finish();
        }
        "curvedRightArrow" | "curvedLeftArrow" | "curvedUpArrow" | "curvedDownArrow" => {
            compile_curved_ribbon_arrow(name, w, h, arena);
        }
        "circularArrow" | "leftCircularArrow" | "leftRightCircularArrow" => {
            let ro = ss * 0.46;
            let ri = ss * 0.28;
            let cx = w * 0.5;
            let cy = h * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            let (st, sw) = if name == "leftCircularArrow" {
                (350.0, -240.0)
            } else {
                (190.0, 240.0)
            };
            let st_r = st * std::f64::consts::PI / 180.0;
            let end_a = st + sw;
            let end_r = end_a * std::f64::consts::PI / 180.0;
            sb.move_to(cx + ro * st_r.cos(), cy + ro * st_r.sin())
                .dml_arc_to(ro, ro, st, sw);
            let tip_a =
                (end_a + if sw > 0.0 { 28.0 } else { -28.0 }) * std::f64::consts::PI / 180.0;
            let r_mid = (ro + ri) * 0.5;
            let r_fl_o = ro + (ro - ri) * 0.45;
            let r_fl_i = (ri - (ro - ri) * 0.45).max(1.0);
            sb.line_to(cx + r_fl_o * end_r.cos(), cy + r_fl_o * end_r.sin())
                .line_to(cx + r_mid * tip_a.cos(), cy + r_mid * tip_a.sin())
                .line_to(cx + r_fl_i * end_r.cos(), cy + r_fl_i * end_r.sin())
                .line_to(cx + ri * end_r.cos(), cy + ri * end_r.sin())
                .dml_arc_to(ri, ri, end_a, -sw)
                .close();
            sb.finish();
        }
        "swooshArrow" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, h)
                .quad_to(w * 0.12, h * 0.22, w * 0.72, h * 0.20)
                .line_to(w * 0.72, 0.0)
                .line_to(w, h * 0.34)
                .line_to(w * 0.72, h * 0.68)
                .line_to(w * 0.72, h * 0.48)
                .quad_to(w * 0.24, h * 0.48, 0.0, h)
                .close();
            sb.finish();
        }
        "rightArrowCallout" => {
            let bx = w * 0.62;
            let sh = h * 0.14;
            let head = w * 0.20;
            let cy = h * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0)
                .line_to(bx, 0.0)
                .line_to(bx, cy - sh)
                .line_to(w - head, cy - sh)
                .line_to(w - head, cy - sh * 2.0)
                .line_to(w, cy)
                .line_to(w - head, cy + sh * 2.0)
                .line_to(w - head, cy + sh)
                .line_to(bx, cy + sh)
                .line_to(bx, h)
                .line_to(0.0, h)
                .close();
            sb.finish();
        }
        "leftArrowCallout" => {
            let bx = w * 0.38;
            let sh = h * 0.14;
            let head = w * 0.20;
            let cy = h * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(bx, 0.0)
                .line_to(w, 0.0)
                .line_to(w, h)
                .line_to(bx, h)
                .line_to(bx, cy + sh)
                .line_to(head, cy + sh)
                .line_to(head, cy + sh * 2.0)
                .line_to(0.0, cy)
                .line_to(head, cy - sh * 2.0)
                .line_to(head, cy - sh)
                .line_to(bx, cy - sh)
                .close();
            sb.finish();
        }
        "upArrowCallout" => {
            let by = h * 0.38;
            let sw = w * 0.12;
            let head = h * 0.20;
            let cx = w * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, by)
                .line_to(cx - sw, by)
                .line_to(cx - sw, head)
                .line_to(cx - sw * 2.0, head)
                .line_to(cx, 0.0)
                .line_to(cx + sw * 2.0, head)
                .line_to(cx + sw, head)
                .line_to(cx + sw, by)
                .line_to(w, by)
                .line_to(w, h)
                .line_to(0.0, h)
                .close();
            sb.finish();
        }
        "downArrowCallout" => {
            let by = h * 0.62;
            let sw = w * 0.12;
            let head = h * 0.20;
            let cx = w * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0)
                .line_to(w, 0.0)
                .line_to(w, by)
                .line_to(cx + sw, by)
                .line_to(cx + sw, h - head)
                .line_to(cx + sw * 2.0, h - head)
                .line_to(cx, h)
                .line_to(cx - sw * 2.0, h - head)
                .line_to(cx - sw, h - head)
                .line_to(cx - sw, by)
                .line_to(0.0, by)
                .close();
            sb.finish();
        }
        "leftRightArrowCallout" => {
            let xl = w * 0.26;
            let xr = w * 0.74;
            let head = w * 0.14;
            let sh = h * 0.12;
            let cy = h * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(xl, 0.0)
                .line_to(xr, 0.0)
                .line_to(xr, cy - sh)
                .line_to(w - head, cy - sh)
                .line_to(w - head, cy - sh * 2.0)
                .line_to(w, cy)
                .line_to(w - head, cy + sh * 2.0)
                .line_to(w - head, cy + sh)
                .line_to(xr, cy + sh)
                .line_to(xr, h)
                .line_to(xl, h)
                .line_to(xl, cy + sh)
                .line_to(head, cy + sh)
                .line_to(head, cy + sh * 2.0)
                .line_to(0.0, cy)
                .line_to(head, cy - sh * 2.0)
                .line_to(head, cy - sh)
                .line_to(xl, cy - sh)
                .close();
            sb.finish();
        }
        "upDownArrowCallout" => {
            let yt = h * 0.26;
            let yb = h * 0.74;
            let head = h * 0.14;
            let sw = w * 0.12;
            let cx = w * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, yt)
                .line_to(cx - sw, yt)
                .line_to(cx - sw, head)
                .line_to(cx - sw * 2.0, head)
                .line_to(cx, 0.0)
                .line_to(cx + sw * 2.0, head)
                .line_to(cx + sw, head)
                .line_to(cx + sw, yt)
                .line_to(w, yt)
                .line_to(w, yb)
                .line_to(cx + sw, yb)
                .line_to(cx + sw, h - head)
                .line_to(cx + sw * 2.0, h - head)
                .line_to(cx, h)
                .line_to(cx - sw * 2.0, h - head)
                .line_to(cx - sw, h - head)
                .line_to(cx - sw, yb)
                .line_to(0.0, yb)
                .close();
            sb.finish();
        }
        "quadArrowCallout" => {
            let xl = w * 0.26;
            let xr = w * 0.74;
            let yt = h * 0.26;
            let yb = h * 0.74;
            let hx = w * 0.13;
            let hy = h * 0.13;
            let sx = w * 0.07;
            let sy = h * 0.07;
            let cx = w * 0.5;
            let cy = h * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(xl, yt)
                .line_to(cx - sx, yt)
                .line_to(cx - sx, hy)
                .line_to(cx - sx * 2.0, hy)
                .line_to(cx, 0.0)
                .line_to(cx + sx * 2.0, hy)
                .line_to(cx + sx, hy)
                .line_to(cx + sx, yt)
                .line_to(xr, yt)
                .line_to(xr, cy - sy)
                .line_to(w - hx, cy - sy)
                .line_to(w - hx, cy - sy * 2.0)
                .line_to(w, cy)
                .line_to(w - hx, cy + sy * 2.0)
                .line_to(w - hx, cy + sy)
                .line_to(xr, cy + sy)
                .line_to(xr, yb)
                .line_to(cx + sx, yb)
                .line_to(cx + sx, h - hy)
                .line_to(cx + sx * 2.0, h - hy)
                .line_to(cx, h)
                .line_to(cx - sx * 2.0, h - hy)
                .line_to(cx - sx, h - hy)
                .line_to(cx - sx, yb)
                .line_to(xl, yb)
                .line_to(xl, cy + sy)
                .line_to(hx, cy + sy)
                .line_to(hx, cy + sy * 2.0)
                .line_to(0.0, cy)
                .line_to(hx, cy - sy * 2.0)
                .line_to(hx, cy - sy)
                .line_to(xl, cy - sy)
                .close();
            sb.finish();
        }
        _ => return false,
    }
    true
}

fn compile_curved_ribbon_arrow(name: &str, w: f64, h: f64, arena: &mut PathArena) {
    match name {
        "curvedRightArrow" => {
            let mut back = arena.begin_subpath(SubpathFlags::new(SubpathShade::DarkenLess, true));
            back.move_to(w, 0.0)
                .quad_to(0.0, 0.0, 0.0, h * 0.36)
                .line_to(0.0, h * 0.58)
                .quad_to(0.0, h * 0.22, w, h * 0.22)
                .close();
            back.finish();

            let mut front = arena.begin_subpath(SubpathFlags::norm());
            front
                .move_to(0.0, h * 0.36)
                .quad_to(0.0, h * 0.68, w * 0.72, h * 0.68)
                .line_to(w * 0.72, h * 0.54)
                .line_to(w, h * 0.77)
                .line_to(w * 0.72, h)
                .line_to(w * 0.72, h * 0.88)
                .quad_to(0.0, h * 0.88, 0.0, h * 0.58)
                .close();
            front.finish();
        }
        "curvedLeftArrow" => {
            let mut back = arena.begin_subpath(SubpathFlags::new(SubpathShade::DarkenLess, true));
            back.move_to(0.0, 0.0)
                .quad_to(w, 0.0, w, h * 0.36)
                .line_to(w, h * 0.58)
                .quad_to(w, h * 0.22, 0.0, h * 0.22)
                .close();
            back.finish();

            let mut front = arena.begin_subpath(SubpathFlags::norm());
            front
                .move_to(w, h * 0.36)
                .quad_to(w, h * 0.68, w * 0.28, h * 0.68)
                .line_to(w * 0.28, h * 0.54)
                .line_to(0.0, h * 0.77)
                .line_to(w * 0.28, h)
                .line_to(w * 0.28, h * 0.88)
                .quad_to(w, h * 0.88, w, h * 0.58)
                .close();
            front.finish();
        }
        "curvedDownArrow" => {
            let mut back = arena.begin_subpath(SubpathFlags::new(SubpathShade::DarkenLess, true));
            back.move_to(0.0, h)
                .quad_to(0.0, 0.0, w * 0.36, 0.0)
                .line_to(w * 0.58, 0.0)
                .quad_to(w * 0.22, 0.0, w * 0.22, h)
                .close();
            back.finish();

            let mut front = arena.begin_subpath(SubpathFlags::norm());
            front
                .move_to(w * 0.36, 0.0)
                .quad_to(w * 0.68, 0.0, w * 0.68, h * 0.72)
                .line_to(w * 0.54, h * 0.72)
                .line_to(w * 0.77, h)
                .line_to(w, h * 0.72)
                .line_to(w * 0.88, h * 0.72)
                .quad_to(w * 0.88, 0.0, w * 0.58, 0.0)
                .close();
            front.finish();
        }
        _ => {
            let mut back = arena.begin_subpath(SubpathFlags::new(SubpathShade::DarkenLess, true));
            back.move_to(0.0, 0.0)
                .quad_to(0.0, h, w * 0.36, h)
                .line_to(w * 0.58, h)
                .quad_to(w * 0.22, h, w * 0.22, 0.0)
                .close();
            back.finish();

            let mut front = arena.begin_subpath(SubpathFlags::norm());
            front
                .move_to(w * 0.36, h)
                .quad_to(w * 0.68, h, w * 0.68, h * 0.28)
                .line_to(w * 0.54, h * 0.28)
                .line_to(w * 0.77, 0.0)
                .line_to(w, h * 0.28)
                .line_to(w * 0.88, h * 0.28)
                .quad_to(w * 0.88, h, w * 0.58, h)
                .close();
            front.finish();
        }
    }
}
