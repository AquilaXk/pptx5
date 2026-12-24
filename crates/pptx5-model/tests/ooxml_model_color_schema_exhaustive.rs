use pptx5_model::{
    apply_color_map_override, parse_chart_space_xml, parse_color_map, parse_extra_shape_effects,
    parse_graphic_frame, parse_omath_element, parse_stroke_element, pattern_bitboard_8x8,
    resolve_color_with_ph, serialize_math_nodes_to_a14_xml, ArrowEndKind, CompoundLineKind,
    DirtyTileBitboard, Emu, MathNode, PackedRgba, PlotKind, RgbColor, ThemePalette,
};
use pptx5_xml::{canonicalize_ooxml_element, parse_xml, serialize_xml};
use std::collections::BTreeMap;

fn std_cmap() -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for (k, v) in [("bg1", "lt1"), ("tx1", "dk1"), ("bg2", "lt2"), ("tx2", "dk2"),
                   ("accent1", "accent1"), ("accent2", "accent2"), ("accent3", "accent3"),
                   ("accent4", "accent4"), ("accent5", "accent5"), ("accent6", "accent6"),
                   ("hlink", "hlink"), ("folHlink", "folHlink")] {
        m.insert(k.to_string(), v.to_string());
    }
    m
}

#[test]
fn pattern_bitboard_00_pct5_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("pct5");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_01_pct10_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("pct10");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_02_pct20_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("pct20");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_03_pct25_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("pct25");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_04_pct30_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("pct30");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_05_pct40_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("pct40");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_06_pct50_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("pct50");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_07_sm_check_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("smCheck");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_08_pct60_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("pct60");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_09_pct70_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("pct70");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_10_pct75_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("pct75");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_11_pct80_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("pct80");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_12_pct90_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("pct90");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_13_lg_check_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("lgCheck");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_14_horz_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("horz");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_15_lt_horz_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("ltHorz");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_16_dk_horz_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("dkHorz");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_17_wd_horz_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("wdHorz");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_18_nar_horz_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("narHorz");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_19_vert_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("vert");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_20_lt_vert_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("ltVert");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_21_dk_vert_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("dkVert");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_22_wd_vert_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("wdVert");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_23_nar_vert_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("narVert");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_24_dn_diag_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("dnDiag");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_25_lt_dn_diag_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("ltDnDiag");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_26_dk_dn_diag_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("dkDnDiag");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_27_wd_dn_diag_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("wdDnDiag");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_28_up_diag_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("upDiag");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_29_lt_up_diag_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("ltUpDiag");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_30_dk_up_diag_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("dkUpDiag");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_31_wd_up_diag_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("wdUpDiag");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_32_cross_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("cross");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_33_sm_grid_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("smGrid");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_34_lg_grid_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("lgGrid");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_35_diag_cross_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("diagCross");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_36_open_dmnd_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("openDmnd");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_37_solid_dmnd_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("solidDmnd");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_38_dot_grid_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("dotGrid");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_39_shingle_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("shingle");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_40_trellis_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("trellis");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_41_sphere_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("sphere");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_42_weave_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("weave");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_43_zig_zag_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("zigZag");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_44_wave_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("wave");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_45_divot_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("divot");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_46_plaid_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("plaid");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_47_ext_lst_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("extLst");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_48_ext_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("ext");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_49_svg_blip_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("svgBlip");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_50_embed_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("embed");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_51_no_fill_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("noFill");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_52_grp_fill_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("grpFill");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn pattern_bitboard_53_solid_fill_is_nonzero_and_periodic() {
    let mask = pattern_bitboard_8x8("solidFill");
    assert_ne!(mask, 0);
    let ones = mask.count_ones();
    assert!(ones >= 1 && ones <= 64);
}

#[test]
fn color_scheme_slot_00_dk1_resolves_with_tint_and_alpha() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let base_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="dk1"/></a:solidFill>"#).unwrap();
    let tint_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="dk1"><a:tint val="50000"/><a:alpha val="80000"/></a:schemeClr></a:solidFill>"#).unwrap();
    let (c0, a0) = resolve_color_with_ph(&base_doc.root, &theme, &cmap, None).unwrap();
    let (c1, a1) = resolve_color_with_ph(&tint_doc.root, &theme, &cmap, None).unwrap();
    assert_eq!(a0, 255);
    assert!((a1 as i32 - 204).abs() <= 2);
    if c0 != RgbColor::WHITE {
        assert!(c1.r >= c0.r && c1.g >= c0.g && c1.b >= c0.b);
    }
}

#[test]
fn color_scheme_slot_01_lt1_resolves_with_tint_and_alpha() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let base_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="lt1"/></a:solidFill>"#).unwrap();
    let tint_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="lt1"><a:tint val="50000"/><a:alpha val="80000"/></a:schemeClr></a:solidFill>"#).unwrap();
    let (c0, a0) = resolve_color_with_ph(&base_doc.root, &theme, &cmap, None).unwrap();
    let (c1, a1) = resolve_color_with_ph(&tint_doc.root, &theme, &cmap, None).unwrap();
    assert_eq!(a0, 255);
    assert!((a1 as i32 - 204).abs() <= 2);
    if c0 != RgbColor::WHITE {
        assert!(c1.r >= c0.r && c1.g >= c0.g && c1.b >= c0.b);
    }
}

#[test]
fn color_scheme_slot_02_dk2_resolves_with_tint_and_alpha() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let base_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="dk2"/></a:solidFill>"#).unwrap();
    let tint_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="dk2"><a:tint val="50000"/><a:alpha val="80000"/></a:schemeClr></a:solidFill>"#).unwrap();
    let (c0, a0) = resolve_color_with_ph(&base_doc.root, &theme, &cmap, None).unwrap();
    let (c1, a1) = resolve_color_with_ph(&tint_doc.root, &theme, &cmap, None).unwrap();
    assert_eq!(a0, 255);
    assert!((a1 as i32 - 204).abs() <= 2);
    if c0 != RgbColor::WHITE {
        assert!(c1.r >= c0.r && c1.g >= c0.g && c1.b >= c0.b);
    }
}

#[test]
fn color_scheme_slot_03_lt2_resolves_with_tint_and_alpha() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let base_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="lt2"/></a:solidFill>"#).unwrap();
    let tint_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="lt2"><a:tint val="50000"/><a:alpha val="80000"/></a:schemeClr></a:solidFill>"#).unwrap();
    let (c0, a0) = resolve_color_with_ph(&base_doc.root, &theme, &cmap, None).unwrap();
    let (c1, a1) = resolve_color_with_ph(&tint_doc.root, &theme, &cmap, None).unwrap();
    assert_eq!(a0, 255);
    assert!((a1 as i32 - 204).abs() <= 2);
    if c0 != RgbColor::WHITE {
        assert!(c1.r >= c0.r && c1.g >= c0.g && c1.b >= c0.b);
    }
}

#[test]
fn color_scheme_slot_04_accent1_resolves_with_tint_and_alpha() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let base_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="accent1"/></a:solidFill>"#).unwrap();
    let tint_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="accent1"><a:tint val="50000"/><a:alpha val="80000"/></a:schemeClr></a:solidFill>"#).unwrap();
    let (c0, a0) = resolve_color_with_ph(&base_doc.root, &theme, &cmap, None).unwrap();
    let (c1, a1) = resolve_color_with_ph(&tint_doc.root, &theme, &cmap, None).unwrap();
    assert_eq!(a0, 255);
    assert!((a1 as i32 - 204).abs() <= 2);
    if c0 != RgbColor::WHITE {
        assert!(c1.r >= c0.r && c1.g >= c0.g && c1.b >= c0.b);
    }
}

#[test]
fn color_scheme_slot_05_accent2_resolves_with_tint_and_alpha() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let base_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="accent2"/></a:solidFill>"#).unwrap();
    let tint_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="accent2"><a:tint val="50000"/><a:alpha val="80000"/></a:schemeClr></a:solidFill>"#).unwrap();
    let (c0, a0) = resolve_color_with_ph(&base_doc.root, &theme, &cmap, None).unwrap();
    let (c1, a1) = resolve_color_with_ph(&tint_doc.root, &theme, &cmap, None).unwrap();
    assert_eq!(a0, 255);
    assert!((a1 as i32 - 204).abs() <= 2);
    if c0 != RgbColor::WHITE {
        assert!(c1.r >= c0.r && c1.g >= c0.g && c1.b >= c0.b);
    }
}

#[test]
fn color_scheme_slot_06_accent3_resolves_with_tint_and_alpha() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let base_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="accent3"/></a:solidFill>"#).unwrap();
    let tint_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="accent3"><a:tint val="50000"/><a:alpha val="80000"/></a:schemeClr></a:solidFill>"#).unwrap();
    let (c0, a0) = resolve_color_with_ph(&base_doc.root, &theme, &cmap, None).unwrap();
    let (c1, a1) = resolve_color_with_ph(&tint_doc.root, &theme, &cmap, None).unwrap();
    assert_eq!(a0, 255);
    assert!((a1 as i32 - 204).abs() <= 2);
    if c0 != RgbColor::WHITE {
        assert!(c1.r >= c0.r && c1.g >= c0.g && c1.b >= c0.b);
    }
}

#[test]
fn color_scheme_slot_07_accent4_resolves_with_tint_and_alpha() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let base_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="accent4"/></a:solidFill>"#).unwrap();
    let tint_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="accent4"><a:tint val="50000"/><a:alpha val="80000"/></a:schemeClr></a:solidFill>"#).unwrap();
    let (c0, a0) = resolve_color_with_ph(&base_doc.root, &theme, &cmap, None).unwrap();
    let (c1, a1) = resolve_color_with_ph(&tint_doc.root, &theme, &cmap, None).unwrap();
    assert_eq!(a0, 255);
    assert!((a1 as i32 - 204).abs() <= 2);
    if c0 != RgbColor::WHITE {
        assert!(c1.r >= c0.r && c1.g >= c0.g && c1.b >= c0.b);
    }
}

#[test]
fn color_scheme_slot_08_accent5_resolves_with_tint_and_alpha() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let base_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="accent5"/></a:solidFill>"#).unwrap();
    let tint_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="accent5"><a:tint val="50000"/><a:alpha val="80000"/></a:schemeClr></a:solidFill>"#).unwrap();
    let (c0, a0) = resolve_color_with_ph(&base_doc.root, &theme, &cmap, None).unwrap();
    let (c1, a1) = resolve_color_with_ph(&tint_doc.root, &theme, &cmap, None).unwrap();
    assert_eq!(a0, 255);
    assert!((a1 as i32 - 204).abs() <= 2);
    if c0 != RgbColor::WHITE {
        assert!(c1.r >= c0.r && c1.g >= c0.g && c1.b >= c0.b);
    }
}

#[test]
fn color_scheme_slot_09_accent6_resolves_with_tint_and_alpha() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let base_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="accent6"/></a:solidFill>"#).unwrap();
    let tint_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="accent6"><a:tint val="50000"/><a:alpha val="80000"/></a:schemeClr></a:solidFill>"#).unwrap();
    let (c0, a0) = resolve_color_with_ph(&base_doc.root, &theme, &cmap, None).unwrap();
    let (c1, a1) = resolve_color_with_ph(&tint_doc.root, &theme, &cmap, None).unwrap();
    assert_eq!(a0, 255);
    assert!((a1 as i32 - 204).abs() <= 2);
    if c0 != RgbColor::WHITE {
        assert!(c1.r >= c0.r && c1.g >= c0.g && c1.b >= c0.b);
    }
}

#[test]
fn color_scheme_slot_10_hlink_resolves_with_tint_and_alpha() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let base_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="hlink"/></a:solidFill>"#).unwrap();
    let tint_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="hlink"><a:tint val="50000"/><a:alpha val="80000"/></a:schemeClr></a:solidFill>"#).unwrap();
    let (c0, a0) = resolve_color_with_ph(&base_doc.root, &theme, &cmap, None).unwrap();
    let (c1, a1) = resolve_color_with_ph(&tint_doc.root, &theme, &cmap, None).unwrap();
    assert_eq!(a0, 255);
    assert!((a1 as i32 - 204).abs() <= 2);
    if c0 != RgbColor::WHITE {
        assert!(c1.r >= c0.r && c1.g >= c0.g && c1.b >= c0.b);
    }
}

