//! Genuine deep Typography, UAX #9 BiDi RTL Reordering, Vertical Text Inset Swap,
//! Emoji Vector Fallback, WordArt Bounding-Box Containment, SmartArt Algorithmic Layouts,
//! Kinsoku / AutoNum, and OpenType Variable Font (`fvar`/`avar`/`gvar` IUP) test suite.

use pptx5_geom::{PathArena, TextWarpPreset, TextWarpSpec};
use pptx5_layout::{
    apply_gvar_iup_contour, compile_shape_text_layout, compute_justified_word_gaps,
    compute_variation_tuple_scalar, compute_visual_bidi_order, deobfuscate_odttf_bytes,
    evaluate_line_break_pair,
    fallback_glyphs::{emit_fallback_glyph_normalized, fallback_advance_norm},
    fallback_optical_kern_1000em, filter_lcd_subpixel_row, format_ooxml_autonum, is_kinsoku_no_end,
    is_kinsoku_no_start, mirror_rtl_bracket, paragraph_has_strong_rtl, solve_smartart_layout,
    warp_positioned_glyphs_in_arena, AvarSegmentMap, DiagramColorCycleMode, FontRegistry,
    LayoutCseStats, LineBreakOpportunity, SmartArtFamily, SmartArtInputNode, SmartArtShapeRole,
    TextStyleCascade, VariationAxis,
};
use pptx5_model::{
    Affine2D, AutofitMode, Emu, ParagraphModel, PropMask, RawShapeStyle, RgbColor, RunPropMask,
    RunStylePatch, ShapeFlags, TextBodyProps, TextRunModel, TextVerticalMode,
};
use std::collections::HashMap;

#[test]
fn uax9_bidi_actually_reorders_rtl_arabic_hebrew_and_mirrors_brackets() {
    let arabic = "مرحبا بالعالم";
    assert!(paragraph_has_strong_rtl(arabic.chars()));
    let chars: Vec<char> = arabic.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    // Pure RTL text MUST be visually reversed: first logical char appears last visually!
    assert_eq!(order[0].0, chars.len() - 1);
    assert!(order[0].1);
    assert_eq!(order[chars.len() - 1].0, 0);

    // Mixed RTL with embedded LTR digits "2026": digits stay left-to-right inside RTL line
    let mixed: Vec<char> = "שלום 2026 עולם".chars().collect();
    let m_order = compute_visual_bidi_order(&mixed, true);
    let pos_2 = m_order
        .iter()
        .position(|&(i, _)| mixed[i] == '2')
        .expect("pos 2");
    let pos_6 = m_order
        .iter()
        .position(|&(i, _)| mixed[i] == '6')
        .expect("pos 6");
    assert!(
        pos_2 < pos_6,
        "LTR digits inside RTL run must stay left-to-right"
    );

    // RTL bracket mirroring
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert_eq!(mirror_rtl_bracket('A'), 'A');
}

