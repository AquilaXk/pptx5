//! Integration tests verifying `tests/fixtures/corpus_feature_tags.tsv` Feature x Sample
//! coverage floors AND validating/compiling/rendering every targeted clean-room fixture in
//! `tests/fixtures/targeted_samples/`.

use pptx5_engine::{validate_presentation, ArchiveLimits, PresentationSession};
use std::collections::BTreeMap;
use std::path::Path;

#[test]
fn corpus_feature_tags_tsv_meets_minimum_feature_coverage_floors() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let tsv_path = root.join("tests/fixtures/corpus_feature_tags.tsv");
    let raw = std::fs::read_to_string(&tsv_path).expect("read corpus_feature_tags.tsv");

    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut deck_count = 0usize;
    let mut targeted_count = 0usize;

    for (idx, line) in raw.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        assert_eq!(cols.len(), 5, "expected 5 TSV columns on line {}", idx + 1);
        let tier = cols[0];
        let rel_path = cols[1];
        assert!(
            root.join(rel_path).is_file(),
            "tagged fixture missing on disk: {rel_path}"
        );
        deck_count += 1;
        if tier == "targeted" {
            targeted_count += 1;
        }
        if cols[4] != "-" {
            for tag in cols[4].split(',') {
                *counts.entry(tag.to_string()).or_insert(0) += 1;
            }
        }
    }

    assert!(
        deck_count >= 220,
        "expected >= 220 total tagged decks, got {deck_count}"
    );
    assert!(
        targeted_count >= 15,
        "expected >= 15 targeted decks, got {targeted_count}"
    );

    let required_floors: &[(&str, usize)] = &[
        ("shapes", 50),
        ("groups", 20),
        ("tables", 20),
        ("charts", 15),
        ("chartex", 3),
        ("smartart", 5),
        ("uncached_smartart", 3),
        ("animations", 10),
        ("transitions", 5),
        ("media", 30),
        ("math", 3),
        ("ink", 4),
        ("embedded_fonts", 4),
        ("comments", 3),
        ("masters", 100),
        ("wordart", 3),
        ("hyperlinks", 15),
        ("notes", 15),
    ];

    for &(tag, min_needed) in required_floors {
        let got = counts.get(tag).copied().unwrap_or(0);
        assert!(
            got >= min_needed,
            "feature '{tag}' coverage {got} < required floor {min_needed}"
        );
    }
}

#[test]
fn targeted_sparse_feature_samples_open_validate_compile_and_render_non_blank() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let targeted_dir = root.join("tests/fixtures/targeted_samples");
    let mut paths: Vec<_> = std::fs::read_dir(&targeted_dir)
        .expect("read targeted_samples dir")
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("pptx"))
        .collect();
    paths.sort();
    assert_eq!(paths.len(), 15, "expected 15 targeted fixtures");

    let limits = ArchiveLimits::default();
    for path in &paths {
        let fname = path
            .file_name()
            .and_then(|s| s.to_str())
            .expect("utf8 filename");
        let bytes = std::fs::read(path).expect("read targeted pptx");
        let session = PresentationSession::open(&bytes, limits)
            .unwrap_or_else(|e| panic!("failed to open {fname}: {e:?}"));
        let val = validate_presentation(&session).expect("validate");
        assert!(val.valid, "targeted fixture {fname} failed validation");

        let resolved = session
            .resolve_slide(0)
            .unwrap_or_else(|e| panic!("failed to resolve {fname}#0: {e:?}"));
        assert!(
            !resolved.nodes.is_empty(),
            "targeted fixture {fname}#0 resolved to 0 nodes"
        );

        let q = session
            .query(0)
            .full_render()
            .run()
            .unwrap_or_else(|e| panic!("failed to compile {fname}#0: {e:?}"));
        if fname.starts_with("chartex_") {
            let mut chartex_count = 0usize;
            for s_idx in 0..session.slide_count() {
                let sq = session
                    .query(s_idx)
                    .full_render()
                    .run()
                    .unwrap_or_else(|e| panic!("failed to compile {fname}#{s_idx}: {e:?}"));
                let charts: Vec<_> = sq.nodes.iter().filter_map(|n| n.chart.as_ref()).collect();
                if charts.is_empty() {
                    continue;
                }
                for chart in charts {
                    chartex_count += 1;
                    let mut path_prims = 0usize;
                    let mut filled_prims = 0usize;
                    let mut text_prims = 0usize;
                    let mut distinct_rgb: Vec<(u8, u8, u8)> = Vec::new();
                    for p in &chart.primitives {
                        match p {
                            pptx5_engine::ChartPrimitive::Path { fill, .. } => {
                                path_prims += 1;
                                if let pptx5_model::FillStyle::Solid { color, alpha } = fill {
                                    if *alpha > 0 {
                                        filled_prims += 1;
                                        let rgb = (color.r, color.g, color.b);
                                        if !distinct_rgb.contains(&rgb) {
                                            distinct_rgb.push(rgb);
                                        }
                                    }
                                }
                            }
                            pptx5_engine::ChartPrimitive::Text { .. } => text_prims += 1,
                        }
                    }
                    assert!(
                        path_prims >= 4 && filled_prims >= 2,
                        "ChartEx fixture {fname}#{s_idx} emitted paths={path_prims} filled={filled_prims}"
                    );
                    assert!(
                        text_prims >= 2,
                        "ChartEx fixture {fname}#{s_idx} emitted only {text_prims} chart text labels"
                    );
                    assert!(
                        !distinct_rgb.is_empty(),
                        "ChartEx fixture {fname}#{s_idx} emitted 0 distinct fill colors"
                    );
                }
                let svg = session.render_slide_svg(s_idx).expect("render ChartEx SVG");
                assert!(
                    svg.contains("<path ") && svg.contains("<text "),
                    "ChartEx fixture {fname}#{s_idx} SVG must contain both vector paths and labels"
                );
            }
            assert!(
                chartex_count >= 1,
                "ChartEx fixture {fname} compiled 0 charts across all slides"
            );
        }
        if fname.starts_with("uncached_smartart_") {
            assert!(
                q.nodes.len() >= 5,
                "Uncached SmartArt fixture {fname} should synthesize diagram shapes (got {})",
                q.nodes.len()
            );
        }

        let surf = session
            .render_slide_raster(0, 48.0)
            .unwrap_or_else(|e| panic!("failed to render {fname}#0: {e:?}"));
        let non_white = surf
            .pixels
            .iter()
            .filter(|p| p.r() < 245 || p.g() < 245 || p.b() < 245)
            .count();
        assert!(
            non_white > 250,
            "targeted fixture {fname}#0 rendered blank ({non_white} non-white px)"
        );
    }
}

