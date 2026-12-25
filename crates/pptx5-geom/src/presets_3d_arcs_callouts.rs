//! ECMA-376 3D/Shaded Shapes, Ribbons, Scrolls, Waves, Arcs, Symbols,
//! Callouts, Action Buttons, and Line/Connector Presets.

use crate::arena::{PathArena, SubpathFlags, SubpathShade};
use crate::GuideTable;
use std::f64::consts::PI;

#[inline]
fn adj_pinned(env: &GuideTable, key: &str, default_val: i64, lo: i64, hi: i64) -> i64 {
    env.resolve(key).unwrap_or(default_val).max(lo).min(hi)
}

pub fn try_compile_special_family(
    name: &str,
    env: &GuideTable,
    w: f64,
    h: f64,
    arena: &mut PathArena,
) -> bool {
    let ss = w.min(h);
    match name {
        "ellipse" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.ellipse_loop(w * 0.5, h * 0.5, w * 0.5, h * 0.5, true);
            sb.finish();
        }
        "donut" => {
            let a = (adj_pinned(env, "adj", 25_000, 0, 50_000) as f64) / 100_000.0;
            let t = (ss * a).min(ss * 0.49);
            let rx_in = (w * 0.5 - t).max(0.5);
            let ry_in = (h * 0.5 - t).max(0.5);
            let mut sb = arena.begin_subpath(SubpathFlags::even_odd_norm());
            sb.ellipse_loop(w * 0.5, h * 0.5, w * 0.5, h * 0.5, true);
            sb.ellipse_loop(w * 0.5, h * 0.5, rx_in, ry_in, false);
            sb.finish();
        }
        "noSmoking" => {
            let a = (adj_pinned(env, "adj", 18_750, 0, 50_000) as f64) / 100_000.0;
            let t = (ss * a).max(2.0);
            let cx = w * 0.5;
            let cy = h * 0.5;
            let rx = w * 0.5;
            let ry = h * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::even_odd_norm());
            sb.ellipse_loop(cx, cy, rx, ry, true);
            let rxi = (rx - t).max(2.0);
            let ryi = (ry - t).max(2.0);
            sb.move_to(cx - rxi * 0.85, cy - ryi * 0.52)
                .dml_arc_to(rxi, ryi, 211.0, 118.0)
                .close();
            sb.move_to(cx + rxi * 0.85, cy + ryi * 0.52)
                .dml_arc_to(rxi, ryi, 31.0, 118.0)
                .close();
            sb.finish();
        }
        "blockArc" => {
            let st = (adj_pinned(env, "adj1", 10_800_000, 0, 21_600_000) as f64) / 60_000.0;
            let end = (adj_pinned(env, "adj2", 0, 0, 21_600_000) as f64) / 60_000.0;
            let th = (adj_pinned(env, "adj3", 25_000, 0, 50_000) as f64) / 100_000.0;
            let mut sw = end - st;
            if sw <= 0.0 {
                sw += 360.0;
            }
            let cx = w * 0.5;
            let cy = h * 0.5;
            let rxo = w * 0.5;
            let ryo = h * 0.5;
            let rxi = (rxo * (1.0 - 2.0 * th)).max(1.0);
            let ryi = (ryo * (1.0 - 2.0 * th)).max(1.0);
            let st_r = st * PI / 180.0;
            let end_r = (st + sw) * PI / 180.0;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(cx + rxo * st_r.cos(), cy + ryo * st_r.sin())
                .dml_arc_to(rxo, ryo, st, sw)
                .line_to(cx + rxi * end_r.cos(), cy + ryi * end_r.sin())
                .dml_arc_to(rxi, ryi, st + sw, -sw)
                .close();
            sb.finish();
        }
        "pie" | "chord" | "arc" => {
            let (def1, def2) = match name {
                "pie" => (0, 16_200_000),
                "chord" => (2_700_000, 16_200_000),
                _ => (16_200_000, 0),
            };
            let st = (adj_pinned(env, "adj1", def1, 0, 21_600_000) as f64) / 60_000.0;
            let end = (adj_pinned(env, "adj2", def2, 0, 21_600_000) as f64) / 60_000.0;
            let mut sw = end - st;
            if sw <= 0.0 {
                sw += 360.0;
            }
            let cx = w * 0.5;
            let cy = h * 0.5;
            let rx = w * 0.5;
            let ry = h * 0.5;
            let st_r = st * PI / 180.0;
            let flags = if name == "arc" {
                SubpathFlags::stroke_only()
            } else {
                SubpathFlags::norm()
            };
            let mut sb = arena.begin_subpath(flags);
            sb.move_to(cx + rx * st_r.cos(), cy + ry * st_r.sin())
                .dml_arc_to(rx, ry, st, sw);
            if name == "pie" {
                sb.line_to(cx, cy).close();
            } else if name == "chord" {
                sb.close();
            }
            sb.finish();
        }
        "pieWedge" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, h)
                .line_to(0.0, 0.0)
                .dml_arc_to(w, h, 270.0, 90.0)
                .close();
            sb.finish();
        }
        "teardrop" => {
            let rx = w * 0.5;
            let ry = h * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(rx, 0.0)
                .line_to(w, 0.0)
                .line_to(w, ry)
                .dml_arc_to(rx, ry, 0.0, 270.0)
                .close();
            sb.finish();
        }
        "cube" => {
            let a = (adj_pinned(env, "adj", 25_000, 0, 100_000) as f64) / 100_000.0;
            let d = (ss * a).min(w * 0.8).min(h * 0.8);
            let mut front = arena.begin_subpath(SubpathFlags::norm());
            front.rect_loop(0.0, d, w - d, h - d, true);
            front.finish();

            let mut top = arena.begin_subpath(SubpathFlags::new(SubpathShade::LightenLess, true));
            top.move_to(0.0, d)
                .line_to(d, 0.0)
                .line_to(w, 0.0)
                .line_to(w - d, d)
                .close();
            top.finish();

            let mut side = arena.begin_subpath(SubpathFlags::new(SubpathShade::DarkenLess, true));
            side.move_to(w - d, d)
                .line_to(w, 0.0)
                .line_to(w, h - d)
                .line_to(w - d, h)
                .close();
            side.finish();
        }
        "can" => {
            let a = (adj_pinned(env, "adj", 25_000, 0, 50_000) as f64) / 100_000.0;
            let ry = (ss * a * 0.5).clamp(1.0, h * 0.45);
            let rx = w * 0.5;
            let mut body = arena.begin_subpath(SubpathFlags::norm());
            body.move_to(0.0, ry)
                .dml_arc_to(rx, ry, 180.0, -180.0)
                .line_to(w, h - ry)
                .dml_arc_to(rx, ry, 0.0, 180.0)
                .close();
            body.finish();

            let mut lid = arena.begin_subpath(SubpathFlags::new(SubpathShade::Lighten, true));
            lid.ellipse_loop(rx, ry, rx, ry, true);
            lid.finish();
        }
        "foldedCorner" => {
            let a = (adj_pinned(env, "adj", 16_667, 0, 50_000) as f64) / 100_000.0;
            let d = (ss * a).min(w * 0.5).min(h * 0.5);
            let mut body = arena.begin_subpath(SubpathFlags::norm());
            body.move_to(0.0, 0.0)
                .line_to(w, 0.0)
                .line_to(w, h - d)
                .line_to(w - d, h)
                .line_to(0.0, h)
                .close();
            body.finish();

            let mut flap = arena.begin_subpath(SubpathFlags::new(SubpathShade::DarkenLess, true));
            flap.move_to(w - d, h)
                .line_to(w - d * 0.80, h - d * 0.80)
                .line_to(w, h - d)
                .close();
            flap.finish();
        }
        "funnel" => {
            let rx = w * 0.5;
            let ry = h * 0.10;
            let nw = w * 0.18;
            let ny = h * 0.62;
            let mut body = arena.begin_subpath(SubpathFlags::norm());
            body.move_to(0.0, ry)
                .line_to(rx - nw * 0.5, ny)
                .line_to(rx - nw * 0.5, h)
                .line_to(rx + nw * 0.5, h)
                .line_to(rx + nw * 0.5, ny)
                .line_to(w, ry)
                .close();
            body.finish();

            let mut rim = arena.begin_subpath(SubpathFlags::new(SubpathShade::LightenLess, true));
            rim.ellipse_loop(rx, ry, rx, ry, true);
            rim.finish();
        }
        "heart" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(w * 0.5, h * 0.24)
                .cubic_to(w * 0.5, h * 0.04, w * 0.96, -h * 0.04, w * 0.98, h * 0.34)
                .cubic_to(w * 1.00, h * 0.62, w * 0.66, h * 0.80, w * 0.5, h)
                .cubic_to(w * 0.34, h * 0.80, 0.0, h * 0.62, w * 0.02, h * 0.34)
                .cubic_to(w * 0.04, -h * 0.04, w * 0.5, h * 0.04, w * 0.5, h * 0.24)
                .close();
            sb.finish();
        }
        "lightningBolt" => {
            let pts = [
                (0.39, 0.0),
                (0.60, 0.28),
                (0.51, 0.32),
                (0.77, 0.58),
                (0.68, 0.62),
                (1.00, 1.00),
                (0.46, 0.71),
                (0.56, 0.66),
                (0.22, 0.43),
                (0.34, 0.37),
                (0.00, 0.16),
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
        "moon" => {
            let a = (adj_pinned(env, "adj", 50_000, 0, 87_500) as f64) / 100_000.0;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(w, 0.0)
                .dml_arc_to(w, h * 0.5, 270.0, -180.0)
                .dml_arc_to(w * (1.0 - a).max(0.08), h * 0.5, 90.0, 180.0)
                .close();
            sb.finish();
        }
        "sun" => {
            let cx = w * 0.5;
            let cy = h * 0.5;
            let rx = w * 0.26;
            let ry = h * 0.26;
            let mut center = arena.begin_subpath(SubpathFlags::norm());
            center.ellipse_loop(cx, cy, rx, ry, true);
            for i in 0..8 {
                let a0 = ((i as f64) * 45.0) * PI / 180.0;
                let am = a0 - 0.16;
                let ap = a0 + 0.16;
                center
                    .move_to(cx + w * 0.50 * a0.cos(), cy + h * 0.50 * a0.sin())
                    .line_to(cx + w * 0.34 * ap.cos(), cy + h * 0.34 * ap.sin())
                    .line_to(cx + w * 0.34 * am.cos(), cy + h * 0.34 * am.sin())
                    .close();
            }
            center.finish();
        }
        "smileyFace" => {
            let mut face = arena.begin_subpath(SubpathFlags::norm());
            face.ellipse_loop(w * 0.5, h * 0.5, w * 0.5, h * 0.5, true);
            face.finish();

            let erx = w * 0.052;
            let ery = h * 0.052;
            let mut eyes = arena.begin_subpath(SubpathFlags::new(SubpathShade::DarkenLess, true));
            eyes.ellipse_loop(w * 0.34, h * 0.36, erx, ery, true);
            eyes.ellipse_loop(w * 0.66, h * 0.36, erx, ery, true);
            eyes.finish();

            let a = (adj_pinned(env, "adj", 4_653, -4_653, 4_653) as f64) / 100_000.0;
            let mut smile = arena.begin_subpath(SubpathFlags::stroke_only());
            smile.move_to(w * 0.25, h * 0.70).quad_to(
                w * 0.50,
                h * (0.76 + a * 3.0),
                w * 0.75,
                h * 0.70,
            );
            smile.finish();
        }
        "cloud" | "cloudCallout" => {
            let bh = if name == "cloudCallout" { h * 0.78 } else { h };
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(w * 0.14, bh * 0.36)
                .cubic_to(
                    w * 0.12,
                    bh * 0.12,
                    w * 0.34,
                    bh * 0.04,
                    w * 0.46,
                    bh * 0.18,
                )
                .cubic_to(
                    w * 0.56,
                    bh * 0.02,
                    w * 0.80,
                    bh * 0.06,
                    w * 0.84,
                    bh * 0.26,
                )
                .cubic_to(
                    w * 0.98,
                    bh * 0.28,
                    w * 1.02,
                    bh * 0.56,
                    w * 0.88,
                    bh * 0.68,
                )
                .cubic_to(
                    w * 0.92,
                    bh * 0.88,
                    w * 0.72,
                    bh * 0.98,
                    w * 0.56,
                    bh * 0.88,
                )
                .cubic_to(
                    w * 0.44,
                    bh * 1.02,
                    w * 0.22,
                    bh * 0.96,
                    w * 0.16,
                    bh * 0.80,
                )
                .cubic_to(
                    w * 0.01,
                    bh * 0.76,
                    -w * 0.01,
                    bh * 0.44,
                    w * 0.14,
                    bh * 0.36,
                )
                .close();
            if name == "cloudCallout" {
                sb.ellipse_loop(w * 0.26, h * 0.85, ss * 0.055, ss * 0.055, true);
                sb.ellipse_loop(w * 0.16, h * 0.93, ss * 0.038, ss * 0.038, true);
                sb.ellipse_loop(w * 0.08, h * 0.98, ss * 0.022, ss * 0.022, true);
            }
            sb.finish();
        }
        "gear6" | "gear9" => {
            let teeth = if name == "gear6" { 6usize } else { 9usize };
            let cx = w * 0.5;
            let cy = h * 0.5;
            let rxo = w * 0.49;
            let ryo = h * 0.49;
            let rxi = w * 0.36;
            let ryi = h * 0.36;
            let mut sb = arena.begin_subpath(SubpathFlags::even_odd_norm());
            let step = 2.0 * PI / (teeth as f64);
            for i in 0..teeth {
                let base = (i as f64) * step;
                let a0 = base;
                let a1 = base + step * 0.20;
                let a2 = base + step * 0.48;
                let a3 = base + step * 0.68;
                if i == 0 {
                    sb.move_to(cx + rxi * a0.cos(), cy + ryi * a0.sin());
                } else {
                    sb.line_to(cx + rxi * a0.cos(), cy + ryi * a0.sin());
                }
                sb.line_to(cx + rxo * a1.cos(), cy + ryo * a1.sin())
                    .line_to(cx + rxo * a2.cos(), cy + ryo * a2.sin())
                    .line_to(cx + rxi * a3.cos(), cy + ryi * a3.sin());
            }
            sb.close();
            sb.ellipse_loop(cx, cy, w * 0.14, h * 0.14, false);
            sb.finish();
        }
        "wave" | "doubleWave" => {
            let amp = if name == "doubleWave" {
                h * 0.08
            } else {
                h * 0.12
            };
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            if name == "wave" {
                sb.move_to(0.0, amp)
                    .cubic_to(w * 0.33, -amp, w * 0.66, amp * 3.0, w, amp)
                    .line_to(w, h - amp)
                    .cubic_to(w * 0.66, h + amp, w * 0.33, h - amp * 3.0, 0.0, h - amp)
                    .close();
            } else {
                sb.move_to(0.0, amp)
                    .quad_to(w * 0.125, 0.0, w * 0.25, amp)
                    .quad_to(w * 0.375, amp * 2.0, w * 0.5, amp)
                    .quad_to(w * 0.625, 0.0, w * 0.75, amp)
                    .quad_to(w * 0.875, amp * 2.0, w, amp)
                    .line_to(w, h - amp)
                    .quad_to(w * 0.875, h, w * 0.75, h - amp)
                    .quad_to(w * 0.625, h - amp * 2.0, w * 0.5, h - amp)
                    .quad_to(w * 0.375, h, w * 0.25, h - amp)
                    .quad_to(w * 0.125, h - amp * 2.0, 0.0, h - amp)
                    .close();
            }
            sb.finish();
        }
        "ribbon" | "ribbon2" | "ellipseRibbon" | "ellipseRibbon2" | "leftRightRibbon" => {
            compile_ribbon(name, w, h, arena);
        }
        "verticalScroll" | "horizontalScroll" => {
            compile_scroll(name, w, h, arena);
        }
        "leftBracket" => {
            let r = (ss * 0.08333).min(w);
            let mut fl = arena.begin_subpath(SubpathFlags::fill_only(SubpathShade::Norm));
            fl.move_to(w, 0.0)
                .dml_arc_to(w, r, 270.0, -90.0)
                .line_to(0.0, h - r)
                .dml_arc_to(w, r, 180.0, -90.0)
                .close();
            fl.finish();
            let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
            sb.move_to(w, 0.0)
                .dml_arc_to(w, r, 270.0, -90.0)
                .line_to(0.0, h - r)
                .dml_arc_to(w, r, 180.0, -90.0);
            sb.finish();
        }
        "rightBracket" => {
            let r = (ss * 0.08333).min(w);
            let mut fl = arena.begin_subpath(SubpathFlags::fill_only(SubpathShade::Norm));
            fl.move_to(0.0, 0.0)
                .dml_arc_to(w, r, 270.0, 90.0)
                .line_to(w, h - r)
                .dml_arc_to(w, r, 0.0, 90.0)
                .close();
            fl.finish();
            let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
            sb.move_to(0.0, 0.0)
                .dml_arc_to(w, r, 270.0, 90.0)
                .line_to(w, h - r)
                .dml_arc_to(w, r, 0.0, 90.0);
            sb.finish();
        }
        "bracketPair" => {
            let r = (ss * 0.16667).min(w * 0.5);
            let mut fl = arena.begin_subpath(SubpathFlags::fill_only(SubpathShade::Norm));
            fl.move_to(r, 0.0)
                .dml_arc_to(r, r, 270.0, -90.0)
                .line_to(0.0, h - r)
                .dml_arc_to(r, r, 180.0, -90.0)
                .line_to(w - r, h)
                .dml_arc_to(r, r, 90.0, -90.0)
                .line_to(w, r)
                .dml_arc_to(r, r, 0.0, -90.0)
                .close();
            fl.finish();
            let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
            sb.move_to(r, 0.0)
                .dml_arc_to(r, r, 270.0, -90.0)
                .line_to(0.0, h - r)
                .dml_arc_to(r, r, 180.0, -90.0);
            sb.move_to(w - r, 0.0)
                .dml_arc_to(r, r, 270.0, 90.0)
                .line_to(w, h - r)
                .dml_arc_to(r, r, 0.0, 90.0);
            sb.finish();
        }
        "leftBrace" => {
            let r = (ss * 0.08333).min(h * 0.25);
            let cy = h * 0.5;
            let mut fl = arena.begin_subpath(SubpathFlags::fill_only(SubpathShade::Norm));
            fl.move_to(w, 0.0)
                .quad_to(w * 0.5, 0.0, w * 0.5, r)
                .line_to(w * 0.5, cy - r)
                .quad_to(w * 0.5, cy, 0.0, cy)
                .quad_to(w * 0.5, cy, w * 0.5, cy + r)
                .line_to(w * 0.5, h - r)
                .quad_to(w * 0.5, h, w, h)
                .close();
            fl.finish();
            let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
            sb.move_to(w, 0.0)
                .quad_to(w * 0.5, 0.0, w * 0.5, r)
                .line_to(w * 0.5, cy - r)
                .quad_to(w * 0.5, cy, 0.0, cy)
                .quad_to(w * 0.5, cy, w * 0.5, cy + r)
                .line_to(w * 0.5, h - r)
                .quad_to(w * 0.5, h, w, h);
            sb.finish();
        }
        "rightBrace" => {
            let r = (ss * 0.08333).min(h * 0.25);
            let cy = h * 0.5;
            let mut fl = arena.begin_subpath(SubpathFlags::fill_only(SubpathShade::Norm));
            fl.move_to(0.0, 0.0)
                .quad_to(w * 0.5, 0.0, w * 0.5, r)
                .line_to(w * 0.5, cy - r)
                .quad_to(w * 0.5, cy, w, cy)
                .quad_to(w * 0.5, cy, w * 0.5, cy + r)
                .line_to(w * 0.5, h - r)
                .quad_to(w * 0.5, h, 0.0, h)
                .close();
            fl.finish();
            let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
            sb.move_to(0.0, 0.0)
                .quad_to(w * 0.5, 0.0, w * 0.5, r)
                .line_to(w * 0.5, cy - r)
                .quad_to(w * 0.5, cy, w, cy)
                .quad_to(w * 0.5, cy, w * 0.5, cy + r)
                .line_to(w * 0.5, h - r)
                .quad_to(w * 0.5, h, 0.0, h);
            sb.finish();
        }
        "bracePair" => {
            let r = (ss * 0.08333).min(w * 0.25).min(h * 0.25);
            let cy = h * 0.5;
            let mut fl = arena.begin_subpath(SubpathFlags::fill_only(SubpathShade::Norm));
            fl.move_to(r * 2.0, 0.0)
                .quad_to(r, 0.0, r, r)
                .line_to(r, cy - r)
                .quad_to(r, cy, 0.0, cy)
                .quad_to(r, cy, r, cy + r)
                .line_to(r, h - r)
                .quad_to(r, h, r * 2.0, h)
                .line_to(w - r * 2.0, h)
                .quad_to(w - r, h, w - r, h - r)
                .line_to(w - r, cy + r)
                .quad_to(w - r, cy, w, cy)
                .quad_to(w - r, cy, w - r, cy - r)
                .line_to(w - r, r)
                .quad_to(w - r, 0.0, w - r * 2.0, 0.0)
                .close();
            fl.finish();
            let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
            sb.move_to(r * 2.0, 0.0)
                .quad_to(r, 0.0, r, r)
                .line_to(r, cy - r)
                .quad_to(r, cy, 0.0, cy)
                .quad_to(r, cy, r, cy + r)
                .line_to(r, h - r)
                .quad_to(r, h, r * 2.0, h);
            sb.move_to(w - r * 2.0, 0.0)
                .quad_to(w - r, 0.0, w - r, r)
                .line_to(w - r, cy - r)
                .quad_to(w - r, cy, w, cy)
                .quad_to(w - r, cy, w - r, cy + r)
                .line_to(w - r, h - r)
                .quad_to(w - r, h, w - r * 2.0, h);
            sb.finish();
        }
        "wedgeRectCallout" => {
            let tx = w
                * (0.5 + (adj_pinned(env, "adj1", -20_833, -200_000, 200_000) as f64) / 100_000.0);
            let ty =
                h * (0.5 + (adj_pinned(env, "adj2", 62_500, -200_000, 200_000) as f64) / 100_000.0);
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0)
                .line_to(w, 0.0)
                .line_to(w, h)
                .line_to(w * 0.42, h)
                .line_to(tx, ty)
                .line_to(w * 0.18, h)
                .line_to(0.0, h)
                .close();
            sb.finish();
        }
        "wedgeRoundRectCallout" => {
            let r = ss * 0.16667;
            let tx = w
                * (0.5 + (adj_pinned(env, "adj1", -20_833, -200_000, 200_000) as f64) / 100_000.0);
            let ty =
                h * (0.5 + (adj_pinned(env, "adj2", 62_500, -200_000, 200_000) as f64) / 100_000.0);
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(r, 0.0)
                .line_to(w - r, 0.0)
                .dml_arc_to(r, r, 270.0, 90.0)
                .line_to(w, h - r)
                .dml_arc_to(r, r, 0.0, 90.0)
                .line_to(w * 0.42, h)
                .line_to(tx, ty)
                .line_to(w * 0.18, h)
                .line_to(r, h)
                .dml_arc_to(r, r, 90.0, 90.0)
                .line_to(0.0, r)
                .dml_arc_to(r, r, 180.0, 90.0)
                .close();
            sb.finish();
        }
        "wedgeEllipseCallout" => {
            let tx = w
                * (0.5 + (adj_pinned(env, "adj1", -20_833, -200_000, 200_000) as f64) / 100_000.0);
            let ty =
                h * (0.5 + (adj_pinned(env, "adj2", 62_500, -200_000, 200_000) as f64) / 100_000.0);
            let rx = w * 0.5;
            let ry = h * 0.5;
            let a0 = 128.0f64;
            let a0_r = a0 * PI / 180.0;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(rx + rx * a0_r.cos(), ry + ry * a0_r.sin())
                .dml_arc_to(rx, ry, a0, 326.0)
                .line_to(tx, ty)
                .close();
            sb.finish();
        }
        n if n.starts_with("callout")
            || n.starts_with("borderCallout")
            || n.starts_with("accentCallout")
            || n.starts_with("accentBorderCallout") =>
        {
            compile_leader_callout(n, w, h, arena);
        }
        n if n.starts_with("actionButton") => {
            compile_action_button(n, w, h, ss, arena);
        }
        "line" | "straightConnector1" => {
            let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
            sb.move_to(0.0, 0.0).line_to(w, h);
            sb.finish();
        }
        "lineInv" => {
            let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
            sb.move_to(0.0, h).line_to(w, 0.0);
            sb.finish();
        }
        "bentConnector2" => {
            let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
            sb.move_to(0.0, 0.0).line_to(w, 0.0).line_to(w, h);
            sb.finish();
        }
        "bentConnector3" => {
            let a = (adj_pinned(env, "adj1", 50_000, 0, 100_000) as f64) / 100_000.0;
            let xm = w * a;
            let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
            sb.move_to(0.0, 0.0)
                .line_to(xm, 0.0)
                .line_to(xm, h)
                .line_to(w, h);
            sb.finish();
        }
        "bentConnector4" => {
            let a1 = (adj_pinned(env, "adj1", 50_000, 0, 100_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 50_000, 0, 100_000) as f64) / 100_000.0;
            let xm = w * a1;
            let ym = h * a2;
            let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
            sb.move_to(0.0, 0.0)
                .line_to(xm, 0.0)
                .line_to(xm, ym)
                .line_to(w, ym)
                .line_to(w, h);
            sb.finish();
        }
        "bentConnector5" => {
            let a1 = (adj_pinned(env, "adj1", 50_000, 0, 100_000) as f64) / 100_000.0;
            let a2 = (adj_pinned(env, "adj2", 50_000, 0, 100_000) as f64) / 100_000.0;
            let a3 = (adj_pinned(env, "adj3", 50_000, 0, 100_000) as f64) / 100_000.0;
            let x1 = w * a1;
            let ym = h * a2;
            let x2 = w * a3;
            let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
            sb.move_to(0.0, 0.0)
                .line_to(x1, 0.0)
                .line_to(x1, ym)
                .line_to(x2, ym)
                .line_to(x2, h)
                .line_to(w, h);
            sb.finish();
        }
        "curvedConnector2" => {
            let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
            sb.move_to(0.0, 0.0).quad_to(w, 0.0, w, h);
            sb.finish();
        }
        "curvedConnector3" => {
            let a = (adj_pinned(env, "adj1", 50_000, 0, 100_000) as f64) / 100_000.0;
            let xm = w * a;
            let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
            sb.move_to(0.0, 0.0)
                .quad_to(xm, 0.0, xm, h * 0.5)
                .quad_to(xm, h, w, h);
            sb.finish();
        }
        "curvedConnector4" => {
            let xm = w * 0.5;
            let ym = h * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
            sb.move_to(0.0, 0.0)
                .quad_to(xm, 0.0, xm, ym * 0.5)
                .quad_to(xm, ym, (xm + w) * 0.5, ym)
                .quad_to(w, ym, w, h);
            sb.finish();
        }
        "curvedConnector5" => {
            let x1 = w * 0.35;
            let ym = h * 0.5;
            let x2 = w * 0.65;
            let mut sb = arena.begin_subpath(SubpathFlags::stroke_only());
            sb.move_to(0.0, 0.0)
                .cubic_to(x1, 0.0, x1, ym, (x1 + x2) * 0.5, ym)
                .cubic_to(x2, ym, x2, h, w, h);
            sb.finish();
        }
        _ => return false,
    }
    true
}