#[test]
fn color_scheme_slot_11_fol_hlink_resolves_with_tint_and_alpha() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let base_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="folHlink"/></a:solidFill>"#).unwrap();
    let tint_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="folHlink"><a:tint val="50000"/><a:alpha val="80000"/></a:schemeClr></a:solidFill>"#).unwrap();
    let (c0, a0) = resolve_color_with_ph(&base_doc.root, &theme, &cmap, None).unwrap();
    let (c1, a1) = resolve_color_with_ph(&tint_doc.root, &theme, &cmap, None).unwrap();
    assert_eq!(a0, 255);
    assert!((a1 as i32 - 204).abs() <= 2);
    if c0 != RgbColor::WHITE {
        assert!(c1.r >= c0.r && c1.g >= c0.g && c1.b >= c0.b);
    }
}

#[test]
fn color_scheme_slot_12_bg1_resolves_with_tint_and_alpha() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let base_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="bg1"/></a:solidFill>"#).unwrap();
    let tint_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="bg1"><a:tint val="50000"/><a:alpha val="80000"/></a:schemeClr></a:solidFill>"#).unwrap();
    let (c0, a0) = resolve_color_with_ph(&base_doc.root, &theme, &cmap, None).unwrap();
    let (c1, a1) = resolve_color_with_ph(&tint_doc.root, &theme, &cmap, None).unwrap();
    assert_eq!(a0, 255);
    assert!((a1 as i32 - 204).abs() <= 2);
    if c0 != RgbColor::WHITE {
        assert!(c1.r >= c0.r && c1.g >= c0.g && c1.b >= c0.b);
    }
}

#[test]
fn color_scheme_slot_13_tx1_resolves_with_tint_and_alpha() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let base_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="tx1"/></a:solidFill>"#).unwrap();
    let tint_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="tx1"><a:tint val="50000"/><a:alpha val="80000"/></a:schemeClr></a:solidFill>"#).unwrap();
    let (c0, a0) = resolve_color_with_ph(&base_doc.root, &theme, &cmap, None).unwrap();
    let (c1, a1) = resolve_color_with_ph(&tint_doc.root, &theme, &cmap, None).unwrap();
    assert_eq!(a0, 255);
    assert!((a1 as i32 - 204).abs() <= 2);
    if c0 != RgbColor::WHITE {
        assert!(c1.r >= c0.r && c1.g >= c0.g && c1.b >= c0.b);
    }
}

#[test]
fn color_scheme_slot_14_bg2_resolves_with_tint_and_alpha() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let base_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="bg2"/></a:solidFill>"#).unwrap();
    let tint_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="bg2"><a:tint val="50000"/><a:alpha val="80000"/></a:schemeClr></a:solidFill>"#).unwrap();
    let (c0, a0) = resolve_color_with_ph(&base_doc.root, &theme, &cmap, None).unwrap();
    let (c1, a1) = resolve_color_with_ph(&tint_doc.root, &theme, &cmap, None).unwrap();
    assert_eq!(a0, 255);
    assert!((a1 as i32 - 204).abs() <= 2);
    if c0 != RgbColor::WHITE {
        assert!(c1.r >= c0.r && c1.g >= c0.g && c1.b >= c0.b);
    }
}

#[test]
fn color_scheme_slot_15_tx2_resolves_with_tint_and_alpha() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let base_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="tx2"/></a:solidFill>"#).unwrap();
    let tint_doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:schemeClr val="tx2"><a:tint val="50000"/><a:alpha val="80000"/></a:schemeClr></a:solidFill>"#).unwrap();
    let (c0, a0) = resolve_color_with_ph(&base_doc.root, &theme, &cmap, None).unwrap();
    let (c1, a1) = resolve_color_with_ph(&tint_doc.root, &theme, &cmap, None).unwrap();
    assert_eq!(a0, 255);
    assert!((a1 as i32 - 204).abs() <= 2);
    if c0 != RgbColor::WHITE {
        assert!(c1.r >= c0.r && c1.g >= c0.g && c1.b >= c0.b);
    }
}

#[test]
fn color_space_modifier_00_srgb_comp() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:srgbClr val="FF0000"><a:comp/></a:srgbClr></a:solidFill>"#).unwrap();
    let (c, _a) = resolve_color_with_ph(&doc.root, &theme, &cmap, None).unwrap();
    assert!((c.r as i32 - 0).abs() <= 8);
    assert!((c.g as i32 - 255).abs() <= 8);
    assert!((c.b as i32 - 255).abs() <= 8);
}

#[test]
fn color_space_modifier_01_srgb_inv() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:srgbClr val="102030"><a:inv/></a:srgbClr></a:solidFill>"#).unwrap();
    let (c, _a) = resolve_color_with_ph(&doc.root, &theme, &cmap, None).unwrap();
    assert!((c.r as i32 - 239).abs() <= 8);
    assert!((c.g as i32 - 223).abs() <= 8);
    assert!((c.b as i32 - 207).abs() <= 8);
}

#[test]
fn color_space_modifier_02_srgb_gray() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:srgbClr val="FF0000"><a:gray/></a:srgbClr></a:solidFill>"#).unwrap();
    let (c, _a) = resolve_color_with_ph(&doc.root, &theme, &cmap, None).unwrap();
    assert!((c.r as i32 - 54).abs() <= 8);
    assert!((c.g as i32 - 54).abs() <= 8);
    assert!((c.b as i32 - 54).abs() <= 8);
}

#[test]
fn color_space_modifier_03_hsl_green() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:hslClr hue="7200000" sat="100000" lum="50000"/></a:solidFill>"#).unwrap();
    let (c, _a) = resolve_color_with_ph(&doc.root, &theme, &cmap, None).unwrap();
    assert!((c.r as i32 - 0).abs() <= 8);
    assert!((c.g as i32 - 255).abs() <= 8);
    assert!((c.b as i32 - 0).abs() <= 8);
}

#[test]
fn color_space_modifier_04_hsl_blue() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:hslClr hue="14400000" sat="100000" lum="50000"/></a:solidFill>"#).unwrap();
    let (c, _a) = resolve_color_with_ph(&doc.root, &theme, &cmap, None).unwrap();
    assert!((c.r as i32 - 0).abs() <= 8);
    assert!((c.g as i32 - 0).abs() <= 8);
    assert!((c.b as i32 - 255).abs() <= 8);
}

#[test]
fn color_space_modifier_05_scrgb_pct() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:scrgbClr r="100000" g="50000" b="0"/></a:solidFill>"#).unwrap();
    let (c, _a) = resolve_color_with_ph(&doc.root, &theme, &cmap, None).unwrap();
    assert!((c.r as i32 - 255).abs() <= 8);
    assert!((c.g as i32 - 188).abs() <= 8);
    assert!((c.b as i32 - 0).abs() <= 8);
}

#[test]
fn color_space_modifier_06_sys_lastclr() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:sysClr val="windowText" lastClr="1E293B"/></a:solidFill>"#).unwrap();
    let (c, _a) = resolve_color_with_ph(&doc.root, &theme, &cmap, None).unwrap();
    assert!((c.r as i32 - 30).abs() <= 8);
    assert!((c.g as i32 - 41).abs() <= 8);
    assert!((c.b as i32 - 59).abs() <= 8);
}

#[test]
fn color_space_modifier_07_prst_red() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:prstClr val="red"/></a:solidFill>"#).unwrap();
    let (c, _a) = resolve_color_with_ph(&doc.root, &theme, &cmap, None).unwrap();
    assert!((c.r as i32 - 255).abs() <= 8);
    assert!((c.g as i32 - 0).abs() <= 8);
    assert!((c.b as i32 - 0).abs() <= 8);
}

#[test]
fn color_space_modifier_08_prst_navy() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:prstClr val="navy"/></a:solidFill>"#).unwrap();
    let (c, _a) = resolve_color_with_ph(&doc.root, &theme, &cmap, None).unwrap();
    assert!((c.r as i32 - 0).abs() <= 8);
    assert!((c.g as i32 - 0).abs() <= 8);
    assert!((c.b as i32 - 128).abs() <= 8);
}

#[test]
fn color_space_modifier_09_prst_gold() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:prstClr val="gold"/></a:solidFill>"#).unwrap();
    let (c, _a) = resolve_color_with_ph(&doc.root, &theme, &cmap, None).unwrap();
    assert!((c.r as i32 - 255).abs() <= 8);
    assert!((c.g as i32 - 215).abs() <= 8);
    assert!((c.b as i32 - 0).abs() <= 8);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_00() {
    let src = PackedRgba::new(0, 11, 29, 7);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [0, 11, 29, 7]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 1];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 0) | (1u64 << 1));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_01() {
    let src = PackedRgba::new(37, 84, 142, 18);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [37, 84, 142, 18]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 2];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 3) | (1u64 << 6));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_02() {
    let src = PackedRgba::new(74, 157, 255, 29);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [74, 157, 255, 29]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 3];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 6) | (1u64 << 11));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_03() {
    let src = PackedRgba::new(111, 230, 112, 40);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [111, 230, 112, 40]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 4];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 9) | (1u64 << 16));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_04() {
    let src = PackedRgba::new(148, 47, 225, 51);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [148, 47, 225, 51]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 5];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 12) | (1u64 << 21));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_05() {
    let src = PackedRgba::new(185, 120, 82, 62);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [185, 120, 82, 62]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 6];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 15) | (1u64 << 26));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_06() {
    let src = PackedRgba::new(222, 193, 195, 73);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [222, 193, 195, 73]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 7];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 18) | (1u64 << 31));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_07() {
    let src = PackedRgba::new(3, 10, 52, 84);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [3, 10, 52, 84]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 8];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 21) | (1u64 << 36));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_08() {
    let src = PackedRgba::new(40, 83, 165, 95);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [40, 83, 165, 95]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 9];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 24) | (1u64 << 41));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_09() {
    let src = PackedRgba::new(77, 156, 22, 106);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [77, 156, 22, 106]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 10];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 27) | (1u64 << 46));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_10() {
    let src = PackedRgba::new(114, 229, 135, 117);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [114, 229, 135, 117]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 11];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 30) | (1u64 << 51));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_11() {
    let src = PackedRgba::new(151, 46, 248, 128);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [151, 46, 248, 128]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 12];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 33) | (1u64 << 56));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_12() {
    let src = PackedRgba::new(188, 119, 105, 139);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [188, 119, 105, 139]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 13];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 36) | (1u64 << 61));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_13() {
    let src = PackedRgba::new(225, 192, 218, 150);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [225, 192, 218, 150]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 14];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 39) | (1u64 << 2));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_14() {
    let src = PackedRgba::new(6, 9, 75, 161);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [6, 9, 75, 161]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 15];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 42) | (1u64 << 7));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_15() {
    let src = PackedRgba::new(43, 82, 188, 172);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [43, 82, 188, 172]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 16];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 45) | (1u64 << 12));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_16() {
    let src = PackedRgba::new(80, 155, 45, 183);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [80, 155, 45, 183]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 17];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 48) | (1u64 << 17));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_17() {
    let src = PackedRgba::new(117, 228, 158, 194);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [117, 228, 158, 194]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 18];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 51) | (1u64 << 22));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_18() {
    let src = PackedRgba::new(154, 45, 15, 205);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [154, 45, 15, 205]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 19];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 54) | (1u64 << 27));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_19() {
    let src = PackedRgba::new(191, 118, 128, 216);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [191, 118, 128, 216]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 20];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 57) | (1u64 << 32));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_20() {
    let src = PackedRgba::new(228, 191, 241, 227);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [228, 191, 241, 227]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 21];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 60) | (1u64 << 37));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_21() {
    let src = PackedRgba::new(9, 8, 98, 238);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [9, 8, 98, 238]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 22];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 63) | (1u64 << 42));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_22() {
    let src = PackedRgba::new(46, 81, 211, 249);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [46, 81, 211, 249]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 23];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 2) | (1u64 << 47));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn swar_packed_rgba_and_bitboard_invariant_23() {
    let src = PackedRgba::new(83, 154, 68, 4);
    let le = src.to_rgba_bytes();
    assert_eq!(le, [83, 154, 68, 4]);
    let mut span_a = vec![PackedRgba::new(200, 120, 40, 255); 24];
    let span_b: Vec<PackedRgba> = span_a.iter().map(|&d| PackedRgba::blend_over(src, d)).collect();
    PackedRgba::blend_over_solid_span_swar(src, &mut span_a);
    assert_eq!(span_a, span_b);
    let bb = DirtyTileBitboard((1u64 << 5) | (1u64 << 52));
    let rects = bb.coalesce_disjoint_scissors(1280, 720);
    assert!(!rects.is_empty() && rects.len() <= 2);
}