#[test]
fn vertical_text_swaps_insets_so_vertical_fits_without_splitting_word() {
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(256, 512);
    let mut cse = HashMap::new();
    let mut stats = LayoutCseStats::default();

    let mut r_patch = RunStylePatch {
        font_size_hundredths_pt: 1_200,
        ..Default::default()
    };
    r_patch.mask.set(RunPropMask::FONT_SIZE);

    let para = ParagraphModel {
        level: 0,
        p_style: Default::default(),
        end_rpr: None,
        runs: vec![TextRunModel {
            text: "vertical".to_string(),
            is_line_break: false,
            field_type: None,
            style: r_patch,
            math_ast: None,
        }],
    };
    let bp = TextBodyProps {
        vert: TextVerticalMode::Vert270,
        l_ins: Emu(91_440),
        r_ins: Emu(91_440),
        t_ins: Emu(45_720),
        b_ins: Emu(45_720),
        wrap: true,
        ..Default::default()
    };

    let synth = RawShapeStyle {
        id: 1,
        name: "VertCell".to_string(),
        prop_mask: PropMask(PropMask::TEXT),
        flags: ShapeFlags::default(),
        placeholder: None,
        xfrm: None,
        geom: None,
        fill: None,
        stroke: None,
        shadow: None,
        extra_effects: Default::default(),
        style_font_color: Some(RgbColor::BLACK),
        style_font_family: None,
        body_props: Some(bp),
        lst_style: None,
        paragraphs: Vec::new(),
    };
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &synth,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri",
    };

    // Narrow horizontal width, tall enough vertically (700,000 EMU) when t_ins/b_ins are used along vertical axis
    let layout = compile_shape_text_layout(
        1,
        (Emu(600_000), Emu(700_000)),
        bp,
        &[para],
        &cascade,
        &mut fonts,
        &mut arena,
        &mut cse,
        &mut stats,
    );
    // Word stays intact on a single line (7 glyphs if OpenType 'ti' ligature fires, else 8)
    assert_eq!(layout.svg_spans.len(), 1);
    assert_eq!(layout.svg_spans[0].text, "vertical");
    assert!((7..=8).contains(&layout.glyphs.len()));
    // All glyphs must sit on a single vertical line (nearly constant X in shape space)
    let x_vals: Vec<f64> = layout
        .glyphs
        .iter()
        .map(|g| g.local_affine_emu.tx)
        .collect();
    let x_spread = x_vals.iter().copied().fold(f64::NEG_INFINITY, f64::max)
        - x_vals.iter().copied().fold(f64::INFINITY, f64::min);
    assert!(
        x_spread < 120_000.0,
        "expected single vertical column, got spread {}",
        x_spread
    );
}

#[test]
fn emoji_fallback_emits_rich_vector_outlines_with_full_em_advance() {
    let mut arena = PathArena::with_capacity(256, 512);
    for ch in ['😀', '🚀', '❤', '⭐', '🔥', '⚠', '👍', '🌍'] {
        let pref = emit_fallback_glyph_normalized(ch, &mut arena);
        assert!(pref.sub_len >= 1, "emoji {:?} must emit vector subpath", ch);
        assert!((fallback_advance_norm(ch) - 1.0).abs() < 1e-6);
    }
    // Zero-width joiner / variation selector emit no stray boxes
    let vs16 = emit_fallback_glyph_normalized('\u{FE0F}', &mut arena);
    assert_eq!(vs16.sub_len, 0);
}

#[test]
fn wordart_polar_and_multiline_warps_stay_strictly_inside_frame_bounds() {
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(512, 1024);
    let mut cse = HashMap::new();
    let mut stats = LayoutCseStats::default();

    let mut r_patch = RunStylePatch {
        font_size_hundredths_pt: 3_200,
        ..Default::default()
    };
    r_patch.mask.set(RunPropMask::FONT_SIZE);

    let paras: Vec<ParagraphModel> = ["Word", "Art", "Text"]
        .iter()
        .map(|line| ParagraphModel {
            level: 0,
            p_style: Default::default(),
            end_rpr: None,
            runs: vec![TextRunModel {
                text: (*line).to_string(),
                is_line_break: false,
                field_type: None,
                style: r_patch.clone(),
                math_ast: None,
            }],
        })
        .collect();

    let fw = 2_667_000.0;
    let fh = 1_238_250.0;
    let bp = TextBodyProps {
        wrap: false,
        l_ins: Emu(0),
        r_ins: Emu(0),
        t_ins: Emu(0),
        b_ins: Emu(0),
        ..Default::default()
    };

    let synth = RawShapeStyle {
        id: 2,
        name: "WordArt".to_string(),
        prop_mask: PropMask(PropMask::TEXT),
        flags: ShapeFlags::default(),
        placeholder: None,
        xfrm: None,
        geom: None,
        fill: None,
        stroke: None,
        shadow: None,
        extra_effects: Default::default(),
        style_font_color: Some(RgbColor {
            r: 112,
            g: 48,
            b: 160,
        }),
        style_font_family: None,
        body_props: Some(bp),
        lst_style: None,
        paragraphs: Vec::new(),
    };
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &synth,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri",
    };

    for preset in [
        TextWarpPreset::TextButton,
        TextWarpPreset::TextArchUp,
        TextWarpPreset::TextRingInside,
        TextWarpPreset::TextDeflateInflate,
    ] {
        let mut layout = compile_shape_text_layout(
            1,
            (Emu(fw as i64), Emu(fh as i64)),
            bp,
            &paras,
            &cascade,
            &mut fonts,
            &mut arena,
            &mut cse,
            &mut stats,
        );
        warp_positioned_glyphs_in_arena(
            &mut layout.glyphs,
            &mut arena,
            TextWarpSpec::from_preset(preset),
            AutofitMode::NoAutofit,
            &Affine2D::IDENTITY,
            fw,
            fh,
        );
        for g in &layout.glyphs {
            let m = pptx5_geom::measure_arena_path_metrics(&arena, g.path_ref);
            assert!(
                m.min_y >= -1.0 && m.max_y <= fh + 1.0,
                "warp {:?} escaped Y bounds: {:?}",
                preset,
                m
            );
            assert!(
                m.min_x >= -1.0 && m.max_x <= fw + 1.0,
                "warp {:?} escaped X bounds: {:?}",
                preset,
                m
            );
        }
    }
}

