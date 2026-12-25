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
            let has_compiled_chart = q
                .nodes
                .iter()
                .any(|n| n.chart.as_ref().is_some_and(|c| !c.primitives.is_empty()));
            assert!(
                has_compiled_chart,
                "ChartEx fixture {fname} did not compile non-empty chart primitives"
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