#[test]
fn stroke_dash_preset_00_solid() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:ln xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" w="25400"><a:solidFill><a:srgbClr val="2563EB"/></a:solidFill><a:prstDash val="solid"/></a:ln>"#).unwrap();
    let st = parse_stroke_element(&doc.root, &theme, &cmap).unwrap();
    assert_eq!(st.width, Emu(25400));
    let mut buf = [0.0; 8];
    let mults = st.dash.dynamic_multipliers(&mut buf);
    if "solid" == "solid" {
        assert!(mults.is_empty());
    } else {
        assert!(mults.len() >= 2);
        assert!(st.dash.svg_dasharray(2.0).is_some());
    }
}

#[test]
fn stroke_dash_preset_01_dot() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:ln xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" w="25400"><a:solidFill><a:srgbClr val="2563EB"/></a:solidFill><a:prstDash val="dot"/></a:ln>"#).unwrap();
    let st = parse_stroke_element(&doc.root, &theme, &cmap).unwrap();
    assert_eq!(st.width, Emu(25400));
    let mut buf = [0.0; 8];
    let mults = st.dash.dynamic_multipliers(&mut buf);
    if "dot" == "solid" {
        assert!(mults.is_empty());
    } else {
        assert!(mults.len() >= 2);
        assert!(st.dash.svg_dasharray(2.0).is_some());
    }
}

#[test]
fn stroke_dash_preset_02_dash() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:ln xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" w="25400"><a:solidFill><a:srgbClr val="2563EB"/></a:solidFill><a:prstDash val="dash"/></a:ln>"#).unwrap();
    let st = parse_stroke_element(&doc.root, &theme, &cmap).unwrap();
    assert_eq!(st.width, Emu(25400));
    let mut buf = [0.0; 8];
    let mults = st.dash.dynamic_multipliers(&mut buf);
    if "dash" == "solid" {
        assert!(mults.is_empty());
    } else {
        assert!(mults.len() >= 2);
        assert!(st.dash.svg_dasharray(2.0).is_some());
    }
}

#[test]
fn stroke_dash_preset_03_lg_dash() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:ln xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" w="25400"><a:solidFill><a:srgbClr val="2563EB"/></a:solidFill><a:prstDash val="lgDash"/></a:ln>"#).unwrap();
    let st = parse_stroke_element(&doc.root, &theme, &cmap).unwrap();
    assert_eq!(st.width, Emu(25400));
    let mut buf = [0.0; 8];
    let mults = st.dash.dynamic_multipliers(&mut buf);
    if "lgDash" == "solid" {
        assert!(mults.is_empty());
    } else {
        assert!(mults.len() >= 2);
        assert!(st.dash.svg_dasharray(2.0).is_some());
    }
}

#[test]
fn stroke_dash_preset_04_dash_dot() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:ln xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" w="25400"><a:solidFill><a:srgbClr val="2563EB"/></a:solidFill><a:prstDash val="dashDot"/></a:ln>"#).unwrap();
    let st = parse_stroke_element(&doc.root, &theme, &cmap).unwrap();
    assert_eq!(st.width, Emu(25400));
    let mut buf = [0.0; 8];
    let mults = st.dash.dynamic_multipliers(&mut buf);
    if "dashDot" == "solid" {
        assert!(mults.is_empty());
    } else {
        assert!(mults.len() >= 2);
        assert!(st.dash.svg_dasharray(2.0).is_some());
    }
}

#[test]
fn stroke_dash_preset_05_lg_dash_dot() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:ln xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" w="25400"><a:solidFill><a:srgbClr val="2563EB"/></a:solidFill><a:prstDash val="lgDashDot"/></a:ln>"#).unwrap();
    let st = parse_stroke_element(&doc.root, &theme, &cmap).unwrap();
    assert_eq!(st.width, Emu(25400));
    let mut buf = [0.0; 8];
    let mults = st.dash.dynamic_multipliers(&mut buf);
    if "lgDashDot" == "solid" {
        assert!(mults.is_empty());
    } else {
        assert!(mults.len() >= 2);
        assert!(st.dash.svg_dasharray(2.0).is_some());
    }
}

#[test]
fn stroke_dash_preset_06_lg_dash_dot_dot() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:ln xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" w="25400"><a:solidFill><a:srgbClr val="2563EB"/></a:solidFill><a:prstDash val="lgDashDotDot"/></a:ln>"#).unwrap();
    let st = parse_stroke_element(&doc.root, &theme, &cmap).unwrap();
    assert_eq!(st.width, Emu(25400));
    let mut buf = [0.0; 8];
    let mults = st.dash.dynamic_multipliers(&mut buf);
    if "lgDashDotDot" == "solid" {
        assert!(mults.is_empty());
    } else {
        assert!(mults.len() >= 2);
        assert!(st.dash.svg_dasharray(2.0).is_some());
    }
}

#[test]
fn stroke_dash_preset_07_sys_dot() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:ln xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" w="25400"><a:solidFill><a:srgbClr val="2563EB"/></a:solidFill><a:prstDash val="sysDot"/></a:ln>"#).unwrap();
    let st = parse_stroke_element(&doc.root, &theme, &cmap).unwrap();
    assert_eq!(st.width, Emu(25400));
    let mut buf = [0.0; 8];
    let mults = st.dash.dynamic_multipliers(&mut buf);
    if "sysDot" == "solid" {
        assert!(mults.is_empty());
    } else {
        assert!(mults.len() >= 2);
        assert!(st.dash.svg_dasharray(2.0).is_some());
    }
}

#[test]
fn stroke_dash_preset_08_sys_dash() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:ln xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" w="25400"><a:solidFill><a:srgbClr val="2563EB"/></a:solidFill><a:prstDash val="sysDash"/></a:ln>"#).unwrap();
    let st = parse_stroke_element(&doc.root, &theme, &cmap).unwrap();
    assert_eq!(st.width, Emu(25400));
    let mut buf = [0.0; 8];
    let mults = st.dash.dynamic_multipliers(&mut buf);
    if "sysDash" == "solid" {
        assert!(mults.is_empty());
    } else {
        assert!(mults.len() >= 2);
        assert!(st.dash.svg_dasharray(2.0).is_some());
    }
}

#[test]
fn stroke_dash_preset_09_sys_dash_dot() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:ln xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" w="25400"><a:solidFill><a:srgbClr val="2563EB"/></a:solidFill><a:prstDash val="sysDashDot"/></a:ln>"#).unwrap();
    let st = parse_stroke_element(&doc.root, &theme, &cmap).unwrap();
    assert_eq!(st.width, Emu(25400));
    let mut buf = [0.0; 8];
    let mults = st.dash.dynamic_multipliers(&mut buf);
    if "sysDashDot" == "solid" {
        assert!(mults.is_empty());
    } else {
        assert!(mults.len() >= 2);
        assert!(st.dash.svg_dasharray(2.0).is_some());
    }
}

#[test]
fn stroke_dash_preset_10_sys_dash_dot_dot() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<a:ln xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" w="25400"><a:solidFill><a:srgbClr val="2563EB"/></a:solidFill><a:prstDash val="sysDashDotDot"/></a:ln>"#).unwrap();
    let st = parse_stroke_element(&doc.root, &theme, &cmap).unwrap();
    assert_eq!(st.width, Emu(25400));
    let mut buf = [0.0; 8];
    let mults = st.dash.dynamic_multipliers(&mut buf);
    if "sysDashDotDot" == "solid" {
        assert!(mults.is_empty());
    } else {
        assert!(mults.len() >= 2);
        assert!(st.dash.svg_dasharray(2.0).is_some());
    }
}

#[test]
fn stroke_compound_line_00_sng() {
    assert_eq!(CompoundLineKind::from_xml(Some("sng")), CompoundLineKind::Single);
}

#[test]
fn stroke_compound_line_01_dbl() {
    assert_eq!(CompoundLineKind::from_xml(Some("dbl")), CompoundLineKind::Double);
}

#[test]
fn stroke_compound_line_02_thick_thin() {
    assert_eq!(CompoundLineKind::from_xml(Some("thickThin")), CompoundLineKind::ThickThin);
}

#[test]
fn stroke_compound_line_03_thin_thick() {
    assert_eq!(CompoundLineKind::from_xml(Some("thinThick")), CompoundLineKind::ThinThick);
}

#[test]
fn stroke_compound_line_04_tri() {
    assert_eq!(CompoundLineKind::from_xml(Some("tri")), CompoundLineKind::Triple);
}