fn compile_ribbon(name: &str, w: f64, h: f64, arena: &mut PathArena) {
    let drop_y = if name.ends_with('2') { 0.0 } else { h * 0.16 };
    let banner_y = if name.ends_with('2') { h * 0.16 } else { 0.0 };
    let bh = h * 0.84;
    let wing = w * 0.18;
    let notch = w * 0.08;

    let mut tails = arena.begin_subpath(SubpathFlags::new(SubpathShade::DarkenLess, true));
    tails
        .move_to(0.0, drop_y)
        .line_to(wing, drop_y)
        .line_to(wing, drop_y + bh)
        .line_to(0.0, drop_y + bh)
        .line_to(notch, drop_y + bh * 0.5)
        .close();
    if name != "leftRightRibbon" {
        tails
            .move_to(w - wing, drop_y)
            .line_to(w, drop_y)
            .line_to(w - notch, drop_y + bh * 0.5)
            .line_to(w, drop_y + bh)
            .line_to(w - wing, drop_y + bh)
            .close();
    } else {
        tails
            .move_to(w - wing, banner_y)
            .line_to(w, banner_y)
            .line_to(w - notch, banner_y + bh * 0.5)
            .line_to(w, banner_y + bh)
            .line_to(w - wing, banner_y + bh)
            .close();
    }
    tails.finish();

    let mut front = arena.begin_subpath(SubpathFlags::norm());
    if name.starts_with("ellipse") {
        front
            .move_to(wing * 0.75, banner_y + bh * 0.08)
            .quad_to(
                w * 0.5,
                banner_y - bh * 0.08,
                w - wing * 0.75,
                banner_y + bh * 0.08,
            )
            .line_to(w - wing * 0.75, banner_y + bh * 0.92)
            .quad_to(
                w * 0.5,
                banner_y + bh * 0.76,
                wing * 0.75,
                banner_y + bh * 0.92,
            )
            .close();
    } else {
        front.rect_loop(wing * 0.75, banner_y, w - wing * 1.5, bh, true);
    }
    front.finish();
}

