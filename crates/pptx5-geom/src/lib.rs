#![forbid(unsafe_code)]
//! Pure-Rust ECMA-376 DrawingML Geometry Engine:
//! 17-operator Guide Evaluator, 187 Preset Geometries, `<a:custGeom>` Compiler, and `PathArena`.
//!
//! ## Example
//!
//! ```
//! use pptx5_geom::{compile_preset_into_arena, GeomError, GuideTable, PathArena, PresetId};
//!
//! let table = GuideTable::from_bbox(1_000, 500);
//! assert_eq!(table.eval("*/ w 1 2")?, 500);
//!
//! let mut arena = PathArena::default();
//! let path_ref = compile_preset_into_arena(PresetId::RECT, 914_400, 457_200, &[], &mut arena);
//! assert_eq!(path_ref.sub_len, 1);
//! # Ok::<(), GeomError>(())
//! ```

/// Contiguous path command arena and adaptive curve flattener.
pub mod arena;
/// Custom DrawingML `<a:custGeom>` guide and path compiler.
pub mod custom_geom;
/// 3D perspective camera projector and side-wall extrusion mesh builder.
pub mod extrusion3d;
/// 3D polygon triangulation, ear clipping, and Blinn-Phong triangle shading pipeline.
pub mod mesh3d_pipeline;
/// 2D Bezier evaluation, arc-length, stroke expansion, clipping, and simplification.
pub mod path_ops;

pub use mesh3d_pipeline::{
    build_regular_polygon, extrude_and_shade_polygon_3d, triangulate_polygon_ear_clipping, Mat4,
    Material3D, ProjectedShadedTriangle, Vec3,
};
/// Compact `PresetId` index covering all 187 OOXML preset shape geometries.
pub mod preset_id;
pub(crate) mod presets_3d_arcs_callouts;
pub(crate) mod presets_arrows;
pub(crate) mod presets_flowchart;
pub(crate) mod presets_rects_polys;
/// All 41 DrawingML WordArt (`a:prstTxWarp`) non-linear text warp evaluators.
pub mod text_warps;

pub use arena::{
    ArenaPathRef, CmdOpcode, FlattenedContour, PackedCmd, PathArena, SubpathBuilder, SubpathFlags,
    SubpathShade, SubpathSpan,
};
pub use custom_geom::compile_custom_geometry;
pub use extrusion3d::{
    build_projected_extrusion_mesh, CameraProjector3D, ExtrudedSideWall2D, ProjectedExtrusionMesh,
};
pub use path_ops::{
    clip_polygon_to_rect, cubic_bezier_arc_length, eval_cubic_bezier, eval_quad_bezier,
    expand_polyline_stroke, flatten_cubic_adaptive, flatten_quad_adaptive,
    measure_arena_path_metrics, point_in_polygon_evenodd, point_in_polygon_nonzero,
    point_to_segment_distance, polygon_signed_area, polygon_winding_number, simplify_polyline_dp,
    split_cubic_de_casteljau, PathGeometryMetrics, StrokeCapStyle, StrokeJoinStyle, Vec2,
};
pub use preset_id::{compute_geom_cse_key, PresetId, PRESET_COUNT, PRESET_NAMES};
pub use text_warps::{
    compile_custom_mapped_path_into_arena, compile_warped_path_into_arena, evaluate_dual_envelope,
    evaluate_multiline_band_point, evaluate_polar_warp_point, evaluate_warp_point, TextWarpPreset,
    TextWarpSpec, TextWarpTopology, WarpBoundingSummary, WarpFrame2D, WarpGuideConstraint,
    WarpGuideLut, ALL_41_TEXT_WARP_PRESETS,
};

use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::fmt;

/// OOXML fixed-point angle units per degree (`60_000` units = 1°).
pub const UNITS_PER_DEGREE: f64 = 60_000.0;
/// Full 360-degree circle expressed in OOXML 60,000ths of a degree (`21_600_000`).
pub const FULL_CIRCLE_60K: i64 = 21_600_000;