fn compute_ink_iou_pm1_and_bbox_iou(
    a: &pptx5_raster::RasterSurface,
    b: &pptx5_raster::RasterSurface,
) -> (f64, f64) {
    let w = a.width.min(b.width) as usize;
    let h = a.height.min(b.height) as usize;
    let is_ink = |p: pptx5_model::PackedRgba| p.r() < 248 || p.g() < 248 || p.b() < 248;

    let mut union_px = 0usize;
    let mut inter_pm1 = 0usize;
    let (mut ax0, mut ay0, mut ax1, mut ay1) = (w, h, 0usize, 0usize);
    let (mut bx0, mut by0, mut bx1, mut by1) = (w, h, 0usize, 0usize);
    let mut a_any = false;
    let mut b_any = false;

    for y in 0..h {
        let ra = y * (a.width as usize);
        let rb = y * (b.width as usize);
        for x in 0..w {
            let ai = is_ink(a.pixels[ra + x]);
            let bi = is_ink(b.pixels[rb + x]);
            if ai {
                a_any = true;
                ax0 = ax0.min(x);
                ay0 = ay0.min(y);
                ax1 = ax1.max(x);
                ay1 = ay1.max(y);
            }
            if bi {
                b_any = true;
                bx0 = bx0.min(x);
                by0 = by0.min(y);
                bx1 = bx1.max(x);
                by1 = by1.max(y);
            }
            if ai || bi {
                union_px += 1;
                if ai && bi {
                    inter_pm1 += 1;
                } else {
                    let y_lo = y.saturating_sub(1);
                    let y_hi = (y + 1).min(h - 1);
                    let x_lo = x.saturating_sub(1);
                    let x_hi = (x + 1).min(w - 1);
                    let mut matched = false;
                    'nbr: for ny in y_lo..=y_hi {
                        for nx in x_lo..=x_hi {
                            if ai && is_ink(b.pixels[ny * (b.width as usize) + nx])
                                || bi && is_ink(a.pixels[ny * (a.width as usize) + nx])
                            {
                                matched = true;
                                break 'nbr;
                            }
                        }
                    }
                    if matched {
                        inter_pm1 += 1;
                    }
                }
            }
        }
    }

    let ink_iou_pm1 = if union_px > 0 {
        (inter_pm1 as f64) * 100.0 / (union_px as f64)
    } else {
        0.0
    };
    let bbox_iou = if a_any && b_any {
        let ix0 = ax0.max(bx0);
        let iy0 = ay0.max(by0);
        let ix1 = ax1.min(bx1);
        let iy1 = ay1.min(by1);
        let inter = if ix1 >= ix0 && iy1 >= iy0 {
            (ix1 - ix0 + 1) * (iy1 - iy0 + 1)
        } else {
            0
        };
        let area_a = (ax1 - ax0 + 1) * (ay1 - ay0 + 1);
        let area_b = (bx1 - bx0 + 1) * (by1 - by0 + 1);
        let uni = area_a + area_b - inter;
        if uni > 0 {
            (inter as f64) * 100.0 / (uni as f64)
        } else {
            0.0
        }
    } else {
        0.0
    };
    (ink_iou_pm1, bbox_iou)
}