fn compile_scroll(name: &str, w: f64, h: f64, arena: &mut PathArena) {
    if name == "verticalScroll" {
        let r = (h * 0.08).min(w * 0.15);
        let mut sheet = arena.begin_subpath(SubpathFlags::norm());
        sheet.rect_loop(r, r, (w - 2.0 * r).max(1.0), (h - 2.0 * r).max(1.0), true);
        sheet.finish();

        let mut rolls = arena.begin_subpath(SubpathFlags::new(SubpathShade::DarkenLess, true));
        rolls.rect_loop(r, 0.0, (w - r).max(1.0), 2.0 * r, true);
        rolls.rect_loop(0.0, h - 2.0 * r, (w - r).max(1.0), 2.0 * r, true);
        rolls.finish();
    } else {
        let r = (w * 0.08).min(h * 0.15);
        let mut sheet = arena.begin_subpath(SubpathFlags::norm());
        sheet.rect_loop(r, r, (w - 2.0 * r).max(1.0), (h - 2.0 * r).max(1.0), true);
        sheet.finish();

        let mut rolls = arena.begin_subpath(SubpathFlags::new(SubpathShade::DarkenLess, true));
        rolls.rect_loop(0.0, r, 2.0 * r, (h - r).max(1.0), true);
        rolls.rect_loop(w - 2.0 * r, 0.0, 2.0 * r, (h - r).max(1.0), true);
        rolls.finish();
    }
}

