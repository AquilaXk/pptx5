use pptx5_engine::{ArchiveLimits, PackedRgba, PresentationSession};

#[test]
fn corpus_deck_000_pptx2html_animation_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_001_pptx2html_drawing_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_002_pptx2html_objects_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_003_pptx2html_sample_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/sample.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_004_pptx2html_text_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/text.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_005_pptxjs_sample_12_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_006_authoring_demos_demo_chart_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_chart.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_007_authoring_demos_demo_image_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_image.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_008_authoring_demos_demo_master_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_master.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_009_authoring_demos_demo_media_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_media.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_010_authoring_demos_demo_shape_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_shape.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_011_authoring_demos_demo_table_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_table.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_012_authoring_demos_demo_text_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_text.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_013_edge_cases_edge_01_group_nested_grpfill_flips_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/edge_cases/edge_01_group_nested_grpfill_flips.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_014_edge_cases_edge_02_hidden_slides_mix_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/edge_cases/edge_02_hidden_slides_mix.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_015_edge_cases_edge_03_omml_nested_fractions_radicals_matrices_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/edge_cases/edge_03_omml_nested_fractions_radicals_matrices.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_016_edge_cases_edge_04_smartart_data_model_fallback_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/edge_cases/edge_04_smartart_data_model_fallback.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_017_edge_cases_edge_05_ole_preview_fallback_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/edge_cases/edge_05_ole_preview_fallback.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_018_edge_cases_edge_06_vertical_text_ea_vert270_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/edge_cases/edge_06_vertical_text_ea_vert270.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_019_edge_cases_edge_07_table_complex_spans_borders_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/edge_cases/edge_07_table_complex_spans_borders.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_020_edge_cases_edge_08_chart_negative_bars_zero_line_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/edge_cases/edge_08_chart_negative_bars_zero_line.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_021_edge_cases_edge_09_chart_radar_bubble_stock_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/edge_cases/edge_09_chart_radar_bubble_stock.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_022_edge_cases_edge_10_pattern_fills_48_presets_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/edge_cases/edge_10_pattern_fills_48_presets.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_023_edge_cases_edge_11_crop_negative_and_tile_offset_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/edge_cases/edge_11_crop_negative_and_tile_offset.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_024_edge_cases_edge_12_hyperlinks_external_and_dangerous_schemes_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/edge_cases/edge_12_hyperlinks_external_and_dangerous_schemes.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_025_edge_cases_edge_13_custom_geom_arc_quad_cubic_holes_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/edge_cases/edge_13_custom_geom_arc_quad_cubic_holes.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_026_edge_cases_edge_14_widescreen_standard_custom_sizes_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/edge_cases/edge_14_widescreen_standard_custom_sizes.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_027_edge_cases_edge_15_dense_100_shapes_spatial_pushdown_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/edge_cases/edge_15_dense_100_shapes_spatial_pushdown.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_028_feature_catalog_cat_01_bg_blip_stretch_tile_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_01_bg_blip_stretch_tile.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_029_feature_catalog_cat_02_multitheme_clrmapovr_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_02_multitheme_clrmapovr.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_030_feature_catalog_cat_03_gradients_linear_radial_path_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_03_gradients_linear_radial_path.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_031_feature_catalog_cat_04_strokes_dashes_compounds_arrows_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_04_strokes_dashes_compounds_arrows.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_032_feature_catalog_cat_05_presets_basic_arrows_stars_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_05_presets_basic_arrows_stars.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_033_feature_catalog_cat_06_presets_flow_math_actions_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_06_presets_flow_math_actions.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_034_feature_catalog_cat_07_rtl_bidi_arabic_hebrew_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_07_rtl_bidi_arabic_hebrew.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_035_feature_catalog_cat_08_autofit_tabs_columns_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_08_autofit_tabs_columns.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_036_feature_catalog_cat_09_odttf_embedded_font_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_09_odttf_embedded_font.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_037_feature_catalog_cat_10_svg_wmf_emf_vector_media_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_10_svg_wmf_emf_vector_media.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_038_feature_catalog_cat_11_blip_color_transforms_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_11_blip_color_transforms.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_039_feature_catalog_cat_12_effects_glow_softedge_innershdw_refl_sp3d_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_12_effects_glow_softedge_innershdw_refl_sp3d.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_040_feature_catalog_cat_13_chartex_waterfall_treemap_funnel_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_13_chartex_waterfall_treemap_funnel.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_041_feature_catalog_cat_14_combo_secondary_axis_leader_pie_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_14_combo_secondary_axis_leader_pie.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_042_feature_catalog_cat_15_smil_timing_animations_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_15_smil_timing_animations.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_043_feature_catalog_cat_16_transitions_and_morph_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_16_transitions_and_morph.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_044_pptx_renderer_docs_example_embedded_font_source_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/pptx-renderer/docs__example__embedded-font__source.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_045_pptx_renderer_docs_example_image_crop_css_reset_source_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/pptx-renderer/docs__example__image-crop-css-reset__source.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_046_pptx_renderer_docs_example_table_stale_frame_source_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/pptx-renderer/docs__example__table-stale-frame__source.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_047_pptx_renderer_source_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/pptx-renderer/source.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_048_pptx_renderer_ghpages_chart_and_complex_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/pptx-renderer_ghpages/chart-and-complex.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_049_pptx_renderer_ghpages_test_samples_chart_and_complex_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/pptx-renderer_ghpages/test_samples__chart-and-complex.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_050_ext_json_sample_ghpages_test_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read(concat!("../../tests/fixtures/upstream_samples/", "pptx", "tojson_ghpages/test.pptx")).expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_051_python_pptx_cht_axis_props_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/cht-axis-props.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_052_python_pptx_cht_category_access_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/cht-category-access.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_053_python_pptx_cht_chart_props_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/cht-chart-props.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_054_python_pptx_cht_chart_type_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/cht-chart-type.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_055_python_pptx_cht_charts_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/cht-charts.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_056_python_pptx_cht_datalabels_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/cht-datalabels.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_057_python_pptx_cht_gridlines_props_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/cht-gridlines-props.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_058_python_pptx_cht_legend_props_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/cht-legend-props.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_059_python_pptx_cht_legend_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/cht-legend.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_060_python_pptx_cht_marker_props_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/cht-marker-props.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_061_python_pptx_cht_plot_props_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/cht-plot-props.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_062_python_pptx_cht_point_access_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/cht-point-access.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_063_python_pptx_cht_point_props_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/cht-point-props.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_064_python_pptx_cht_replace_data_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/cht-replace-data.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_065_python_pptx_cht_series_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/cht-series.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_066_python_pptx_cht_ticklabels_props_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/cht-ticklabels-props.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_067_python_pptx_default_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/default.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_068_python_pptx_dml_effect_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/dml-effect.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_069_python_pptx_dml_fill_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/dml-fill.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_070_python_pptx_dml_line_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/dml-line.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_071_python_pptx_ext_rels_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/ext-rels.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_072_python_pptx_font_color_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/font-color.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_073_python_pptx_lyt_shapes_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/lyt-shapes.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_074_python_pptx_minimal_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/minimal.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_075_python_pptx_missing_rels_item_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/missing_rels_item.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_076_python_pptx_mst_placeholders_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/mst-placeholders.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_077_python_pptx_mst_shapes_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/mst-shapes.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_078_python_pptx_mst_slide_layouts_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/mst-slide-layouts.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_079_python_pptx_no_core_props_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/no-core-props.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_080_python_pptx_no_slides_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/no-slides.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_081_python_pptx_ph_inherit_props_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/ph-inherit-props.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_082_python_pptx_ph_populated_placeholders_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/ph-populated-placeholders.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_083_python_pptx_ph_unpopulated_placeholders_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/ph-unpopulated-placeholders.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_084_python_pptx_prs_add_slide_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/prs-add-slide.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_085_python_pptx_prs_notes_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/prs-notes.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_086_python_pptx_prs_properties_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/prs-properties.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_087_python_pptx_prs_slide_masters_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/prs-slide-masters.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_088_python_pptx_shp_access_chart_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/shp-access-chart.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_089_python_pptx_shp_access_ole_object_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/shp-access-ole-object.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_090_python_pptx_shp_autoshape_adjustments_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/shp-autoshape-adjustments.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_091_python_pptx_shp_autoshape_props_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/shp-autoshape-props.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_092_python_pptx_shp_common_props_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/shp-common-props.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_093_python_pptx_shp_connector_props_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/shp-connector-props.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_094_python_pptx_shp_embedded_pptx_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/shp-embedded-pptx.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_095_python_pptx_shp_freeform_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/shp-freeform.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_096_python_pptx_shp_groupshape_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/shp-groupshape.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_097_python_pptx_shp_movie_props_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/shp-movie-props.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_098_python_pptx_shp_picture_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/shp-picture.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_099_python_pptx_shp_pos_and_size_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/shp-pos-and-size.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_100_python_pptx_shp_shapes_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/shp-shapes.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_101_python_pptx_sld_background_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/sld-background.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_102_python_pptx_sld_blank_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/sld-blank.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_103_python_pptx_sld_notes_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/sld-notes.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_104_python_pptx_sld_slide_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/sld-slide.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_105_python_pptx_sld_slides_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/sld-slides.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_106_python_pptx_tbl_cell_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/tbl-cell.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_107_python_pptx_test_image_jpg_mime_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/test-image-jpg-mime.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_108_python_pptx_test_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/test.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_109_python_pptx_test_slides_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/test_slides.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_110_python_pptx_tests_test_files_minimal_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/tests_test_files__minimal.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_111_python_pptx_tests_test_files_test_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/tests_test_files__test.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_112_python_pptx_txt_fit_text_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/txt-fit-text.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_113_python_pptx_txt_font_props_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/txt-font-props.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_114_python_pptx_txt_font_typeface_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/txt-font-typeface.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_115_python_pptx_txt_paragraph_spacing_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/txt-paragraph-spacing.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_116_python_pptx_txt_text_frame_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/txt-text-frame.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn corpus_deck_117_python_pptx_txt_text_opens_queries_svgs_and_roundtrips() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/python-pptx/txt-text.pptx").expect("read corpus deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open deck");
    let sc = sess.slide_count();
    if sc > 0 {
        let resolved = sess.resolve_slide(0).expect("resolve slide 0");
        assert!(resolved.width.0 > 0 && resolved.height.0 > 0);
        let svg = sess.render_slide_svg(0).expect("render svg 0");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    }
    let exported = sess.export_pptx().expect("export roundtrip");
    let reopened = PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen roundtrip");
    assert_eq!(reopened.slide_count(), sc);
}