#[test]
fn uncached_smartart_solver_matches_cached_drawing_pixel_similarity_and_layout_overlap() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let limits = ArchiveLimits {
        max_entries: 4_096,
        max_single_entry_bytes: 32 * 1024 * 1024,
        max_total_uncompressed_bytes: 128 * 1024 * 1024,
    };

    // Real upstream SmartArt decks covering List/Grid, Venn, OrgChart Hierarchy, and Hexagon families.
    // (rel_path, slide_idx, min_ssim, min_ink_iou_pm1_pct, min_bbox_iou_pct)
    let cases: &[(&str, usize, f64, f64, f64)] = &[
        (
            "tests/fixtures/upstream_samples/apache-poi/SmartArt.pptx",
            0,
            0.85,
            60.0,
            65.0,
        ),
        (
            "tests/fixtures/upstream_samples/apache-tika/testPPT_groups.pptx",
            1,
            0.92,
            85.0,
            90.0,
        ),
        (
            "tests/fixtures/upstream_samples/apache-tika/testPPT_diagramData.pptx",
            0,
            0.85,
            45.0,
            65.0,
        ),
        (
            "tests/fixtures/upstream_samples/apache-poi/smartart-simple.pptx",
            0,
            0.68,
            80.0,
            75.0,
        ),
        (
            "tests/fixtures/upstream_samples/apache-poi/smartart-rotated-text.pptx",
            0,
            0.55,
            45.0,
            50.0,
        ),
    ];

    for &(rel, slide_idx, min_ssim, min_iou, min_bbox) in cases {
        let bytes = std::fs::read(root.join(rel)).expect("read SmartArt corpus deck");
        let cached_sess = PresentationSession::open(&bytes, limits).expect("open cached deck");
        let cached_surf = cached_sess
            .render_slide_raster(slide_idx, 72.0)
            .expect("render cached SmartArt");

        let mut uncached_sess =
            PresentationSession::open(&bytes, limits).expect("open uncached deck");
        let removed = uncached_sess
            .rebuild_smartart_layouts(slide_idx)
            .expect("strip cached diagrams/drawing*.xml");
        assert!(
            removed >= 1,
            "{rel}#{slide_idx} must strip >= 1 cached diagrams/drawing*.xml part"
        );
        let uncached_surf = uncached_sess
            .render_slide_raster(slide_idx, 72.0)
            .expect("render uncached SmartArt");

        let parity = pptx5_raster::compare_raster_surfaces(&cached_surf, &uncached_surf);
        let (ink_iou_pm1, bbox_iou) =
            compute_ink_iou_pm1_and_bbox_iou(&cached_surf, &uncached_surf);
        assert!(
            parity.ssim >= min_ssim,
            "Uncached SmartArt {rel}#{slide_idx} SSIM {:.4} < floor {:.4}",
            parity.ssim,
            min_ssim
        );
        assert!(
            ink_iou_pm1 >= min_iou,
            "Uncached SmartArt {rel}#{slide_idx} ±1px Ink IoU {:.2}% < floor {:.2}%",
            ink_iou_pm1,
            min_iou
        );
        assert!(
            bbox_iou >= min_bbox,
            "Uncached SmartArt {rel}#{slide_idx} BBox IoU {:.2}% < floor {:.2}%",
            bbox_iou,
            min_bbox
        );
    }
}