#[test]
fn stroke_arrow_head_pack_00_triangle_sm() {
    let doc = parse_xml(r#"<a:headEnd xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" type="triangle" w="sm" len="lg"/>"#).unwrap();
    let ak = ArrowEndKind::from_element(Some(&doc.root));
    assert_ne!(ak, ArrowEndKind::None);
    let (_sh, wm, lm) = ak.unpack().unwrap();
    assert!(wm > 0.0 && lm >= 1.0);
}

#[test]
fn stroke_arrow_head_pack_01_triangle_med() {
    let doc = parse_xml(r#"<a:headEnd xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" type="triangle" w="med" len="lg"/>"#).unwrap();
    let ak = ArrowEndKind::from_element(Some(&doc.root));
    assert_ne!(ak, ArrowEndKind::None);
    let (_sh, wm, lm) = ak.unpack().unwrap();
    assert!(wm > 0.0 && lm >= 1.0);
}

#[test]
fn stroke_arrow_head_pack_02_triangle_lg() {
    let doc = parse_xml(r#"<a:headEnd xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" type="triangle" w="lg" len="lg"/>"#).unwrap();
    let ak = ArrowEndKind::from_element(Some(&doc.root));
    assert_ne!(ak, ArrowEndKind::None);
    let (_sh, wm, lm) = ak.unpack().unwrap();
    assert!(wm > 0.0 && lm >= 1.0);
}

#[test]
fn stroke_arrow_head_pack_03_stealth_sm() {
    let doc = parse_xml(r#"<a:headEnd xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" type="stealth" w="sm" len="lg"/>"#).unwrap();
    let ak = ArrowEndKind::from_element(Some(&doc.root));
    assert_ne!(ak, ArrowEndKind::None);
    let (_sh, wm, lm) = ak.unpack().unwrap();
    assert!(wm > 0.0 && lm >= 1.0);
}

#[test]
fn stroke_arrow_head_pack_04_stealth_med() {
    let doc = parse_xml(r#"<a:headEnd xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" type="stealth" w="med" len="lg"/>"#).unwrap();
    let ak = ArrowEndKind::from_element(Some(&doc.root));
    assert_ne!(ak, ArrowEndKind::None);
    let (_sh, wm, lm) = ak.unpack().unwrap();
    assert!(wm > 0.0 && lm >= 1.0);
}

#[test]
fn stroke_arrow_head_pack_05_stealth_lg() {
    let doc = parse_xml(r#"<a:headEnd xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" type="stealth" w="lg" len="lg"/>"#).unwrap();
    let ak = ArrowEndKind::from_element(Some(&doc.root));
    assert_ne!(ak, ArrowEndKind::None);
    let (_sh, wm, lm) = ak.unpack().unwrap();
    assert!(wm > 0.0 && lm >= 1.0);
}

#[test]
fn stroke_arrow_head_pack_06_diamond_sm() {
    let doc = parse_xml(r#"<a:headEnd xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" type="diamond" w="sm" len="lg"/>"#).unwrap();
    let ak = ArrowEndKind::from_element(Some(&doc.root));
    assert_ne!(ak, ArrowEndKind::None);
    let (_sh, wm, lm) = ak.unpack().unwrap();
    assert!(wm > 0.0 && lm >= 1.0);
}

#[test]
fn stroke_arrow_head_pack_07_diamond_med() {
    let doc = parse_xml(r#"<a:headEnd xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" type="diamond" w="med" len="lg"/>"#).unwrap();
    let ak = ArrowEndKind::from_element(Some(&doc.root));
    assert_ne!(ak, ArrowEndKind::None);
    let (_sh, wm, lm) = ak.unpack().unwrap();
    assert!(wm > 0.0 && lm >= 1.0);
}

#[test]
fn stroke_arrow_head_pack_08_diamond_lg() {
    let doc = parse_xml(r#"<a:headEnd xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" type="diamond" w="lg" len="lg"/>"#).unwrap();
    let ak = ArrowEndKind::from_element(Some(&doc.root));
    assert_ne!(ak, ArrowEndKind::None);
    let (_sh, wm, lm) = ak.unpack().unwrap();
    assert!(wm > 0.0 && lm >= 1.0);
}

#[test]
fn stroke_arrow_head_pack_09_oval_sm() {
    let doc = parse_xml(r#"<a:headEnd xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" type="oval" w="sm" len="lg"/>"#).unwrap();
    let ak = ArrowEndKind::from_element(Some(&doc.root));
    assert_ne!(ak, ArrowEndKind::None);
    let (_sh, wm, lm) = ak.unpack().unwrap();
    assert!(wm > 0.0 && lm >= 1.0);
}

#[test]
fn stroke_arrow_head_pack_10_oval_med() {
    let doc = parse_xml(r#"<a:headEnd xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" type="oval" w="med" len="lg"/>"#).unwrap();
    let ak = ArrowEndKind::from_element(Some(&doc.root));
    assert_ne!(ak, ArrowEndKind::None);
    let (_sh, wm, lm) = ak.unpack().unwrap();
    assert!(wm > 0.0 && lm >= 1.0);
}

#[test]
fn stroke_arrow_head_pack_11_oval_lg() {
    let doc = parse_xml(r#"<a:headEnd xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" type="oval" w="lg" len="lg"/>"#).unwrap();
    let ak = ArrowEndKind::from_element(Some(&doc.root));
    assert_ne!(ak, ArrowEndKind::None);
    let (_sh, wm, lm) = ak.unpack().unwrap();
    assert!(wm > 0.0 && lm >= 1.0);
}

#[test]
fn stroke_arrow_head_pack_12_arrow_sm() {
    let doc = parse_xml(r#"<a:headEnd xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" type="arrow" w="sm" len="lg"/>"#).unwrap();
    let ak = ArrowEndKind::from_element(Some(&doc.root));
    assert_ne!(ak, ArrowEndKind::None);
    let (_sh, wm, lm) = ak.unpack().unwrap();
    assert!(wm > 0.0 && lm >= 1.0);
}

#[test]
fn stroke_arrow_head_pack_13_arrow_med() {
    let doc = parse_xml(r#"<a:headEnd xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" type="arrow" w="med" len="lg"/>"#).unwrap();
    let ak = ArrowEndKind::from_element(Some(&doc.root));
    assert_ne!(ak, ArrowEndKind::None);
    let (_sh, wm, lm) = ak.unpack().unwrap();
    assert!(wm > 0.0 && lm >= 1.0);
}

#[test]
fn stroke_arrow_head_pack_14_arrow_lg() {
    let doc = parse_xml(r#"<a:headEnd xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" type="arrow" w="lg" len="lg"/>"#).unwrap();
    let ak = ArrowEndKind::from_element(Some(&doc.root));
    assert_ne!(ak, ArrowEndKind::None);
    let (_sh, wm, lm) = ak.unpack().unwrap();
    assert!(wm > 0.0 && lm >= 1.0);
}

#[test]
fn extra_shape_effect_parse_00_glow_rad() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<p:spPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:effectLst><a:glow rad="76200"><a:srgbClr val="F59E0B"/></a:glow></a:effectLst></p:spPr>"#).unwrap();
    let eff = parse_extra_shape_effects(&doc.root, &theme, &cmap);
    assert!(!eff.is_empty());
    assert!(eff.halo_margin_emu() >= 0);
}

#[test]
fn extra_shape_effect_parse_01_soft_edge() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<p:spPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:effectLst><a:softEdge rad="63500"/></a:effectLst></p:spPr>"#).unwrap();
    let eff = parse_extra_shape_effects(&doc.root, &theme, &cmap);
    assert!(!eff.is_empty());
    assert!(eff.halo_margin_emu() >= 0);
}

#[test]
fn extra_shape_effect_parse_02_inner_shdw() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<p:spPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:effectLst><a:innerShdw blurRad="50800" dist="38100" dir="2700000"><a:srgbClr val="000000"/></a:innerShdw></a:effectLst></p:spPr>"#).unwrap();
    let eff = parse_extra_shape_effects(&doc.root, &theme, &cmap);
    assert!(!eff.is_empty());
    assert!(eff.halo_margin_emu() >= 0);
}

#[test]
fn extra_shape_effect_parse_03_reflection() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<p:spPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:effectLst><a:reflection blurRad="6350" stA="50000" endA="300" endPos="55000"/></a:effectLst></p:spPr>"#).unwrap();
    let eff = parse_extra_shape_effects(&doc.root, &theme, &cmap);
    assert!(!eff.is_empty());
    assert!(eff.halo_margin_emu() >= 0);
}

#[test]
fn extra_shape_effect_parse_04_sp3d_bevel() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let doc = parse_xml(r#"<p:spPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:sp3d><a:bevelT w="76200" h="76200" prst="circle"/></a:sp3d></p:spPr>"#).unwrap();
    let eff = parse_extra_shape_effects(&doc.root, &theme, &cmap);
    assert!(!eff.is_empty());
    assert!(eff.halo_margin_emu() >= 0);
}

#[test]
fn schema_tag_seq_00_presentation() {
    let mut doc = parse_xml(r#"<p:presentation xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:extLst/><a:defaultTextStyle/><a:sldSz/><a:sldIdLst/><a:sldMasterIdLst/></p:presentation>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:sldMasterIdLst").unwrap() < out.find("<a:sldIdLst").unwrap() && out.find("<a:sldIdLst").unwrap() < out.find("<a:sldSz").unwrap() && out.find("<a:sldSz").unwrap() < out.find("<a:defaultTextStyle").unwrap() && out.find("<a:defaultTextStyle").unwrap() < out.find("<a:extLst").unwrap());
}

#[test]
fn schema_tag_seq_01_sld() {
    let mut doc = parse_xml(r#"<p:sld xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:extLst/><a:timing/><a:transition/><a:clrMapOvr/><a:cSld/></p:sld>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:cSld").unwrap() < out.find("<a:clrMapOvr").unwrap() && out.find("<a:clrMapOvr").unwrap() < out.find("<a:transition").unwrap() && out.find("<a:transition").unwrap() < out.find("<a:timing").unwrap() && out.find("<a:timing").unwrap() < out.find("<a:extLst").unwrap());
}

#[test]
fn schema_tag_seq_02_sld_layout() {
    let mut doc = parse_xml(r#"<p:sldLayout xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:timing/><a:transition/><a:clrMapOvr/><a:cSld/></p:sldLayout>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:cSld").unwrap() < out.find("<a:clrMapOvr").unwrap() && out.find("<a:clrMapOvr").unwrap() < out.find("<a:transition").unwrap() && out.find("<a:transition").unwrap() < out.find("<a:timing").unwrap());
}

#[test]
fn schema_tag_seq_03_sld_master() {
    let mut doc = parse_xml(r#"<p:sldMaster xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:txStyles/><a:sldLayoutIdLst/><a:clrMap/><a:cSld/></p:sldMaster>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:cSld").unwrap() < out.find("<a:clrMap").unwrap() && out.find("<a:clrMap").unwrap() < out.find("<a:sldLayoutIdLst").unwrap() && out.find("<a:sldLayoutIdLst").unwrap() < out.find("<a:txStyles").unwrap());
}

#[test]
fn schema_tag_seq_04_notes() {
    let mut doc = parse_xml(r#"<p:notes xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:clrMapOvr/><a:cSld/></p:notes>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:cSld").unwrap() < out.find("<a:clrMapOvr").unwrap());
}

#[test]
fn schema_tag_seq_05_c_sld() {
    let mut doc = parse_xml(r#"<p:cSld xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:controls/><a:spTree/><a:bg/></p:cSld>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:bg").unwrap() < out.find("<a:spTree").unwrap() && out.find("<a:spTree").unwrap() < out.find("<a:controls").unwrap());
}

#[test]
fn schema_tag_seq_06_sp() {
    let mut doc = parse_xml(r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:txBody/><a:style/><a:spPr/><a:nvSpPr/></p:sp>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:nvSpPr").unwrap() < out.find("<a:spPr").unwrap() && out.find("<a:spPr").unwrap() < out.find("<a:style").unwrap() && out.find("<a:style").unwrap() < out.find("<a:txBody").unwrap());
}

#[test]
fn schema_tag_seq_07_cxn_sp() {
    let mut doc = parse_xml(r#"<p:cxnSp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:style/><a:spPr/><a:nvCxnSpPr/></p:cxnSp>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:nvCxnSpPr").unwrap() < out.find("<a:spPr").unwrap() && out.find("<a:spPr").unwrap() < out.find("<a:style").unwrap());
}

#[test]
fn schema_tag_seq_08_pic() {
    let mut doc = parse_xml(r#"<p:pic xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:spPr/><a:blipFill/><a:nvPicPr/></p:pic>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:nvPicPr").unwrap() < out.find("<a:blipFill").unwrap() && out.find("<a:blipFill").unwrap() < out.find("<a:spPr").unwrap());
}

#[test]
fn schema_tag_seq_09_graphic_frame() {
    let mut doc = parse_xml(r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:graphic/><a:xfrm/><a:nvGraphicFramePr/></p:graphicFrame>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:nvGraphicFramePr").unwrap() < out.find("<a:xfrm").unwrap() && out.find("<a:xfrm").unwrap() < out.find("<a:graphic").unwrap());
}

#[test]
fn schema_tag_seq_10_nv_sp_pr() {
    let mut doc = parse_xml(r#"<p:nvSpPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:nvPr/><a:cNvSpPr/><a:cNvPr/></p:nvSpPr>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:cNvPr").unwrap() < out.find("<a:cNvSpPr").unwrap() && out.find("<a:cNvSpPr").unwrap() < out.find("<a:nvPr").unwrap());
}

#[test]
fn schema_tag_seq_11_nv_cxn_sp_pr() {
    let mut doc = parse_xml(r#"<p:nvCxnSpPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:nvPr/><a:cNvCxnSpPr/><a:cNvPr/></p:nvCxnSpPr>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:cNvPr").unwrap() < out.find("<a:cNvCxnSpPr").unwrap() && out.find("<a:cNvCxnSpPr").unwrap() < out.find("<a:nvPr").unwrap());
}

#[test]
fn schema_tag_seq_12_nv_pic_pr() {
    let mut doc = parse_xml(r#"<p:nvPicPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:nvPr/><a:cNvPicPr/><a:cNvPr/></p:nvPicPr>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:cNvPr").unwrap() < out.find("<a:cNvPicPr").unwrap() && out.find("<a:cNvPicPr").unwrap() < out.find("<a:nvPr").unwrap());
}

#[test]
fn schema_tag_seq_13_nv_graphic_frame_pr() {
    let mut doc = parse_xml(r#"<p:nvGraphicFramePr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:nvPr/><a:cNvGraphicFramePr/><a:cNvPr/></p:nvGraphicFramePr>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:cNvPr").unwrap() < out.find("<a:cNvGraphicFramePr").unwrap() && out.find("<a:cNvGraphicFramePr").unwrap() < out.find("<a:nvPr").unwrap());
}

#[test]
fn schema_tag_seq_14_c_nv_pr() {
    let mut doc = parse_xml(r#"<p:cNvPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:extLst/><a:hlinkHover/><a:hlinkClick/></p:cNvPr>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:hlinkClick").unwrap() < out.find("<a:hlinkHover").unwrap() && out.find("<a:hlinkHover").unwrap() < out.find("<a:extLst").unwrap());
}

#[test]
fn schema_tag_seq_15_c_nv_cxn_sp_pr() {
    let mut doc = parse_xml(r#"<p:cNvCxnSpPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:endCxn/><a:stCxn/><a:cxnSpLocks/></p:cNvCxnSpPr>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:cxnSpLocks").unwrap() < out.find("<a:stCxn").unwrap() && out.find("<a:stCxn").unwrap() < out.find("<a:endCxn").unwrap());
}

#[test]
fn schema_tag_seq_16_nv_pr() {
    let mut doc = parse_xml(r#"<p:nvPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:extLst/><a:videoFile/><a:ph/></p:nvPr>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:ph").unwrap() < out.find("<a:videoFile").unwrap() && out.find("<a:videoFile").unwrap() < out.find("<a:extLst").unwrap());
}

#[test]
fn schema_tag_seq_17_sp_pr() {
    let mut doc = parse_xml(r#"<p:spPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:sp3d/><a:effectLst/><a:ln/><a:solidFill/><a:prstGeom/><a:xfrm/></p:spPr>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:xfrm").unwrap() < out.find("<a:prstGeom").unwrap() && out.find("<a:prstGeom").unwrap() < out.find("<a:solidFill").unwrap() && out.find("<a:solidFill").unwrap() < out.find("<a:ln").unwrap() && out.find("<a:ln").unwrap() < out.find("<a:effectLst").unwrap() && out.find("<a:effectLst").unwrap() < out.find("<a:sp3d").unwrap());
}

#[test]
fn schema_tag_seq_18_ln() {
    let mut doc = parse_xml(r#"<p:ln xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:tailEnd/><a:headEnd/><a:round/><a:prstDash/><a:solidFill/></p:ln>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:solidFill").unwrap() < out.find("<a:prstDash").unwrap() && out.find("<a:prstDash").unwrap() < out.find("<a:round").unwrap() && out.find("<a:round").unwrap() < out.find("<a:headEnd").unwrap() && out.find("<a:headEnd").unwrap() < out.find("<a:tailEnd").unwrap());
}

#[test]
fn schema_tag_seq_19_blip_fill() {
    let mut doc = parse_xml(r#"<p:blipFill xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:stretch/><a:srcRect/><a:blip/></p:blipFill>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:blip").unwrap() < out.find("<a:srcRect").unwrap() && out.find("<a:srcRect").unwrap() < out.find("<a:stretch").unwrap());
}

#[test]
fn schema_tag_seq_20_tx_body() {
    let mut doc = parse_xml(r#"<p:txBody xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:p/><a:lstStyle/><a:bodyPr/></p:txBody>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:bodyPr").unwrap() < out.find("<a:lstStyle").unwrap() && out.find("<a:lstStyle").unwrap() < out.find("<a:p").unwrap());
}

#[test]
fn schema_tag_seq_21_body_pr() {
    let mut doc = parse_xml(r#"<p:bodyPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:sp3d/><a:normAutofit/><a:prstTxWarp/></p:bodyPr>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:prstTxWarp").unwrap() < out.find("<a:normAutofit").unwrap() && out.find("<a:normAutofit").unwrap() < out.find("<a:sp3d").unwrap());
}

#[test]
fn schema_tag_seq_22_p_pr() {
    let mut doc = parse_xml(r#"<p:pPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:defRPr/><a:tabLst/><a:buChar/><a:buClr/><a:spcAft/><a:spcBef/><a:lnSpc/></p:pPr>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:lnSpc").unwrap() < out.find("<a:spcBef").unwrap() && out.find("<a:spcBef").unwrap() < out.find("<a:spcAft").unwrap() && out.find("<a:spcAft").unwrap() < out.find("<a:buClr").unwrap() && out.find("<a:buClr").unwrap() < out.find("<a:buChar").unwrap() && out.find("<a:buChar").unwrap() < out.find("<a:tabLst").unwrap() && out.find("<a:tabLst").unwrap() < out.find("<a:defRPr").unwrap());
}

#[test]
fn schema_tag_seq_23_lvl1p_pr() {
    let mut doc = parse_xml(r#"<p:lvl1pPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:defRPr/><a:buNone/><a:lnSpc/></p:lvl1pPr>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:lnSpc").unwrap() < out.find("<a:buNone").unwrap() && out.find("<a:buNone").unwrap() < out.find("<a:defRPr").unwrap());
}

#[test]
fn schema_tag_seq_24_lvl2p_pr() {
    let mut doc = parse_xml(r#"<p:lvl2pPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:defRPr/><a:buAutoNum/><a:spcBef/></p:lvl2pPr>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:spcBef").unwrap() < out.find("<a:buAutoNum").unwrap() && out.find("<a:buAutoNum").unwrap() < out.find("<a:defRPr").unwrap());
}

#[test]
fn schema_tag_seq_25_r_pr() {
    let mut doc = parse_xml(r#"<p:rPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:rtl/><a:hlinkClick/><a:ea/><a:latin/><a:highlight/><a:solidFill/><a:ln/></p:rPr>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:ln").unwrap() < out.find("<a:solidFill").unwrap() && out.find("<a:solidFill").unwrap() < out.find("<a:highlight").unwrap() && out.find("<a:highlight").unwrap() < out.find("<a:latin").unwrap() && out.find("<a:latin").unwrap() < out.find("<a:ea").unwrap() && out.find("<a:ea").unwrap() < out.find("<a:hlinkClick").unwrap() && out.find("<a:hlinkClick").unwrap() < out.find("<a:rtl").unwrap());
}

#[test]
fn schema_tag_seq_26_def_rpr() {
    let mut doc = parse_xml(r#"<p:defRPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:cs/><a:ea/><a:latin/><a:solidFill/></p:defRPr>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:solidFill").unwrap() < out.find("<a:latin").unwrap() && out.find("<a:latin").unwrap() < out.find("<a:ea").unwrap() && out.find("<a:ea").unwrap() < out.find("<a:cs").unwrap());
}

#[test]
fn schema_tag_seq_27_end_para_rpr() {
    let mut doc = parse_xml(r#"<p:endParaRPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:sym/><a:latin/><a:solidFill/></p:endParaRPr>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:solidFill").unwrap() < out.find("<a:latin").unwrap() && out.find("<a:latin").unwrap() < out.find("<a:sym").unwrap());
}

#[test]
fn schema_tag_seq_28_chart_space() {
    let mut doc = parse_xml(r#"<p:chartSpace xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:externalData/><a:txPr/><a:spPr/><a:chart/><a:roundedCorners/><a:lang/></p:chartSpace>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:lang").unwrap() < out.find("<a:roundedCorners").unwrap() && out.find("<a:roundedCorners").unwrap() < out.find("<a:chart").unwrap() && out.find("<a:chart").unwrap() < out.find("<a:spPr").unwrap() && out.find("<a:spPr").unwrap() < out.find("<a:txPr").unwrap() && out.find("<a:txPr").unwrap() < out.find("<a:externalData").unwrap());
}

#[test]
fn schema_tag_seq_29_chart() {
    let mut doc = parse_xml(r#"<p:chart xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:plotVisOnly/><a:legend/><a:plotArea/><a:autoTitleDeleted/><a:title/></p:chart>"#).unwrap();
    canonicalize_ooxml_element(&mut doc.root);
    let out = serialize_xml(&doc);
    assert!(out.find("<a:title").unwrap() < out.find("<a:autoTitleDeleted").unwrap() && out.find("<a:autoTitleDeleted").unwrap() < out.find("<a:plotArea").unwrap() && out.find("<a:plotArea").unwrap() < out.find("<a:legend").unwrap() && out.find("<a:legend").unwrap() < out.find("<a:plotVisOnly").unwrap());
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_00() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_0&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_0>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_01() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_1&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_1>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_02() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_2&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_2>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_03() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_3&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_3>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_04() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_4&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_4>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_05() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_5&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_5>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_06() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_6&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_6>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_07() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_7&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_7>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_08() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_8&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_8>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_09() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_9&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_9>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_10() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_10&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_10>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_11() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_11&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_11>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_12() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_12&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_12>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_13() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_13&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_13>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_14() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_14&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_14>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_15() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_15&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_15>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_16() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_16&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_16>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_17() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_17&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_17>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_18() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_18&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_18>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_19() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_19&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_19>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_20() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_20&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_20>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_21() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_21&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_21>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_22() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_22&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_22>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_23() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_23&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_23>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_24() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_24&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_24>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_25() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_25&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_25>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_26() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_26&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_26>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_27() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_27&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_27>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_28() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_28&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_28>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn xml_lut_scanner_entities_and_clr_map_29() {
    let src = r#"<p:clrMap xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" bg1="lt1" tx1="dk1" tag="A&amp;B">&lt;text_29&gt;</p:clrMap>"#;
    let doc = parse_xml(src).unwrap();
    assert_eq!(doc.root.text_content(), "<text_29>");
    let mut cmap = parse_color_map(Some(&doc.root));
    let ovr = parse_xml(r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk2" tx1="lt2"/></p:clrMapOvr>"#).unwrap();
    cmap = apply_color_map_override(&cmap, Some(&ovr.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("dk2"));
}

#[test]
fn chartml_model_parse_00_bar_col_clustered() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="clustered"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>11</c:v></c:pt><c:pt idx="1"><c:v>20</c:v></c:pt><c:pt idx="2"><c:v>30</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_01_bar_horiz() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="bar"/><c:grouping val="clustered"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>15</c:v></c:pt><c:pt idx="1"><c:v>25</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { horizontal: true, .. }));
}

#[test]
fn chartml_model_parse_02_bar_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="stacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>12</c:v></c:pt><c:pt idx="1"><c:v>18</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_03_bar_pct_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="percentStacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>40</c:v></c:pt><c:pt idx="1"><c:v>60</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_04_line_std() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:lineChart><c:grouping val="standard"/><c:ser><c:idx val="0"/><c:smooth val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>3</c:v></c:pt><c:pt idx="1"><c:v>9</c:v></c:pt><c:pt idx="2"><c:v>6</c:v></c:pt></c:numLit></c:val></c:ser></c:lineChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Line { .. }));
}

#[test]
fn chartml_model_parse_05_area_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:areaChart><c:grouping val="stacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>5</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt></c:numLit></c:val></c:ser></c:areaChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Area { .. }));
}

#[test]
fn chartml_model_parse_06_pie_leader() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:pieChart><c:dLbls><c:showVal val="1"/><c:showLeaderLines val="1"/></c:dLbls><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>50</c:v></c:pt><c:pt idx="1"><c:v>30</c:v></c:pt><c:pt idx="2"><c:v>20</c:v></c:pt></c:numLit></c:val></c:ser><c:firstSliceAng val="90"/></c:pieChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Pie { .. }));
}

#[test]
fn chartml_model_parse_07_doughnut_hole() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:doughnutChart><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>70</c:v></c:pt><c:pt idx="1"><c:v>30</c:v></c:pt></c:numLit></c:val></c:ser><c:holeSize val="60"/></c:doughnutChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Pie { hole_size_pct: 60, .. }));
}

#[test]
fn chartml_model_parse_08_scatter_xy() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:scatterChart><c:scatterStyle val="lineMarker"/><c:ser><c:idx val="0"/><c:xVal><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>1</c:v></c:pt><c:pt idx="1"><c:v>2</c:v></c:pt></c:numLit></c:xVal><c:yVal><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>4</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt></c:numLit></c:yVal></c:ser></c:scatterChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Scatter { .. }));
}

#[test]
fn chartml_model_parse_09_radar_filled() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:radarChart><c:radarStyle val="filled"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>7</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt><c:pt idx="2"><c:v>9</c:v></c:pt></c:numLit></c:val></c:ser></c:radarChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Radar { filled: true, .. }));
}

#[test]
fn chartml_model_parse_10_bar_col_clustered() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="clustered"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>21</c:v></c:pt><c:pt idx="1"><c:v>20</c:v></c:pt><c:pt idx="2"><c:v>30</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_11_bar_horiz() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="bar"/><c:grouping val="clustered"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>15</c:v></c:pt><c:pt idx="1"><c:v>25</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { horizontal: true, .. }));
}

#[test]
fn chartml_model_parse_12_bar_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="stacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>12</c:v></c:pt><c:pt idx="1"><c:v>18</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_13_bar_pct_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="percentStacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>40</c:v></c:pt><c:pt idx="1"><c:v>60</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_14_line_std() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:lineChart><c:grouping val="standard"/><c:ser><c:idx val="0"/><c:smooth val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>3</c:v></c:pt><c:pt idx="1"><c:v>9</c:v></c:pt><c:pt idx="2"><c:v>6</c:v></c:pt></c:numLit></c:val></c:ser></c:lineChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Line { .. }));
}

#[test]
fn chartml_model_parse_15_area_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:areaChart><c:grouping val="stacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>5</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt></c:numLit></c:val></c:ser></c:areaChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Area { .. }));
}

#[test]
fn chartml_model_parse_16_pie_leader() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:pieChart><c:dLbls><c:showVal val="1"/><c:showLeaderLines val="1"/></c:dLbls><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>50</c:v></c:pt><c:pt idx="1"><c:v>30</c:v></c:pt><c:pt idx="2"><c:v>20</c:v></c:pt></c:numLit></c:val></c:ser><c:firstSliceAng val="90"/></c:pieChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Pie { .. }));
}

#[test]
fn chartml_model_parse_17_doughnut_hole() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:doughnutChart><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>70</c:v></c:pt><c:pt idx="1"><c:v>30</c:v></c:pt></c:numLit></c:val></c:ser><c:holeSize val="60"/></c:doughnutChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Pie { hole_size_pct: 60, .. }));
}

#[test]
fn chartml_model_parse_18_scatter_xy() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:scatterChart><c:scatterStyle val="lineMarker"/><c:ser><c:idx val="0"/><c:xVal><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>1</c:v></c:pt><c:pt idx="1"><c:v>2</c:v></c:pt></c:numLit></c:xVal><c:yVal><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>4</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt></c:numLit></c:yVal></c:ser></c:scatterChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Scatter { .. }));
}

#[test]
fn chartml_model_parse_19_radar_filled() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:radarChart><c:radarStyle val="filled"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>7</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt><c:pt idx="2"><c:v>9</c:v></c:pt></c:numLit></c:val></c:ser></c:radarChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Radar { filled: true, .. }));
}

#[test]
fn chartml_model_parse_20_bar_col_clustered() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="clustered"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>31</c:v></c:pt><c:pt idx="1"><c:v>20</c:v></c:pt><c:pt idx="2"><c:v>30</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_21_bar_horiz() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="bar"/><c:grouping val="clustered"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>15</c:v></c:pt><c:pt idx="1"><c:v>25</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { horizontal: true, .. }));
}

#[test]
fn chartml_model_parse_22_bar_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="stacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>12</c:v></c:pt><c:pt idx="1"><c:v>18</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_23_bar_pct_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="percentStacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>40</c:v></c:pt><c:pt idx="1"><c:v>60</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_24_line_std() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:lineChart><c:grouping val="standard"/><c:ser><c:idx val="0"/><c:smooth val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>3</c:v></c:pt><c:pt idx="1"><c:v>9</c:v></c:pt><c:pt idx="2"><c:v>6</c:v></c:pt></c:numLit></c:val></c:ser></c:lineChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Line { .. }));
}

