//! Genuine deep OOXML Model, Pattern Bitboard, Predefined Table Styles (DarkStyle1/LightStyle1),
//! Perceptual Color Space (CIE Lab / OKLab / CIEDE2000 / WCAG 2.1), Chart Formula Evaluator,
//! and SWAR 8-Byte XML Scanner test suite.

use pptx5_model::{
    builtin_table_style_registry, dark_inverted_color_map, default_ooxml_color_map, delta_e_2000,
    generate_harmonious_accent_palette, lerp_oklab, oklab_to_rgb, parse_chart_space_xml,
    parse_omath_element, pattern_bitboard_8x8, resolve_accessible_theme_text_color, rgb_to_cielab,
    rgb_to_oklab, sample_pattern_bit, synthesize_predefined_table_style, wcag_contrast_ratio,
    CellCoord, CellRange, ChartSheetGrid, FillStyle, RgbColor, TableRegion, ThemePalette,
    ALL_54_PRESET_PATTERNS,
};
use pptx5_xml::{
    byte_offset_to_line_col, canonicalize_ooxml_element, decode_xml_entities_fast,
    parse_hex_rgb24_fast, parse_i64_fast, parse_xml, prescan_xml_swar, swar_find_any3,
    swar_find_byte, swar_find_either2, swar_skip_ws, TagBloom64,
};

#[test]
fn all_54_pattern_bitboards_have_distinct_structure_and_exact_bit_sampling() {
    assert_eq!(ALL_54_PRESET_PATTERNS.len(), 54);
    let mut distinct_masks = std::collections::HashSet::new();
    for &pat in &ALL_54_PRESET_PATTERNS {
        let mask = pattern_bitboard_8x8(pat);
        assert_ne!(mask, 0, "pattern {} must set at least one texel", pat);
        distinct_masks.insert(mask);
        // Verify sample_pattern_bit wraps modulo 8 identically to bitboard bits
        let mut set_count = 0u32;
        for y in 0..8 {
            for x in 0..8 {
                let b0 = sample_pattern_bit(mask, x, y);
                let b1 = sample_pattern_bit(mask, x + 8, y + 16);
                assert_eq!(b0, b1);
                if b0 {
                    set_count += 1;
                }
            }
        }
        assert_eq!(set_count, mask.count_ones());
    }
    assert!(
        distinct_masks.len() >= 48,
        "expected >= 48 unique pattern masks, got {}",
        distinct_masks.len()
    );
}

#[test]
fn predefined_table_styles_resolve_dark_style_1_and_light_style_1_accurately() {
    let theme = ThemePalette::default();
    let cmap = default_ooxml_color_map();

    // Verify Dark Style 1 ({E8034E78-7F5D-4C2E-B375-FC64B27BC917}): black firstRow/lastRow + white text, gray nwCell + white text
    let dark1 =
        synthesize_predefined_table_style("{E8034E78-7F5D-4C2E-B375-FC64B27BC917}", &theme, &cmap);
    let frow = dark1.parts[TableRegion::FirstRow as usize]
        .as_ref()
        .expect("DarkStyle1 firstRow");
    assert_eq!(frow.fill, Some(FillStyle::solid_opaque(RgbColor::BLACK)));
    assert_eq!(frow.text_color, Some(RgbColor::WHITE));
    let lrow = dark1.parts[TableRegion::LastRow as usize]
        .as_ref()
        .expect("DarkStyle1 lastRow");
    assert_eq!(lrow.fill, Some(FillStyle::solid_opaque(RgbColor::BLACK)));
    assert_eq!(lrow.text_color, Some(RgbColor::WHITE));
    let nw = dark1.parts[TableRegion::NwCell as usize]
        .as_ref()
        .expect("DarkStyle1 nwCell");
    assert_eq!(nw.text_color, Some(RgbColor::WHITE));

    // Verify Light Style 1 Accent 2 ({0E3FDE45-AF77-4B5C-9715-49D594BDF05E}): black bold header text
    let light1 =
        synthesize_predefined_table_style("{0E3FDE45-AF77-4B5C-9715-49D594BDF05E}", &theme, &cmap);
    let lf = light1.parts[TableRegion::FirstRow as usize]
        .as_ref()
        .expect("LightStyle1 firstRow");
    assert_eq!(lf.text_color, Some(RgbColor::BLACK));
    assert_eq!(lf.bold, Some(true));

    // Verify all 78 built-in Office styles synthesize cleanly
    assert_eq!(builtin_table_style_registry().len(), 78);
    for meta in builtin_table_style_registry() {
        let def = synthesize_predefined_table_style(meta.guid, &theme, &cmap);
        assert!(def.parts[TableRegion::WholeTbl as usize].is_some());
    }
}