#[test]
fn export_reopen_roundtrip_preserves_structure_and_pixel_parity_across_corpus() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let limits = ArchiveLimits {
        max_entries: 4_096,
        max_single_entry_bytes: 32 * 1024 * 1024,
        max_total_uncompressed_bytes: 128 * 1024 * 1024,
    };
    let decks = [
        "tests/fixtures/upstream_samples/PPTX2HTML/text.pptx",
        "tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx",
        "tests/fixtures/upstream_samples/PPTX2HTML/drawing.pptx",
        "tests/fixtures/upstream_samples/apache-poi/line-chart.pptx",
        "tests/fixtures/upstream_samples/apache-poi/bar-chart.pptx",
        "tests/fixtures/upstream_samples/apache-poi/SmartArt.pptx",
        "tests/fixtures/upstream_samples/apache-poi/chart-slide-bg.pptx",
        "tests/fixtures/upstream_samples/apache-poi/layouts.pptx",
        "tests/fixtures/upstream_samples/python-pptx/tbl-cell.pptx",
        "tests/fixtures/upstream_samples/python-pptx/dml-effect.pptx",
    ];

    for rel in decks {
        let bytes = std::fs::read(root.join(rel)).expect("read corpus deck");
        let orig = PresentationSession::open(&bytes, limits).expect("open orig");
        let exported = orig.export_pptx().expect("export_pptx");
        let reopened = PresentationSession::open(&exported, limits).expect("reopen exported");

        assert_eq!(
            orig.slide_count(),
            reopened.slide_count(),
            "slide count mismatch on {rel}"
        );
        let diff = pptx5_engine::diff_presentations(&orig, &reopened).expect("diff_presentations");
        assert!(
            diff.is_semantically_identical(),
            "reopened export diverged structurally on {rel}"
        );
        let surf_a = orig.render_slide_raster(0, 72.0).expect("render orig#0");
        let surf_b = reopened
            .render_slide_raster(0, 72.0)
            .expect("render reopened#0");
        let parity = pptx5_raster::compare_raster_surfaces(&surf_a, &surf_b);
        assert!(
            parity.ssim >= 0.9999 && parity.within16_pct >= 99.99,
            "reopened export pixel parity failed on {rel}: ssim={:.6} within16={:.4}%",
            parity.ssim,
            parity.within16_pct
        );
    }
}

#[test]
fn chart_xml_parses_up_down_bars_hi_low_lines_and_drop_lines() {
    let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">
      <c:chart><c:plotArea><c:stockChart>
        <c:ser><c:idx val="0"/><c:order val="0"/><c:tx><c:v>Open</c:v></c:tx><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>10</c:v></c:pt><c:pt idx="1"><c:v>20</c:v></c:pt></c:numLit></c:val></c:ser>
        <c:ser><c:idx val="1"/><c:order val="1"/><c:tx><c:v>High</c:v></c:tx><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>25</c:v></c:pt><c:pt idx="1"><c:v>28</c:v></c:pt></c:numLit></c:val></c:ser>
        <c:ser><c:idx val="2"/><c:order val="2"/><c:tx><c:v>Low</c:v></c:tx><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>8</c:v></c:pt><c:pt idx="1"><c:v>12</c:v></c:pt></c:numLit></c:val></c:ser>
        <c:ser><c:idx val="3"/><c:order val="3"/><c:tx><c:v>Close</c:v></c:tx><c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>22</c:v></c:pt><c:pt idx="1"><c:v>15</c:v></c:pt></c:numLit></c:val></c:ser>
        <c:dropLines><c:spPr><a:ln w="9525"><a:solidFill><a:srgbClr val="777777"/></a:solidFill></a:ln></c:spPr></c:dropLines>
        <c:hiLowLines><c:spPr><a:ln w="12700"><a:solidFill><a:srgbClr val="111111"/></a:solidFill></a:ln></c:spPr></c:hiLowLines>
        <c:upDownBars><c:gapWidth val="140"/><c:upBars><c:spPr><a:solidFill><a:srgbClr val="2E7D32"/></a:solidFill></c:spPr></c:upBars><c:downBars><c:spPr><a:solidFill><a:srgbClr val="C62828"/></a:solidFill></c:spPr></c:downBars></c:upDownBars>
        <c:axId val="1"/><c:axId val="2"/>
      </c:stockChart></c:plotArea></c:chart>
    </c:chartSpace>"#;
    let doc = pptx5_xml::parse_xml(xml).expect("parse stockChart xml");
    let theme = pptx5_model::ThemePalette::default();
    let cmap = pptx5_model::default_ooxml_color_map();
    let model = pptx5_model::parse_chart_space_xml(&doc.root, &theme, &cmap).expect("chartSpace");
    let pg = &model.plots[0];
    assert!(pg.drop_lines.is_some());
    assert!(pg.hi_low_lines.is_some());
    let udb = pg.up_down_bars.as_ref().expect("upDownBars");
    assert_eq!(udb.gap_width_pct, 140);
    assert!(udb.up_fill.is_some());
    assert!(udb.down_fill.is_some());
}