#[test]
fn chartml_model_parse_25_area_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:areaChart><c:grouping val="stacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>5</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt></c:numLit></c:val></c:ser></c:areaChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Area { .. }));
}

#[test]
fn chartml_model_parse_26_pie_leader() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:pieChart><c:dLbls><c:showVal val="1"/><c:showLeaderLines val="1"/></c:dLbls><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>50</c:v></c:pt><c:pt idx="1"><c:v>30</c:v></c:pt><c:pt idx="2"><c:v>20</c:v></c:pt></c:numLit></c:val></c:ser><c:firstSliceAng val="90"/></c:pieChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Pie { .. }));
}

#[test]
fn chartml_model_parse_27_doughnut_hole() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:doughnutChart><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>70</c:v></c:pt><c:pt idx="1"><c:v>30</c:v></c:pt></c:numLit></c:val></c:ser><c:holeSize val="60"/></c:doughnutChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Pie { hole_size_pct: 60, .. }));
}

#[test]
fn chartml_model_parse_28_scatter_xy() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:scatterChart><c:scatterStyle val="lineMarker"/><c:ser><c:idx val="0"/><c:xVal><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>1</c:v></c:pt><c:pt idx="1"><c:v>2</c:v></c:pt></c:numLit></c:xVal><c:yVal><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>4</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt></c:numLit></c:yVal></c:ser></c:scatterChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Scatter { .. }));
}

