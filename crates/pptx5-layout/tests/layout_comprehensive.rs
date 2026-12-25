//! Comprehensive behavioral integration tests for `pptx5-layout`:
//! - Binary-search `normAutofit` font-size solver (`autofit_bst`)
//! - Korean word-break & Kinsoku line-breaking rules (`breaker`, `font_metrics_engine`)
//! - Arabic contextual shaping & CJK vertical presentation forms (`gsub_shaper`)
//! - 9-level `TextStyleCascade` inheritance & hyperlink URL sanitization (`cascade`)
//! - Header/footer visibility matrix, `SlideFieldContext`, and OOXML field formatting (`warp_layout`)
//! - All 41 WordArt warp presets bounding/geometry invariants (`warp_layout` + `pptx5-geom`)
//! - SmartArt diagram graph compilation (`smartart_engine` + `smartart_algorithms`)
//! - OpenType variation axes `f2dot14`, `AvarTable`, tuple scalars, LCD filtering (`opentype_var`)
//! - Embedded font decoding & Fail-Closed handling (`eot_mtx`).

use pptx5_geom::{PathArena, TextWarpPreset, TextWarpSpec, ALL_41_TEXT_WARP_PRESETS};
use pptx5_layout::{
    can_break_between_with_korean, classify_char_break, compile_shape_text_layout,
    compile_smartart_diagram, compute_ooxml_metric_line_height, compute_variation_tuple_scalar,
    decode_embedded_font_bytes, deobfuscate_odttf_bytes, equalize_smartart_font_sizes,
    f2dot14_to_f64, filter_lcd_subpixel_row, fit_paragraphs_font_size_hundredths_pt,
    fit_text_font_size_hundredths_pt, format_ooxml_field_value, has_arabic_joining_chars,
    is_hanging_punctuation, is_kinsoku_no_end, is_kinsoku_no_start,
    map_cjk_vertical_presentation_char, measure_multiline_block_at_size,
    resolve_diagram_cycle_color, resolve_vertical_insets_for_overflow, sanitize_hyperlink_url,
    shape_arabic_contextual_chars, solve_smartart_layout, warp_positioned_glyphs_in_arena,
    ArabicJoinForm, AutoNumberTracker, AvarSegmentMap, AvarTable, BreakClassBits,
    DiagramColorCycleMode, DiagramDataGraph, FitParagraphSpec, FitTextSpec, FontRegistry,
    GsubEngine, HeaderFooterVisibility, KoreanWordBreak, LayoutCseStats, PositionedGlyph,
    SlideFieldContext, SmartArtFamily, SmartArtInputNode, TextStyleCascade, VariationAxis,
    PRESENTATIONML_DEFAULT_LINE_HEIGHT_RATIO,
};
use pptx5_model::{
    default_ooxml_color_map, Affine2D, AutofitMode, BulletMode, Emu, FillStyle,
    NineLevelStyleSheet, ParaPropMask, ParagraphModel, PlaceholderRef, PropMask, RawShapeStyle,
    RgbColor, RunPropMask, RunStylePatch, ShapeFlags, TextAlign, TextAnchor, TextBodyProps,
    TextLevelStyle, TextRunModel, TextVerticalMode, ThemePalette, Transform2D,
};
use std::collections::HashMap;
use std::sync::Arc;

fn make_text_shape(paragraphs: Vec<ParagraphModel>, bp: TextBodyProps) -> RawShapeStyle {
    RawShapeStyle {
        id: 42,
        name: "TestShape".to_string(),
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
        style_font_family: Some("Calibri".to_string()),
        body_props: Some(bp),
        lst_style: None,
        paragraphs,
    }
}

fn plain_para(text: &str, pt_hundredths: u32) -> ParagraphModel {
    let mut style = RunStylePatch {
        font_size_hundredths_pt: pt_hundredths,
        ..Default::default()
    };
    style.mask.set(RunPropMask::FONT_SIZE);
    ParagraphModel {
        level: 0,
        p_style: Default::default(),
        end_rpr: None,
        runs: vec![TextRunModel {
            text: text.to_string(),
            is_line_break: false,
            field_type: None,
            style,
            math_ast: None,
        }],
    }
}

#[test]
fn autofit_bst_shrinks_long_text_monotonically_and_respects_bounds() {
    let mut fonts = FontRegistry::new();
    let short_text = "Short title";
    let long_text = "This is a much longer multi-sentence paragraph designed to overflow a compact presentation callout box so the binary search autofit solver must shrink the font size cleanly.";

    let spec = FitTextSpec::new("Calibri", Emu::from_inches(3.0), Emu::from_inches(1.0))
        .font_bounds_pt(6.0, 36.0)
        .insets_emu(45_720, 45_720, 45_720, 45_720)
        .word_wrap(true);

    let fit_short = fit_text_font_size_hundredths_pt(short_text, &spec, &mut fonts);
    let fit_long = fit_text_font_size_hundredths_pt(long_text, &spec, &mut fonts);

    assert!(!fit_short.overflowed_at_min, "short text must fit");
    assert!(!fit_long.overflowed_at_min, "long text must fit at >=6pt");
    assert!(
        fit_short.chosen_size_hundredths_pt > fit_long.chosen_size_hundredths_pt,
        "shorter text ({}) should get larger fitted size than longer text ({})",
        fit_short.chosen_size_hundredths_pt,
        fit_long.chosen_size_hundredths_pt
    );
    assert!(fit_long.chosen_size_hundredths_pt >= 600);
    assert!(fit_short.chosen_size_hundredths_pt <= 3_600);

    let fine_spec = FitTextSpec::new("Calibri", Emu::from_inches(4.0), Emu::from_inches(1.2))
        .font_bounds_pt(8.0, 28.0)
        .fine_tenth_pt_steps()
        .bold(true)
        .italic(false);
    let paras = vec![
        FitParagraphSpec::plain("Executive Summary"),
        FitParagraphSpec::bulleted("Revenue grew 24% year-over-year across core segments.", 0),
        FitParagraphSpec::bulleted("Operating margin expanded by 310 basis points.", 1),
    ];
    let multi = fit_paragraphs_font_size_hundredths_pt(&paras, &fine_spec, &mut fonts);
    assert!(!multi.overflowed_at_min);
    let measured = measure_multiline_block_at_size(
        &paras,
        &fine_spec,
        multi.chosen_size_hundredths_pt,
        &mut fonts,
    );
    assert!(measured.fits());
    assert!(measured.total_lines >= 3);
}

