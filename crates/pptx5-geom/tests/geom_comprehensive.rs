//! Comprehensive behavioral integration tests for `pptx5-geom`:
//! - All 187 ECMA-376 preset geometries (`PRESET_NAMES`) compile into `PathArena` cleanly
//! - DrawingML `GuideTable` evaluator across all 17 ECMA-376 opcodes (`*/`, `+-`, `+/`, `?:`,
//!   `abs`, `at2`, `cat2`, `cos`, `max`, `min`, `mod`, `pin`, `sat2`, `sin`, `sqrt`, `tan`, `val`)
//! - Custom geometry XML (`a:custGeom`) compilation & Fail-Closed malformed paths
//! - `PathArena` flattening, cubic subdivision, bounding box & winding invariants
//! - SplitMix64 geometry CSE key determinism and collision resistance
//! - Text warp `WarpGuideLut`, `TextWarpSpec::parse_guides`, `to_ooxml_fragment`, and `WarpBoundingSummary`.

use pptx5_geom::{
    compile_custom_geometry, compile_preset_into_arena, compile_warped_path_into_arena,
    compute_geom_cse_key, evaluate_dual_envelope, evaluate_multiline_band_point,
    evaluate_warp_point, GuideTable, PathArena, PresetId, TextWarpPreset, TextWarpSpec,
    TextWarpTopology, WarpBoundingSummary, WarpGuideLut, ALL_41_TEXT_WARP_PRESETS, FULL_CIRCLE_60K,
    PRESET_COUNT, PRESET_NAMES,
};
use pptx5_xml::parse_xml;

#[test]
fn all_187_ooxml_preset_geometries_compile_with_valid_finite_paths() {
    assert_eq!(PRESET_COUNT, 187);
    assert_eq!(PRESET_NAMES.len(), 187);

    let mut arena = PathArena::with_capacity(2048, 32_768);
    let mut total_subs = 0usize;
    for (idx, &name) in PRESET_NAMES.iter().enumerate() {
        let pid = PresetId::from_name(name).expect("known preset name");
        assert_eq!(pid.as_str(), name);
        let pref = compile_preset_into_arena(pid, 1_828_800, 914_400, &[], &mut arena);
        assert!(
            pref.sub_len > 0,
            "preset #{} '{}' emitted zero subpaths",
            idx,
            name
        );
        total_subs += pref.sub_len as usize;
        let subpaths = arena.subpaths_of(pref);
        assert!(!subpaths.is_empty());
        for &sp in subpaths {
            let flattened = arena.flatten_subpath(sp, 1.0, 4_000.0);
            for contour in &flattened {
                for &(x, y) in &contour.points {
                    assert!(
                        x.is_finite() && y.is_finite(),
                        "preset '{}' produced non-finite point ({}, {})",
                        name,
                        x,
                        y
                    );
                }
            }
        }
    }
    assert!(total_subs >= 187);
}

#[test]
fn preset_geometry_adjustment_overrides_alter_compiled_geometry() {
    let mut arena = PathArena::with_capacity(128, 2048);
    let rr = PresetId::from_name("roundRect").expect("roundRect");
    let default_ref = compile_preset_into_arena(rr, 2_000_000, 1_000_000, &[], &mut arena);
    let sharp_ref = compile_preset_into_arena(
        rr,
        2_000_000,
        1_000_000,
        &[("adj".to_string(), 0)],
        &mut arena,
    );
    let pill_ref = compile_preset_into_arena(
        rr,
        2_000_000,
        1_000_000,
        &[("adj".to_string(), 50_000)],
        &mut arena,
    );

    let f_def = arena.flatten_subpath(arena.subpaths_of(default_ref)[0], 1.0, 2_000.0);
    let f_sharp = arena.flatten_subpath(arena.subpaths_of(sharp_ref)[0], 1.0, 2_000.0);
    let f_pill = arena.flatten_subpath(arena.subpaths_of(pill_ref)[0], 1.0, 2_000.0);

    assert_ne!(f_sharp[0].points.len(), f_pill[0].points.len());
    assert!(f_def[0].points.len() >= 4);
}