fn compile_leader_callout(name: &str, w: f64, h: f64, arena: &mut PathArena) {
    let has_border = name.contains("border") || name.contains("Border");
    let has_accent = name.contains("accent");
    let segs = if name.ends_with('3') {
        3
    } else if name.ends_with('2') {
        2
    } else {
        1
    };

    if has_border {
        let mut box_sb = arena.begin_subpath(SubpathFlags::norm());
        box_sb.rect_loop(0.0, 0.0, w, h, true);
        box_sb.finish();
    } else {
        let mut box_sb = arena.begin_subpath(SubpathFlags::fill_only(SubpathShade::Norm));
        box_sb.rect_loop(0.0, 0.0, w, h, true);
        box_sb.finish();
    }

    let mut leader = arena.begin_subpath(SubpathFlags::stroke_only());
    if has_accent {
        leader.move_to(-w * 0.06, 0.0).line_to(-w * 0.06, h);
    }
    match segs {
        1 => {
            leader
                .move_to(-w * 0.06, h * 0.25)
                .line_to(-w * 0.30, h * 1.12);
        }
        2 => {
            leader
                .move_to(-w * 0.06, h * 0.25)
                .line_to(-w * 0.18, h * 1.12)
                .line_to(-w * 0.32, h * 1.12);
        }
        _ => {
            leader
                .move_to(-w * 0.06, h * 0.25)
                .line_to(-w * 0.18, h * 0.25)
                .line_to(-w * 0.18, h * 1.12)
                .line_to(-w * 0.32, h * 1.12);
        }
    }
    leader.finish();
}