#[test]
fn all_11_smartart_algorithm_families_produce_non_empty_bounded_equalized_layouts() {
    let palette = [
        RgbColor {
            r: 68,
            g: 114,
            b: 196,
        },
        RgbColor {
            r: 237,
            g: 125,
            b: 49,
        },
        RgbColor {
            r: 165,
            g: 165,
            b: 165,
        },
        RgbColor {
            r: 255,
            g: 192,
            b: 0,
        },
    ];
    let tree = vec![
        SmartArtInputNode::leaf("r1", "Executive Sponsor").with_children(vec![
            SmartArtInputNode::leaf("c1", "Platform Engineering").with_children(vec![
                SmartArtInputNode::leaf("g1", "Core Rust"),
                SmartArtInputNode::leaf("g2", "WASM Studio"),
            ]),
            SmartArtInputNode::leaf("c2", "Quality & Parity"),
        ]),
    ];
    let flat = vec![
        SmartArtInputNode::leaf("s1", "Discover"),
        SmartArtInputNode::leaf("s2", "Design"),
        SmartArtInputNode::leaf("s3", "Implement"),
        SmartArtInputNode::leaf("s4", "Verify"),
        SmartArtInputNode::leaf("s5", "Release"),
    ];

    let fw = 9_144_000i64;
    let fh = 4_572_000i64;
    let all_families = [
        SmartArtFamily::HierarchyOrgChart,
        SmartArtFamily::CycleOrbit,
        SmartArtFamily::RadialHub,
        SmartArtFamily::ChevronProcess,
        SmartArtFamily::BendingSnakeProcess,
        SmartArtFamily::MatrixQuadrant,
        SmartArtFamily::PyramidStack,
        SmartArtFamily::FunnelStack,
        SmartArtFamily::VennOverlap,
        SmartArtFamily::TimelineSpine,
        SmartArtFamily::VerticalList,
    ];

    for family in all_families {
        let input = if matches!(
            family,
            SmartArtFamily::HierarchyOrgChart | SmartArtFamily::RadialHub
        ) {
            &tree
        } else {
            &flat
        };
        let placed = solve_smartart_layout(
            family,
            input,
            fw,
            fh,
            &palette,
            DiagramColorCycleMode::Cycle,
        );
        let primaries: Vec<_> = placed
            .iter()
            .filter(|s| {
                matches!(
                    s.role,
                    SmartArtShapeRole::PrimaryNode | SmartArtShapeRole::HubNode
                )
            })
            .collect();
        assert!(
            !primaries.is_empty(),
            "family {:?} emitted 0 primary nodes",
            family
        );
        // Check font-size auto-equalization across all text nodes
        let text_sizes: std::collections::HashSet<u32> = placed
            .iter()
            .filter(|s| !s.text.is_empty())
            .map(|s| s.font_size_100pt)
            .collect();
        assert_eq!(
            text_sizes.len(),
            1,
            "family {:?} did not equalize font sizes",
            family
        );
        for s in &placed {
            assert!(s.xfrm.cx.0 > 0 && s.xfrm.cy.0 > 0);
        }
    }

    // Verify Hierarchy emits orthogonal elbow connectors
    let org = solve_smartart_layout(
        SmartArtFamily::HierarchyOrgChart,
        &tree,
        fw,
        fh,
        &palette,
        DiagramColorCycleMode::Span,
    );
    assert!(org
        .iter()
        .any(|s| s.role == SmartArtShapeRole::ConnectorElbow && s.custom_points_emu.len() == 4));
}

