//! Comprehensive behavioral integration tests for `pptx5-model`:
//! - Spreadsheet cell coordinates, ranges, and formula evaluation (`formula_eval`)
//! - Custom number format codes and Excel serial date conversion (`numfmt`)
//! - Office MathML AST parsing and `a14:m` round-trip serialization (`omath`)
//! - All 74 built-in Office table style GUIDs and XML serialization (`predefined_table_styles`)
//! - All 62 3D cameras, 27 light rigs, 12 bevels, 15 materials, and Mat4x4 projection (`scene3d`)
//! - All 54 preset patterns, dashes, arrowheads, gradients, and blip crops/tiles (`fills_strokes`)
//! - Perceptual OKLab / CIELAB / Delta-E 2000 / WCAG contrast & theme palettes (`theme_cascade`)
//! - ChartML parsing, ECMA-376 single-series auto-title inheritance, and ChartDataArena (`chart`)
//! - Table flags, borders, graphicFrame parsing, text style helpers, and `Affine2D`.

use pptx5_model::predefined_table_styles::{
    list_builtin_table_styles_by_family, resolve_builtin_table_style_guid_by_name,
};
use pptx5_model::{
    builtin_table_style_registry, dark_inverted_color_map, default_ooxml_color_map, delta_e_2000,
    excel_serial_to_ymd_hms, format_auto_number, format_general_number,
    generate_harmonious_accent_palette, lerp_oklab, lookup_builtin_table_style_meta,
    lookup_preset_color, lookup_system_color, map_symbol_pua_bullet, oklab_to_rgb,
    parse_blip_filter_chain, parse_chart_space_xml, parse_color_map, parse_extra_shape_effects,
    parse_fill_from_container, parse_graphic_frame, parse_omath_element, parse_outer_shadow,
    parse_stroke_element, parse_three_d_properties, pattern_bitboard_8x8,
    resolve_accessible_theme_text_color, resolve_theme_font_alias, rgb_to_cielab, rgb_to_oklab,
    sample_pattern_bit, serialize_math_nodes_to_a14_xml, serialize_table_styles_part_xml,
    synthesize_predefined_table_style, wcag_contrast_ratio, wcag_relative_luminance, Affine2D,
    ArrowEndKind, ArrowEndSize, ArrowShape, AxisFlags, Bar3DShape, BevelPresetType, BlipFilter,
    BorderMask, BorderSet, BuiltinTableFamily, Camera3DSpec, CellCoord, CellFlags, CellRange,
    ChartDataArena, ChartFlags, ChartSheetGrid, CompoundLineKind, CropRectPct, DashPreset, Emu,
    FillStyle, GradientKind, LightRigDirection, LightRigSpec, LightRigType, Mat4x4, MathNode,
    NumFmtFormatter, OverlayBlendMode, PlotKind, PresetCameraType, PresetMaterialType,
    RawTableStylesXml, RectAlign, RgbColor, Rotation3D, SeriesFlags, StrokeStyle, TableFlags,
    ThemePalette, TileFlipMode, ALL_12_BEVEL_PRESETS, ALL_15_MATERIALS, ALL_27_LIGHT_RIGS,
    ALL_54_PRESET_PATTERNS, ALL_62_PRESET_CAMERAS, BUILTIN_OFFICE_TABLE_STYLES, PRESET_COLOR_TABLE,
    SYSTEM_COLOR_DEFAULTS,
};
use pptx5_xml::parse_xml;

#[test]
fn formula_eval_a1_coords_and_formatting_roundtrip() {
    assert_eq!(
        CellCoord::parse_a1("A1"),
        Some(CellCoord { col: 0, row: 0 })
    );
    assert_eq!(
        CellCoord::parse_a1("$B$3"),
        Some(CellCoord { col: 1, row: 2 })
    );
    assert_eq!(
        CellCoord::parse_a1("AA10"),
        Some(CellCoord { col: 26, row: 9 })
    );
    assert_eq!(
        CellCoord::parse_a1("C4"),
        Some(CellCoord { col: 2, row: 3 })
    );
    assert_eq!(CellCoord::parse_a1("A0"), None);
    assert_eq!(CellCoord::parse_a1("123"), None);

    for (col, row, expected) in [(0, 0, "A1"), (25, 0, "Z1"), (26, 0, "AA1"), (27, 4, "AB5")] {
        let c = CellCoord { col, row };
        assert_eq!(c.format_a1(), expected);
        assert_eq!(CellCoord::parse_a1(&c.format_a1()), Some(c));
    }
}