#[test]
fn breaker_korean_word_break_kinsoku_and_autonumber_tracker() {
    let hangul_a = classify_char_break('한');
    let hangul_b = classify_char_break('글');
    let space_cls = classify_char_break(' ');
    let cjk_cls = classify_char_break('漢');

    assert!(space_cls.has(BreakClassBits::SPACE));
    assert!(cjk_cls.has(BreakClassBits::CJK_SYLLABLE));
    assert!(hangul_a.has(BreakClassBits::HANGUL_SYLLABLE));

    assert!(
        !can_break_between_with_korean(hangul_a, hangul_b, KoreanWordBreak::KeepAll),
        "Korean KeepAll must not split adjacent Hangul syllables"
    );
    assert!(
        can_break_between_with_korean(hangul_a, hangul_b, KoreanWordBreak::BreakAll),
        "Korean BreakAll permits syllable-level breaks"
    );
    assert!(can_break_between_with_korean(
        space_cls,
        hangul_a,
        KoreanWordBreak::KeepAll
    ));

    assert!(is_kinsoku_no_start('。'));
    assert!(is_kinsoku_no_start('）'));
    assert!(is_kinsoku_no_end('（'));
    assert!(is_kinsoku_no_end('「'));
    assert!(is_hanging_punctuation('。'));
    assert!(!is_hanging_punctuation('A'));

    let mut tracker = AutoNumberTracker::new();
    let scheme = BulletMode::AutoNum {
        scheme: "arabicPeriod".to_string(),
        start_at: 1,
    };
    assert_eq!(
        tracker.next_prefix(0, &scheme, true),
        Some("1.".to_string())
    );
    assert_eq!(
        tracker.next_prefix(0, &scheme, true),
        Some("2.".to_string())
    );
    assert_eq!(
        tracker.next_prefix(1, &scheme, true),
        Some("1.".to_string())
    );
    assert_eq!(
        tracker.next_prefix(1, &scheme, true),
        Some("2.".to_string())
    );
    assert_eq!(
        tracker.next_prefix(0, &scheme, true),
        Some("3.".to_string())
    );
    assert_eq!(
        tracker.next_prefix(1, &scheme, true),
        Some("1.".to_string())
    );
    assert_eq!(
        tracker.next_prefix(0, &BulletMode::Char('•'), true),
        Some("•".to_string())
    );
}

#[test]
fn gsub_shaper_arabic_contextual_forms_cjk_vertical_and_fail_closed_tables() {
    assert!(has_arabic_joining_chars("مرحبا"));
    assert!(!has_arabic_joining_chars("Hello 123"));

    let shaped = shape_arabic_contextual_chars("كتب");
    assert_eq!(shaped.len(), 3);
    assert_eq!(shaped[0].1, Some(ArabicJoinForm::Initial));
    assert_eq!(shaped[1].1, Some(ArabicJoinForm::Medial));
    assert_eq!(shaped[2].1, Some(ArabicJoinForm::Final));

    let single = shape_arabic_contextual_chars("ب");
    assert_eq!(single.len(), 1);
    assert_eq!(single[0].1, Some(ArabicJoinForm::Isolated));

    assert_eq!(map_cjk_vertical_presentation_char('（'), Some('︵'));
    assert_eq!(map_cjk_vertical_presentation_char('）'), Some('︶'));
    assert_eq!(map_cjk_vertical_presentation_char('「'), Some('﹁'));
    assert_eq!(map_cjk_vertical_presentation_char('」'), Some('﹂'));
    assert_eq!(map_cjk_vertical_presentation_char('A'), None);

    let empty_gsub = GsubEngine::parse(Arc::from(&[][..]), None);
    assert!(empty_gsub.is_empty());
    assert_eq!(empty_gsub.substitute_vertical(10), None);
    assert_eq!(
        empty_gsub.substitute_arabic(10, ArabicJoinForm::Initial),
        None
    );
    assert_eq!(empty_gsub.substitute_ligature(&[1, 2]), None);

    let corrupt_gsub = GsubEngine::parse(Arc::from(&[0u8; 8][..]), Some((0, 8)));
    assert!(corrupt_gsub.is_empty());
}

#[test]
fn cascade_hyperlink_sanitization_and_nine_level_inheritance() {
    assert_eq!(
        sanitize_hyperlink_url("https://example.com/deck#slide2"),
        Some("https://example.com/deck#slide2".to_string())
    );
    assert_eq!(
        sanitize_hyperlink_url("mailto:qa@example.org"),
        Some("mailto:qa@example.org".to_string())
    );
    assert_eq!(
        sanitize_hyperlink_url("#slide3"),
        Some("#slide3".to_string())
    );
    for bad in [
        "javascript:alert(1)",
        "JAVASCRIPT:void(0)",
        "vbscript:msgbox(1)",
        "data:text/html,<script>alert(1)</script>",
        "file:///etc/passwd",
        "   ",
    ] {
        assert_eq!(
            sanitize_hyperlink_url(bad),
            None,
            "unsafe URL '{}' must be rejected",
            bad
        );
    }

    let mut sheet = NineLevelStyleSheet::default();
    let mut lvl1 = TextLevelStyle::default();
    lvl1.p_mask.set(ParaPropMask::ALIGN);
    lvl1.align = TextAlign::Center;
    lvl1.p_mask.set(ParaPropMask::BULLET_MODE);
    lvl1.bullet_mode = Some(BulletMode::Char('•'));
    lvl1.def_rpr.font_size_hundredths_pt = 2_400;
    lvl1.def_rpr.mask.set(RunPropMask::FONT_SIZE);
    lvl1.def_rpr.color = Some(RgbColor {
        r: 20,
        g: 80,
        b: 160,
    });
    lvl1.def_rpr.mask.set(RunPropMask::COLOR);
    sheet.levels[1] = lvl1;

    let mut shape = make_text_shape(vec![], TextBodyProps::default());
    shape.lst_style = Some(Box::new(sheet));

    let para = ParagraphModel {
        level: 1,
        p_style: Default::default(),
        end_rpr: None,
        runs: vec![TextRunModel {
            text: "Inherited run".to_string(),
            is_line_break: false,
            field_type: None,
            style: RunStylePatch::default(),
            math_ast: None,
        }],
    };
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Cambria",
    };

    let rp = cascade.resolve_paragraph(&para, 0);
    assert_eq!(rp.align, TextAlign::Center);
    assert_eq!(rp.bullet_mode, BulletMode::Char('•'));
    let rr = cascade.resolve_run(&para.runs[0].style, &rp);
    assert_eq!(rr.font_size_hundredths_pt, 2_400);
    assert_eq!(
        rr.color,
        RgbColor {
            r: 20,
            g: 80,
            b: 160
        }
    );
}