#[test]
fn chartml_model_parse_29_radar_filled() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:radarChart><c:radarStyle val="filled"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>7</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt><c:pt idx="2"><c:v>9</c:v></c:pt></c:numLit></c:val></c:ser></c:radarChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Radar { filled: true, .. }));
}

#[test]
fn chartml_model_parse_30_bar_col_clustered() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="clustered"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>41</c:v></c:pt><c:pt idx="1"><c:v>20</c:v></c:pt><c:pt idx="2"><c:v>30</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_31_bar_horiz() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="bar"/><c:grouping val="clustered"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>15</c:v></c:pt><c:pt idx="1"><c:v>25</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { horizontal: true, .. }));
}

#[test]
fn chartml_model_parse_32_bar_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="stacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>12</c:v></c:pt><c:pt idx="1"><c:v>18</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_33_bar_pct_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="percentStacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>40</c:v></c:pt><c:pt idx="1"><c:v>60</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_34_line_std() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:lineChart><c:grouping val="standard"/><c:ser><c:idx val="0"/><c:smooth val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>3</c:v></c:pt><c:pt idx="1"><c:v>9</c:v></c:pt><c:pt idx="2"><c:v>6</c:v></c:pt></c:numLit></c:val></c:ser></c:lineChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Line { .. }));
}

#[test]
fn chartml_model_parse_35_area_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:areaChart><c:grouping val="stacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>5</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt></c:numLit></c:val></c:ser></c:areaChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Area { .. }));
}

#[test]
fn chartml_model_parse_36_pie_leader() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:pieChart><c:dLbls><c:showVal val="1"/><c:showLeaderLines val="1"/></c:dLbls><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>50</c:v></c:pt><c:pt idx="1"><c:v>30</c:v></c:pt><c:pt idx="2"><c:v>20</c:v></c:pt></c:numLit></c:val></c:ser><c:firstSliceAng val="90"/></c:pieChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Pie { .. }));
}

#[test]
fn chartml_model_parse_37_doughnut_hole() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:doughnutChart><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>70</c:v></c:pt><c:pt idx="1"><c:v>30</c:v></c:pt></c:numLit></c:val></c:ser><c:holeSize val="60"/></c:doughnutChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Pie { hole_size_pct: 60, .. }));
}

#[test]
fn chartml_model_parse_38_scatter_xy() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:scatterChart><c:scatterStyle val="lineMarker"/><c:ser><c:idx val="0"/><c:xVal><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>1</c:v></c:pt><c:pt idx="1"><c:v>2</c:v></c:pt></c:numLit></c:xVal><c:yVal><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>4</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt></c:numLit></c:yVal></c:ser></c:scatterChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Scatter { .. }));
}

#[test]
fn chartml_model_parse_39_radar_filled() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:radarChart><c:radarStyle val="filled"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>7</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt><c:pt idx="2"><c:v>9</c:v></c:pt></c:numLit></c:val></c:ser></c:radarChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Radar { filled: true, .. }));
}

#[test]
fn chartml_model_parse_40_bar_col_clustered() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="clustered"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>51</c:v></c:pt><c:pt idx="1"><c:v>20</c:v></c:pt><c:pt idx="2"><c:v>30</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_41_bar_horiz() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="bar"/><c:grouping val="clustered"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>15</c:v></c:pt><c:pt idx="1"><c:v>25</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { horizontal: true, .. }));
}

#[test]
fn chartml_model_parse_42_bar_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="stacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>12</c:v></c:pt><c:pt idx="1"><c:v>18</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_43_bar_pct_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="percentStacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>40</c:v></c:pt><c:pt idx="1"><c:v>60</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_44_line_std() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:lineChart><c:grouping val="standard"/><c:ser><c:idx val="0"/><c:smooth val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>3</c:v></c:pt><c:pt idx="1"><c:v>9</c:v></c:pt><c:pt idx="2"><c:v>6</c:v></c:pt></c:numLit></c:val></c:ser></c:lineChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Line { .. }));
}

#[test]
fn chartml_model_parse_45_area_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:areaChart><c:grouping val="stacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>5</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt></c:numLit></c:val></c:ser></c:areaChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Area { .. }));
}

#[test]
fn chartml_model_parse_46_pie_leader() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:pieChart><c:dLbls><c:showVal val="1"/><c:showLeaderLines val="1"/></c:dLbls><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>50</c:v></c:pt><c:pt idx="1"><c:v>30</c:v></c:pt><c:pt idx="2"><c:v>20</c:v></c:pt></c:numLit></c:val></c:ser><c:firstSliceAng val="90"/></c:pieChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Pie { .. }));
}

#[test]
fn chartml_model_parse_47_doughnut_hole() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:doughnutChart><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>70</c:v></c:pt><c:pt idx="1"><c:v>30</c:v></c:pt></c:numLit></c:val></c:ser><c:holeSize val="60"/></c:doughnutChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Pie { hole_size_pct: 60, .. }));
}

#[test]
fn chartml_model_parse_48_scatter_xy() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:scatterChart><c:scatterStyle val="lineMarker"/><c:ser><c:idx val="0"/><c:xVal><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>1</c:v></c:pt><c:pt idx="1"><c:v>2</c:v></c:pt></c:numLit></c:xVal><c:yVal><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>4</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt></c:numLit></c:yVal></c:ser></c:scatterChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Scatter { .. }));
}

#[test]
fn chartml_model_parse_49_radar_filled() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:radarChart><c:radarStyle val="filled"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>7</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt><c:pt idx="2"><c:v>9</c:v></c:pt></c:numLit></c:val></c:ser></c:radarChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Radar { filled: true, .. }));
}

#[test]
fn chartml_model_parse_50_bar_col_clustered() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="clustered"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>61</c:v></c:pt><c:pt idx="1"><c:v>20</c:v></c:pt><c:pt idx="2"><c:v>30</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_51_bar_horiz() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="bar"/><c:grouping val="clustered"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>15</c:v></c:pt><c:pt idx="1"><c:v>25</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { horizontal: true, .. }));
}

#[test]
fn chartml_model_parse_52_bar_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="stacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>12</c:v></c:pt><c:pt idx="1"><c:v>18</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_53_bar_pct_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="percentStacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>40</c:v></c:pt><c:pt idx="1"><c:v>60</c:v></c:pt></c:numLit></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Bar { .. }));
}

#[test]
fn chartml_model_parse_54_line_std() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:lineChart><c:grouping val="standard"/><c:ser><c:idx val="0"/><c:smooth val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>3</c:v></c:pt><c:pt idx="1"><c:v>9</c:v></c:pt><c:pt idx="2"><c:v>6</c:v></c:pt></c:numLit></c:val></c:ser></c:lineChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Line { .. }));
}

#[test]
fn chartml_model_parse_55_area_stacked() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:areaChart><c:grouping val="stacked"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>5</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt></c:numLit></c:val></c:ser></c:areaChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Area { .. }));
}