#[test]
fn guide_table_evaluates_all_17_ecma376_drawingml_opcodes() {
    let mut g = GuideTable::from_bbox(2_000, 1_000);
    assert_eq!(g.resolve("w").expect("w"), 2_000);
    assert_eq!(g.resolve("h").expect("h"), 1_000);
    assert_eq!(g.resolve("hc").expect("hc"), 1_000);
    assert_eq!(g.resolve("vc").expect("vc"), 500);
    assert_eq!(g.resolve("ss").expect("ss"), 1_000);
    assert_eq!(g.resolve("ls").expect("ls"), 2_000);

    assert_eq!(g.eval("val 420").expect("val"), 420);
    assert_eq!(g.eval("*/ 100 300 50").expect("*/"), 600);
    assert_eq!(g.eval("+- 100 50 30").expect("+-"), 120);
    assert_eq!(g.eval("+/ 100 50 3").expect("+/"), 50);
    assert_eq!(g.eval("?: 1 77 99").expect("?: pos"), 77);
    assert_eq!(g.eval("?: 0 77 99").expect("?: zero"), 99);
    assert_eq!(g.eval("abs -350").expect("abs"), 350);
    assert_eq!(g.eval("max 15 42").expect("max"), 42);
    assert_eq!(g.eval("min 15 42").expect("min"), 15);
    assert_eq!(g.eval("pin 10 250 100").expect("pin hi"), 100);
    assert_eq!(g.eval("pin 10 -5 100").expect("pin lo"), 10);
    assert_eq!(g.eval("pin 10 50 100").expect("pin mid"), 50);
    assert_eq!(g.eval("sqrt 10000").expect("sqrt"), 100);
    assert_eq!(g.eval("mod 3 4 12").expect("mod"), 13);

    // Trigonometric opcodes in 1/60,000 degree units
    let ninety_deg = FULL_CIRCLE_60K / 4;
    let s90 = g.eval(&format!("sin 1000 {}", ninety_deg)).expect("sin 90");
    let c90 = g.eval(&format!("cos 1000 {}", ninety_deg)).expect("cos 90");
    assert!((s90 - 1_000).abs() <= 2);
    assert!(c90.abs() <= 2);

    let t45 = g
        .eval(&format!("tan 1000 {}", FULL_CIRCLE_60K / 8))
        .expect("tan 45");
    assert!((t45 - 1_000).abs() <= 2);

    let ang = g.eval("at2 1000 1000").expect("at2 45deg");
    assert!((ang - FULL_CIRCLE_60K / 8).abs() <= 200);

    let sat = g.eval("sat2 1000 0 1000").expect("sat2");
    let cat = g.eval("cat2 1000 1000 0").expect("cat2");
    assert!((sat - 1_000).abs() <= 2);
    assert!((cat - 1_000).abs() <= 2);

    // Binding custom guide names
    assert_eq!(g.eval_and_bind("myHalf", "*/ w 1 2").expect("bind"), 1_000);
    assert_eq!(g.resolve("myHalf").expect("resolve bound"), 1_000);
}

#[test]
fn guide_table_zero_denominator_and_unknown_opcode_behave_safely() {
    let g = GuideTable::from_bbox(1_000, 1_000);
    // Zero denominators saturate safely to 0 without panicking
    assert_eq!(g.eval("*/ 10 20 0").expect("safe div0"), 0);
    assert_eq!(g.eval("+/ 10 20 0").expect("safe div0"), 0);
    // Unknown opcodes and unbound identifiers fail closed
    assert!(g.eval("unknownOp 1 2 3").is_err());
    assert!(g.resolve("nonexistent_guide_xyz").is_err());
}

#[test]
fn custom_geometry_xml_compiles_lines_quad_cubic_arcs_and_guides() {
    let xml = r#"
    <a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">
      <a:avLst><a:gd name="adj" fmla="val 25000"/></a:avLst>
      <a:gdLst><a:gd name="x1" fmla="*/ w adj 100000"/></a:gdLst>
      <a:pathLst>
        <a:path w="1000" h="1000">
          <a:moveTo><a:pt x="0" y="0"/></a:moveTo>
          <a:lnTo><a:pt x="1000" y="0"/></a:lnTo>
          <a:cubicBezTo>
            <a:pt x="1000" y="333"/><a:pt x="666" y="1000"/><a:pt x="500" y="1000"/>
          </a:cubicBezTo>
          <a:quadBezTo>
            <a:pt x="250" y="1000"/><a:pt x="0" y="500"/>
          </a:quadBezTo>
          <a:close/>
        </a:path>
      </a:pathLst>
    </a:custGeom>
    "#;
    let doc = parse_xml(xml).expect("parse custGeom");
    let mut arena = PathArena::with_capacity(64, 512);
    let pref = compile_custom_geometry(&doc.root, 2_000_000, 1_000_000, &mut arena)
        .expect("compile custGeom");
    assert!(pref.sub_len >= 1);
    let contours = arena.flatten_subpath(arena.subpaths_of(pref)[0], 1.0, 2_000.0);
    assert_eq!(contours.len(), 1);
    assert!(contours[0].closed);
    assert!(contours[0].points.len() >= 8);
}

