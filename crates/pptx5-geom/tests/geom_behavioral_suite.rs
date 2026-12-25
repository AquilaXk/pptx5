//! Additional behavioral unit tests for `pptx5-geom` (all 187 presets, 41 warps, guide formulas, errors).

use pptx5_geom::{
    compile_preset_into_arena, evaluate_warp_point, GeomError, PathArena, PresetId, TextWarpPreset,
    TextWarpSpec, WarpBoundingSummary, ALL_41_TEXT_WARP_PRESETS,
};

#[test]
fn preset_id_lookup_recognizes_core_ooxml_shapes_and_rejects_unknown() {
    for name in [
        "rect",
        "roundRect",
        "ellipse",
        "triangle",
        "diamond",
        "pentagon",
        "hexagon",
        "rightArrow",
        "leftArrow",
        "upArrow",
        "downArrow",
        "star4",
        "star5",
        "heart",
        "cloud",
        "donut",
        "cube",
        "can",
        "line",
        "straightConnector1",
        "bentConnector3",
    ] {
        assert!(
            PresetId::from_name(name).is_some(),
            "missing preset '{}'",
            name
        );
    }
    assert!(PresetId::from_name("nonexistentShapeXYZ").is_none());
}

#[test]
fn all_41_text_warps_roundtrip_xml_names() {
    assert_eq!(ALL_41_TEXT_WARP_PRESETS.len(), 41);
    for &p in &ALL_41_TEXT_WARP_PRESETS {
        let name = p.xml_name();
        assert_eq!(TextWarpPreset::from_xml(name), p);
    }
}

#[test]
fn all_41_text_warps_produce_finite_bounding_summaries() {
    for &p in &ALL_41_TEXT_WARP_PRESETS {
        let spec = TextWarpSpec::from_preset(p);
        let summary = WarpBoundingSummary::compute(spec, 3_000_000.0, 1_000_000.0);
        assert!(summary.min_x.is_finite() && summary.max_x.is_finite());
        assert!(summary.min_y.is_finite() && summary.max_y.is_finite());
        assert!(summary.max_x >= summary.min_x);
        assert!(summary.max_y >= summary.min_y);
    }
}

#[test]
fn warp_identity_and_plain_preserve_corners() {
    for preset in [TextWarpPreset::TextNoShape, TextWarpPreset::TextPlain] {
        let spec = TextWarpSpec::from_preset(preset);
        assert_eq!(
            evaluate_warp_point(spec, 0.0, 0.0, 1000.0, 500.0),
            (0.0, 0.0)
        );
        assert_eq!(
            evaluate_warp_point(spec, 1.0, 1.0, 1000.0, 500.0),
            (1000.0, 500.0)
        );
    }
}

#[test]
fn compile_rect_and_ellipse_emit_non_empty_valid_subpaths() {
    let mut arena = PathArena::with_capacity(64, 128);
    let r = compile_preset_into_arena(
        PresetId::from_name("rect").expect("rect"),
        1_000_000,
        500_000,
        &[],
        &mut arena,
    );
    assert!(r.sub_len > 0);
    let e = compile_preset_into_arena(
        PresetId::from_name("ellipse").expect("ellipse"),
        1_000_000,
        500_000,
        &[],
        &mut arena,
    );
    assert!(e.sub_len > 0);
}

#[test]
fn compile_zero_dimension_preset_never_produces_nan() {
    let mut arena = PathArena::with_capacity(64, 128);
    let p = compile_preset_into_arena(
        PresetId::from_name("roundRect").expect("roundRect"),
        0,
        0,
        &[("adj".to_string(), 50_000)],
        &mut arena,
    );
    for &sp in arena.subpaths_of(p) {
        let d = arena.format_subpath_svg(sp, 1.0);
        assert!(!d.contains("NaN") && !d.contains("inf"));
    }
}

#[test]
fn geom_error_implements_std_error_and_display() {
    let err = GeomError::InvalidFormula("bad op".to_string());
    let _: &dyn std::error::Error = &err;
    assert!(format!("{}", err).contains("bad op"));
}

#[test]
fn wave_and_inflate_warps_deform_midpoints_distinctly_from_plain() {
    let w = 2_000_000.0;
    let h = 1_000_000.0;
    let plain_mid = evaluate_warp_point(
        TextWarpSpec::from_preset(TextWarpPreset::TextPlain),
        0.75,
        0.0,
        w,
        h,
    );
    let wave_mid = evaluate_warp_point(
        TextWarpSpec::from_preset(TextWarpPreset::TextWave1),
        0.75,
        0.0,
        w,
        h,
    );
    let inflate_mid = evaluate_warp_point(
        TextWarpSpec::from_preset(TextWarpPreset::TextInflate),
        0.0,
        0.0,
        w,
        h,
    );
    assert_ne!(wave_mid.1, plain_mid.1);
    assert!(inflate_mid.1 > 0.0);
}

#[test]
fn chevron_and_slant_warps_remain_bounded() {
    for preset in [
        TextWarpPreset::TextChevron,
        TextWarpPreset::TextChevronInverted,
        TextWarpPreset::TextSlantUp,
        TextWarpPreset::TextSlantDown,
        TextWarpPreset::TextFadeLeft,
        TextWarpPreset::TextFadeRight,
    ] {
        let spec = TextWarpSpec::from_preset(preset);
        for iu in 0..=10 {
            let u = iu as f64 / 10.0;
            let (x, y) = evaluate_warp_point(spec, u, 0.5, 1000.0, 500.0);
            assert!((-1.0..=1001.0).contains(&x));
            assert!((-1.0..=501.0).contains(&y));
        }
    }
}

#[test]
fn polar_arch_warps_curve_text_along_arc() {
    let up_l = evaluate_warp_point(
        TextWarpSpec::from_preset(TextWarpPreset::TextArchUp),
        0.0,
        0.5,
        1000.0,
        500.0,
    );
    let up_m = evaluate_warp_point(
        TextWarpSpec::from_preset(TextWarpPreset::TextArchUp),
        0.5,
        0.5,
        1000.0,
        500.0,
    );
    let up_r = evaluate_warp_point(
        TextWarpSpec::from_preset(TextWarpPreset::TextArchUp),
        1.0,
        0.5,
        1000.0,
        500.0,
    );
    assert!(
        up_m.1 < up_l.1 && up_m.1 < up_r.1,
        "ArchUp apex must sit above endpoints"
    );

    let dn_l = evaluate_warp_point(
        TextWarpSpec::from_preset(TextWarpPreset::TextArchDown),
        0.0,
        0.5,
        1000.0,
        500.0,
    );
    let dn_m = evaluate_warp_point(
        TextWarpSpec::from_preset(TextWarpPreset::TextArchDown),
        0.5,
        0.5,
        1000.0,
        500.0,
    );
    let dn_r = evaluate_warp_point(
        TextWarpSpec::from_preset(TextWarpPreset::TextArchDown),
        1.0,
        0.5,
        1000.0,
        500.0,
    );
    assert!(
        dn_m.1 > dn_l.1 && dn_m.1 > dn_r.1,
        "ArchDown trough must sit below endpoints"
    );
}