#[test]
fn header_footer_visibility_field_formatting_and_vertical_overflow_insets() {
    // Order is (sld_num, dt, hdr, ftr)
    let mut vis = HeaderFooterVisibility::from_optional_flags(
        Some(true),
        Some(true),
        Some(true),
        Some(false),
    );
    assert!(vis.allows_placeholder_type(Some("hdr")));
    assert!(!vis.allows_placeholder_type(Some("ftr")));
    assert!(vis.allows_placeholder_type(Some("dt")));
    assert!(vis.allows_placeholder_type(Some("sldNum")));
    assert!(vis.allows_placeholder_type(Some("title")));

    let ftr_ph = PlaceholderRef {
        ph_type: Some("ftr".to_string()),
        idx: None,
    };
    assert!(!vis.allows_placeholder_ref(Some(&ftr_ph)));
    assert!(!vis.to_ooxml_hf_attributes().is_empty());
    vis = vis.apply_override(None, None, None, Some(true));
    assert!(vis.allows_placeholder_ref(Some(&ftr_ph)));
    assert!(vis.to_ooxml_hf_attributes().is_empty());

    assert!(!HeaderFooterVisibility::ALL_HIDDEN.allows_placeholder_type(Some("sldNum")));
    assert!(HeaderFooterVisibility::ALL_VISIBLE.allows_placeholder_type(Some("sldNum")));

    let ctx = SlideFieldContext::for_slide(7).with_visibility(HeaderFooterVisibility::ALL_VISIBLE);
    let field_para = ParagraphModel {
        level: 0,
        p_style: Default::default(),
        end_rpr: None,
        runs: vec![TextRunModel {
            text: "<#>".to_string(),
            is_line_break: false,
            field_type: Some("slidenum".to_string()),
            style: RunStylePatch::default(),
            math_ast: None,
        }],
    };
    let resolved = ctx.resolve_paragraphs(&[field_para]);
    assert_eq!(resolved[0].runs[0].text, "7");
    assert_eq!(
        format_ooxml_field_value("slidenum", "<#>", 12, None, None, None),
        "12"
    );

    let fs_emu = 20.0 * 12_700.0;
    let lh = compute_ooxml_metric_line_height(fs_emu * 0.75, fs_emu * 0.2, 0.0, fs_emu);
    assert!((lh - fs_emu * PRESENTATIONML_DEFAULT_LINE_HEIGHT_RATIO).abs() < 1_000.0);

    let (t_in, b_in) = resolve_vertical_insets_for_overflow(
        100_000.0,
        100_000.0,
        400_000.0,
        500_000.0,
        TextAnchor::Top,
    );
    assert!(t_in <= 100_000.0 && b_in <= 100_000.0);
}

#[test]
fn all_41_wordart_warps_transform_glyphs_without_nans() {
    assert_eq!(ALL_41_TEXT_WARP_PRESETS.len(), 41);
    let mut fonts = FontRegistry::new();
    let para = plain_para("WORDART", 2400);
    let shape = make_text_shape(vec![para.clone()], TextBodyProps::default());
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri",
    };

    for &preset in &ALL_41_TEXT_WARP_PRESETS {
        let mut arena = PathArena::with_capacity(64, 512);
        let mut cse = HashMap::new();
        let mut stats = LayoutCseStats::default();
        let mut layout = compile_shape_text_layout(
            42,
            (Emu::from_inches(4.0), Emu::from_inches(1.5)),
            shape.body_props.expect("bp"),
            std::slice::from_ref(&para),
            &cascade,
            &mut fonts,
            &mut arena,
            &mut cse,
            &mut stats,
        );
        assert!(!layout.glyphs.is_empty());
        let spec = TextWarpSpec::from_preset(preset);
        if spec.is_active() {
            warp_positioned_glyphs_in_arena(
                &mut layout.glyphs,
                &mut arena,
                spec,
                AutofitMode::NoAutofit,
                &Affine2D::IDENTITY,
                Emu::from_inches(4.0).0 as f64,
                Emu::from_inches(1.5).0 as f64,
            );
        }
        for g in &layout.glyphs {
            assert!(
                g.local_affine_emu.m00.is_finite()
                    && g.local_affine_emu.m11.is_finite()
                    && g.local_affine_emu.tx.is_finite()
                    && g.local_affine_emu.ty.is_finite(),
                "warp preset {:?} produced non-finite glyph affine",
                preset
            );
        }
    }
    let _ = TextWarpPreset::TextRingInside;
    let _ = PositionedGlyph {
        path_ref: pptx5_geom::ArenaPathRef::default(),
        local_affine_emu: Affine2D::IDENTITY,
        color: RgbColor::BLACK,
        fill: FillStyle::None,
        stroke: None,
        faux_bold_stroke_emu: 0.0,
    };
}

#[test]
fn smartart_all_families_and_xml_diagram_graph_compilation() {
    let nodes: Vec<SmartArtInputNode> = vec![SmartArtInputNode::leaf("root", "Stage 1")
        .with_children(vec![
            SmartArtInputNode::leaf("n2", "Stage 2"),
            SmartArtInputNode::leaf("n3", "Stage 3"),
            SmartArtInputNode::leaf("n4", "Stage 4"),
        ])];
    let palette = vec![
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
            r: 112,
            g: 173,
            b: 71,
        },
    ];

    for family in [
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
    ] {
        let mut placed = solve_smartart_layout(
            family,
            &nodes,
            Emu::from_inches(8.0).0,
            Emu::from_inches(4.5).0,
            &palette,
            DiagramColorCycleMode::Cycle,
        );
        assert!(
            !placed.is_empty(),
            "SmartArt family {:?} must emit placed shapes",
            family
        );
        for p in &placed {
            assert!(p.xfrm.cx.0 > 0 && p.xfrm.cy.0 > 0);
        }
        let eq_100pt = equalize_smartart_font_sizes(&mut placed, 800, 1800);
        assert!((800..=1800).contains(&eq_100pt));
    }

    let c0 = resolve_diagram_cycle_color(&palette, 0, 5, DiagramColorCycleMode::Cycle);
    let c1 = resolve_diagram_cycle_color(&palette, 1, 5, DiagramColorCycleMode::Cycle);
    assert_ne!(c0, c1);

    let xml = r#"
    <dgm:dataModel xmlns:dgm="http://schemas.openxmlformats.org/drawingml/2006/diagram"
                   xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">
      <dgm:ptLst>
        <dgm:pt modelId="doc" type="doc"/>
        <dgm:pt modelId="1"><dgm:t><a:bodyPr/><a:p><a:r><a:t>Plan</a:t></a:r></a:p></dgm:t></dgm:pt>
        <dgm:pt modelId="2"><dgm:t><a:bodyPr/><a:p><a:r><a:t>Build</a:t></a:r></a:p></dgm:t></dgm:pt>
        <dgm:pt modelId="3"><dgm:t><a:bodyPr/><a:p><a:r><a:t>Verify</a:t></a:r></a:p></dgm:t></dgm:pt>
      </dgm:ptLst>
      <dgm:cxnLst>
        <dgm:cxn modelId="c1" srcId="doc" destId="1" srcOrd="0"/>
        <dgm:cxn modelId="c2" srcId="doc" destId="2" srcOrd="1"/>
        <dgm:cxn modelId="c3" srcId="doc" destId="3" srcOrd="2"/>
      </dgm:cxnLst>
    </dgm:dataModel>
    "#;
    let doc = pptx5_xml::parse_xml(xml).expect("parse dataModel");
    let theme = ThemePalette::default();
    let cmap = default_ooxml_color_map();
    let graph = DiagramDataGraph::from_data_model_xml(&doc.root, &theme, &cmap).expect("graph");
    assert!(graph.points.len() >= 4);

    let group = compile_smartart_diagram(
        &doc.root,
        None,
        None,
        100,
        "SmartArt1",
        ShapeFlags::default(),
        Transform2D {
            x: Emu(457_200),
            y: Emu(457_200),
            cx: Emu::from_inches(8.0),
            cy: Emu::from_inches(3.0),
            rot: Default::default(),
            flip_h: false,
            flip_v: false,
        },
        &theme,
        &cmap,
    )
    .expect("compiled SmartArt group");
    assert!(group.children.len() >= 3);
}