#[test]
fn formula_eval_ranges_and_spreadsheet_functions() {
    let range = CellRange::parse("A1:B3").expect("range");
    assert_eq!(range.iter_coords().len(), 6);
    assert!(CellRange::parse("bad_range").is_none());

    let mut grid = ChartSheetGrid::default();
    assert!(grid.set("A1", 10.0));
    assert!(grid.set("A2", 20.0));
    assert!(grid.set("A3", 30.0));
    assert!(grid.set("B1", 5.0));
    assert!(grid.set("B2", 15.0));
    assert!(grid.set("B3", 25.0));

    assert_eq!(grid.collect_range(range).len(), 6);
    assert!((grid.eval_formula("=SUM(A1:A3)").expect("sum") - 60.0).abs() < 1e-9);
    assert!((grid.eval_formula("=AVERAGE(A1:A3)").expect("avg") - 20.0).abs() < 1e-9);
    assert!((grid.eval_formula("=MIN(B1:B3)").expect("min") - 5.0).abs() < 1e-9);
    assert!((grid.eval_formula("=MAX(B1:B3)").expect("max") - 25.0).abs() < 1e-9);
    assert!((grid.eval_formula("=COUNT(A1:B3)").expect("count") - 6.0).abs() < 1e-9);
    assert!(
        (grid
            .eval_formula("=(A1 + A2) * B1 / 5 - 10")
            .expect("arith")
            - 20.0)
            .abs()
            < 1e-9
    );
    assert!(
        grid.eval_formula("=1/0").is_err(),
        "division by zero must fail closed"
    );
}

#[test]
fn numfmt_general_currency_percent_and_multi_section_colors() {
    assert_eq!(format_general_number(0.0), "0");
    assert_eq!(format_general_number(42.0), "42");
    assert_eq!(format_general_number(-3.5), "-3.5");
    assert_eq!(NumFmtFormatter::format_value(0.25, None, true).text, "25%");
    assert_eq!(
        NumFmtFormatter::format_value(1234.56, Some("#,##0.00"), false).text,
        "1,234.56"
    );
    assert_eq!(
        NumFmtFormatter::format_value(0.125, Some("0.0%"), false).text,
        "12.5%"
    );
    let neg_colored =
        NumFmtFormatter::format_value(-42.0, Some("$#,##0;[Red]($#,##0);\"-\""), false);
    assert!(neg_colored.text.contains("42"));
    assert_eq!(
        neg_colored.override_color,
        Some(RgbColor { r: 255, g: 0, b: 0 })
    );
    let zero_section = NumFmtFormatter::format_value(0.0, Some("#,##0;(#,##0);\"zero\""), false);
    assert_eq!(zero_section.text, "zero");

    let sci = NumFmtFormatter::format_value(12345.0, Some("0.00E+00"), false);
    assert!(sci.text.contains('E') || sci.text.contains('e'));
}

#[test]
fn numfmt_excel_serial_date_and_time_formatting() {
    let (y, m, d, hh, mm, ss) = excel_serial_to_ymd_hms(45292.5);
    assert_eq!((y, m, d), (2024, 1, 1));
    assert_eq!((hh, mm, ss), (12, 0, 0));

    let dt = NumFmtFormatter::format_value(45292.0, Some("yyyy-mm-dd"), false);
    assert_eq!(dt.text, "2024-01-01");

    let (y2, m2, d2, _, _, _) = excel_serial_to_ymd_hms(1.0);
    assert_eq!((y2, m2, d2), (1900, 1, 1));
}