#[test]
fn custom_geometry_arc_to_path_generates_smooth_curved_contour() {
    let xml = r#"
    <a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">
      <a:pathLst>
        <a:path w="1000" h="1000">
          <a:moveTo><a:pt x="1000" y="500"/></a:moveTo>
          <a:arcTo wR="500" hR="500" stAng="0" swAng="10800000"/>
          <a:close/>
        </a:path>
      </a:pathLst>
    </a:custGeom>
    "#;
    let doc = parse_xml(xml).expect("parse arcTo");
    let mut arena = PathArena::with_capacity(64, 512);
    let pref = compile_custom_geometry(&doc.root, 1_000_000, 1_000_000, &mut arena)
        .expect("compile arcTo");
    let contours = arena.flatten_subpath(arena.subpaths_of(pref)[0], 1.0, 2_000.0);
    assert_eq!(contours.len(), 1);
    assert!(contours[0].points.len() >= 6);
}

#[test]
fn geom_cse_key_is_deterministic_and_distinguishes_size_preset_and_adjustments() {
    let rect = PresetId::RECT;
    let oval = PresetId::from_name("ellipse").expect("ellipse");
    let k1 = compute_geom_cse_key(rect, 1_000_000, 500_000, &[]);
    let k2 = compute_geom_cse_key(rect, 1_000_000, 500_000, &[]);
    let k_diff_preset = compute_geom_cse_key(oval, 1_000_000, 500_000, &[]);
    let k_diff_size = compute_geom_cse_key(rect, 1_000_001, 500_000, &[]);
    let k_diff_adj = compute_geom_cse_key(rect, 1_000_000, 500_000, &[("adj".to_string(), 12_345)]);

    assert_eq!(k1, k2);
    assert_ne!(k1, k_diff_preset);
    assert_ne!(k1, k_diff_size);
    assert_ne!(k1, k_diff_adj);
}

#[test]
fn text_warps_all_41_presets_parse_serialize_and_evaluate_cleanly() {
    assert_eq!(ALL_41_TEXT_WARP_PRESETS.len(), 41);
    for &preset in &ALL_41_TEXT_WARP_PRESETS {
        let name = preset.xml_name();
        assert_eq!(TextWarpPreset::from_xml(name), preset);
        let spec = TextWarpSpec::from_preset(preset);
        let guides = spec.serialized_guides();
        let frag = spec.to_ooxml_fragment();
        assert!(frag.contains(name));

        let guide_strs: Vec<(&str, String)> = guides
            .iter()
            .map(|&(k, v)| (k, format!("val {}", v)))
            .collect();
        let guide_refs: Vec<(&str, &str)> =
            guide_strs.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let reparsed = TextWarpSpec::parse_guides(name, &guide_refs);
        assert_eq!(reparsed.preset, preset);

        let (px, py) = evaluate_warp_point(spec, 0.5, 0.5, 400.0, 120.0);
        assert!(px.is_finite() && py.is_finite());

        let (mx, my) = evaluate_multiline_band_point(spec, 0, 2, 0.5, 0.5, 400.0, 120.0);
        assert!(mx.is_finite() && my.is_finite());

        let ((tx, ty), (bx, by)) = evaluate_dual_envelope(spec, 0.5);
        assert!(tx.is_finite() && ty.is_finite() && bx.is_finite() && by.is_finite());

        let summary = WarpBoundingSummary::compute(spec, 400.0, 120.0);
        assert!(summary.max_x >= summary.min_x && summary.max_y >= summary.min_y);
    }

    assert_eq!(
        TextWarpPreset::TextNoShape.topology(),
        TextWarpTopology::Identity
    );
    assert!(TextWarpPreset::TextArchUp.is_polar_path());
    assert!(TextWarpPreset::TextArchUp.is_polar_single_guide());
    assert!(!TextWarpPreset::TextWave1.is_polar_path());
}

#[test]
fn text_warp_guide_lut_arc_length_inversion_is_monotonic_and_warps_arena_path() {
    let spec = TextWarpSpec::with_adjustments(TextWarpPreset::TextWave1, Some(15_000), Some(0));
    let lut = WarpGuideLut::build(spec, 600.0, 150.0);
    assert!(lut.total_midline_arc_length() > 500.0);
    assert!(lut.total_top_arc_length() > 500.0);
    assert!(lut.total_bottom_arc_length() > 500.0);

    let mut prev_u = -1.0;
    for step in 0..=10 {
        let frac = (step as f64) / 10.0;
        let u = lut.parameter_u_for_arc_fraction(frac);
        assert!(u >= prev_u - 1e-9, "arc-length parameter must be monotonic");
        prev_u = u;
        let frame = lut.sample_frame_at(frac, 0.5);
        let t_len = frame.tangent_x.hypot(frame.tangent_y);
        assert!((t_len - 1.0).abs() < 1e-4, "tangent must be unit-length");
    }

    let mut arena = PathArena::with_capacity(64, 512);
    let src = compile_preset_into_arena(PresetId::RECT, 100, 100, &[], &mut arena);
    let warped = compile_warped_path_into_arena(
        &mut arena,
        src,
        |x, y| (x, y),
        0.0,
        0.0,
        100.0,
        100.0,
        spec,
        600.0,
        150.0,
    );
    assert!(warped.sub_len > 0);
}