#[test]
fn opentype_var_f2dot14_avar_tuple_scalars_lcd_filter_and_font_fail_closed() {
    assert!((f2dot14_to_f64(0x4000) - 1.0).abs() < 1e-6);
    assert!((f2dot14_to_f64(-0x4000) + 1.0).abs() < 1e-6);
    assert!((f2dot14_to_f64(0x2000) - 0.5).abs() < 1e-6);

    let wght = VariationAxis {
        tag: *b"wght",
        min_value: 100.0,
        default_value: 400.0,
        max_value: 900.0,
        flags: 0,
        name_id: 256,
    };
    assert!((wght.normalize_value(400.0) - 0.0).abs() < 1e-6);
    assert!((wght.normalize_value(900.0) - 1.0).abs() < 1e-6);
    assert!((wght.normalize_value(100.0) + 1.0).abs() < 1e-6);

    let avar = AvarTable {
        axis_maps: vec![AvarSegmentMap {
            pairs: vec![(-1.0, -1.0), (0.0, 0.0), (0.5, 0.25), (1.0, 1.0)],
        }],
    };
    assert!((avar.axis_maps[0].map_coord(0.5) - 0.25).abs() < 1e-6);
    assert!((avar.axis_maps[0].map_coord(0.25) - 0.125).abs() < 1e-6);

    let scalar = compute_variation_tuple_scalar(&[0.5], &[0.0], &[1.0], &[1.0]);
    assert!((scalar - 0.5).abs() < 1e-6);

    let solid = vec![255u8; 24];
    let filtered = filter_lcd_subpixel_row(&solid);
    assert_eq!(filtered.len(), solid.len() / 3);
    assert_eq!(filtered[4], [255, 255, 255]);

    let orig = vec![0xAAu8; 64];
    let guid = "12345678-9ABC-DEF0-1234-56789ABCDEF0";
    let obf = deobfuscate_odttf_bytes(&orig, guid).expect("obfuscate");
    assert_ne!(&obf[..32], &orig[..32]);
    let restored = deobfuscate_odttf_bytes(&obf, guid).expect("restore");
    assert_eq!(restored, orig);
    assert!(deobfuscate_odttf_bytes(&orig, "not-a-guid").is_none());

    assert!(decode_embedded_font_bytes(b"garbage", "ppt/fonts/font1.fntdata").is_none());
    assert!(decode_embedded_font_bytes(&[], "ppt/fonts/font1.fntdata").is_none());

    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 512);
    let mut cse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let bp = TextBodyProps {
        vert: TextVerticalMode::Horz,
        autofit: AutofitMode::Normal {
            font_scale_100k: 80_000,
            ln_spc_reduction_100k: 10_000,
        },
        ..Default::default()
    };
    let para = plain_para("Autofit Scaled Heading", 3200);
    let shape = make_text_shape(vec![para.clone()], bp);
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri",
    };
    let out = compile_shape_text_layout(
        42,
        (Emu::from_inches(5.0), Emu::from_inches(1.0)),
        bp,
        &[para],
        &cascade,
        &mut fonts,
        &mut arena,
        &mut cse,
        &mut stats,
    );
    assert!(!out.glyphs.is_empty());
}