/// Errors returned during OOXML geometry formula parsing or evaluation.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeomError {
    InvalidFormula(String),
    UnknownSymbol(String),
}

impl fmt::Display for GeomError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormula(s) => write!(f, "invalid DrawingML guide formula: {}", s),
            Self::UnknownSymbol(sym) => write!(f, "unknown DrawingML guide symbol: {}", sym),
        }
    }
}

impl std::error::Error for GeomError {}

/// Symbol environment for evaluating ECMA-376 DrawingML 17-operator geometry guide formulas.
#[derive(Debug, Clone)]
pub struct GuideTable {
    vars: BTreeMap<String, i64>,
}

impl GuideTable {
    /// Initializes built-in OOXML geometry constants (`w`, `h`, `ss`, `ls`, `cd2`, etc.) for `(width, height)`.
    pub fn from_bbox(width: i64, height: i64) -> Self {
        let mut vars = BTreeMap::new();
        let ss = width.min(height);
        let ls = width.max(height);
        vars.insert("w".to_string(), width);
        vars.insert("h".to_string(), height);
        vars.insert("l".to_string(), 0);
        vars.insert("t".to_string(), 0);
        vars.insert("r".to_string(), width);
        vars.insert("b".to_string(), height);
        vars.insert("hc".to_string(), width / 2);
        vars.insert("vc".to_string(), height / 2);
        vars.insert("wd2".to_string(), width / 2);
        vars.insert("wd3".to_string(), width / 3);
        vars.insert("wd4".to_string(), width / 4);
        vars.insert("wd5".to_string(), width / 5);
        vars.insert("wd6".to_string(), width / 6);
        vars.insert("wd8".to_string(), width / 8);
        vars.insert("wd10".to_string(), width / 10);
        vars.insert("wd12".to_string(), width / 12);
        vars.insert("wd32".to_string(), width / 32);
        vars.insert("hd2".to_string(), height / 2);
        vars.insert("hd3".to_string(), height / 3);
        vars.insert("hd4".to_string(), height / 4);
        vars.insert("hd5".to_string(), height / 5);
        vars.insert("hd6".to_string(), height / 6);
        vars.insert("hd8".to_string(), height / 8);
        vars.insert("hd10".to_string(), height / 10);
        vars.insert("ss".to_string(), ss);
        vars.insert("ls".to_string(), ls);
        vars.insert("ssd2".to_string(), ss / 2);
        vars.insert("ssd4".to_string(), ss / 4);
        vars.insert("ssd6".to_string(), ss / 6);
        vars.insert("ssd8".to_string(), ss / 8);
        vars.insert("ssd16".to_string(), ss / 16);
        vars.insert("ssd32".to_string(), ss / 32);
        vars.insert("cd2".to_string(), FULL_CIRCLE_60K / 2);
        vars.insert("cd4".to_string(), FULL_CIRCLE_60K / 4);
        vars.insert("cd8".to_string(), FULL_CIRCLE_60K / 8);
        vars.insert("3cd4".to_string(), (FULL_CIRCLE_60K / 4) * 3);
        vars.insert("3cd8".to_string(), (FULL_CIRCLE_60K / 8) * 3);
        vars.insert("5cd8".to_string(), (FULL_CIRCLE_60K / 8) * 5);
        vars.insert("7cd8".to_string(), (FULL_CIRCLE_60K / 8) * 7);
        Self { vars }
    }

    /// Binds guide variable `name` to `value`.
    pub fn set(&mut self, name: &str, value: i64) {
        self.vars.insert(name.to_string(), value);
    }

    /// Resolves either a signed integer literal or a named guide variable.
    pub fn resolve(&self, token: &str) -> Result<i64, GeomError> {
        if let Ok(num) = token.parse::<i64>() {
            return Ok(num);
        }
        self.vars
            .get(token)
            .copied()
            .ok_or_else(|| GeomError::UnknownSymbol(token.to_string()))
    }