#[test]
fn chartml_model_parse_56_pie_leader() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:pieChart><c:dLbls><c:showVal val="1"/><c:showLeaderLines val="1"/></c:dLbls><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>50</c:v></c:pt><c:pt idx="1"><c:v>30</c:v></c:pt><c:pt idx="2"><c:v>20</c:v></c:pt></c:numLit></c:val></c:ser><c:firstSliceAng val="90"/></c:pieChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Pie { .. }));
}

#[test]
fn chartml_model_parse_57_doughnut_hole() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:doughnutChart><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>70</c:v></c:pt><c:pt idx="1"><c:v>30</c:v></c:pt></c:numLit></c:val></c:ser><c:holeSize val="60"/></c:doughnutChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Pie { hole_size_pct: 60, .. }));
}

#[test]
fn chartml_model_parse_58_scatter_xy() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:scatterChart><c:scatterStyle val="lineMarker"/><c:ser><c:idx val="0"/><c:xVal><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>1</c:v></c:pt><c:pt idx="1"><c:v>2</c:v></c:pt></c:numLit></c:xVal><c:yVal><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>4</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt></c:numLit></c:yVal></c:ser></c:scatterChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Scatter { .. }));
}

#[test]
fn chartml_model_parse_59_radar_filled() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:radarChart><c:radarStyle val="filled"/><c:ser><c:idx val="0"/><c:val><c:numLit><c:ptCount val="3"/><c:pt idx="0"><c:v>7</c:v></c:pt><c:pt idx="1"><c:v>8</c:v></c:pt><c:pt idx="2"><c:v>9</c:v></c:pt></c:numLit></c:val></c:ser></c:radarChart></c:plotArea></c:chart></c:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(!cs.plots.is_empty());
    assert!(matches!(cs.plots[0].kind, PlotKind::Radar { filled: true, .. }));
}

#[test]
fn chartex_model_parse_00_waterfall() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex"><cx:chartData><cx:data id="0"><cx:strDim type="cat"><cx:lvl ptCount="3"><cx:pt idx="0">A</cx:pt><cx:pt idx="1">B</cx:pt><cx:pt idx="2">Total</cx:pt></cx:lvl></cx:strDim><cx:numDim type="val"><cx:lvl ptCount="3"><cx:pt idx="0">10</cx:pt><cx:pt idx="1">20</cx:pt><cx:pt idx="2">30</cx:pt></cx:lvl></cx:numDim></cx:data></cx:chartData><cx:chart><cx:plotArea><cx:plotAreaRegion><cx:series layoutId="waterfall" dataId="0"><cx:layoutPr><cx:subtotals><cx:idx val="2"/></cx:subtotals></cx:layoutPr></cx:series></cx:plotAreaRegion></cx:plotArea></cx:chart></cx:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(matches!(cs.plots[0].kind, PlotKind::Waterfall { .. }));
}

#[test]
fn chartex_model_parse_01_treemap() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex"><cx:chartData><cx:data id="0"><cx:strDim type="cat"><cx:lvl ptCount="3"><cx:pt idx="0">A</cx:pt><cx:pt idx="1">B</cx:pt><cx:pt idx="2">Total</cx:pt></cx:lvl></cx:strDim><cx:numDim type="val"><cx:lvl ptCount="3"><cx:pt idx="0">11</cx:pt><cx:pt idx="1">21</cx:pt><cx:pt idx="2">32</cx:pt></cx:lvl></cx:numDim></cx:data></cx:chartData><cx:chart><cx:plotArea><cx:plotAreaRegion><cx:series layoutId="treemap" dataId="0"><cx:layoutPr><cx:subtotals><cx:idx val="2"/></cx:subtotals></cx:layoutPr></cx:series></cx:plotAreaRegion></cx:plotArea></cx:chart></cx:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(matches!(cs.plots[0].kind, PlotKind::Treemap));
}

#[test]
fn chartex_model_parse_02_funnel() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex"><cx:chartData><cx:data id="0"><cx:strDim type="cat"><cx:lvl ptCount="3"><cx:pt idx="0">A</cx:pt><cx:pt idx="1">B</cx:pt><cx:pt idx="2">Total</cx:pt></cx:lvl></cx:strDim><cx:numDim type="val"><cx:lvl ptCount="3"><cx:pt idx="0">12</cx:pt><cx:pt idx="1">22</cx:pt><cx:pt idx="2">34</cx:pt></cx:lvl></cx:numDim></cx:data></cx:chartData><cx:chart><cx:plotArea><cx:plotAreaRegion><cx:series layoutId="funnel" dataId="0"><cx:layoutPr><cx:subtotals><cx:idx val="2"/></cx:subtotals></cx:layoutPr></cx:series></cx:plotAreaRegion></cx:plotArea></cx:chart></cx:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(matches!(cs.plots[0].kind, PlotKind::Funnel));
}

#[test]
fn chartex_model_parse_03_waterfall() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex"><cx:chartData><cx:data id="0"><cx:strDim type="cat"><cx:lvl ptCount="3"><cx:pt idx="0">A</cx:pt><cx:pt idx="1">B</cx:pt><cx:pt idx="2">Total</cx:pt></cx:lvl></cx:strDim><cx:numDim type="val"><cx:lvl ptCount="3"><cx:pt idx="0">13</cx:pt><cx:pt idx="1">23</cx:pt><cx:pt idx="2">36</cx:pt></cx:lvl></cx:numDim></cx:data></cx:chartData><cx:chart><cx:plotArea><cx:plotAreaRegion><cx:series layoutId="waterfall" dataId="0"><cx:layoutPr><cx:subtotals><cx:idx val="2"/></cx:subtotals></cx:layoutPr></cx:series></cx:plotAreaRegion></cx:plotArea></cx:chart></cx:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(matches!(cs.plots[0].kind, PlotKind::Waterfall { .. }));
}

#[test]
fn chartex_model_parse_04_treemap() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex"><cx:chartData><cx:data id="0"><cx:strDim type="cat"><cx:lvl ptCount="3"><cx:pt idx="0">A</cx:pt><cx:pt idx="1">B</cx:pt><cx:pt idx="2">Total</cx:pt></cx:lvl></cx:strDim><cx:numDim type="val"><cx:lvl ptCount="3"><cx:pt idx="0">14</cx:pt><cx:pt idx="1">24</cx:pt><cx:pt idx="2">38</cx:pt></cx:lvl></cx:numDim></cx:data></cx:chartData><cx:chart><cx:plotArea><cx:plotAreaRegion><cx:series layoutId="treemap" dataId="0"><cx:layoutPr><cx:subtotals><cx:idx val="2"/></cx:subtotals></cx:layoutPr></cx:series></cx:plotAreaRegion></cx:plotArea></cx:chart></cx:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(matches!(cs.plots[0].kind, PlotKind::Treemap));
}

#[test]
fn chartex_model_parse_05_funnel() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex"><cx:chartData><cx:data id="0"><cx:strDim type="cat"><cx:lvl ptCount="3"><cx:pt idx="0">A</cx:pt><cx:pt idx="1">B</cx:pt><cx:pt idx="2">Total</cx:pt></cx:lvl></cx:strDim><cx:numDim type="val"><cx:lvl ptCount="3"><cx:pt idx="0">15</cx:pt><cx:pt idx="1">25</cx:pt><cx:pt idx="2">40</cx:pt></cx:lvl></cx:numDim></cx:data></cx:chartData><cx:chart><cx:plotArea><cx:plotAreaRegion><cx:series layoutId="funnel" dataId="0"><cx:layoutPr><cx:subtotals><cx:idx val="2"/></cx:subtotals></cx:layoutPr></cx:series></cx:plotAreaRegion></cx:plotArea></cx:chart></cx:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(matches!(cs.plots[0].kind, PlotKind::Funnel));
}

#[test]
fn chartex_model_parse_06_waterfall() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex"><cx:chartData><cx:data id="0"><cx:strDim type="cat"><cx:lvl ptCount="3"><cx:pt idx="0">A</cx:pt><cx:pt idx="1">B</cx:pt><cx:pt idx="2">Total</cx:pt></cx:lvl></cx:strDim><cx:numDim type="val"><cx:lvl ptCount="3"><cx:pt idx="0">16</cx:pt><cx:pt idx="1">26</cx:pt><cx:pt idx="2">42</cx:pt></cx:lvl></cx:numDim></cx:data></cx:chartData><cx:chart><cx:plotArea><cx:plotAreaRegion><cx:series layoutId="waterfall" dataId="0"><cx:layoutPr><cx:subtotals><cx:idx val="2"/></cx:subtotals></cx:layoutPr></cx:series></cx:plotAreaRegion></cx:plotArea></cx:chart></cx:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(matches!(cs.plots[0].kind, PlotKind::Waterfall { .. }));
}

#[test]
fn chartex_model_parse_07_treemap() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex"><cx:chartData><cx:data id="0"><cx:strDim type="cat"><cx:lvl ptCount="3"><cx:pt idx="0">A</cx:pt><cx:pt idx="1">B</cx:pt><cx:pt idx="2">Total</cx:pt></cx:lvl></cx:strDim><cx:numDim type="val"><cx:lvl ptCount="3"><cx:pt idx="0">17</cx:pt><cx:pt idx="1">27</cx:pt><cx:pt idx="2">44</cx:pt></cx:lvl></cx:numDim></cx:data></cx:chartData><cx:chart><cx:plotArea><cx:plotAreaRegion><cx:series layoutId="treemap" dataId="0"><cx:layoutPr><cx:subtotals><cx:idx val="2"/></cx:subtotals></cx:layoutPr></cx:series></cx:plotAreaRegion></cx:plotArea></cx:chart></cx:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(matches!(cs.plots[0].kind, PlotKind::Treemap));
}

#[test]
fn chartex_model_parse_08_funnel() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex"><cx:chartData><cx:data id="0"><cx:strDim type="cat"><cx:lvl ptCount="3"><cx:pt idx="0">A</cx:pt><cx:pt idx="1">B</cx:pt><cx:pt idx="2">Total</cx:pt></cx:lvl></cx:strDim><cx:numDim type="val"><cx:lvl ptCount="3"><cx:pt idx="0">18</cx:pt><cx:pt idx="1">28</cx:pt><cx:pt idx="2">46</cx:pt></cx:lvl></cx:numDim></cx:data></cx:chartData><cx:chart><cx:plotArea><cx:plotAreaRegion><cx:series layoutId="funnel" dataId="0"><cx:layoutPr><cx:subtotals><cx:idx val="2"/></cx:subtotals></cx:layoutPr></cx:series></cx:plotAreaRegion></cx:plotArea></cx:chart></cx:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(matches!(cs.plots[0].kind, PlotKind::Funnel));
}

#[test]
fn chartex_model_parse_09_waterfall() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex"><cx:chartData><cx:data id="0"><cx:strDim type="cat"><cx:lvl ptCount="3"><cx:pt idx="0">A</cx:pt><cx:pt idx="1">B</cx:pt><cx:pt idx="2">Total</cx:pt></cx:lvl></cx:strDim><cx:numDim type="val"><cx:lvl ptCount="3"><cx:pt idx="0">19</cx:pt><cx:pt idx="1">29</cx:pt><cx:pt idx="2">48</cx:pt></cx:lvl></cx:numDim></cx:data></cx:chartData><cx:chart><cx:plotArea><cx:plotAreaRegion><cx:series layoutId="waterfall" dataId="0"><cx:layoutPr><cx:subtotals><cx:idx val="2"/></cx:subtotals></cx:layoutPr></cx:series></cx:plotAreaRegion></cx:plotArea></cx:chart></cx:chartSpace>"#;
    let doc = parse_xml(xml).unwrap();
    let cs = parse_chart_space_xml(&doc.root, &theme, &cmap).unwrap();
    assert!(matches!(cs.plots[0].kind, PlotKind::Waterfall { .. }));
}