fn compile_action_button(name: &str, w: f64, h: f64, ss: f64, arena: &mut PathArena) {
    let mut face = arena.begin_subpath(SubpathFlags::norm());
    face.rect_loop(0.0, 0.0, w, h, true);
    face.finish();

    if name == "actionButtonBlank" {
        return;
    }

    let cx = w * 0.5;
    let cy = h * 0.5;
    let s = ss * 0.375;
    let mut icon = arena.begin_subpath(SubpathFlags::new(SubpathShade::Darken, true));
    match name {
        "actionButtonForwardNext" => {
            icon.move_to(cx - s * 0.6, cy - s)
                .line_to(cx + s * 0.8, cy)
                .line_to(cx - s * 0.6, cy + s)
                .close();
        }
        "actionButtonBackPrevious" => {
            icon.move_to(cx + s * 0.6, cy - s)
                .line_to(cx - s * 0.8, cy)
                .line_to(cx + s * 0.6, cy + s)
                .close();
        }
        "actionButtonBeginning" => {
            icon.rect_loop(cx - s * 0.9, cy - s, s * 0.28, s * 2.0, true);
            icon.move_to(cx + s * 0.9, cy - s)
                .line_to(cx - s * 0.35, cy)
                .line_to(cx + s * 0.9, cy + s)
                .close();
        }
        "actionButtonEnd" => {
            icon.move_to(cx - s * 0.9, cy - s)
                .line_to(cx + s * 0.35, cy)
                .line_to(cx - s * 0.9, cy + s)
                .close();
            icon.rect_loop(cx + s * 0.62, cy - s, s * 0.28, s * 2.0, true);
        }
        "actionButtonHome" => {
            icon.move_to(cx, cy - s)
                .line_to(cx + s, cy)
                .line_to(cx + s * 0.68, cy)
                .line_to(cx + s * 0.68, cy + s)
                .line_to(cx - s * 0.68, cy + s)
                .line_to(cx - s * 0.68, cy)
                .line_to(cx - s, cy)
                .close();
        }
        "actionButtonDocument" => {
            icon.move_to(cx - s * 0.7, cy - s)
                .line_to(cx + s * 0.3, cy - s)
                .line_to(cx + s * 0.7, cy - s * 0.6)
                .line_to(cx + s * 0.7, cy + s)
                .line_to(cx - s * 0.7, cy + s)
                .close();
        }
        "actionButtonSound" => {
            icon.move_to(cx - s * 0.8, cy - s * 0.4)
                .line_to(cx - s * 0.3, cy - s * 0.4)
                .line_to(cx + s * 0.35, cy - s * 0.95)
                .line_to(cx + s * 0.35, cy + s * 0.95)
                .line_to(cx - s * 0.3, cy + s * 0.4)
                .line_to(cx - s * 0.8, cy + s * 0.4)
                .close();
        }
        "actionButtonMovie" => {
            icon.rect_loop(cx - s * 0.85, cy - s * 0.55, s * 1.25, s * 1.1, true);
            icon.move_to(cx + s * 0.40, cy - s * 0.25)
                .line_to(cx + s * 0.90, cy - s * 0.55)
                .line_to(cx + s * 0.90, cy + s * 0.55)
                .line_to(cx + s * 0.40, cy + s * 0.25)
                .close();
        }
        "actionButtonReturn" => {
            icon.move_to(cx - s * 0.85, cy - s * 0.2)
                .line_to(cx - s * 0.85, cy + s * 0.55)
                .line_to(cx + s * 0.25, cy + s * 0.55)
                .line_to(cx + s * 0.25, cy)
                .line_to(cx - s * 0.05, cy)
                .line_to(cx + s * 0.45, cy - s * 0.65)
                .line_to(cx + s * 0.95, cy)
                .line_to(cx + s * 0.65, cy)
                .line_to(cx + s * 0.65, cy + s * 0.95)
                .line_to(cx - s * 1.0, cy + s * 0.95)
                .line_to(cx - s * 1.0, cy - s * 0.2)
                .close();
        }
        "actionButtonInformation" => {
            icon.ellipse_loop(cx, cy, s, s, true);
        }
        _ => {
            icon.ellipse_loop(cx, cy - s * 0.35, s * 0.45, s * 0.40, true);
            icon.ellipse_loop(cx, cy + s * 0.75, s * 0.16, s * 0.16, true);
        }
    }
    icon.finish();
}
