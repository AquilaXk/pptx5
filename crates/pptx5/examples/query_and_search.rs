#![forbid(unsafe_code)]
//! Query & Search example: inspect cost-based query plans across optimization profiles,
//! run viewport-pushed-down queries, and execute Okapi BM25 full-text search.

use pptx5::{
    build_sample_presentation, explain_slide_cost_plan, OptimizationProfile, Projection,
    SlideBm25Index,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let session = build_sample_presentation()?;

    let plan = explain_slide_cost_plan(
        &session,
        1,
        OptimizationProfile::Balanced,
        None,
        Projection::FULL_RENDER,
    )?;
    assert!(plan.total_shapes > 0);

    let viewport = session
        .query(1)
        .in_rect_px(0.0, 0.0, 960.0, 540.0)
        .full_render()
        .run()?;
    assert!(!viewport.nodes.is_empty());

    let index = SlideBm25Index::build(&session)?;
    let hits = index.search("Quarterly Metrics", 5);
    assert!(!hits.is_empty());
    assert_eq!(hits[0].slide_index, 1);

    println!(
        "query_and_search_ok shapes={} viewport_nodes={} top_bm25_slide={} score={:.3}",
        plan.total_shapes,
        viewport.nodes.len(),
        hits[0].slide_index,
        hits[0].score
    );
    Ok(())
}
