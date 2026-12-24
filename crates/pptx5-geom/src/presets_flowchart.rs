//! All 29 ECMA-376 Flowchart Preset Geometries with multi-subpath divider strokes.

use crate::arena::{PathArena, SubpathFlags};
use crate::presets_rects_polys::emit_corners_rect;

pub fn try_compile_flowchart_family(name: &str, w: f64, h: f64, arena: &mut PathArena) -> bool {
    let ss = w.min(h);
    match name {
        "flowChartProcess" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.rect_loop(0.0, 0.0, w, h, true);
            sb.finish();
        }
        "flowChartAlternateProcess" => {
            emit_corners_rect(
                arena,
                w,
                h,
                ss,
                (true, 0.16667),
                (true, 0.16667),
                (true, 0.16667),
                (true, 0.16667),
            );
        }
        "flowChartDecision" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(w * 0.5, 0.0)
                .line_to(w, h * 0.5)
                .line_to(w * 0.5, h)
                .line_to(0.0, h * 0.5)
                .close();
            sb.finish();
        }
        "flowChartInputOutput" => {
            let dx = w * 0.20;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(dx, 0.0)
                .line_to(w, 0.0)
                .line_to(w - dx, h)
                .line_to(0.0, h)
                .close();
            sb.finish();
        }
        "flowChartPredefinedProcess" => {
            let inset = w * 0.125;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.rect_loop(0.0, 0.0, w, h, true);
            sb.finish();
            let mut lines = arena.begin_subpath(SubpathFlags::stroke_only());
            lines
                .move_to(inset, 0.0)
                .line_to(inset, h)
                .move_to(w - inset, 0.0)
                .line_to(w - inset, h);
            lines.finish();
        }
        "flowChartInternalStorage" => {
            let ix = w * 0.125;
            let iy = h * 0.125;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.rect_loop(0.0, 0.0, w, h, true);
            sb.finish();
            let mut lines = arena.begin_subpath(SubpathFlags::stroke_only());
            lines
                .move_to(ix, 0.0)
                .line_to(ix, h)
                .move_to(0.0, iy)
                .line_to(w, iy);
            lines.finish();
        }
        "flowChartDocument" => {
            let yh = h * 0.86;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0)
                .line_to(w, 0.0)
                .line_to(w, yh)
                .cubic_to(w * 0.68, yh - h * 0.14, w * 0.34, h + h * 0.08, 0.0, yh)
                .close();
            sb.finish();
        }
        "flowChartMultidocument" => {
            let dx = w * 0.07;
            let dy = h * 0.07;
            let bw = w - 2.0 * dx;
            let bh = h - 2.0 * dy;
            for layer in (0..3).rev() {
                let ox = (layer as f64) * dx;
                let oy = (2 - layer) as f64 * dy;
                let yh = oy + bh * 0.86;
                let mut sb = arena.begin_subpath(SubpathFlags::norm());
                sb.move_to(ox, oy)
                    .line_to(ox + bw, oy)
                    .line_to(ox + bw, yh)
                    .cubic_to(
                        ox + bw * 0.68,
                        yh - bh * 0.12,
                        ox + bw * 0.34,
                        oy + bh * 1.05,
                        ox,
                        yh,
                    )
                    .close();
                sb.finish();
            }
        }
        "flowChartTerminator" => {
            let rx = (w * 0.5).min(w * 0.16129);
            let ry = h * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(rx, 0.0)
                .line_to(w - rx, 0.0)
                .dml_arc_to(rx, ry, 270.0, 180.0)
                .line_to(rx, h)
                .dml_arc_to(rx, ry, 90.0, 180.0)
                .close();
            sb.finish();
        }
        "flowChartPreparation" => {
            let dx = w * 0.20;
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
        "flowChartManualInput" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, h * 0.20)
                .line_to(w, 0.0)
                .line_to(w, h)
                .line_to(0.0, h)
                .close();
            sb.finish();
        }
        "flowChartManualOperation" => {
            let dx = w * 0.20;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0)
                .line_to(w, 0.0)
                .line_to(w - dx, h)
                .line_to(dx, h)
                .close();
            sb.finish();
        }
        "flowChartConnector" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.ellipse_loop(w * 0.5, h * 0.5, w * 0.5, h * 0.5, true);
            sb.finish();
        }
        "flowChartOffpageConnector" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0)
                .line_to(w, 0.0)
                .line_to(w, h * 0.80)
                .line_to(w * 0.5, h)
                .line_to(0.0, h * 0.80)
                .close();
            sb.finish();
        }
        "flowChartPunchedCard" => {
            let d = ss * 0.20;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(d, 0.0)
                .line_to(w, 0.0)
                .line_to(w, h)
                .line_to(0.0, h)
                .line_to(0.0, d)
                .close();
            sb.finish();
        }
        "flowChartPunchedTape" => {
            let amp = h * 0.10;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, amp)
                .quad_to(w * 0.25, amp * 2.0, w * 0.5, amp)
                .quad_to(w * 0.75, 0.0, w, amp)
                .line_to(w, h - amp)
                .quad_to(w * 0.75, h - amp * 2.0, w * 0.5, h - amp)
                .quad_to(w * 0.25, h, 0.0, h - amp)
                .close();
            sb.finish();
        }
        "flowChartSummingJunction" => {
            let rx = w * 0.5;
            let ry = h * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.ellipse_loop(rx, ry, rx, ry, true);
            sb.finish();
            let c = std::f64::consts::FRAC_1_SQRT_2;
            let mut lines = arena.begin_subpath(SubpathFlags::stroke_only());
            lines
                .move_to(rx - rx * c, ry - ry * c)
                .line_to(rx + rx * c, ry + ry * c)
                .move_to(rx + rx * c, ry - ry * c)
                .line_to(rx - rx * c, ry + ry * c);
            lines.finish();
        }
        "flowChartOr" => {
            let rx = w * 0.5;
            let ry = h * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.ellipse_loop(rx, ry, rx, ry, true);
            sb.finish();
            let mut lines = arena.begin_subpath(SubpathFlags::stroke_only());
            lines
                .move_to(rx, 0.0)
                .line_to(rx, h)
                .move_to(0.0, ry)
                .line_to(w, ry);
            lines.finish();
        }
        "flowChartCollate" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0)
                .line_to(w, 0.0)
                .line_to(w * 0.5, h * 0.5)
                .close();
            sb.move_to(w * 0.5, h * 0.5)
                .line_to(w, h)
                .line_to(0.0, h)
                .close();
            sb.finish();
        }
        "flowChartSort" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(w * 0.5, 0.0)
                .line_to(w, h * 0.5)
                .line_to(w * 0.5, h)
                .line_to(0.0, h * 0.5)
                .close();
            sb.finish();
            let mut line = arena.begin_subpath(SubpathFlags::stroke_only());
            line.move_to(0.0, h * 0.5).line_to(w, h * 0.5);
            line.finish();
        }
        "flowChartExtract" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(w * 0.5, 0.0)
                .line_to(w, h)
                .line_to(0.0, h)
                .close();
            sb.finish();
        }
        "flowChartMerge" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0)
                .line_to(w, 0.0)
                .line_to(w * 0.5, h)
                .close();
            sb.finish();
        }
        "flowChartOfflineStorage" => {
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0)
                .line_to(w, 0.0)
                .line_to(w * 0.5, h)
                .close();
            sb.finish();
            let mut line = arena.begin_subpath(SubpathFlags::stroke_only());
            line.move_to(w * 0.10, h * 0.80)
                .line_to(w * 0.90, h * 0.80);
            line.finish();
        }
        "flowChartOnlineStorage" => {
            let rx = w * 0.16667;
            let ry = h * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(rx, 0.0)
                .line_to(w, 0.0)
                .dml_arc_to(rx, ry, 270.0, -180.0)
                .line_to(rx, h)
                .dml_arc_to(rx, ry, 90.0, 180.0)
                .close();
            sb.finish();
        }
        "flowChartDelay" => {
            let rx = w * 0.5;
            let ry = h * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, 0.0)
                .line_to(w - rx, 0.0)
                .dml_arc_to(rx, ry, 270.0, 180.0)
                .line_to(0.0, h)
                .close();
            sb.finish();
        }
        "flowChartMagneticTape" => {
            let r = ss * 0.48;
            let cx = w * 0.5;
            let cy = r;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(cx, h)
                .dml_arc_to(r, r, 90.0, 270.0)
                .dml_arc_to(r, r, 0.0, 45.0)
                .line_to(w, cy + r * std::f64::consts::FRAC_1_SQRT_2)
                .line_to(w, h)
                .close();
            sb.finish();
        }
        "flowChartMagneticDisk" => {
            let ry = h * 0.16667;
            let rx = w * 0.5;
            let mut body = arena.begin_subpath(SubpathFlags::norm());
            body.move_to(0.0, ry)
                .dml_arc_to(rx, ry, 180.0, -180.0)
                .line_to(w, h - ry)
                .dml_arc_to(rx, ry, 0.0, 180.0)
                .close();
            body.finish();

            let mut lid = arena.begin_subpath(SubpathFlags::norm());
            lid.ellipse_loop(rx, ry, rx, ry, true);
            lid.finish();
        }
        "flowChartMagneticDrum" => {
            let rx = w * 0.16667;
            let ry = h * 0.5;
            let mut body = arena.begin_subpath(SubpathFlags::norm());
            body.move_to(rx, 0.0)
                .line_to(w - rx, 0.0)
                .dml_arc_to(rx, ry, 270.0, -180.0)
                .line_to(rx, h)
                .dml_arc_to(rx, ry, 90.0, 180.0)
                .close();
            body.finish();

            let mut cap = arena.begin_subpath(SubpathFlags::norm());
            cap.ellipse_loop(w - rx, ry, rx, ry, true);
            cap.finish();
        }
        "flowChartDisplay" => {
            let x_tip = w * 0.16667;
            let rx = w * 0.16667;
            let ry = h * 0.5;
            let mut sb = arena.begin_subpath(SubpathFlags::norm());
            sb.move_to(0.0, h * 0.5)
                .line_to(x_tip, 0.0)
                .line_to(w - rx, 0.0)
                .dml_arc_to(rx, ry, 270.0, 180.0)
                .line_to(x_tip, h)
                .close();
            sb.finish();
        }
        _ => return false,
    }
    true
}
