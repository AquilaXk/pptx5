//! Clean-room ECMA-376 <a:custGeom> Custom Geometry DAG & Path Compiler.

use crate::arena::{ArenaPathRef, PathArena, SubpathFlags};
use crate::{GeomError, GuideTable, UNITS_PER_DEGREE};
use pptx5_xml::XmlElement;

pub fn compile_custom_geometry(
    cust_geom: &XmlElement,
    width_emu: i64,
    height_emu: i64,
    arena: &mut PathArena,
) -> Result<ArenaPathRef, GeomError> {
    let mut env = GuideTable::from_bbox(width_emu, height_emu);

    if let Some(av_lst) = cust_geom.find_child("avLst") {
        for gd in av_lst.child_elements() {
            if gd.local_name() == "gd" {
                if let (Some(name), Some(fmla)) = (gd.attr("name"), gd.attr("fmla")) {
                    let _ = env.eval_and_bind(name, fmla);
                }
            }
        }
    }

    if let Some(gd_lst) = cust_geom.find_child("gdLst") {
        for gd in gd_lst.child_elements() {
            if gd.local_name() == "gd" {
                if let (Some(name), Some(fmla)) = (gd.attr("name"), gd.attr("fmla")) {
                    let _ = env.eval_and_bind(name, fmla);
                }
            }
        }
    }

    let shape_start = arena.mark_shape_start();
    if let Some(path_lst) = cust_geom.find_child("pathLst") {
        for path_el in path_lst.child_elements() {
            if path_el.local_name() != "path" {
                continue;
            }
            let local_w = path_el.attr_i64("w").unwrap_or(0);
            let local_h = path_el.attr_i64("h").unwrap_or(0);
            let sx = if local_w > 0 {
                (width_emu as f64) / (local_w as f64)
            } else {
                1.0
            };
            let sy = if local_h > 0 {
                (height_emu as f64) / (local_h as f64)
            } else {
                1.0
            };

            let flags = SubpathFlags::from_dml_attrs(
                path_el.attr("fill"),
                path_el.attr_bool("stroke"),
            );
            let mut sb = arena.begin_subpath(flags);

            for cmd_el in path_el.child_elements() {
                match cmd_el.local_name() {
                    "moveTo" => {
                        if let Some((x, y)) = read_pt_child(cmd_el, &env, sx, sy) {
                            sb.move_to(x, y);
                        }
                    }
                    "lnTo" => {
                        if let Some((x, y)) = read_pt_child(cmd_el, &env, sx, sy) {
                            sb.line_to(x, y);
                        }
                    }
                    "quadBezTo" => {
                        let pts = read_all_pts(cmd_el, &env, sx, sy);
                        if pts.len() >= 2 {
                            sb.quad_to(pts[0].0, pts[0].1, pts[1].0, pts[1].1);
                        }
                    }
                    "cubicBezTo" => {
                        let pts = read_all_pts(cmd_el, &env, sx, sy);
                        if pts.len() >= 3 {
                            sb.cubic_to(
                                pts[0].0, pts[0].1, pts[1].0, pts[1].1, pts[2].0, pts[2].1,
                            );
                        }
                    }
                    "arcTo" => {
                        let wr = cmd_el
                            .attr("wR")
                            .and_then(|t| env.resolve(t).ok())
                            .unwrap_or(0) as f64
                            * sx;
                        let hr = cmd_el
                            .attr("hR")
                            .and_then(|t| env.resolve(t).ok())
                            .unwrap_or(0) as f64
                            * sy;
                        let st = cmd_el
                            .attr("stAng")
                            .and_then(|t| env.resolve(t).ok())
                            .unwrap_or(0) as f64
                            / UNITS_PER_DEGREE;
                        let sw = cmd_el
                            .attr("swAng")
                            .and_then(|t| env.resolve(t).ok())
                            .unwrap_or(0) as f64
                            / UNITS_PER_DEGREE;
                        sb.dml_arc_to(wr, hr, st, sw);
                    }
                    "close" => {
                        sb.close();
                    }
                    _ => {}
                }
            }
            sb.finish();
        }
    }

    Ok(arena.finish_shape(shape_start))
}

fn read_pt_child(cmd_el: &XmlElement, env: &GuideTable, sx: f64, sy: f64) -> Option<(f64, f64)> {
    let pt = cmd_el.find_child("pt")?;
    let x = env.resolve(pt.attr("x")?).ok()? as f64 * sx;
    let y = env.resolve(pt.attr("y")?).ok()? as f64 * sy;
    Some((x, y))
}

fn read_all_pts(cmd_el: &XmlElement, env: &GuideTable, sx: f64, sy: f64) -> Vec<(f64, f64)> {
    let mut out = Vec::with_capacity(3);
    for child in cmd_el.child_elements() {
        if child.local_name() == "pt" {
            if let (Some(xt), Some(yt)) = (child.attr("x"), child.attr("y")) {
                if let (Ok(xv), Ok(yv)) = (env.resolve(xt), env.resolve(yt)) {
                    out.push((xv as f64 * sx, yv as f64 * sy));
                }
            }
        }
    }
    out
}