#[test]
fn omath_parses_fractions_radicals_scripts_matrices_and_roundtrips_a14_xml() {
    let xml = r#"
    <m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math">
      <m:f>
        <m:num><m:r><m:t>a</m:t></m:r><m:r><m:t>+</m:t></m:r><m:r><m:t>b</m:t></m:r></m:num>
        <m:den><m:rad><m:deg><m:r><m:t>3</m:t></m:r></m:deg><m:e><m:r><m:t>x</m:t></m:r></m:e></m:rad></m:den>
      </m:f>
      <m:sSup>
        <m:e><m:r><m:t>y</m:t></m:r></m:e>
        <m:sup><m:r><m:t>2</m:t></m:r></m:sup>
      </m:sSup>
      <m:d>
        <m:dPr><m:begChr m:val="["/><m:endChr m:val="]"/></m:dPr>
        <m:e><m:m><m:mr><m:e><m:r><m:t>1</m:t></m:r></m:e><m:e><m:r><m:t>0</m:t></m:r></m:e></m:mr></m:m></m:e>
      </m:d>
    </m:oMath>
    "#;
    let doc = parse_xml(xml).expect("parse omath");
    let theme = ThemePalette::default();
    let cmap = default_ooxml_color_map();
    let nodes = parse_omath_element(&doc.root, &theme, &cmap);
    assert_eq!(nodes.len(), 3);
    assert!(matches!(nodes[0], MathNode::Fraction { .. }));
    assert!(matches!(nodes[1], MathNode::Script { sup: Some(_), .. }));
    assert!(matches!(nodes[2], MathNode::Delimiter { .. }));

    let a14 = serialize_math_nodes_to_a14_xml(&nodes, 1_800, Some(RgbColor::BLACK));
    assert_eq!(a14.local_name(), "m");
    let xml_out = pptx5_xml::serialize_xml(&pptx5_xml::XmlDocument {
        declaration: None,
        root: a14,
    });
    assert!(xml_out.contains("oMath"));
    assert!(xml_out.contains("m:f"));
    assert!(xml_out.contains("m:rad"));
    assert!(xml_out.contains("m:sSup"));
    assert!(xml_out.contains("m:m"));
}

#[test]
fn predefined_table_styles_cover_all_78_guids_and_ooxml_serialization() {
    let reg = builtin_table_style_registry();
    assert_eq!(reg.len(), 78);
    assert_eq!(BUILTIN_OFFICE_TABLE_STYLES.len(), 78);

    let theme = ThemePalette::default();
    let cmap = default_ooxml_color_map();
    let mut synthesized_defs = Vec::with_capacity(reg.len());

    for meta in reg {
        let found = lookup_builtin_table_style_meta(meta.guid).expect("guid lookup");
        assert_eq!(found.guid, meta.guid);
        let lower = meta.guid.to_ascii_lowercase();
        assert!(
            lookup_builtin_table_style_meta(&lower).is_some(),
            "GUID lookup must be case-insensitive for {}",
            meta.guid
        );
        let resolved_by_name = resolve_builtin_table_style_guid_by_name(meta.display_name);
        assert_eq!(resolved_by_name, Some(meta.guid));

        let def = synthesize_predefined_table_style(meta.guid, &theme, &cmap);
        assert_eq!(def.style_id, meta.guid);
        let el = def.to_ooxml_element();
        assert_eq!(el.local_name(), "tblStyle");
        synthesized_defs.push(def);
    }

    let all_families = [
        BuiltinTableFamily::NoStyleNoGrid,
        BuiltinTableFamily::TableGrid,
        BuiltinTableFamily::ThemedStyle1,
        BuiltinTableFamily::ThemedStyle2,
        BuiltinTableFamily::LightStyle1,
        BuiltinTableFamily::LightStyle2,
        BuiltinTableFamily::LightStyle3,
        BuiltinTableFamily::MediumStyle1,
        BuiltinTableFamily::MediumStyle2,
        BuiltinTableFamily::MediumStyle3,
        BuiltinTableFamily::MediumStyle4,
        BuiltinTableFamily::DarkStyle1,
        BuiltinTableFamily::DarkStyle2,
    ];
    let family_sum: usize = all_families
        .iter()
        .map(|&f| list_builtin_table_styles_by_family(f).len())
        .sum();
    assert_eq!(family_sum, 78);

    let guids: Vec<&str> = reg[..4].iter().map(|m| m.guid).collect();
    let styles_el = serialize_table_styles_part_xml(&guids, reg[0].guid, &theme, &cmap);
    let styles_xml = RawTableStylesXml::from_xml(&styles_el);
    assert_eq!(styles_xml.default_style_id.as_deref(), Some(reg[0].guid));
    let resolved = styles_xml.resolve_style(Some(reg[0].guid), &theme, &cmap);
    assert_eq!(resolved.style_id, reg[0].guid);
}

