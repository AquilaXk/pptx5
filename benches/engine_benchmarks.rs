#![forbid(unsafe_code)]
//! Pure-Rust Zero-3P Performance Benchmark Suite for `pptx5`.
//!
//! Exercises:
//!   1. SWAR 8-byte `u64` XML tag/entity prescan throughput
//!   2. OPC ZIP + PresentationML deck open & parse (`objects.pptx`)
//!   3. Slide layout + text shaping + glyph CSE resolution (`objects.pptx#3`)
//!   4. Cost-based spatial query optimizer across `Balanced`, `LowLatency`, `LowMemory`, `InteractiveTile`
//!   5. Full 1280x720 4x4 MSAA software rasterization
//!   6. 64-bit `DirtyTileBitboard` incremental drag rasterization speedup vs full render

use pptx5::engine::{
    explain_slide_cost_plan, EditCommand, Emu, IncrementalSlideEditor, OptimizationProfile,
    PresentationSession, Projection,
};
use pptx5::opc::ArchiveLimits;
use pptx5::xml::prescan_xml_swar;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

fn fixture_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

fn bench_loop<F: FnMut()>(name: &str, iters: usize, mut f: F) {
    // Warmup
    f();
    let mut samples_us = Vec::with_capacity(iters);
    let t_all = Instant::now();
    for _ in 0..iters {
        let t0 = Instant::now();
        f();
        samples_us.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
    }
    let total_ms = t_all.elapsed().as_secs_f64() * 1_000.0;
    samples_us.sort_by(|a, b| a.total_cmp(b));
    let median = samples_us[samples_us.len() / 2];
    let p95 = samples_us[(samples_us.len() * 95) / 100];
    let min_v = samples_us[0];
    println!(
        "BENCH {:36} iters={:4} min={:9.2}us median={:9.2}us p95={:9.2}us total={:8.2}ms",
        name, iters, min_v, median, p95, total_ms
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let quick = args.iter().any(|a| a == "--quick" || a == "--test");

    println!(
        "pptx5 pure-Rust benchmark suite (version {})",
        pptx5::version()
    );

    // 1. SWAR XML scanner benchmark
    let xml_chunk = br#"<p:sp><p:nvSpPr><p:cNvPr id="42" name="Title 1"/></p:nvSpPr><p:txBody><a:p><a:r><a:t>Hello &amp; World &lt;pptx5&gt;</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let mut big_xml = Vec::with_capacity(xml_chunk.len() * 2048);
    for _ in 0..2048 {
        big_xml.extend_from_slice(xml_chunk);
    }
    let mut swar_sink = 0usize;
    bench_loop("swar_xml_prescan_320kb", if quick { 5 } else { 50 }, || {
        let stats = prescan_xml_swar(&big_xml);
        swar_sink = swar_sink.wrapping_add(stats.open_angle_count + stats.entity_amp_count);
    });
    assert!(swar_sink > 0);

    // 2. Real upstream deck open/parse
    let objects_path = fixture_path("tests/fixtures/upstream_samples/PPTX2HTML/objects.pptx");
    let objects_bytes = fs::read(&objects_path).expect("read objects.pptx");
    let limits = ArchiveLimits::default();
    let mut slide_sink = 0usize;
    bench_loop(
        "parse_open_objects_pptx",
        if quick { 3 } else { 20 },
        || {
            let sess =
                PresentationSession::open(&objects_bytes, limits).expect("open objects.pptx");
            slide_sink = slide_sink.wrapping_add(sess.slide_count());
        },
    );
    assert!(slide_sink > 0);

    let session = PresentationSession::open(&objects_bytes, limits).expect("open session");

    // 3. Layout + compilation resolution
    let mut node_sink = 0usize;
    bench_loop(
        "layout_resolve_slide3_tables",
        if quick { 3 } else { 15 },
        || {
            let resolved = session.resolve_slide(3).expect("resolve slide 3");
            node_sink = node_sink.wrapping_add(resolved.nodes.len());
        },
    );
    assert!(node_sink > 0);

    // 4. Cost-based query optimizer across all 4 trade-off profiles
    let profiles = [
        OptimizationProfile::Balanced,
        OptimizationProfile::LowLatency,
        OptimizationProfile::LowMemory,
        OptimizationProfile::InteractiveTile,
    ];
    let mut cost_sink = 0usize;
    bench_loop(
        "cost_optimizer_4_profiles",
        if quick { 5 } else { 40 },
        || {
            for &prof in &profiles {
                let plan =
                    explain_slide_cost_plan(&session, 4, prof, None, Projection::FULL_RENDER)
                        .expect("explain cost plan");
                cost_sink = cost_sink.wrapping_add(plan.total_shapes);
            }
        },
    );
    assert!(cost_sink > 0);

    // 5. Full 1280x720 4x4 MSAA software raster
    let mut px_sink = 0usize;
    bench_loop(
        "raster_1280x720_full_slide3",
        if quick { 2 } else { 8 },
        || {
            let surface = session.render_slide_raster(3, 96.0).expect("render raster");
            px_sink = px_sink.wrapping_add(surface.pixels.len());
        },
    );
    assert!(px_sink > 0);

    // 6. Dirty-tile 64-bit bitboard incremental edit rasterization
    let resolved0 = session.resolve_slide(0).expect("resolve slide 0");
    let target_id = resolved0.nodes[0].id;
    let mut edit_session =
        PresentationSession::open(&objects_bytes, limits).expect("open editable session");
    let mut editor =
        IncrementalSlideEditor::new(&edit_session, 0, 96.0).expect("incremental editor");
    let mut step = 0i64;
    let mut dirty_sink = 0u32;
    bench_loop(
        "dirty_tile_bitboard_incremental",
        if quick { 4 } else { 30 },
        || {
            step = (step + 1) % 6;
            let cmd = EditCommand::MoveShape {
                slide_index: 0,
                shape_id: target_id,
                x: Emu(914_400 + step * 38_100),
                y: Emu(914_400 + (step % 3) * 38_100),
            };
            let stats = editor
                .apply_incremental(&mut edit_session, &[cmd])
                .expect("incremental move");
            dirty_sink = dirty_sink.wrapping_add(stats.dirty_tiles);
        },
    );
    assert!(dirty_sink > 0);
    println!("BENCH_SUITE=PASS");
}