#[test]
fn perceptual_color_spaces_ciede2000_oklab_and_wcag_contrast_invariants() {
    let white = RgbColor::WHITE;
    let black = RgbColor::BLACK;
    let blue = RgbColor {
        r: 68,
        g: 114,
        b: 196,
    };

    // WCAG contrast: white vs black == 21:1, identical == 1:1
    assert!((wcag_contrast_ratio(white, black) - 21.0).abs() < 0.01);
    assert!((wcag_contrast_ratio(blue, blue) - 1.0).abs() < 1e-6);

    // CIEDE2000 identity, symmetry, and perceptual ordering
    assert!(delta_e_2000(blue, blue) < 1e-9);
    let d12 = delta_e_2000(blue, white);
    let d21 = delta_e_2000(white, blue);
    assert!((d12 - d21).abs() < 1e-9);
    assert!(delta_e_2000(black, white) > 95.0);

    // CIE Lab D65 white -> L* = 100, a* ~ 0, b* ~ 0
    let lab_w = rgb_to_cielab(white);
    assert!((lab_w.l - 100.0).abs() < 0.1 && lab_w.a.abs() < 0.1 && lab_w.b.abs() < 0.1);

    // OKLab roundtrip accuracy across primaries
    for c in [
        white,
        black,
        blue,
        RgbColor {
            r: 237,
            g: 125,
            b: 49,
        },
    ] {
        let rt = oklab_to_rgb(rgb_to_oklab(c));
        assert!((rt.r as i32 - c.r as i32).abs() <= 1);
        assert!((rt.g as i32 - c.g as i32).abs() <= 1);
        assert!((rt.b as i32 - c.b as i32).abs() <= 1);
    }

    let mid = lerp_oklab(black, white, 0.5);
    assert!(mid.r > 80 && mid.r < 170);

    let theme = ThemePalette::default();
    let dark_cmap = dark_inverted_color_map();
    assert_eq!(
        resolve_accessible_theme_text_color(black, &theme, &dark_cmap),
        white
    );
    assert_eq!(
        resolve_accessible_theme_text_color(white, &theme, &dark_cmap),
        black
    );

    let pal = generate_harmonious_accent_palette(blue, 6);
    assert_eq!(pal.len(), 6);
}

#[test]
fn chart_worksheet_formula_evaluator_handles_ranges_precedence_and_stats() {
    let mut grid = ChartSheetGrid::default();
    assert!(grid.set("A1", 10.0));
    assert!(grid.set("A2", 20.0));
    assert!(grid.set("A3", 30.0));
    assert!(grid.set("A4", 40.0));
    assert!(grid.set("B1", 5.0));

    assert_eq!(
        CellCoord::parse_a1("AA10").map(|c| c.format_a1()),
        Some("AA10".to_string())
    );
    assert_eq!(
        CellRange::parse("Sheet1!$A$1:$A$4").map(|r| r.iter_coords().len()),
        Some(4)
    );

    assert!((grid.eval_formula("=SUM(A1:A4)").unwrap() - 100.0).abs() < 1e-9);
    assert!((grid.eval_formula("=AVERAGE(A1:A4)").unwrap() - 25.0).abs() < 1e-9);
    assert!((grid.eval_formula("=MEDIAN(A1:A4)").unwrap() - 25.0).abs() < 1e-9);
    assert!((grid.eval_formula("=MIN(A1:A4) + MAX(A1:A4) * 2").unwrap() - 90.0).abs() < 1e-9);
    assert!((grid.eval_formula("=IF(A2>15, POWER(B1, 2), 0)").unwrap() - 25.0).abs() < 1e-9);
    assert!((grid.eval_formula("=ROUND(SQRT(2), 3)").unwrap() - 1.414).abs() < 1e-9);
    assert!(grid.eval_formula("=STDEV(A1:A4)").unwrap() > 12.9);
    assert!(grid.eval_formula("=1/0").is_err());
}