#[test]
fn scene3d_exhaustive_62_cameras_and_mat4x4_projection() {
    assert_eq!(ALL_62_PRESET_CAMERAS.len(), 62);
    for cam_kind in ALL_62_PRESET_CAMERAS {
        let name = cam_kind.xml_name();
        assert_eq!(PresetCameraType::from_xml(name), cam_kind);
        let (lat, lon, rev, fov, (ox, oy)) = cam_kind.default_angles_deg_and_fov();
        assert!(lat.is_finite() && lon.is_finite() && rev.is_finite());
        assert!(fov.is_finite() && (0.0..=120.0).contains(&fov));
        assert!(ox.is_finite() && oy.is_finite());

        let spec = Camera3DSpec {
            preset: cam_kind,
            fov_60k: None,
            zoom_100k: 100_000,
            rot_override: None,
        };
        let m = Mat4x4::from_camera(&spec);
        let (px, py, pz) = m.project_point_centered(&spec, 50.0, 25.0, 10.0, 200.0);
        assert!(px.is_finite() && py.is_finite() && pz.is_finite());
    }

    let front = Camera3DSpec {
        preset: PresetCameraType::OrthographicFront,
        fov_60k: None,
        zoom_100k: 100_000,
        rot_override: None,
    };
    assert!(front.is_identity_front());

    let rotated = Camera3DSpec {
        preset: PresetCameraType::PerspectiveFront,
        fov_60k: Some(2_700_000),
        zoom_100k: 100_000,
        rot_override: Some(Rotation3D {
            lat_60k: 1_800_000,
            lon_60k: 1_200_000,
            rev_60k: 0,
        }),
    };
    assert!(!rotated.is_identity_front());
    let (_, _, _, fov, _) = rotated.resolved_angles_and_fov();
    assert!((fov - 45.0).abs() < 1e-6);

    let r = Mat4x4::rotation_x(0.4)
        .mul(&Mat4x4::rotation_y(-0.7))
        .mul(&Mat4x4::rotation_z(1.1));
    let (vx, vy, vz) = r.transform_vec3(3.0, 4.0, 12.0);
    let norm = (vx * vx + vy * vy + vz * vz).sqrt();
    assert!(
        (norm - 13.0).abs() < 1e-9,
        "3D rotation must preserve Euclidean norm"
    );
    assert_eq!(
        Mat4x4::IDENTITY.transform_vec3(7.0, -2.0, 5.0),
        (7.0, -2.0, 5.0)
    );
}

#[test]
fn scene3d_exhaustive_27_light_rigs_12_bevels_and_15_materials() {
    assert_eq!(ALL_27_LIGHT_RIGS.len(), 27);
    for rig in ALL_27_LIGHT_RIGS {
        for dir in [
            LightRigDirection::Top,
            LightRigDirection::TopLeft,
            LightRigDirection::Right,
            LightRigDirection::BottomRight,
        ] {
            let spec = LightRigSpec {
                rig,
                dir,
                rot_override: None,
            };
            let eval = spec.evaluate();
            assert!(eval.light_count >= 1);
            assert!(eval.ambient[0] >= 0.0 && eval.ambient[0] <= 1.0);
            assert!(dir.azimuth_angle_rad().is_finite());
        }
    }
    assert_eq!(LightRigType::from_xml("threePt"), LightRigType::ThreePt);

    assert_eq!(ALL_12_BEVEL_PRESETS.len(), 12);
    for bevel in ALL_12_BEVEL_PRESETS {
        for step in 0..=10 {
            let d = (step as f64) / 10.0;
            let (h, slope) = bevel.eval_height_and_slope(d);
            assert!(h.is_finite() && slope.is_finite());
        }
    }
    assert_eq!(
        BevelPresetType::from_xml(Some("circle")),
        BevelPresetType::Circle
    );

    assert_eq!(ALL_15_MATERIALS.len(), 15);
    for mat in ALL_15_MATERIALS {
        let c = mat.coefficients();
        assert!(c.ambient >= 0.0 && c.diffuse >= 0.0 && c.specular >= 0.0 && c.shininess >= 1.0);
    }
    assert_eq!(
        PresetMaterialType::from_xml(Some("metal")),
        PresetMaterialType::Metal
    );
}