#[test]
fn p1_6_contextual_gsub_gpos_marks_indic_and_arabic_diacritic_shaping() {
    use pptx5_layout::{
        has_indic_chars, is_combining_mark, shape_arabic_contextual_chars, shape_indic_syllables,
        GsubEngine, KerningEngine,
    };
    use std::sync::Arc;

    // 1. Arabic Lam + Fatha + Alef ligature preserves the intervening diacritic!
    let lam_fatha_alef = "\u{0644}\u{064E}\u{0627}";
    let shaped_ar = shape_arabic_contextual_chars(lam_fatha_alef);
    assert_eq!(shaped_ar.len(), 2);
    assert_eq!(shaped_ar[0].0, '\u{FEFB}'); // Isolated Lam-Alef ligature
    assert_eq!(shaped_ar[1].0, '\u{064E}'); // Fatha preserved after ligature
    assert!(is_combining_mark('\u{064E}'));

    // Joined Beh + Lam + Fatha + Alef => Initial Beh + Final Lam-Alef + Fatha
    let b_lam_alef = "\u{0628}\u{0644}\u{064E}\u{0627}";
    let shaped_b = shape_arabic_contextual_chars(b_lam_alef);
    assert_eq!(shaped_b.len(), 3);
    assert_eq!(shaped_b[0].0, '\u{FE91}'); // Initial Beh
    assert_eq!(shaped_b[1].0, '\u{FEFC}'); // Final Lam-Alef
    assert_eq!(shaped_b[2].0, '\u{064E}'); // Fatha

    // 2. Indic syllable shaping:
    // Devanagari pre-base short 'i' (U+093F) moves BEFORE consonant conjunct (क + ् + ष + ि -> ि + क + ् + ष)
    let dev_conjunct = "\u{0915}\u{094D}\u{0937}\u{093F}";
    assert!(has_indic_chars(dev_conjunct));
    let dev_shaped = shape_indic_syllables(dev_conjunct);
    assert_eq!(
        dev_shaped,
        vec!['\u{093F}', '\u{0915}', '\u{094D}', '\u{0937}']
    );

    // Devanagari Reph: initial Ra + Halant (र्) before consonant moves after syllable core/matra (र्क -> क + र्)
    let dev_reph = "\u{0930}\u{094D}\u{0915}\u{093E}";
    let reph_shaped = shape_indic_syllables(dev_reph);
    assert_eq!(
        reph_shaped,
        vec!['\u{0915}', '\u{093E}', '\u{0930}', '\u{094D}']
    );

    // Bengali split two-part matra (কো = ক + ো -> ে + ক + া)
    let ben_split = "\u{0995}\u{09CB}";
    let ben_shaped = shape_indic_syllables(ben_split);
    assert_eq!(ben_shaped, vec!['\u{09C7}', '\u{0995}', '\u{09BE}']);

    // 3. Synthetic OpenType GSUB LookupType 6 Format 3 Chaining Contextual Substitution
    // Context: backtrack=[10], input=[20], lookahead=[30] => apply Lookup 1 (SingleSubst 20 -> 200)
    let mut gsub_buf = vec![0u8; 256];
    // Header: major=1, minor=0, scriptList=10, featureList=14, lookupList=30
    gsub_buf[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    gsub_buf[4..6].copy_from_slice(&10u16.to_be_bytes());
    gsub_buf[6..8].copy_from_slice(&14u16.to_be_bytes());
    gsub_buf[8..10].copy_from_slice(&30u16.to_be_bytes());
    // FeatureList at 14: 1 feature 'calt' at +8 (=22) referencing lookup 0
    gsub_buf[14..16].copy_from_slice(&1u16.to_be_bytes());
    gsub_buf[16..20].copy_from_slice(b"calt");
    gsub_buf[20..22].copy_from_slice(&8u16.to_be_bytes());
    gsub_buf[22..24].copy_from_slice(&0u16.to_be_bytes());
    gsub_buf[24..26].copy_from_slice(&1u16.to_be_bytes());
    gsub_buf[26..28].copy_from_slice(&0u16.to_be_bytes());
    // LookupList at 30: 2 lookups (lookup 0 at +6=36, lookup 1 at +90=120)
    gsub_buf[30..32].copy_from_slice(&2u16.to_be_bytes());
    gsub_buf[32..34].copy_from_slice(&6u16.to_be_bytes());
    gsub_buf[34..36].copy_from_slice(&90u16.to_be_bytes());
    // Lookup 0 at 36: LookupType 6 (chaining context), 1 subtable at +8 (=44)
    gsub_buf[36..38].copy_from_slice(&6u16.to_be_bytes());
    gsub_buf[40..42].copy_from_slice(&1u16.to_be_bytes());
    gsub_buf[42..44].copy_from_slice(&8u16.to_be_bytes());
    // Subtable at 44 (Format 3): bt=1 (+24=68), in=1 (+30=74), la=1 (+36=80), subst=1 (seqIdx=0, lookupIdx=1)
    let sub = 44usize;
    gsub_buf[sub..sub + 2].copy_from_slice(&3u16.to_be_bytes());
    gsub_buf[sub + 2..sub + 4].copy_from_slice(&1u16.to_be_bytes());
    gsub_buf[sub + 4..sub + 6].copy_from_slice(&24u16.to_be_bytes());
    gsub_buf[sub + 6..sub + 8].copy_from_slice(&1u16.to_be_bytes());
    gsub_buf[sub + 8..sub + 10].copy_from_slice(&30u16.to_be_bytes());
    gsub_buf[sub + 10..sub + 12].copy_from_slice(&1u16.to_be_bytes());
    gsub_buf[sub + 12..sub + 14].copy_from_slice(&36u16.to_be_bytes());
    gsub_buf[sub + 14..sub + 16].copy_from_slice(&1u16.to_be_bytes());
    gsub_buf[sub + 16..sub + 18].copy_from_slice(&0u16.to_be_bytes());
    gsub_buf[sub + 18..sub + 20].copy_from_slice(&1u16.to_be_bytes());
    // Cov backtrack (gid 10) at 68, input (gid 20) at 74, lookahead (gid 30) at 80
    for (off, gid) in [(68usize, 10u16), (74, 20), (80, 30)] {
        gsub_buf[off..off + 2].copy_from_slice(&1u16.to_be_bytes());
        gsub_buf[off + 2..off + 4].copy_from_slice(&1u16.to_be_bytes());
        gsub_buf[off + 4..off + 6].copy_from_slice(&gid.to_be_bytes());
    }
    // Lookup 1 at 120: LookupType 1 (SingleSubst Format 2), 1 subtable at +8 (=128): 20 -> 200
    gsub_buf[120..122].copy_from_slice(&1u16.to_be_bytes());
    gsub_buf[124..126].copy_from_slice(&1u16.to_be_bytes());
    gsub_buf[126..128].copy_from_slice(&8u16.to_be_bytes());
    let s1 = 128usize;
    gsub_buf[s1..s1 + 2].copy_from_slice(&2u16.to_be_bytes());
    gsub_buf[s1 + 2..s1 + 4].copy_from_slice(&10u16.to_be_bytes()); // cov at 138
    gsub_buf[s1 + 4..s1 + 6].copy_from_slice(&1u16.to_be_bytes());
    gsub_buf[s1 + 6..s1 + 8].copy_from_slice(&200u16.to_be_bytes());
    gsub_buf[138..140].copy_from_slice(&1u16.to_be_bytes());
    gsub_buf[140..142].copy_from_slice(&1u16.to_be_bytes());
    gsub_buf[142..144].copy_from_slice(&20u16.to_be_bytes());

    let gsub = GsubEngine::parse(Arc::from(gsub_buf), Some((0, 200)));
    assert_eq!(gsub.contextual_rule_count(), 1);
    let mut seq_match = vec![10u16, 20, 30];
    assert_eq!(gsub.apply_contextual(&mut seq_match), 1);
    assert_eq!(seq_match, vec![10, 200, 30]);
    let mut seq_nomatch = vec![10u16, 20, 99];
    assert_eq!(gsub.apply_contextual(&mut seq_nomatch), 0);
    assert_eq!(seq_nomatch, vec![10, 20, 99]);
    // Short slices (n < bt_len + in_len + la_len) must never panic (including bt_len == 0).
    assert_eq!(gsub.apply_contextual(&mut [20u16]), 0);
    assert_eq!(gsub.apply_contextual(&mut [10u16, 20]), 0);

    // Explicit bt_len=0, in_len=1, la_len=1 rule on a len-1 slice must never underflow/panic.
    let mut gsub_la = vec![0u8; 200];
    gsub_la[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    gsub_la[4..6].copy_from_slice(&10u16.to_be_bytes());
    gsub_la[6..8].copy_from_slice(&14u16.to_be_bytes());
    gsub_la[8..10].copy_from_slice(&30u16.to_be_bytes());
    gsub_la[14..16].copy_from_slice(&1u16.to_be_bytes());
    gsub_la[16..20].copy_from_slice(b"calt");
    gsub_la[20..22].copy_from_slice(&8u16.to_be_bytes());
    gsub_la[24..26].copy_from_slice(&1u16.to_be_bytes());
    gsub_la[26..28].copy_from_slice(&0u16.to_be_bytes());
    gsub_la[30..32].copy_from_slice(&2u16.to_be_bytes());
    gsub_la[32..34].copy_from_slice(&6u16.to_be_bytes());
    gsub_la[34..36].copy_from_slice(&90u16.to_be_bytes());
    gsub_la[36..38].copy_from_slice(&6u16.to_be_bytes());
    gsub_la[40..42].copy_from_slice(&1u16.to_be_bytes());
    gsub_la[42..44].copy_from_slice(&8u16.to_be_bytes());
    // Subtable at 44 (Format 3): bt=0, in=1 (+22=66), la=1 (+28=72), subst=1 (0 -> lookup 1)
    let sub_la = 44usize;
    gsub_la[sub_la..sub_la + 2].copy_from_slice(&3u16.to_be_bytes());
    gsub_la[sub_la + 2..sub_la + 4].copy_from_slice(&0u16.to_be_bytes()); // bt=0
    gsub_la[sub_la + 4..sub_la + 6].copy_from_slice(&1u16.to_be_bytes()); // in=1
    gsub_la[sub_la + 6..sub_la + 8].copy_from_slice(&22u16.to_be_bytes());
    gsub_la[sub_la + 8..sub_la + 10].copy_from_slice(&1u16.to_be_bytes()); // la=1
    gsub_la[sub_la + 10..sub_la + 12].copy_from_slice(&28u16.to_be_bytes());
    gsub_la[sub_la + 12..sub_la + 14].copy_from_slice(&1u16.to_be_bytes()); // subst=1
    gsub_la[sub_la + 14..sub_la + 16].copy_from_slice(&0u16.to_be_bytes());
    gsub_la[sub_la + 16..sub_la + 18].copy_from_slice(&1u16.to_be_bytes());
    for (off, gid) in [(66usize, 20u16), (72, 30)] {
        gsub_la[off..off + 2].copy_from_slice(&1u16.to_be_bytes());
        gsub_la[off + 2..off + 4].copy_from_slice(&1u16.to_be_bytes());
        gsub_la[off + 4..off + 6].copy_from_slice(&gid.to_be_bytes());
    }
    gsub_la[120..122].copy_from_slice(&1u16.to_be_bytes());
    gsub_la[124..126].copy_from_slice(&1u16.to_be_bytes());
    gsub_la[126..128].copy_from_slice(&8u16.to_be_bytes());
    gsub_la[128..130].copy_from_slice(&2u16.to_be_bytes());
    gsub_la[130..132].copy_from_slice(&10u16.to_be_bytes());
    gsub_la[132..134].copy_from_slice(&1u16.to_be_bytes());
    gsub_la[134..136].copy_from_slice(&200u16.to_be_bytes());
    gsub_la[138..140].copy_from_slice(&1u16.to_be_bytes());
    gsub_la[140..142].copy_from_slice(&1u16.to_be_bytes());
    gsub_la[142..144].copy_from_slice(&20u16.to_be_bytes());
    let gsub_zero_bt = GsubEngine::parse(Arc::from(gsub_la), Some((0, 200)));
    assert_eq!(gsub_zero_bt.contextual_rule_count(), 1);
    let mut single_gid = vec![20u16];
    assert_eq!(gsub_zero_bt.apply_contextual(&mut single_gid), 0);
    assert_eq!(single_gid, vec![20]);
    let mut pair_gid = vec![20u16, 30];
    assert_eq!(gsub_zero_bt.apply_contextual(&mut pair_gid), 1);
    assert_eq!(pair_gid, vec![200, 30]);

    // 4. Synthetic OpenType GPOS LookupType 4 (Mark-to-Base) Format 1
    // Base gid 50 anchor=(300, 700), Mark gid 80 anchor=(100, 550) => delta=(200, 150)
    let mut gpos_buf = vec![0u8; 200];
    gpos_buf[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    gpos_buf[4..6].copy_from_slice(&10u16.to_be_bytes());
    gpos_buf[6..8].copy_from_slice(&14u16.to_be_bytes());
    gpos_buf[8..10].copy_from_slice(&30u16.to_be_bytes());
    // FeatureList at 14: 'mark' -> lookup 0
    gpos_buf[14..16].copy_from_slice(&1u16.to_be_bytes());
    gpos_buf[16..20].copy_from_slice(b"mark");
    gpos_buf[20..22].copy_from_slice(&8u16.to_be_bytes());
    gpos_buf[24..26].copy_from_slice(&1u16.to_be_bytes());
    gpos_buf[26..28].copy_from_slice(&0u16.to_be_bytes());
    // LookupList at 30: lookup 0 at +4 (=34), Type 4, 1 subtable at +8 (=42)
    gpos_buf[30..32].copy_from_slice(&1u16.to_be_bytes());
    gpos_buf[32..34].copy_from_slice(&4u16.to_be_bytes());
    gpos_buf[34..36].copy_from_slice(&4u16.to_be_bytes());
    gpos_buf[38..40].copy_from_slice(&1u16.to_be_bytes());
    gpos_buf[40..42].copy_from_slice(&8u16.to_be_bytes());
    // MarkBasePos Format 1 at 42: markCov=+12(54), baseCov=+18(60), classCount=1, markArray=+24(66), baseArray=+42(84)
    let msub = 42usize;
    gpos_buf[msub..msub + 2].copy_from_slice(&1u16.to_be_bytes());
    gpos_buf[msub + 2..msub + 4].copy_from_slice(&12u16.to_be_bytes());
    gpos_buf[msub + 4..msub + 6].copy_from_slice(&18u16.to_be_bytes());
    gpos_buf[msub + 6..msub + 8].copy_from_slice(&1u16.to_be_bytes());
    gpos_buf[msub + 8..msub + 10].copy_from_slice(&24u16.to_be_bytes());
    gpos_buf[msub + 10..msub + 12].copy_from_slice(&42u16.to_be_bytes());
    // markCov (gid 80) at 54, baseCov (gid 50) at 60
    gpos_buf[54..56].copy_from_slice(&1u16.to_be_bytes());
    gpos_buf[56..58].copy_from_slice(&1u16.to_be_bytes());
    gpos_buf[58..60].copy_from_slice(&80u16.to_be_bytes());
    gpos_buf[60..62].copy_from_slice(&1u16.to_be_bytes());
    gpos_buf[62..64].copy_from_slice(&1u16.to_be_bytes());
    gpos_buf[64..66].copy_from_slice(&50u16.to_be_bytes());
    // MarkArray at 66: count=1, record(class=0, anchorOff=+6 => 72): AnchorFmt1 (100, 550)
    gpos_buf[66..68].copy_from_slice(&1u16.to_be_bytes());
    gpos_buf[68..70].copy_from_slice(&0u16.to_be_bytes());
    gpos_buf[70..72].copy_from_slice(&6u16.to_be_bytes());
    gpos_buf[72..74].copy_from_slice(&1u16.to_be_bytes());
    gpos_buf[74..76].copy_from_slice(&100i16.to_be_bytes());
    gpos_buf[76..78].copy_from_slice(&550i16.to_be_bytes());
    // BaseArray at 84: count=1, anchorOff=+4 => 88: AnchorFmt1 (300, 700)
    gpos_buf[84..86].copy_from_slice(&1u16.to_be_bytes());
    gpos_buf[86..88].copy_from_slice(&4u16.to_be_bytes());
    gpos_buf[88..90].copy_from_slice(&1u16.to_be_bytes());
    gpos_buf[90..92].copy_from_slice(&300i16.to_be_bytes());
    gpos_buf[92..94].copy_from_slice(&700i16.to_be_bytes());

    let gpos = KerningEngine::parse(Arc::from(gpos_buf), None, Some((0, 120)));
    assert_eq!(gpos.mark_subtable_count(), 1);
    assert_eq!(
        gpos.query_mark_to_base_offset_funits(50, 80),
        Some((200, 150))
    );
    assert_eq!(gpos.query_mark_to_base_offset_funits(50, 81), None);

    // 5. End-to-end compile_shape_text_layout with Arabic + diacritics and Devanagari Indic text
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 512);
    let mut cse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let bp = TextBodyProps::default();
    for sample in [
        "\u{0628}\u{0644}\u{064E}\u{0627}",
        "\u{0915}\u{094D}\u{0937}\u{093F} \u{0930}\u{094D}\u{0915}",
    ] {
        let para = plain_para(sample, 1800);
        let shape = make_text_shape(vec![para.clone()], bp);
        let cascade = TextStyleCascade {
            default_text_style: None,
            master_tx_styles: None,
            master_placeholder: None,
            layout_placeholder: None,
            slide_shape: &shape,
            slide_rels: None,
            theme_minor_font: "Carlito",
            theme_major_font: "Carlito",
        };
        let layout = compile_shape_text_layout(
            1,
            (Emu::from_inches(5.0), Emu::from_inches(1.0)),
            bp,
            &[para],
            &cascade,
            &mut fonts,
            &mut arena,
            &mut cse,
            &mut stats,
        );
        assert!(!layout.glyphs.is_empty(), "empty glyphs for '{}'", sample);
    }
}

/// Helper: replaces or appends the `GSUB` table inside an existing SFNT `.ttf` byte slice.
fn patch_sfnt_with_custom_gsub(orig: &[u8], custom_gsub: &[u8]) -> Vec<u8> {
    let num_tables = u16::from_be_bytes([orig[4], orig[5]]) as usize;
    let mut records: Vec<([u8; 4], Vec<u8>)> = Vec::with_capacity(num_tables + 1);
    let mut replaced = false;
    for i in 0..num_tables {
        let rec = 12 + i * 16;
        let tag = [orig[rec], orig[rec + 1], orig[rec + 2], orig[rec + 3]];
        let off = u32::from_be_bytes([orig[rec + 8], orig[rec + 9], orig[rec + 10], orig[rec + 11]])
            as usize;
        let len = u32::from_be_bytes([
            orig[rec + 12],
            orig[rec + 13],
            orig[rec + 14],
            orig[rec + 15],
        ]) as usize;
        if &tag == b"GSUB" {
            records.push((tag, custom_gsub.to_vec()));
            replaced = true;
        } else if off + len <= orig.len() {
            records.push((tag, orig[off..off + len].to_vec()));
        }
    }
    if !replaced {
        records.push((*b"GSUB", custom_gsub.to_vec()));
    }
    records.sort_by_key(|(tag, _)| *tag);

    let n = records.len() as u16;
    let mut out = Vec::with_capacity(orig.len() + custom_gsub.len() + 64);
    out.extend_from_slice(&orig[0..4]); // sfntVersion
    out.extend_from_slice(&n.to_be_bytes());
    out.extend_from_slice(&[0u8; 6]); // searchRange, entrySelector, rangeShift
    let dir_start = out.len();
    out.resize(dir_start + records.len() * 16, 0);

    for (idx, (tag, data)) in records.iter().enumerate() {
        while out.len() % 4 != 0 {
            out.push(0);
        }
        let off = out.len() as u32;
        let len = data.len() as u32;
        out.extend_from_slice(data);
        let rec = dir_start + idx * 16;
        out[rec..rec + 4].copy_from_slice(tag);
        out[rec + 8..rec + 12].copy_from_slice(&off.to_be_bytes());
        out[rec + 12..rec + 16].copy_from_slice(&len.to_be_bytes());
    }
    out
}

#[test]
fn end_to_end_layout_applies_opentype_contextual_gsub_and_ligatures_from_font_table() {
    let font_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fonts/Carlito-Regular.ttf");
    let orig_bytes = std::fs::read(&font_path).expect("read Carlito-Regular.ttf");
    let orig_font =
        pptx5_layout::SfntFont::parse(Arc::from(orig_bytes.as_slice()), 0).expect("parse sfnt");
    let gid_a = orig_font.map_char('A');
    let gid_i = orig_font.map_char('i'); // narrow glyph
    let gid_c = orig_font.map_char('C');
    let gid_w = orig_font.map_char('W'); // wide target glyph
    let gid_x = orig_font.map_char('X');
    let gid_y = orig_font.map_char('Y');
    assert_ne!(gid_i, gid_w);

    // Build GSUB table with:
    // - Feature 'calt' -> Lookup 0 (LookupType 6 Chaining Context: A [i] C -> SingleSubst Lookup 1: i -> W)
    // - Feature 'liga' -> Lookup 2 (LookupType 4 Ligature: X + Y -> W)
    let mut g = vec![0u8; 256];
    g[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]); // v1.0
    g[4..6].copy_from_slice(&10u16.to_be_bytes()); // scriptList
    g[6..8].copy_from_slice(&14u16.to_be_bytes()); // featureList
    g[8..10].copy_from_slice(&50u16.to_be_bytes()); // lookupList

    // FeatureList at 14: count=2 ('calt' at +14=28, 'liga' at +20=34)
    g[14..16].copy_from_slice(&2u16.to_be_bytes());
    g[16..20].copy_from_slice(b"calt");
    g[20..22].copy_from_slice(&14u16.to_be_bytes());
    g[22..26].copy_from_slice(b"liga");
    g[26..28].copy_from_slice(&20u16.to_be_bytes());
    // Feature 'calt' at 28 -> lookup 0
    g[30..32].copy_from_slice(&1u16.to_be_bytes());
    g[32..34].copy_from_slice(&0u16.to_be_bytes());
    // Feature 'liga' at 34 -> lookup 2
    g[36..38].copy_from_slice(&1u16.to_be_bytes());
    g[38..40].copy_from_slice(&2u16.to_be_bytes());

    // LookupList at 50: count=3; lookup0=+10 (60), lookup1=+90 (140), lookup2=+130 (180)
    g[50..52].copy_from_slice(&3u16.to_be_bytes());
    g[52..54].copy_from_slice(&10u16.to_be_bytes());
    g[54..56].copy_from_slice(&90u16.to_be_bytes());
    g[56..58].copy_from_slice(&130u16.to_be_bytes());

    // Lookup 0 at 60: Type 6 (Chaining Context Format 3), subtable at +8 (68)
    g[60..62].copy_from_slice(&6u16.to_be_bytes());
    g[64..66].copy_from_slice(&1u16.to_be_bytes());
    g[66..68].copy_from_slice(&8u16.to_be_bytes());
    let s0 = 68usize;
    g[s0..s0 + 2].copy_from_slice(&3u16.to_be_bytes());
    g[s0 + 2..s0 + 4].copy_from_slice(&1u16.to_be_bytes());
    g[s0 + 4..s0 + 6].copy_from_slice(&24u16.to_be_bytes()); // bt cov at 92
    g[s0 + 6..s0 + 8].copy_from_slice(&1u16.to_be_bytes());
    g[s0 + 8..s0 + 10].copy_from_slice(&30u16.to_be_bytes()); // in cov at 98
    g[s0 + 10..s0 + 12].copy_from_slice(&1u16.to_be_bytes());
    g[s0 + 12..s0 + 14].copy_from_slice(&36u16.to_be_bytes()); // la cov at 104
    g[s0 + 14..s0 + 16].copy_from_slice(&1u16.to_be_bytes()); // 1 seq lookup
    g[s0 + 16..s0 + 18].copy_from_slice(&0u16.to_be_bytes()); // seqIdx=0
    g[s0 + 18..s0 + 20].copy_from_slice(&1u16.to_be_bytes()); // lookupIdx=1
    for (off, gid) in [(92usize, gid_a), (98, gid_i), (104, gid_c)] {
        g[off..off + 2].copy_from_slice(&1u16.to_be_bytes());
        g[off + 2..off + 4].copy_from_slice(&1u16.to_be_bytes());
        g[off + 4..off + 6].copy_from_slice(&gid.to_be_bytes());
    }

    // Lookup 1 at 140: Type 1 (SingleSubst Format 2), subtable at +8 (148): gid_i -> gid_w
    g[140..142].copy_from_slice(&1u16.to_be_bytes());
    g[144..146].copy_from_slice(&1u16.to_be_bytes());
    g[146..148].copy_from_slice(&8u16.to_be_bytes());
    let s1 = 148usize;
    g[s1..s1 + 2].copy_from_slice(&2u16.to_be_bytes());
    g[s1 + 2..s1 + 4].copy_from_slice(&10u16.to_be_bytes()); // cov at 158
    g[s1 + 4..s1 + 6].copy_from_slice(&1u16.to_be_bytes());
    g[s1 + 6..s1 + 8].copy_from_slice(&gid_w.to_be_bytes());
    g[158..160].copy_from_slice(&1u16.to_be_bytes());
    g[160..162].copy_from_slice(&1u16.to_be_bytes());
    g[162..164].copy_from_slice(&gid_i.to_be_bytes());

    // Lookup 2 at 180: Type 4 (LigatureSubst Format 1), subtable at +8 (188): gid_x + gid_y -> gid_w
    g[180..182].copy_from_slice(&4u16.to_be_bytes());
    g[184..186].copy_from_slice(&1u16.to_be_bytes());
    g[186..188].copy_from_slice(&8u16.to_be_bytes());
    let s2 = 188usize;
    g[s2..s2 + 2].copy_from_slice(&1u16.to_be_bytes()); // format 1
    g[s2 + 2..s2 + 4].copy_from_slice(&10u16.to_be_bytes()); // cov at 198
    g[s2 + 4..s2 + 6].copy_from_slice(&1u16.to_be_bytes()); // ligSetCount=1
    g[s2 + 6..s2 + 8].copy_from_slice(&16u16.to_be_bytes()); // ligSet at 204
                                                             // cov at 198: [gid_x]
    g[198..200].copy_from_slice(&1u16.to_be_bytes());
    g[200..202].copy_from_slice(&1u16.to_be_bytes());
    g[202..204].copy_from_slice(&gid_x.to_be_bytes());
    // ligSet at 204: ligCount=1, ligOff=+4 (208)
    g[204..206].copy_from_slice(&1u16.to_be_bytes());
    g[206..208].copy_from_slice(&4u16.to_be_bytes());
    // ligature at 208: ligGlyph=gid_w, compCount=2, comp[1]=gid_y
    g[208..210].copy_from_slice(&gid_w.to_be_bytes());
    g[210..212].copy_from_slice(&2u16.to_be_bytes());
    g[212..214].copy_from_slice(&gid_y.to_be_bytes());

    let patched_bytes: Arc<[u8]> = Arc::from(patch_sfnt_with_custom_gsub(&orig_bytes, &g));

    struct SingleFontDb(Arc<[u8]>);
    impl pptx5_layout::SharedFontDb for SingleFontDb {
        fn query_font(
            &self,
            family: &str,
            _bold: bool,
            _italic: bool,
        ) -> Option<(Arc<[u8]>, usize)> {
            if family.eq_ignore_ascii_case("CarlitoCtxTest") {
                Some((Arc::clone(&self.0), 0))
            } else {
                None
            }
        }
    }

    let mut fonts = FontRegistry::with_shared_font_db(Arc::new(SingleFontDb(patched_bytes)));
    let mut arena = PathArena::with_capacity(64, 512);
    let mut cse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let bp = TextBodyProps::default();

    let run_layout = |text: &str,
                      fonts: &mut FontRegistry,
                      arena: &mut PathArena,
                      cse: &mut HashMap<_, _>,
                      stats: &mut LayoutCseStats| {
        let para = plain_para(text, 2400);
        let mut shape = make_text_shape(vec![para.clone()], bp);
        shape.style_font_family = Some("CarlitoCtxTest".to_string());
        let cascade = TextStyleCascade {
            default_text_style: None,
            master_tx_styles: None,
            master_placeholder: None,
            layout_placeholder: None,
            slide_shape: &shape,
            slide_rels: None,
            theme_minor_font: "CarlitoCtxTest",
            theme_major_font: "CarlitoCtxTest",
        };
        compile_shape_text_layout(
            1,
            (Emu::from_inches(6.0), Emu::from_inches(1.2)),
            bp,
            &[para],
            &cascade,
            fonts,
            arena,
            cse,
            stats,
        )
    };

    let layout_match = run_layout("AiC", &mut fonts, &mut arena, &mut cse, &mut stats);
    let layout_nomatch = run_layout("AiZ", &mut fonts, &mut arena, &mut cse, &mut stats);
    let layout_ref_w = run_layout("W", &mut fonts, &mut arena, &mut cse, &mut stats);
    let layout_liga = run_layout("XY", &mut fonts, &mut arena, &mut cse, &mut stats);

    assert_eq!(layout_match.glyphs.len(), 3);
    assert_eq!(layout_nomatch.glyphs.len(), 3);
    // Contextual rule replaced 'i' with 'W' in "AiC", so glyph 1 reuses 'W''s CSE path_ref
    // and glyph 2 ('C') is shifted significantly further right than glyph 2 ('Z') in "AiZ"!
    assert_eq!(
        layout_match.glyphs[1].path_ref, layout_ref_w.glyphs[0].path_ref,
        "GSUB LookupType 6 contextual rule must substitute 'i' -> 'W' in CompiledTextLayout"
    );
    assert_ne!(
        layout_nomatch.glyphs[1].path_ref, layout_ref_w.glyphs[0].path_ref,
        "non-matching lookahead 'Z' must NOT trigger contextual substitution"
    );
    assert!(
        layout_match.glyphs[2].local_affine_emu.tx
            > layout_nomatch.glyphs[2].local_affine_emu.tx + 100_000.0,
        "substituted wide 'W' glyph must shift trailing glyph right ({} vs {})",
        layout_match.glyphs[2].local_affine_emu.tx,
        layout_nomatch.glyphs[2].local_affine_emu.tx
    );

    // Ligature rule collapsed 'X' + 'Y' -> single 'W' glyph in CompiledTextLayout!
    assert_eq!(
        layout_liga.glyphs.len(),
        1,
        "GSUB LookupType 4 ligature must collapse 'XY' into 1 glyph"
    );
    assert_eq!(
        layout_liga.glyphs[0].path_ref, layout_ref_w.glyphs[0].path_ref,
        "ligature glyph must use target 'W' path_ref"
    );
    assert_eq!(
        layout_liga.svg_spans[0].text, "XY",
        "ligature glyph collapse must preserve original searchable text 'XY'"
    );
}