#[test]
fn kinsoku_autonum_odttf_and_opentype_variable_font_iup_invariants() {
    assert!(is_kinsoku_no_start('。'));
    assert!(is_kinsoku_no_end('「'));
    assert_eq!(
        evaluate_line_break_pair('漢', '。', true, true),
        LineBreakOpportunity::Prohibited
    );
    assert_eq!(
        evaluate_line_break_pair('「', '漢', true, true),
        LineBreakOpportunity::Prohibited
    );
    assert_eq!(
        evaluate_line_break_pair('漢', '字', true, true),
        LineBreakOpportunity::Allowed
    );
    assert!(fallback_optical_kern_1000em('A', 'V') < 0);
    assert_eq!(format_ooxml_autonum("romanUcPeriod", 4), "IV.");
    assert_eq!(format_ooxml_autonum("alphaLcParenR", 27), "aa)");
    assert_eq!(format_ooxml_autonum("circleNumDbPlain", 3), "③");
    assert_eq!(format_ooxml_autonum("ea1ChsPeriod", 12), "十二.");
    assert_eq!(format_ooxml_autonum("koreanGanada", 1), "가.");
    let (sp_gap, _) = compute_justified_word_gaps(400_000.0, 500_000.0, 4, 20, false);
    assert!(sp_gap > 0.0);

    // ODTTF XOR is self-inverse on first 32 bytes
    let hint = "ppt/fonts/12345678-1234-1234-1234-123456789ABC.odttf";
    let orig = vec![0xABu8; 64];
    let obf = deobfuscate_odttf_bytes(&orig, hint).expect("obfuscate");
    let restored = deobfuscate_odttf_bytes(&obf, hint).expect("deobfuscate");
    assert_eq!(orig, restored);

    // OpenType Variable Font fvar + avar + tuple scalar + gvar IUP
    let wght = VariationAxis {
        tag: *b"wght",
        min_value: 100.0,
        default_value: 400.0,
        max_value: 900.0,
        flags: 0,
        name_id: 256,
    };
    assert!((wght.normalize_value(400.0) - 0.0).abs() < 1e-9);
    assert!((wght.normalize_value(900.0) - 1.0).abs() < 1e-9);
    assert!((wght.normalize_value(250.0) + 0.5).abs() < 1e-9);
    let seg = AvarSegmentMap {
        pairs: vec![(-1.0, -1.0), (0.0, 0.0), (0.5, 0.75), (1.0, 1.0)],
    };
    assert!((seg.map_coord(0.5) - 0.75).abs() < 1e-9);
    assert!((compute_variation_tuple_scalar(&[0.5], &[0.0], &[1.0], &[1.0]) - 0.5).abs() < 1e-9);

    let orig_pts = [(0.0, 0.0), (50.0, 0.0), (100.0, 0.0), (100.0, 100.0)];
    let mut deltas = [(0.0, 0.0), (0.0, 0.0), (20.0, 0.0), (20.0, 0.0)];
    let touched = [true, false, true, true];
    apply_gvar_iup_contour(&orig_pts, &mut deltas, &touched);
    assert!((deltas[1].0 - 10.0).abs() < 1e-6);

    let lcd = filter_lcd_subpixel_row(&[0, 0, 255, 255, 255, 255, 0, 0, 0]);
    assert_eq!(lcd.len(), 3);
    assert!(lcd[1][0] > 180 && lcd[1][1] > 180);
}