    /// Evaluates guide formula `fmla` and stores the resulting integer under `name`.
    pub fn eval_and_bind(&mut self, name: &str, fmla: &str) -> Result<i64, GeomError> {
        let val = self.eval(fmla)?;
        self.set(name, val);
        Ok(val)
    }

    /// Evaluates a single ECMA-376 DrawingML guide formula string (e.g. `"*/ w 1 2"`).
    pub fn eval(&self, fmla: &str) -> Result<i64, GeomError> {
        let parts: Vec<&str> = fmla.split_whitespace().collect();
        if parts.is_empty() {
            return Err(GeomError::InvalidFormula("empty formula".to_string()));
        }
        let arg = |idx: usize| -> Result<i64, GeomError> {
            let tok = parts
                .get(idx)
                .ok_or_else(|| GeomError::InvalidFormula(fmla.to_string()))?;
            self.resolve(tok)
        };
        let to_rad = |ang60k: i64| -> f64 { ((ang60k as f64) / UNITS_PER_DEGREE) * (PI / 180.0) };
        let from_rad = |rad: f64| -> i64 { ((rad * 180.0 / PI) * UNITS_PER_DEGREE).round() as i64 };

        match parts[0] {
            "val" => arg(1),
            "*/" => {
                let (x, y, z) = (arg(1)? as i128, arg(2)? as i128, arg(3)? as i128);
                if z == 0 {
                    Ok(0)
                } else {
                    Ok(((x * y) / z) as i64)
                }
            }
            "+-" => Ok(arg(1)?.saturating_add(arg(2)?).saturating_sub(arg(3)?)),
            "+/" => {
                let (x, y, z) = (arg(1)? as i128, arg(2)? as i128, arg(3)? as i128);
                if z == 0 {
                    Ok(0)
                } else {
                    Ok(((x + y) / z) as i64)
                }
            }
            "?:" => {
                if arg(1)? > 0 {
                    arg(2)
                } else {
                    arg(3)
                }
            }
            "abs" => Ok(arg(1)?.abs()),
            "at2" => {
                let (x, y) = (arg(1)? as f64, arg(2)? as f64);
                Ok(from_rad(y.atan2(x)))
            }
            "cat2" => {
                let (x, y, z) = (arg(1)? as f64, arg(2)? as f64, arg(3)? as f64);
                Ok((x * z.atan2(y).cos()).round() as i64)
            }
            "cos" => {
                let (x, y) = (arg(1)? as f64, to_rad(arg(2)?));
                Ok((x * y.cos()).round() as i64)
            }
            "max" => Ok(arg(1)?.max(arg(2)?)),
            "min" => Ok(arg(1)?.min(arg(2)?)),
            "mod" => {
                let (x, y, z) = (arg(1)? as f64, arg(2)? as f64, arg(3)? as f64);
                Ok((x * x + y * y + z * z).sqrt().round() as i64)
            }
            "pin" => {
                let (lo, val, hi) = (arg(1)?, arg(2)?, arg(3)?);
                Ok(val.max(lo).min(hi))
            }
            "sat2" => {
                let (x, y, z) = (arg(1)? as f64, arg(2)? as f64, arg(3)? as f64);
                Ok((x * z.atan2(y).sin()).round() as i64)
            }
            "sin" => {
                let (x, y) = (arg(1)? as f64, to_rad(arg(2)?));
                Ok((x * y.sin()).round() as i64)
            }
            "sqrt" => Ok((arg(1)?.max(0) as f64).sqrt().round() as i64),
            "tan" => {
                let (x, y) = (arg(1)? as f64, to_rad(arg(2)?));
                Ok((x * y.tan()).round() as i64)
            }
            _ => Err(GeomError::InvalidFormula(fmla.to_string())),
        }
    }
}