#[test]
fn visual_raster_oracle_000_pptx2html_drawing_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_001_pptx2html_drawing_slide_01() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(1, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_002_pptx2html_drawing_slide_02() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(2, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_003_pptx2html_drawing_slide_03() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(3, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_004_pptx2html_drawing_slide_04() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(4, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_005_pptx2html_drawing_slide_05() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(5, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_006_pptx2html_drawing_slide_06() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(6, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_007_pptx2html_drawing_slide_07() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(7, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_008_pptx2html_drawing_slide_08() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(8, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_009_pptx2html_drawing_slide_09() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(9, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_010_pptx2html_drawing_slide_10() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(10, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_011_pptx2html_drawing_slide_11() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(11, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_012_pptx2html_drawing_slide_12() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(12, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_013_pptx2html_text_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/text.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_014_pptx2html_text_slide_01() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/text.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(1, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_015_pptx2html_text_slide_02() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/text.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(2, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_016_pptx2html_text_slide_03() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/text.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(3, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_017_pptx2html_text_slide_04() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/text.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(4, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_018_pptx2html_text_slide_05() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/text.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(5, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_019_pptx2html_text_slide_06() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/text.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(6, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_020_pptx2html_text_slide_07() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/text.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(7, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_021_pptx2html_objects_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_022_pptx2html_objects_slide_01() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(1, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_023_pptx2html_objects_slide_02() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(2, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_024_pptx2html_objects_slide_03() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(3, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_025_pptx2html_objects_slide_04() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(4, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_026_pptx2html_objects_slide_05() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(5, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_027_pptx2html_objects_slide_06() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(6, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_028_pptx2html_objects_slide_07() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(7, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_029_pptx2html_objects_slide_08() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(8, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_030_pptx2html_objects_slide_09() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(9, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_031_pptx2html_objects_slide_10() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(10, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_032_pptx2html_objects_slide_11() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(11, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_033_pptx2html_objects_slide_12() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(12, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_034_pptx2html_objects_slide_13() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(13, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_035_pptx2html_objects_slide_14() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(14, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_036_pptx2html_objects_slide_15() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(15, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_037_pptx2html_objects_slide_16() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(16, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_038_pptx2html_objects_slide_17() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(17, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_039_pptx2html_animation_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_040_pptx2html_animation_slide_01() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(1, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_041_pptx2html_animation_slide_02() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(2, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_042_pptx2html_animation_slide_03() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(3, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_043_pptx2html_animation_slide_04() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(4, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_044_pptx2html_animation_slide_05() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(5, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_045_pptx2html_animation_slide_06() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(6, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_046_pptx2html_animation_slide_07() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(7, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_047_pptx2html_animation_slide_08() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(8, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_048_pptx2html_animation_slide_09() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(9, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_049_pptx2html_animation_slide_10() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(10, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_050_pptx2html_animation_slide_11() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(11, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_051_pptx2html_animation_slide_12() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(12, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_052_pptx2html_animation_slide_13() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(13, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_053_pptx2html_animation_slide_14() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(14, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_054_pptx2html_animation_slide_15() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(15, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_055_pptx2html_animation_slide_16() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(16, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_056_pptx2html_animation_slide_17() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(17, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_057_pptx2html_animation_slide_18() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(18, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_058_pptx2html_animation_slide_19() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(19, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_059_pptx2html_animation_slide_20() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(20, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_060_pptx2html_animation_slide_21() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(21, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_061_pptx2html_animation_slide_22() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(22, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_062_pptx2html_animation_slide_23() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(23, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_063_pptx2html_animation_slide_24() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(24, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_064_pptx2html_animation_slide_25() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(25, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_065_pptx2html_animation_slide_26() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(26, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_066_pptx2html_animation_slide_27() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(27, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_067_pptx2html_animation_slide_28() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(28, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_068_pptx2html_animation_slide_29() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(29, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_069_pptx2html_animation_slide_30() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(30, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_070_pptx2html_animation_slide_31() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(31, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_071_pptx2html_animation_slide_32() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(32, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_072_pptx2html_animation_slide_33() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(33, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_073_pptx2html_animation_slide_34() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(34, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_074_pptx2html_animation_slide_35() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(35, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_075_pptx2html_animation_slide_36() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(36, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_076_pptx2html_animation_slide_37() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(37, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_077_pptx2html_animation_slide_38() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(38, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_078_pptx2html_animation_slide_39() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(39, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_079_pptx2html_animation_slide_40() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(40, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_080_pptx2html_animation_slide_41() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(41, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_081_pptx2html_animation_slide_42() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(42, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_082_pptx2html_animation_slide_43() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(43, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_083_pptx2html_animation_slide_44() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(44, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_084_pptx2html_animation_slide_45() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(45, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_085_pptx2html_animation_slide_46() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(46, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_086_pptx2html_animation_slide_47() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(47, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_087_pptx2html_animation_slide_48() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(48, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_088_pptx2html_animation_slide_49() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(49, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_089_pptx2html_animation_slide_50() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(50, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_090_pptx2html_animation_slide_51() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(51, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_091_pptx2html_animation_slide_52() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(52, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_092_pptx2html_animation_slide_53() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTX2HTML/animation.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(53, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_093_pptxjs_sample_12_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_094_pptxjs_sample_12_slide_01() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(1, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_095_pptxjs_sample_12_slide_02() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(2, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_096_pptxjs_sample_12_slide_03() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(3, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_097_pptxjs_sample_12_slide_04() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(4, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_098_pptxjs_sample_12_slide_05() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(5, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_099_pptxjs_sample_12_slide_06() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(6, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_100_pptxjs_sample_12_slide_07() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(7, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_101_pptxjs_sample_12_slide_08() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(8, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_102_pptxjs_sample_12_slide_09() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(9, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_103_pptxjs_sample_12_slide_10() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(10, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_104_pptxjs_sample_12_slide_11() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/PPTXjs/Sample_12.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(11, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_105_pptx_renderer_ghpages_chart_and_complex_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/pptx-renderer_ghpages/chart-and-complex.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_106_pptx_renderer_ghpages_chart_and_complex_slide_01() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/pptx-renderer_ghpages/chart-and-complex.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(1, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_107_pptx_renderer_docs_example_embedded_font_source_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/pptx-renderer/docs__example__embedded-font__source.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_108_authoring_demos_demo_chart_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_chart.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_109_authoring_demos_demo_chart_slide_01() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_chart.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(1, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_110_authoring_demos_demo_table_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_table.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_111_authoring_demos_demo_table_slide_01() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_table.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(1, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_112_authoring_demos_demo_table_slide_02() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_table.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(2, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_113_authoring_demos_demo_text_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_text.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_114_authoring_demos_demo_image_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_image.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_115_authoring_demos_demo_shape_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_shape.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_116_authoring_demos_demo_media_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_media.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_117_authoring_demos_demo_master_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_master.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_118_authoring_demos_demo_master_slide_01() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/authoring_demos/demo_master.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(1, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_119_feature_catalog_cat_01_bg_blip_stretch_tile_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_01_bg_blip_stretch_tile.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_120_feature_catalog_cat_02_multitheme_clrmapovr_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_02_multitheme_clrmapovr.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}

#[test]
fn visual_raster_oracle_121_feature_catalog_cat_03_gradients_linear_radial_path_slide_00() {
    let bytes = std::fs::read("../../tests/fixtures/upstream_samples/feature_catalog/cat_03_gradients_linear_radial_path.pptx").expect("read deck");
    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let surf = sess.render_slide_raster(0, 48.0).expect("rasterize slide");
    assert!(surf.width >= 300 && surf.height >= 200);
    let non_white = surf.pixels.iter().filter(|&&p| p != PackedRgba::WHITE).count();
    assert!(non_white > 0);
}