#[test]
fn scene3d_and_blip_filter_chain_xml_parsing() {
    let sp_xml = r#"
    <p:spPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"
            xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">
      <a:scene3d>
        <a:camera prst="isometricTopUp" fov="2700000"/>
        <a:lightRig rig="threePt" dir="tl"/>
      </a:scene3d>
      <a:sp3d extrusionH="127000" contourW="25400" prstMaterial="plastic">
        <a:bevelT w="76200" h="38100" prst="circle"/>
        <a:extrusionClr><a:srgbClr val="336699"/></a:extrusionClr>
        <a:contourClr><a:srgbClr val="112233"/></a:contourClr>
      </a:sp3d>
    </p:spPr>
    "#;
    let doc = parse_xml(sp_xml).expect("parse spPr 3d");
    let theme = ThemePalette::default();
    let cmap = default_ooxml_color_map();
    let td = parse_three_d_properties(&doc.root, &theme, &cmap).expect("active 3d props");
    assert!(td.is_active());
    assert_eq!(td.extrusion_h, Emu(127_000));
    assert_eq!(td.contour_w, Emu(25_400));
    assert_eq!(td.material, PresetMaterialType::Plastic);
    assert!(td.top_bevel.is_some());

    let blip_xml = r#"
    <a:blip xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">
      <a:grayscl/>
      <a:lum bright="15000" contrast="-10000"/>
      <a:alphaModFix amt="75000"/>
      <a:duotone><a:srgbClr val="000000"/><a:srgbClr val="4488CC"/></a:duotone>
      <a:clrChange>
        <a:clrFrom><a:srgbClr val="FFFFFF"/></a:clrFrom>
        <a:clrTo><a:srgbClr val="FFFFFF"><a:alpha val="0"/></a:srgbClr></a:clrTo>
      </a:clrChange>
      <a:fillOverlay blend="mult"><a:solidFill><a:srgbClr val="FFCC00"/></a:solidFill></a:fillOverlay>
    </a:blip>
    "#;
    let bdoc = parse_xml(blip_xml).expect("parse blip filters");
    let chain = parse_blip_filter_chain(&bdoc.root, &theme, &cmap, None);
    assert_eq!(chain.len(), 6);
    assert!(matches!(chain[0], BlipFilter::Grayscale));
    assert!(matches!(chain[1], BlipFilter::Luminance { .. }));
    assert!(matches!(chain[2], BlipFilter::AlphaModFix { .. }));
    assert!(matches!(chain[3], BlipFilter::Duotone { .. }));
    assert!(matches!(chain[4], BlipFilter::ClrChange { .. }));
    assert!(matches!(
        chain[5],
        BlipFilter::FillOverlay {
            blend: OverlayBlendMode::Mult,
            ..
        }
    ));
}

#[test]
fn fills_strokes_all_54_pattern_bitboards_and_orientation_invariants() {
    assert_eq!(ALL_54_PRESET_PATTERNS.len(), 54);
    for prst in ALL_54_PRESET_PATTERNS {
        let bb = pattern_bitboard_8x8(prst);
        let ones = bb.count_ones();
        assert!(
            ones > 0 && ones < 64,
            "pattern '{}' bitboard must mix fg and bg bits (got {})",
            prst,
            ones
        );
        let mut sampled_ones = 0u32;
        for y in 0..8 {
            for x in 0..8 {
                if sample_pattern_bit(bb, x, y) {
                    sampled_ones += 1;
                }
            }
        }
        assert_eq!(sampled_ones, ones);
    }

    assert_eq!(pattern_bitboard_8x8("ltHorz").count_ones(), 16);
    assert_eq!(pattern_bitboard_8x8("dkHorz").count_ones(), 32);
    assert_eq!(pattern_bitboard_8x8("ltVert").count_ones(), 16);
    assert_eq!(pattern_bitboard_8x8("dkVert").count_ones(), 32);
    assert!(
        pattern_bitboard_8x8("smGrid").count_ones() > pattern_bitboard_8x8("lgGrid").count_ones()
    );
}

