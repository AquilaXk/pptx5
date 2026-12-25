//! Genuine deep geometry, custom-formula, WordArt warp, computational geometry (`path_ops`),
//! and 3D ear-clipping mesh extrusion (`mesh3d_pipeline`) test suite.

use pptx5_geom::{
    build_regular_polygon, clip_polygon_to_rect, compile_custom_geometry,
    compile_preset_into_arena, compute_geom_cse_key, cubic_bezier_arc_length,
    evaluate_multiline_band_point, evaluate_warp_point, expand_polyline_stroke,
    extrude_and_shade_polygon_3d, flatten_cubic_adaptive, measure_arena_path_metrics,
    point_in_polygon_evenodd, point_in_polygon_nonzero, polygon_signed_area, simplify_polyline_dp,
    split_cubic_de_casteljau, triangulate_polygon_ear_clipping, Mat4, Material3D, PathArena,
    PresetId, StrokeCapStyle, StrokeJoinStyle, TextWarpPreset, TextWarpSpec, Vec2, Vec3,
    WarpBoundingSummary, WarpGuideLut, ALL_41_TEXT_WARP_PRESETS, PRESET_COUNT, PRESET_NAMES,
};
use pptx5_xml::parse_xml;

#[test]
fn all_187_ooxml_presets_compile_with_finite_bounds_and_deterministic_cse() {
    assert_eq!(PRESET_COUNT, 187);
    assert_eq!(PRESET_NAMES.len(), 187);
    let mut arena = PathArena::with_capacity(4096, 8192);
    let w = 1_828_800i64;
    let h = 914_400i64;
    let mut distinct_keys = std::collections::HashSet::new();

    for &name in PRESET_NAMES.iter().take(PRESET_COUNT) {
        let pid = PresetId::from_name(name).expect("preset name must resolve");
        let pref = compile_preset_into_arena(pid, w, h, &[], &mut arena);
        let m = measure_arena_path_metrics(&arena, pref);
        assert!(m.subpath_count >= 1, "preset {} emitted 0 subpaths", name);
        assert!(
            m.min_x.is_finite()
                && m.max_x.is_finite()
                && m.min_y.is_finite()
                && m.max_y.is_finite(),
            "preset {} emitted non-finite coords",
            name
        );
        assert!(
            m.total_arc_length > 10_000.0,
            "preset {} has degenerate arc length {}",
            name,
            m.total_arc_length
        );
        let key1 = compute_geom_cse_key(pid, w, h, &[]);
        let key2 = compute_geom_cse_key(pid, w, h, &[]);
        assert_eq!(key1, key2);
        distinct_keys.insert(key1);
    }
    assert_eq!(distinct_keys.len(), PRESET_COUNT);
}

#[test]
fn custom_geometry_guide_formulas_and_arcs_produce_valid_closed_area() {
    let xml = r#"<a:custGeom>
        <a:avLst><a:gd name="adj" fmla="val 25000"/></a:avLst>
        <a:gdLst>
            <a:gd name="x1" fmla="*/ 1000 adj 100000"/>
            <a:gd name="x2" fmla="+- 1000 0 x1"/>
        </a:gdLst>
        <a:pathLst>
            <a:path w="1000" h="1000">
                <a:moveTo><a:pt x="x1" y="0"/></a:moveTo>
                <a:lnTo><a:pt x="x2" y="0"/></a:lnTo>
                <a:lnTo><a:pt x="1000" y="1000"/></a:lnTo>
                <a:lnTo><a:pt x="0" y="1000"/></a:lnTo>
                <a:close/>
            </a:path>
        </a:pathLst>
    </a:custGeom>"#;
    let doc = parse_xml(xml).expect("valid xml");
    let mut arena = PathArena::with_capacity(64, 128);
    let pref = compile_custom_geometry(&doc.root, 1_000_000, 1_000_000, &mut arena)
        .expect("custGeom compile");
    let m = measure_arena_path_metrics(&arena, pref);
    assert_eq!(m.closed_subpath_count, 1);
    // Trapezoid with top width 500k, bottom width 1000k, height 1000k -> exact area = 750,000,000,000 EMU^2
    let expected = 7.5e11;
    assert!((m.total_signed_area - expected).abs() / expected < 0.02);
}

#[test]
fn all_41_wordart_warps_stay_bounded_and_monotonic_in_arclength() {
    assert_eq!(ALL_41_TEXT_WARP_PRESETS.len(), 41);
    let fw = 2_667_000.0;
    let fh = 1_238_250.0;
    for &preset in &ALL_41_TEXT_WARP_PRESETS {
        let spec = TextWarpSpec::from_preset(preset);
        let summary = WarpBoundingSummary::compute(spec, fw, fh);
        assert!(summary.min_x >= -fw * 0.15 && summary.max_x <= fw * 1.15);
        assert!(summary.min_y >= -fh * 0.15 && summary.max_y <= fh * 1.15);
        assert!(summary.midline_arc_length > 100_000.0);

        let lut = WarpGuideLut::build(spec, fw, fh);
        let mut prev_u = 0.0;
        for step in 0..=16 {
            let u = lut.parameter_u_for_arc_fraction((step as f64) / 16.0);
            assert!(u + 1e-9 >= prev_u, "non-monotonic LUT on {:?}", preset);
            prev_u = u;
        }
    }

    // Verify 3-line TextButton separates top/mid/bottom vertically inside frame
    let btn = TextWarpSpec::from_preset(TextWarpPreset::TextButton);
    let p_top = evaluate_multiline_band_point(btn, 0, 3, 0.5, 0.5, fw, fh);
    let p_mid = evaluate_multiline_band_point(btn, 1, 3, 0.5, 0.5, fw, fh);
    let p_bot = evaluate_multiline_band_point(btn, 2, 3, 0.5, 0.5, fw, fh);
    assert!(p_top.1 >= 0.0 && p_top.1 < p_mid.1 && p_mid.1 < p_bot.1 && p_bot.1 <= fh);

    // Verify TextRingInside maps x across an elliptical curve rather than identity
    let ring = TextWarpSpec::from_preset(TextWarpPreset::TextRingInside);
    let r_left = evaluate_warp_point(ring, 0.0, 0.5, fw, fh);
    let r_mid = evaluate_warp_point(ring, 0.5, 0.5, fw, fh);
    assert!((r_mid.0 - fw * 0.5).abs() < fw * 0.05);
    assert!(r_left.0 < r_mid.0);
}