pub fn compile_preset_into_arena(
    preset: PresetId,
    width_emu: i64,
    height_emu: i64,
    adjustments: &[(String, i64)],
    arena: &mut PathArena,
) -> ArenaPathRef {
    let mut env = GuideTable::from_bbox(width_emu, height_emu);
    for (k, v) in adjustments {
        env.set(k, *v);
    }
    let w = width_emu.max(0) as f64;
    let h = height_emu.max(0) as f64;
    let name = preset.as_str();
    let start = arena.mark_shape_start();

    let handled = presets_rects_polys::try_compile_rect_poly_family(name, &env, w, h, arena)
        || presets_arrows::try_compile_arrow_family(name, &env, w, h, arena)
        || presets_flowchart::try_compile_flowchart_family(name, w, h, arena)
        || presets_3d_arcs_callouts::try_compile_special_family(name, &env, w, h, arena);

    if !handled {
        let mut sb = arena.begin_subpath(SubpathFlags::norm());
        sb.rect_loop(0.0, 0.0, w, h, true);
        sb.finish();
    }

    arena.finish_shape(start)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pptx5_xml::parse_xml;

    #[test]
    fn preset_table_is_strictly_sorted_and_covers_all_187_presets() {
        assert_eq!(PRESET_NAMES.len(), 187);
        for pair in PRESET_NAMES.windows(2) {
            assert!(
                pair[0] < pair[1],
                "PRESET_NAMES out of lexicographical order: {} >= {}",
                pair[0],
                pair[1]
            );
        }
        let mut arena = PathArena::with_capacity(4096, 16384);
        for pid in PresetId::all() {
            assert_eq!(PresetId::from_name(pid.as_str()), Some(pid));
            let pref = compile_preset_into_arena(pid, 1_828_800, 914_400, &[], &mut arena);
            assert!(
                pref.sub_len >= 1,
                "preset {} produced zero subpaths",
                pid.as_str()
            );
            for span in arena.subpaths_of(pref) {
                let contours = arena.flatten_subpath(*span, 1.0 / 9525.0, 0.2);
                assert!(
                    !contours.is_empty(),
                    "preset {} produced empty flattened contour",
                    pid.as_str()
                );
                for c in contours {
                    for (x, y) in c.points {
                        assert!(
                            x.is_finite() && y.is_finite(),
                            "non-finite point in {}",
                            pid.as_str()
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn compiles_custom_geometry_with_guides_and_local_coordinate_scaling() {
        let xml = r#"<a:custGeom>
            <a:avLst><a:gd name="adj" fmla="val 25000"/></a:avLst>
            <a:gdLst><a:gd name="xMid" fmla="*/ 1000 adj 100000"/></a:gdLst>
            <a:pathLst>
                <a:path w="1000" h="1000" fill="darkenLess" stroke="1">
                    <a:moveTo><a:pt x="xMid" y="0"/></a:moveTo>
                    <a:lnTo><a:pt x="1000" y="500"/></a:lnTo>
                    <a:quadBezTo><a:pt x="500" y="1000"/><a:pt x="0" y="500"/></a:quadBezTo>
                    <a:close/>
                </a:path>
            </a:pathLst>
        </a:custGeom>"#;
        let doc = parse_xml(xml).unwrap();
        let mut arena = PathArena::default();
        let pref = compile_custom_geometry(&doc.root, 952_500, 952_500, &mut arena).unwrap();
        assert_eq!(pref.sub_len, 1);
        let span = arena.subpaths_of(pref)[0];
        assert_eq!(span.flags.shade(), SubpathShade::DarkenLess);
        assert!(span.flags.is_stroked());
        let svg_d = arena.format_subpath_svg(span, 1.0 / 9525.0);
        assert!(svg_d.starts_with("M 25.00 0.00 L 100.00 50.00 Q 50.00 100.00 0.00 50.00 Z"));
    }
}