#[test]
fn fills_strokes_dashes_arrows_gradients_shadows_and_effects_xml() {
    for name in [
        "solid",
        "dot",
        "dash",
        "lgDash",
        "dashDot",
        "lgDashDot",
        "lgDashDotDot",
        "sysDash",
        "sysDot",
        "sysDashDot",
        "sysDashDotDot",
    ] {
        let d = DashPreset::from_xml(Some(name));
        let mut buf = [0.0f64; 8];
        let dyn_m = d.dynamic_multipliers(&mut buf);
        assert_eq!(dyn_m, d.multipliers());
        if name == "solid" {
            assert!(d.svg_dasharray(2.0).is_none());
        } else {
            assert!(d.svg_dasharray(2.0).is_some());
        }
    }

    let arr_xml = parse_xml(r#"<a:tailEnd type="stealth" w="lg" len="sm"/>"#).expect("arrow");
    let kind = ArrowEndKind::from_element(Some(&arr_xml.root));
    let (shape, wm, lm) = kind.unpack().expect("unpack arrow");
    assert_eq!(shape, ArrowShape::Stealth);
    assert!(wm > lm);
    assert_eq!(ArrowEndSize::from_xml(Some("lg")).multiplier(), wm);
    assert_eq!(ArrowEndKind::from_xml(Some("none")).unpack(), None);

    assert_eq!(
        CompoundLineKind::from_xml(Some("dbl")),
        CompoundLineKind::Double
    );
    assert_eq!(TileFlipMode::from_xml(Some("xy")), TileFlipMode::XY);
    assert_eq!(
        RectAlign::from_xml(Some("ctr")).anchor_factors(),
        (0.5, 0.5)
    );
    let crop_doc = parse_xml(r#"<a:srcRect l="10000" t="0" r="20000" b="5000"/>"#).expect("crop");
    let crop = CropRectPct::from_xml(&crop_doc.root);
    assert!(!crop.is_identity());

    let theme = ThemePalette::default();
    let cmap = default_ooxml_color_map();
    let grad_doc = parse_xml(
        r#"<p:spPr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"
                    xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">
             <a:gradFill>
               <a:gsLst>
                 <a:gs pos="0"><a:srgbClr val="112233"/></a:gs>
                 <a:gs pos="100000"><a:srgbClr val="AABBCC"/></a:gs>
               </a:gsLst>
               <a:lin ang="5400000" scaled="1"/>
             </a:gradFill>
             <a:ln w="25400">
               <a:solidFill><a:srgbClr val="224466"/></a:solidFill>
               <a:prstDash val="dashDot"/>
               <a:tailEnd type="triangle" w="med" len="med"/>
             </a:ln>
             <a:effectLst>
               <a:outerShdw blurRad="50800" dist="38100" dir="2700000"><a:srgbClr val="000000"><a:alpha val="40000"/></a:srgbClr></a:outerShdw>
               <a:glow rad="63500"><a:srgbClr val="FF9900"/></a:glow>
               <a:softEdge rad="25400"/>
             </a:effectLst>
           </p:spPr>"#,
    )
    .expect("parse spPr");
    match parse_fill_from_container(&grad_doc.root, &theme, &cmap) {
        Some(FillStyle::Gradient { stops, kind }) => {
            assert_eq!(stops.len(), 2);
            assert!(matches!(kind, GradientKind::Linear { .. }));
        }
        other => panic!("expected gradient fill, got {:?}", other),
    }
    let ln_el = grad_doc.root.find_child("ln").expect("ln");
    let stroke = parse_stroke_element(ln_el, &theme, &cmap).expect("stroke");
    assert_eq!(stroke.width, Emu(25_400));
    assert_eq!(stroke.dash, DashPreset::DashDot);
    assert!(stroke.tail_end.unpack().is_some());

    let shdw_el = grad_doc
        .root
        .find_child("effectLst")
        .and_then(|e| e.find_child("outerShdw"))
        .expect("outerShdw");
    let shdw = parse_outer_shadow(shdw_el, &theme, &cmap).expect("outer shadow");
    assert_eq!(shdw.blur_rad, Emu(50_800));
    let extra = parse_extra_shape_effects(&grad_doc.root, &theme, &cmap);
    assert!(!extra.is_empty());
    assert!(extra.halo_margin_emu() >= 63_500);
}

#[test]
fn theme_cascade_oklab_cielab_delta_e_wcag_and_preset_tables() {
    let black = RgbColor::BLACK;
    let white = RgbColor::WHITE;
    let blue = RgbColor {
        r: 30,
        g: 100,
        b: 220,
    };

    assert!(delta_e_2000(blue, blue) < 1e-6);
    assert!(delta_e_2000(black, white) > 95.0);
    let lab = rgb_to_cielab(white);
    assert!((lab.l - 100.0).abs() < 0.5);

    for c in [
        black,
        white,
        blue,
        RgbColor {
            r: 220,
            g: 50,
            b: 40,
        },
        RgbColor {
            r: 40,
            g: 180,
            b: 90,
        },
    ] {
        let rt = oklab_to_rgb(rgb_to_oklab(c));
        assert!((rt.r as i32 - c.r as i32).abs() <= 1);
        assert!((rt.g as i32 - c.g as i32).abs() <= 1);
        assert!((rt.b as i32 - c.b as i32).abs() <= 1);
    }

    assert_eq!(lerp_oklab(black, white, 0.0), black);
    assert_eq!(lerp_oklab(black, white, 1.0), white);
    let mid = lerp_oklab(black, white, 0.5);
    assert!(mid.r > 80 && mid.r < 180);

    assert!((wcag_relative_luminance(black) - 0.0).abs() < 1e-6);
    assert!((wcag_relative_luminance(white) - 1.0).abs() < 1e-6);
    assert!((wcag_contrast_ratio(white, black) - 21.0).abs() < 0.05);

    let theme = ThemePalette::default();
    let cmap = default_ooxml_color_map();
    let inv = dark_inverted_color_map();
    assert_eq!(inv.get("bg1").map(String::as_str), Some("dk1"));
    assert_eq!(
        resolve_accessible_theme_text_color(RgbColor::BLACK, &theme, &cmap),
        RgbColor::WHITE
    );
    assert_eq!(
        resolve_accessible_theme_text_color(RgbColor::WHITE, &theme, &cmap),
        RgbColor::BLACK
    );

    let palette = generate_harmonious_accent_palette(blue, 6);
    assert_eq!(palette.len(), 6);
    assert!(PRESET_COLOR_TABLE.len() >= 140);
    assert!(SYSTEM_COLOR_DEFAULTS.len() >= 25);
    assert_eq!(
        lookup_preset_color("crimson"),
        Some(RgbColor {
            r: 220,
            g: 20,
            b: 60
        })
    );
    assert!(lookup_system_color("windowText").is_some());
}

#[test]
fn chart_space_xml_parses_single_series_auto_title_and_data_arena() {
    let chart_xml = r#"
    <c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"
                  xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">
      <c:chart>
        <c:title><c:overlay val="0"/></c:title>
        <c:autoTitleDeleted val="0"/>
        <c:plotArea>
          <c:lineChart>
            <c:grouping val="standard"/>
            <c:ser>
              <c:idx val="0"/><c:order val="0"/>
              <c:tx><c:v>Quarterly Sales</c:v></c:tx>
              <c:cat><c:strLit><c:pt idx="0"><c:v>Q1</c:v></c:pt><c:pt idx="1"><c:v>Q2</c:v></c:pt></c:strLit></c:cat>
              <c:val><c:numLit><c:pt idx="0"><c:v>10.5</c:v></c:pt><c:pt idx="1"><c:v>22.0</c:v></c:pt></c:numLit></c:val>
            </c:ser>
            <c:axId val="1"/><c:axId val="2"/>
          </c:lineChart>
          <c:catAx><c:axId val="1"/><c:axPos val="b"/><c:crossAx val="2"/></c:catAx>
          <c:valAx><c:axId val="2"/><c:axPos val="l"/><c:majorGridlines/><c:crossAx val="1"/></c:valAx>
        </c:plotArea>
        <c:legend><c:legendPos val="r"/></c:legend>
      </c:chart>
    </c:chartSpace>
    "#;
    let doc = parse_xml(chart_xml).expect("parse chart xml");
    let theme = ThemePalette::default();
    let cmap = parse_color_map(None);
    let chart = parse_chart_space_xml(&doc.root, &theme, &cmap).expect("chart model");

    let title = chart.title.as_ref().expect("auto title inherited");
    assert_eq!(title.text, "Quarterly Sales");
    assert!(chart.flags.has(ChartFlags::HAS_LEGEND));
    assert!(!chart.flags.has(ChartFlags::AUTO_TITLE_DELETED));
    assert_eq!(chart.plots.len(), 1);
    assert!(matches!(chart.plots[0].kind, PlotKind::Line { .. }));
    assert_eq!(chart.plots[0].series.len(), 1);
    let ser = &chart.plots[0].series[0];
    assert_eq!(chart.arena.categories_of(ser.cat_slice), &["Q1", "Q2"]);
    assert_eq!(chart.arena.values_of(ser.y_slice), &[10.5, 22.0]);
    assert_eq!(chart.axes.len(), 2);
    assert!(chart.axes[1].flags.has(AxisFlags::MAJOR_GRIDLINES));
    assert_eq!(Bar3DShape::from_xml(Some("cylinder")), Bar3DShape::Cylinder);

    let mut arena = ChartDataArena::default();
    let vs = arena.push_values(&[1.0, 2.5, 3.0]);
    let cs = arena.push_categories(&["A".to_string(), "B".to_string()]);
    assert_eq!(arena.values_of(vs), &[1.0, 2.5, 3.0]);
    assert_eq!(arena.categories_of(cs), &["A", "B"]);
}

#[test]
fn table_flags_borders_graphic_frame_text_helpers_and_affine2d() {
    let mut tf = TableFlags::default();
    tf.set(TableFlags::FIRST_ROW, true);
    tf.set(TableFlags::BAND_ROW, true);
    assert!(tf.has(TableFlags::FIRST_ROW) && tf.has(TableFlags::BAND_ROW));
    tf.set(TableFlags::BAND_ROW, false);
    assert!(!tf.has(TableFlags::BAND_ROW));

    let mut cf = CellFlags::default();
    assert!(!cf.is_merged_continuation());
    cf.set(CellFlags::H_MERGE, true);
    assert!(cf.is_merged_continuation());

    let mut sf = SeriesFlags::default();
    sf.set(SeriesFlags::SMOOTH, true);
    sf.set(SeriesFlags::EXPLICIT_NO_LINE, true);
    assert!(sf.has(SeriesFlags::SMOOTH) && sf.has(SeriesFlags::EXPLICIT_NO_LINE));

    let mut bs = BorderSet::default();
    let red_stroke = StrokeStyle::solid(RgbColor { r: 200, g: 0, b: 0 }, Emu(12_700));
    bs.set_slot(BorderMask::TOP, Some(red_stroke));
    bs.set_slot(BorderMask::BOTTOM, None);
    assert!(bs.get_slot(BorderMask::TOP).flatten().is_some());
    assert_eq!(bs.get_slot(BorderMask::BOTTOM), Some(None));
    assert_eq!(bs.get_slot(BorderMask::LEFT), None);

    let gf_xml = r#"
    <p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"
                    xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">
      <p:nvGraphicFramePr><p:cNvPr id="7" name="Table 7"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr>
      <p:xfrm><a:off x="914400" y="914400"/><a:ext cx="4572000" cy="1828800"/></p:xfrm>
      <a:graphic>
        <a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table">
          <a:tbl>
            <a:tblPr firstRow="1" bandRow="1"/>
            <a:tblGrid><a:gridCol w="2286000"/><a:gridCol w="2286000"/></a:tblGrid>
            <a:tr h="914400">
              <a:tc><a:txBody><a:bodyPr/><a:p><a:r><a:t>H1</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc>
              <a:tc><a:txBody><a:bodyPr/><a:p><a:r><a:t>H2</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc>
            </a:tr>
            <a:tr h="914400">
              <a:tc gridSpan="2"><a:txBody><a:bodyPr/><a:p><a:r><a:t>Merged</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc>
              <a:tc hMerge="1"><a:txBody><a:bodyPr/><a:p/></a:txBody><a:tcPr/></a:tc>
            </a:tr>
          </a:tbl>
        </a:graphicData>
      </a:graphic>
    </p:graphicFrame>
    "#;
    let gf_doc = parse_xml(gf_xml).expect("parse graphicFrame");
    let theme = ThemePalette::default();
    let cmap = default_ooxml_color_map();
    let node = parse_graphic_frame(&gf_doc.root, &theme, &cmap).expect("table node");
    match node {
        pptx5_model::RawSceneNode::Table(tbl) => {
            assert_eq!(tbl.rows, 2);
            assert_eq!(tbl.cols, 2);
            assert_eq!(tbl.col_widths.len(), 2);
            assert_eq!(tbl.row_heights.len(), 2);
            assert_eq!(tbl.cells.len(), 4);
            assert_eq!(tbl.cells[2].grid_span, 2);
            assert!(tbl.cells[3].flags.is_merged_continuation());
        }
        other => panic!("expected RawSceneNode::Table, got {:?}", other),
    }

    assert_eq!(format_auto_number("arabicPeriod", 3), "3.");
    assert_eq!(format_auto_number("romanUcPeriod", 4), "IV.");
    assert_eq!(format_auto_number("alphaLcParenR", 2), "b)");
    assert_eq!(map_symbol_pua_bullet('\u{F0A7}', Some("Wingdings")), '▪');
    assert_eq!(resolve_theme_font_alias("+mj-lt", &theme), theme.major_font);
    assert_eq!(resolve_theme_font_alias("+mn-lt", &theme), theme.minor_font);
    assert_eq!(resolve_theme_font_alias("Arial", &theme), "Arial");

    let a = Affine2D::translation(100.0, 250.0)
        .then(&Affine2D::rotation_rad(0.5))
        .then(&Affine2D::scale(2.0, 0.5));
    let inv = a.inverse().expect("invertible");
    let (x, y) = a.apply(12.0, -7.0);
    let (rx, ry) = inv.apply(x, y);
    assert!((rx - 12.0).abs() < 1e-6 && (ry + 7.0).abs() < 1e-6);
}