#[test]
fn computational_geometry_bezier_clipping_hit_testing_and_stroke_expansion() {
    // 1. De Casteljau split preserves arc length
    let p0 = Vec2::new(0.0, 0.0);
    let p1 = Vec2::new(30.0, 80.0);
    let p2 = Vec2::new(70.0, 80.0);
    let p3 = Vec2::new(100.0, 0.0);
    let total_len = cubic_bezier_arc_length(p0, p1, p2, p3);
    let (left, right) = split_cubic_de_casteljau(p0, p1, p2, p3, 0.5);
    let split_len = cubic_bezier_arc_length(left[0], left[1], left[2], left[3])
        + cubic_bezier_arc_length(right[0], right[1], right[2], right[3]);
    assert!((total_len - split_len).abs() < 0.05);

    let mut flat = vec![p0];
    flatten_cubic_adaptive(p0, p1, p2, p3, 0.25, &mut flat);
    assert!(flat.len() >= 8);
    let simplified = simplify_polyline_dp(&flat, 2.0);
    assert!(simplified.len() < flat.len() && simplified.len() >= 3);

    // 2. Non-convex L-polygon hit testing (nonzero vs evenodd) & rect clipping
    let l_poly = vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(100.0, 0.0),
        Vec2::new(100.0, 30.0),
        Vec2::new(30.0, 30.0),
        Vec2::new(30.0, 100.0),
        Vec2::new(0.0, 100.0),
    ];
    assert!(point_in_polygon_nonzero(Vec2::new(15.0, 15.0), &l_poly));
    assert!(point_in_polygon_evenodd(Vec2::new(15.0, 80.0), &l_poly));
    assert!(!point_in_polygon_nonzero(Vec2::new(60.0, 60.0), &l_poly));

    let clipped = clip_polygon_to_rect(&l_poly, 0.0, 0.0, 50.0, 50.0);
    let clipped_area = polygon_signed_area(&clipped).abs();
    // Area inside 50x50: 50x30 (1500) + 30x20 (600) = 2100
    assert!((clipped_area - 2100.0).abs() < 1.0);

    // 3. Stroke-to-outline expansion produces closed positive-area ribbon
    let outline = expand_polyline_stroke(
        &[
            Vec2::new(0.0, 0.0),
            Vec2::new(100.0, 0.0),
            Vec2::new(100.0, 100.0),
        ],
        false,
        10.0,
        StrokeCapStyle::Round,
        StrokeJoinStyle::Miter,
        4.0,
    );
    assert!(outline.len() >= 14);
    assert!(polygon_signed_area(&outline).abs() > 1800.0);
}

#[test]
fn ear_clipping_and_3d_extrusion_pipeline_preserve_area_and_painter_order() {
    // Non-convex concave L-shape triangulation must sum to exact polygon area (5100)
    let l_poly = vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(100.0, 0.0),
        Vec2::new(100.0, 30.0),
        Vec2::new(30.0, 30.0),
        Vec2::new(30.0, 100.0),
        Vec2::new(0.0, 100.0),
    ];
    let tris = triangulate_polygon_ear_clipping(&l_poly);
    assert_eq!(tris.len(), l_poly.len() - 2);
    let tri_area: f64 = tris
        .iter()
        .map(|&[a, b, c]| polygon_signed_area(&[l_poly[a], l_poly[b], l_poly[c]]).abs())
        .sum();
    assert!((tri_area - 5100.0).abs() < 1e-4);

    // 3D extrusion with bevel + perspective camera produces depth-sorted shaded triangles
    let hex = build_regular_polygon(100.0, 100.0, 60.0, 6);
    let mat = Material3D::from_ooxml_preset("metal");
    let mesh = extrude_and_shade_polygon_3d(
        &hex,
        30.0,
        6.0,
        25.0,
        -20.0,
        0.0,
        45.0,
        mat,
        Vec3::new(0.4, -0.5, 0.8),
    );
    assert!(mesh.len() >= 16);
    for w in mesh.windows(2) {
        assert!(w[0].depth_z <= w[1].depth_z + 1e-9);
    }

    // Mat4 rotation orthogonality check
    let m = Mat4::rotate_x(0.7).mul(Mat4::rotate_y(-0.4));
    let p = Vec3::new(3.0, 4.0, 12.0);
    let q = m.transform_point(p);
    assert!((p.len() - q.len()).abs() < 1e-9);
}