#[test]
fn swar_xml_scanner_matches_scalar_across_all_alignments_and_decodes_entities() {
    let sample =
        b"   \t\n<p:sld><p:cSld><a:t>Hello &amp; &#x2605; &lt;world&gt;</a:t></p:cSld></p:sld>";
    for start in 0..sample.len() {
        for &needle in b"<>&:z" {
            let expected = sample[start..]
                .iter()
                .position(|&b| b == needle)
                .map(|o| o + start);
            assert_eq!(swar_find_byte(sample, start, needle), expected);
        }
        let exp2 = sample[start..]
            .iter()
            .position(|&b| b == b'<' || b == b'&')
            .map(|o| o + start);
        assert_eq!(swar_find_either2(sample, start, b'<', b'&'), exp2);
        let exp3 = sample[start..]
            .iter()
            .position(|&b| b == b'<' || b == b'&' || b == b'>')
            .map(|o| o + start);
        assert_eq!(swar_find_any3(sample, start, b'<', b'&', b'>'), exp3);
    }

    assert_eq!(swar_skip_ws(sample, 0), 5);
    assert_eq!(
        decode_xml_entities_fast("A &amp; B &lt; C &#65; &#x42;").as_ref(),
        "A & B < C A B"
    );
    assert_eq!(parse_i64_fast(b"  -12192000 "), Some(-12_192_000));
    assert_eq!(parse_hex_rgb24_fast(b"#4472C4"), Some((0x44, 0x72, 0xC4)));

    let stats = prescan_xml_swar(sample);
    assert_eq!(stats.open_angle_count, 6);
    assert_eq!(stats.entity_amp_count, 4);
    assert!(stats.tag_bloom.might_contain(b"sld"));
    assert!(stats.tag_bloom.might_contain(b"cSld"));
    assert!(stats.tag_bloom.might_contain(b"t"));
    let mut bloom = TagBloom64::EMPTY;
    bloom.insert(b"tbl");
    assert!(bloom.might_contain(b"tbl"));

    let (line, col) = byte_offset_to_line_col(b"line1\nline2\n  abc", 14);
    assert_eq!((line, col), (3, 3));
}

#[test]
fn ooxml_chart_omath_and_schema_ordering_roundtrip() {
    let chart_xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart">
        <c:chart><c:plotArea>
            <c:barChart><c:barDir val="col"/><c:grouping val="clustered"/>
                <c:ser><c:idx val="0"/><c:order val="0"/>
                    <c:val><c:numRef><c:numCache>
                        <c:pt idx="0"><c:v>10</c:v></c:pt>
                        <c:pt idx="1"><c:v>25</c:v></c:pt>
                    </c:numCache></c:numRef></c:val>
                </c:ser>
            </c:barChart>
        </c:plotArea></c:chart>
    </c:chartSpace>"#;
    let doc = parse_xml(chart_xml).expect("chart xml");
    let theme = ThemePalette::default();
    let cmap = default_ooxml_color_map();
    let model = parse_chart_space_xml(&doc.root, &theme, &cmap).expect("chart model");
    assert_eq!(model.plots.len(), 1);
    assert_eq!(model.plots[0].series.len(), 1);

    let omath_xml = r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math">
        <m:f><m:num><m:r><m:t>x</m:t></m:r></m:num><m:den><m:r><m:t>2</m:t></m:r></m:den></m:f>
    </m:oMath>"#;
    let mdoc = parse_xml(omath_xml).expect("omath xml");
    let nodes = parse_omath_element(&mdoc.root, &theme, &cmap);
    assert!(!nodes.is_empty());

    let unsorted = parse_xml(
        r#"<p:spPr><a:ln w="12700"/><a:solidFill/><a:prstGeom prst="rect"/><a:xfrm/></p:spPr>"#,
    )
    .expect("spPr xml");
    let mut el = unsorted.root;
    canonicalize_ooxml_element(&mut el);
    let names: Vec<&str> = el.child_elements().map(|c| c.local_name()).collect();
    assert_eq!(names, vec!["xfrm", "prstGeom", "solidFill", "ln"]);
}