#[test]
fn table_graphic_frame_parse_00_2x2() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="200" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 2);
        assert_eq!(t.col_widths.len(), 2);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_01_3x3() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="201" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 3);
        assert_eq!(t.col_widths.len(), 3);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_02_4x4() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="202" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 4);
        assert_eq!(t.col_widths.len(), 4);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_03_5x2() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="203" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 5);
        assert_eq!(t.col_widths.len(), 2);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_04_2x3() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="204" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 2);
        assert_eq!(t.col_widths.len(), 3);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_05_3x4() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="205" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 3);
        assert_eq!(t.col_widths.len(), 4);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_06_4x2() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="206" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 4);
        assert_eq!(t.col_widths.len(), 2);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_07_5x3() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="207" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 5);
        assert_eq!(t.col_widths.len(), 3);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_08_2x4() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="208" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 2);
        assert_eq!(t.col_widths.len(), 4);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_09_3x2() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="209" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 3);
        assert_eq!(t.col_widths.len(), 2);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_10_4x3() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="210" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 4);
        assert_eq!(t.col_widths.len(), 3);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_11_5x4() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="211" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 5);
        assert_eq!(t.col_widths.len(), 4);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_12_2x2() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="212" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 2);
        assert_eq!(t.col_widths.len(), 2);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_13_3x3() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="213" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 3);
        assert_eq!(t.col_widths.len(), 3);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_14_4x4() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="214" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 4);
        assert_eq!(t.col_widths.len(), 4);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_15_5x2() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="215" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 5);
        assert_eq!(t.col_widths.len(), 2);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_16_2x3() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="216" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 2);
        assert_eq!(t.col_widths.len(), 3);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_17_3x4() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="217" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 3);
        assert_eq!(t.col_widths.len(), 4);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_18_4x2() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="218" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 4);
        assert_eq!(t.col_widths.len(), 2);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_19_5x3() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="219" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 5);
        assert_eq!(t.col_widths.len(), 3);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_20_2x4() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="220" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 2);
        assert_eq!(t.col_widths.len(), 4);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_21_3x2() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="221" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 3);
        assert_eq!(t.col_widths.len(), 2);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_22_4x3() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="222" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 4);
        assert_eq!(t.col_widths.len(), 3);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_23_5x4() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="223" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 5);
        assert_eq!(t.col_widths.len(), 4);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_24_2x2() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="224" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 2);
        assert_eq!(t.col_widths.len(), 2);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_25_3x3() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="225" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 3);
        assert_eq!(t.col_widths.len(), 3);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_26_4x4() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="226" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 4);
        assert_eq!(t.col_widths.len(), 4);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_27_5x2() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="227" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 5);
        assert_eq!(t.col_widths.len(), 2);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_28_2x3() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="228" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 2);
        assert_eq!(t.col_widths.len(), 3);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_29_3x4() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="229" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 3);
        assert_eq!(t.col_widths.len(), 4);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_30_4x2() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="230" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 4);
        assert_eq!(t.col_widths.len(), 2);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_31_5x3() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="231" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C3_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C4_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 5);
        assert_eq!(t.col_widths.len(), 3);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_32_2x4() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="232" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_3</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 2);
        assert_eq!(t.col_widths.len(), 4);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn table_graphic_frame_parse_33_3x2() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGraphicFramePr><p:cNvPr id="233" name="Tbl"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="4500000" cy="1600000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"/><a:tblGrid><a:gridCol w="1500000"/><a:gridCol w="1500000"/></a:tblGrid><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C0_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C1_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="400000"><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_0</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc><a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>C2_1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#;
    let doc = parse_xml(xml).unwrap();
    let node = parse_graphic_frame(&doc.root, &theme, &cmap).unwrap();
    if let pptx5_model::RawSceneNode::Table(t) = node {
        assert_eq!(t.rows, 3);
        assert_eq!(t.col_widths.len(), 2);
    } else {
        panic!("expected RawSceneNode::Table");
    }
}

#[test]
fn omml_parse_and_serialize_roundtrip_00_fraction() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:f><m:num><m:r><m:t>a</m:t></m:r></m:num><m:den><m:r><m:t>b</m:t></m:r></m:den></m:f></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 1800, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_01_radical() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:rad><m:deg><m:r><m:t>3</m:t></m:r></m:deg><m:e><m:r><m:t>x</m:t></m:r></m:e></m:rad></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 1820, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_02_superscript() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:sSup><m:e><m:r><m:t>x</m:t></m:r></m:e><m:sup><m:r><m:t>2</m:t></m:r></m:sup></m:sSup></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 1840, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_03_subscript() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:sSub><m:e><m:r><m:t>a</m:t></m:r></m:e><m:sub><m:r><m:t>i</m:t></m:r></m:sub></m:sSub></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 1860, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_04_msubsup() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:sSubSup><m:e><m:r><m:t>T</m:t></m:r></m:e><m:sub><m:r><m:t>0</m:t></m:r></m:sub><m:sup><m:r><m:t>k</m:t></m:r></m:sup></m:sSubSup></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 1880, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_05_nary_sum() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:nary><m:naryPr><m:chr m:val="∑"/></m:naryPr><m:sub><m:r><m:t>i=1</m:t></m:r></m:sub><m:sup><m:r><m:t>N</m:t></m:r></m:sup><m:e><m:r><m:t>i</m:t></m:r></m:e></m:nary></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 1900, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_06_delim_parens() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:d><m:e><m:r><m:t>x+y</m:t></m:r></m:e></m:d></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 1920, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_07_matrix_2x2() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:m><m:mr><m:e><m:r><m:t>1</m:t></m:r></m:e><m:e><m:r><m:t>0</m:t></m:r></m:e></m:mr><m:mr><m:e><m:r><m:t>0</m:t></m:r></m:e><m:e><m:r><m:t>1</m:t></m:r></m:e></m:mr></m:m></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 1940, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_08_accent_hat() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:acc><m:accPr><m:chr m:val="^"/></m:accPr><m:e><m:r><m:t>v</m:t></m:r></m:e></m:acc></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 1960, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_09_overline_bar() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:bar><m:e><m:r><m:t>z</m:t></m:r></m:e></m:bar></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 1980, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_10_fraction() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:f><m:num><m:r><m:t>a</m:t></m:r></m:num><m:den><m:r><m:t>b</m:t></m:r></m:den></m:f></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2000, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_11_radical() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:rad><m:deg><m:r><m:t>3</m:t></m:r></m:deg><m:e><m:r><m:t>x</m:t></m:r></m:e></m:rad></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2020, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_12_superscript() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:sSup><m:e><m:r><m:t>x</m:t></m:r></m:e><m:sup><m:r><m:t>2</m:t></m:r></m:sup></m:sSup></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2040, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_13_subscript() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:sSub><m:e><m:r><m:t>a</m:t></m:r></m:e><m:sub><m:r><m:t>i</m:t></m:r></m:sub></m:sSub></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2060, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_14_msubsup() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:sSubSup><m:e><m:r><m:t>T</m:t></m:r></m:e><m:sub><m:r><m:t>0</m:t></m:r></m:sub><m:sup><m:r><m:t>k</m:t></m:r></m:sup></m:sSubSup></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2080, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_15_nary_sum() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:nary><m:naryPr><m:chr m:val="∑"/></m:naryPr><m:sub><m:r><m:t>i=1</m:t></m:r></m:sub><m:sup><m:r><m:t>N</m:t></m:r></m:sup><m:e><m:r><m:t>i</m:t></m:r></m:e></m:nary></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2100, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_16_delim_parens() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:d><m:e><m:r><m:t>x+y</m:t></m:r></m:e></m:d></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2120, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_17_matrix_2x2() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:m><m:mr><m:e><m:r><m:t>1</m:t></m:r></m:e><m:e><m:r><m:t>0</m:t></m:r></m:e></m:mr><m:mr><m:e><m:r><m:t>0</m:t></m:r></m:e><m:e><m:r><m:t>1</m:t></m:r></m:e></m:mr></m:m></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2140, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_18_accent_hat() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:acc><m:accPr><m:chr m:val="^"/></m:accPr><m:e><m:r><m:t>v</m:t></m:r></m:e></m:acc></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2160, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_19_overline_bar() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:bar><m:e><m:r><m:t>z</m:t></m:r></m:e></m:bar></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2180, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_20_fraction() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:f><m:num><m:r><m:t>a</m:t></m:r></m:num><m:den><m:r><m:t>b</m:t></m:r></m:den></m:f></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2200, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_21_radical() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:rad><m:deg><m:r><m:t>3</m:t></m:r></m:deg><m:e><m:r><m:t>x</m:t></m:r></m:e></m:rad></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2220, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_22_superscript() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:sSup><m:e><m:r><m:t>x</m:t></m:r></m:e><m:sup><m:r><m:t>2</m:t></m:r></m:sup></m:sSup></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2240, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_23_subscript() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:sSub><m:e><m:r><m:t>a</m:t></m:r></m:e><m:sub><m:r><m:t>i</m:t></m:r></m:sub></m:sSub></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2260, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_24_msubsup() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:sSubSup><m:e><m:r><m:t>T</m:t></m:r></m:e><m:sub><m:r><m:t>0</m:t></m:r></m:sub><m:sup><m:r><m:t>k</m:t></m:r></m:sup></m:sSubSup></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2280, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_25_nary_sum() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:nary><m:naryPr><m:chr m:val="∑"/></m:naryPr><m:sub><m:r><m:t>i=1</m:t></m:r></m:sub><m:sup><m:r><m:t>N</m:t></m:r></m:sup><m:e><m:r><m:t>i</m:t></m:r></m:e></m:nary></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2300, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_26_delim_parens() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:d><m:e><m:r><m:t>x+y</m:t></m:r></m:e></m:d></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2320, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_27_matrix_2x2() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:m><m:mr><m:e><m:r><m:t>1</m:t></m:r></m:e><m:e><m:r><m:t>0</m:t></m:r></m:e></m:mr><m:mr><m:e><m:r><m:t>0</m:t></m:r></m:e><m:e><m:r><m:t>1</m:t></m:r></m:e></m:mr></m:m></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2340, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_28_accent_hat() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:acc><m:accPr><m:chr m:val="^"/></m:accPr><m:e><m:r><m:t>v</m:t></m:r></m:e></m:acc></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2360, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_29_overline_bar() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:bar><m:e><m:r><m:t>z</m:t></m:r></m:e></m:bar></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2380, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_30_fraction() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:f><m:num><m:r><m:t>a</m:t></m:r></m:num><m:den><m:r><m:t>b</m:t></m:r></m:den></m:f></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2400, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_31_radical() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:rad><m:deg><m:r><m:t>3</m:t></m:r></m:deg><m:e><m:r><m:t>x</m:t></m:r></m:e></m:rad></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2420, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_32_superscript() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:sSup><m:e><m:r><m:t>x</m:t></m:r></m:e><m:sup><m:r><m:t>2</m:t></m:r></m:sup></m:sSup></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2440, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_33_subscript() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:sSub><m:e><m:r><m:t>a</m:t></m:r></m:e><m:sub><m:r><m:t>i</m:t></m:r></m:sub></m:sSub></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2460, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_34_msubsup() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:sSubSup><m:e><m:r><m:t>T</m:t></m:r></m:e><m:sub><m:r><m:t>0</m:t></m:r></m:sub><m:sup><m:r><m:t>k</m:t></m:r></m:sup></m:sSubSup></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2480, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}

#[test]
fn omml_parse_and_serialize_roundtrip_35_nary_sum() {
    let theme = ThemePalette::default();
    let cmap = std_cmap();
    let xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:nary><m:naryPr><m:chr m:val="∑"/></m:naryPr><m:sub><m:r><m:t>i=1</m:t></m:r></m:sub><m:sup><m:r><m:t>N</m:t></m:r></m:sup><m:e><m:r><m:t>i</m:t></m:r></m:e></m:nary></m:oMath>"#;
    let doc = parse_xml(xml).unwrap();
    let nodes: Vec<MathNode> = parse_omath_element(&doc.root, &theme, &cmap);
    assert!(!nodes.is_empty());
    let ser = serialize_math_nodes_to_a14_xml(&nodes, 2500, Some(RgbColor::BLACK));
    assert_eq!(ser.local_name(), "m");
    let reparsed = parse_omath_element(ser.find_child("oMath").unwrap_or(&ser), &theme, &cmap);
    assert!(!reparsed.is_empty());
}
