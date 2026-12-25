#![forbid(unsafe_code)]
//! `pptx5_cli` — Production CLI for ECMA-376 PresentationML (`.pptx`) Rendering, Inspection,
//! Semantic Diff, Validation, Cost-Based Query Optimization, Exporters, and Benchmarks.

use pptx5::engine::{
    diff_presentations, explain_slide_cost_plan, inspect_presentation, validate_presentation,
    EditCommand, Emu, IncrementalSlideEditor, OptimizationProfile, PresentationSession, Projection,
    RgbColor, ShapePatchBuilder,
};
use pptx5::model::{AabbEmu, PackedRgba};
use pptx5::opc::{audit_opc_package, ArchiveLimits, OpcPackage};
use pptx5::raster::swar_blend::{blend_premul_span_swar_2x, PremulRgba};
use pptx5::xml::prescan_xml_swar;
use std::env;
use std::fs;
use std::process;
use std::time::Instant;

fn exit_err(msg: &str) -> ! {
    eprintln!("error: {}", msg);
    process::exit(1);
}

fn read_bytes(path: &str) -> Vec<u8> {
    fs::read(path).unwrap_or_else(|e| exit_err(&format!("failed to read '{}': {}", path, e)))
}

fn open_session(path: &str) -> PresentationSession {
    let raw = read_bytes(path);
    PresentationSession::open(&raw, ArchiveLimits::default())
        .unwrap_or_else(|e| exit_err(&format!("failed to open '{}': {}", path, e)))
}

fn parse_usize(s: &str, name: &str) -> usize {
    s.parse::<usize>()
        .unwrap_or_else(|_| exit_err(&format!("invalid {} '{}'", name, s)))
}

fn parse_i64(s: &str, name: &str) -> i64 {
    s.parse::<i64>()
        .unwrap_or_else(|_| exit_err(&format!("invalid {} '{}'", name, s)))
}

fn parse_profile(s: &str) -> OptimizationProfile {
    match s.to_ascii_lowercase().as_str() {
        "low-latency" | "low_latency" | "latency" => OptimizationProfile::LowLatency,
        "low-memory" | "low_memory" | "memory" => OptimizationProfile::LowMemory,
        "interactive" | "interactive-tile" | "tile" => OptimizationProfile::InteractiveTile,
        _ => OptimizationProfile::Balanced,
    }
}

fn print_help() {
    println!(
        "pptx5_cli — Pure-Rust ECMA-376 PresentationML Engine CLI\n\n\
         COMMANDS:\n  \
           render <in.pptx> <slide_idx> <out.png> <out.svg> [dpi]\n  \
           inspect <in.pptx>\n  \
           diff <a.pptx> <b.pptx>\n  \
           validate <in.pptx>\n  \
           explain-query <in.pptx> <slide_idx> [profile] [vp_x vp_y vp_w vp_h]\n  \
           explain <in.pptx> <slide_idx> [vp_x vp_y vp_w vp_h]\n  \
           export-html <in.pptx> <out.html>\n  \
           export-odp <in.pptx> <out.odp>\n  \
           export-pdf <in.pptx> <out.pdf>\n  \
           roundtrip <in.pptx> <out.pptx> <slide0.svg>\n  \
           bench <in.pptx> [iterations]\n  \
           bench_table <in.pptx> [iterations]\n  \
           bench_chart <in.pptx> [iterations]\n  \
           bench_dirty <in.pptx> [iterations]\n  \
           bench-swar [iterations]"
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 || args[1] == "--help" || args[1] == "-h" {
        print_help();
        process::exit(if args.len() >= 2 { 0 } else { 2 });
    }

    match args[1].as_str() {
        "render" => {
            if args.len() < 6 {
                exit_err("usage: pptx5_cli render <in.pptx> <slide_idx> <out.png> <out.svg> [dpi]");
            }
            let slide_idx = parse_usize(&args[3], "slide_idx");
            let dpi = args
                .get(6)
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(96.0);
            let session = open_session(&args[2]);
            let png = session
                .render_slide_png(slide_idx, dpi)
                .unwrap_or_else(|e| exit_err(&format!("png render failed: {}", e)));
            fs::write(&args[4], &png)
                .unwrap_or_else(|e| exit_err(&format!("write png failed: {}", e)));
            let svg = session
                .render_slide_svg(slide_idx)
                .unwrap_or_else(|e| exit_err(&format!("svg render failed: {}", e)));
            fs::write(&args[5], svg.as_bytes())
                .unwrap_or_else(|e| exit_err(&format!("write svg failed: {}", e)));
            println!(
                "RENDER_OK slide={} dpi={} png_bytes={} svg_bytes={}",
                slide_idx,
                dpi,
                png.len(),
                svg.len()
            );
        }
        "inspect" => {
            if args.len() < 3 {
                exit_err("usage: pptx5_cli inspect <in.pptx>");
            }
            let session = open_session(&args[2]);
            let rep = inspect_presentation(&session)
                .unwrap_or_else(|e| exit_err(&format!("inspect failed: {}", e)));
            println!(
                "INSPECT_OK slides={} size_emu={}x{} size_96dpi={}x{} shapes={} tables={} charts={} pictures={}",
                rep.slide_count,
                rep.width_emu,
                rep.height_emu,
                rep.width_px_96dpi,
                rep.height_px_96dpi,
                rep.total_shapes,
                rep.total_tables,
                rep.total_charts,
                rep.total_pictures
            );
        }
        "diff" => {
            if args.len() < 4 {
                exit_err("usage: pptx5_cli diff <a.pptx> <b.pptx>");
            }
            let sa = open_session(&args[2]);
            let sb = open_session(&args[3]);
            let rep = diff_presentations(&sa, &sb)
                .unwrap_or_else(|e| exit_err(&format!("diff failed: {}", e)));
            println!(
                "DIFF_OK identical={} slides_a={} slides_b={} dims_equal={}",
                rep.is_semantically_identical(),
                rep.slide_count_a,
                rep.slide_count_b,
                rep.dimensions_equal
            );
            for sd in &rep.slide_diffs {
                if !sd.added_ids.is_empty()
                    || !sd.removed_ids.is_empty()
                    || !sd.moved_or_resized_ids.is_empty()
                    || !sd.text_changed_ids.is_empty()
                {
                    println!(
                        "  slide {}: +{} -{} moved={} text_changed={}",
                        sd.slide_index,
                        sd.added_ids.len(),
                        sd.removed_ids.len(),
                        sd.moved_or_resized_ids.len(),
                        sd.text_changed_ids.len()
                    );
                }
            }
        }
        "validate" => {
            if args.len() < 3 {
                exit_err("usage: pptx5_cli validate <in.pptx>");
            }
            let raw = read_bytes(&args[2]);
            let pkg = OpcPackage::from_bytes(&raw, ArchiveLimits::default())
                .unwrap_or_else(|e| exit_err(&format!("opc parse failed: {}", e)));
            let opc_rep = audit_opc_package(&pkg, ArchiveLimits::default());
            let session = PresentationSession::open(&raw, ArchiveLimits::default())
                .unwrap_or_else(|e| exit_err(&format!("presentation open failed: {}", e)));
            let pres_rep = validate_presentation(&session)
                .unwrap_or_else(|e| exit_err(&format!("validate failed: {}", e)));
            let all_ok = opc_rep.valid && pres_rep.valid;
            println!(
                "VALIDATE={} slides={} opc_parts={} rels_edges={} cycles={} dangling={} issues={}",
                if all_ok { "PASS" } else { "FAIL" },
                pres_rep.slide_count,
                opc_rep.part_count,
                opc_rep.rels_edges_checked,
                opc_rep.relationship_cycles,
                opc_rep.dangling_targets,
                pres_rep.issues.len() + opc_rep.findings.len()
            );
            if !all_ok {
                process::exit(1);
            }
        }
        "explain-query" => {
            if args.len() < 4 {
                exit_err("usage: pptx5_cli explain-query <in.pptx> <slide_idx> [profile] [vp_x vp_y vp_w vp_h]");
            }
            let session = open_session(&args[2]);
            let slide_idx = parse_usize(&args[3], "slide_idx");
            let profile = args
                .get(4)
                .map(|s| parse_profile(s))
                .unwrap_or(OptimizationProfile::Balanced);
            let vp = if args.len() >= 9 {
                let x = parse_i64(&args[5], "vp_x");
                let y = parse_i64(&args[6], "vp_y");
                let w = parse_i64(&args[7], "vp_w");
                let h = parse_i64(&args[8], "vp_h");
                Some(AabbEmu {
                    min_x: x,
                    min_y: y,
                    max_x: x + w,
                    max_y: y + h,
                })
            } else {
                None
            };
            let plan =
                explain_slide_cost_plan(&session, slide_idx, profile, vp, Projection::FULL_RENDER)
                    .unwrap_or_else(|e| exit_err(&format!("explain-query failed: {}", e)));
            print!("{}", plan);
        }
        "explain" => {
            if args.len() < 4 {
                exit_err("usage: pptx5_cli explain <in.pptx> <slide_idx> [vp_x vp_y vp_w vp_h]");
            }
            let session = open_session(&args[2]);
            let slide_idx = parse_usize(&args[3], "slide_idx");
            let mut qb = session.query(slide_idx).full_render();
            if args.len() >= 8 {
                let x = parse_i64(&args[4], "vp_x");
                let y = parse_i64(&args[5], "vp_y");
                let w = parse_i64(&args[6], "vp_w");
                let h = parse_i64(&args[7], "vp_h");
                qb = qb.in_rect_emu(x, y, w, h);
            }
            let plan = qb
                .explain()
                .unwrap_or_else(|e| exit_err(&format!("explain failed: {}", e)));
            println!("{}", plan);
        }
        "export-html" => {
            if args.len() < 4 {
                exit_err("usage: pptx5_cli export-html <in.pptx> <out.html>");
            }
            let session = open_session(&args[2]);
            let html = session
                .export_standalone_html_player()
                .unwrap_or_else(|e| exit_err(&format!("export-html failed: {}", e)));
            fs::write(&args[3], html.as_bytes())
                .unwrap_or_else(|e| exit_err(&format!("write html failed: {}", e)));
            println!("EXPORT_HTML_OK bytes={}", html.len());
        }
        "export-odp" => {
            if args.len() < 4 {
                exit_err("usage: pptx5_cli export-odp <in.pptx> <out.odp>");
            }
            let session = open_session(&args[2]);
            let odp = session
                .export_odp_bytes()
                .unwrap_or_else(|e| exit_err(&format!("export-odp failed: {}", e)));
            fs::write(&args[3], &odp)
                .unwrap_or_else(|e| exit_err(&format!("write odp failed: {}", e)));
            println!("EXPORT_ODP_OK bytes={}", odp.len());
        }
        "export-pdf" => {
            if args.len() < 4 {
                exit_err("usage: pptx5_cli export-pdf <in.pptx> <out.pdf>");
            }
            let session = open_session(&args[2]);
            let pdf = session
                .export_vector_pdf()
                .unwrap_or_else(|e| exit_err(&format!("export-pdf failed: {}", e)));
            fs::write(&args[3], &pdf)
                .unwrap_or_else(|e| exit_err(&format!("write pdf failed: {}", e)));
            println!("EXPORT_PDF_OK bytes={}", pdf.len());
        }
        "bench" => {
            if args.len() < 3 {
                exit_err("usage: pptx5_cli bench <in.pptx> [iterations]");
            }
            let iters = args
                .get(3)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(20)
                .max(1);
            let session = open_session(&args[2]);

            let t0 = Instant::now();
            let mut full_rows = 0usize;
            for _ in 0..iters {
                let out = session
                    .query(0)
                    .full_render()
                    .run()
                    .unwrap_or_else(|e| exit_err(&format!("bench full failed: {}", e)));
                full_rows += out.nodes.len();
            }
            let full_us = t0.elapsed().as_micros() as f64 / (iters as f64);

            let t1 = Instant::now();
            let mut opt_rows = 0usize;
            for _ in 0..iters {
                let out = session
                    .query(0)
                    .in_rect_emu(0, 0, 2_286_000, 1_714_500)
                    .projection(Projection::BOUNDS_ONLY)
                    .run()
                    .unwrap_or_else(|e| exit_err(&format!("bench opt failed: {}", e)));
                opt_rows += out.nodes.len();
            }
            let opt_us = t1.elapsed().as_micros() as f64 / (iters as f64);

            println!(
                "BENCH iters={} full_avg_us={:.2} opt_pushdown_avg_us={:.2} speedup={:.2}x full_rows={} opt_rows={}",
                iters,
                full_us,
                opt_us.max(0.01),
                full_us / opt_us.max(0.01),
                full_rows,
                opt_rows
            );
        }
        "bench_table" => {
            if args.len() < 3 {
                exit_err("usage: pptx5_cli bench_table <in.pptx> [iterations]");
            }
            let iters = args
                .get(3)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(50)
                .max(1);
            let session = open_session(&args[2]);

            let t0 = Instant::now();
            let mut full_cells = 0usize;
            for _ in 0..iters {
                let out = session
                    .query(0)
                    .full_render()
                    .run()
                    .unwrap_or_else(|e| exit_err(&format!("bench_table failed: {}", e)));
                full_cells += out.explain.table_cells_compiled;
            }
            let full_us = t0.elapsed().as_micros() as f64 / (iters as f64);

            let t1 = Instant::now();
            let mut tile_cells = 0usize;
            let mut pruned_cells = 0usize;
            for _ in 0..iters {
                let out = session
                    .query(0)
                    .in_rect_emu(0, 0, 1_800_000, 1_200_000)
                    .run()
                    .unwrap_or_else(|e| exit_err(&format!("bench_table tile failed: {}", e)));
                tile_cells += out.explain.table_cells_compiled;
                pruned_cells += out.explain.table_cells_pruned_by_viewport;
            }
            let tile_us = t1.elapsed().as_micros() as f64 / (iters as f64);

            println!(
                "BENCH_TABLE iters={} full_avg_us={:.2} tile_avg_us={:.2} speedup={:.2}x full_cells={} tile_cells={} pruned_cells={}",
                iters,
                full_us,
                tile_us.max(0.01),
                full_us / tile_us.max(0.01),
                full_cells,
                tile_cells,
                pruned_cells
            );
        }
        "bench_chart" => {
            if args.len() < 3 {
                exit_err("usage: pptx5_cli bench_chart <in.pptx> [iterations]");
            }
            let iters = args
                .get(3)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(80)
                .max(1);
            let session = open_session(&args[2]);

            let t0 = Instant::now();
            let mut full_pts = 0usize;
            for _ in 0..iters {
                let out = session
                    .query(0)
                    .full_render()
                    .run()
                    .unwrap_or_else(|e| exit_err(&format!("bench_chart failed: {}", e)));
                full_pts += out.explain.chart_points_compiled;
            }
            let full_us = t0.elapsed().as_micros() as f64 / (iters as f64);

            let t1 = Instant::now();
            let mut tile_pts = 0usize;
            let mut pruned_pts = 0usize;
            for _ in 0..iters {
                let out = session
                    .query(0)
                    .in_rect_emu(1_150_000, 900_000, 380_000, 4_500_000)
                    .shapes_without_text()
                    .run()
                    .unwrap_or_else(|e| exit_err(&format!("bench_chart tile failed: {}", e)));
                tile_pts += out.explain.chart_points_compiled;
                pruned_pts += out.explain.chart_points_pruned_by_viewport;
            }
            let tile_us = t1.elapsed().as_micros() as f64 / (iters as f64);

            let t2 = Instant::now();
            let mut skipped_charts = 0usize;
            for _ in 0..iters {
                let out = session
                    .query(0)
                    .bounds_only()
                    .run()
                    .unwrap_or_else(|e| exit_err(&format!("bench_chart bounds failed: {}", e)));
                skipped_charts += out.explain.charts_skipped_by_projection;
            }
            let proj_us = t2.elapsed().as_micros() as f64 / (iters as f64);

            println!(
                "BENCH_CHART iters={} full_avg_us={:.2} tile_avg_us={:.2} proj_avg_us={:.2} tile_speedup={:.2}x proj_speedup={:.2}x full_pts={} tile_pts={} pruned_pts={} skipped_charts={}",
                iters,
                full_us,
                tile_us.max(0.01),
                proj_us.max(0.01),
                full_us / tile_us.max(0.01),
                full_us / proj_us.max(0.01),
                full_pts,
                tile_pts,
                pruned_pts,
                skipped_charts
            );
        }
        "bench_dirty" => {
            if args.len() < 3 {
                exit_err("usage: pptx5_cli bench_dirty <in.pptx> [iterations]");
            }
            let iters = args
                .get(3)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(40)
                .max(1);
            let raw = read_bytes(&args[2]);

            let mut session_full = PresentationSession::open(&raw, ArchiveLimits::default())
                .unwrap_or_else(|e| exit_err(&format!("open failed: {}", e)));
            let s0 = session_full
                .resolve_slide(0)
                .unwrap_or_else(|e| exit_err(&format!("resolve slide 0 failed: {}", e)));
            if s0.nodes.is_empty() {
                exit_err("slide 0 has no shapes to benchmark");
            }
            let target_id = s0.nodes[0].id;
            let base_x = s0.nodes[0].local_xfrm.x.0;
            let base_y = s0.nodes[0].local_xfrm.y.0;

            let t0 = Instant::now();
            let mut full_px_acc = 0usize;
            for i in 0..iters {
                let dx = ((i % 5) as i64) * 19_050;
                let cmd = EditCommand::MoveShape {
                    slide_index: 0,
                    shape_id: target_id,
                    x: Emu(base_x + dx),
                    y: Emu(base_y + dx),
                };
                session_full
                    .apply(cmd)
                    .unwrap_or_else(|e| exit_err(&format!("apply failed: {}", e)));
                let surf = session_full
                    .render_slide_raster(0, 96.0)
                    .unwrap_or_else(|e| exit_err(&format!("render failed: {}", e)));
                full_px_acc += surf.pixels.len();
            }
            let full_us = t0.elapsed().as_micros() as f64 / (iters as f64);

            let mut session_inc = PresentationSession::open(&raw, ArchiveLimits::default())
                .unwrap_or_else(|e| exit_err(&format!("open failed: {}", e)));
            let mut editor = IncrementalSlideEditor::new(&session_inc, 0, 96.0)
                .unwrap_or_else(|e| exit_err(&format!("editor init failed: {}", e)));

            let t1 = Instant::now();
            let mut dirty_px_acc = 0usize;
            let mut dirty_tiles_last = 0u32;
            for i in 0..iters {
                let dx = ((i % 5) as i64) * 19_050;
                let cmd = EditCommand::MoveShape {
                    slide_index: 0,
                    shape_id: target_id,
                    x: Emu(base_x + dx),
                    y: Emu(base_y + dx),
                };
                let stats = editor
                    .apply_incremental(&mut session_inc, &[cmd])
                    .unwrap_or_else(|e| exit_err(&format!("incremental failed: {}", e)));
                dirty_px_acc += stats.dirty_pixels as usize;
                dirty_tiles_last = stats.dirty_tiles;
            }
            let inc_us = t1.elapsed().as_micros() as f64 / (iters as f64);

            let oracle_surf = session_inc
                .render_slide_raster(0, 96.0)
                .unwrap_or_else(|e| exit_err(&format!("oracle render failed: {}", e)));
            let mismatches = editor
                .surface()
                .pixels
                .iter()
                .zip(oracle_surf.pixels.iter())
                .filter(|(a, b)| a != b)
                .count();
            println!(
                "BENCH_DIRTY iters={} full_avg_us={:.2} inc_avg_us={:.2} speedup={:.2}x dirty_tiles={}/64 dirty_px_ratio={:.3} parity_mismatches={}",
                iters,
                full_us,
                inc_us.max(0.01),
                full_us / inc_us.max(0.01),
                dirty_tiles_last,
                (dirty_px_acc as f64) / (full_px_acc.max(1) as f64),
                mismatches
            );
        }
        "bench-swar" => {
            let iters = args
                .get(2)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(200)
                .max(1);
            let span_len = 65_536usize;
            let src = PremulRgba::from_straight(PackedRgba::new(68, 114, 196, 160));
            let mut buf_scalar = vec![PremulRgba::from_straight(PackedRgba::WHITE); span_len];
            let mut buf_swar = buf_scalar.clone();

            let t0 = Instant::now();
            for _ in 0..iters {
                for p in &mut buf_scalar {
                    *p = PremulRgba::src_over(src, *p);
                }
            }
            let scalar_us = t0.elapsed().as_micros() as f64 / (iters as f64);

            let t1 = Instant::now();
            for _ in 0..iters {
                blend_premul_span_swar_2x(src, &mut buf_swar);
            }
            let swar_us = t1.elapsed().as_micros() as f64 / (iters as f64);

            let exact_match = buf_scalar == buf_swar;
            let sample_xml = b"<p:sld><p:cSld><p:spTree><p:sp><a:t>Hello &amp; World</a:t></p:sp></p:spTree></p:cSld></p:sld>".repeat(512);
            let t2 = Instant::now();
            let mut tags = 0usize;
            for _ in 0..iters {
                tags += prescan_xml_swar(&sample_xml).open_angle_count;
            }
            let xml_us = t2.elapsed().as_micros() as f64 / (iters as f64);

            println!(
                "BENCH_SWAR iters={} px_scalar_us={:.2} px_swar2x_us={:.2} px_speedup={:.2}x bit_exact={} xml_swar_us={:.2} tags_scanned={}",
                iters,
                scalar_us,
                swar_us.max(0.01),
                scalar_us / swar_us.max(0.01),
                exact_match,
                xml_us,
                tags
            );
        }
        "roundtrip" => {
            if args.len() < 5 {
                exit_err("usage: pptx5_cli roundtrip <in.pptx> <out.pptx> <slide0.svg>");
            }
            let mut session = open_session(&args[2]);
            let s0 = session
                .resolve_slide(0)
                .unwrap_or_else(|e| exit_err(&format!("resolve slide 0 failed: {}", e)));
            if let Some(first) = s0.nodes.first() {
                let patch = ShapePatchBuilder::on_slide(0, first.id).fill_rgb(RgbColor {
                    r: 230,
                    g: 120,
                    b: 40,
                });
                let _ = session.apply_patch(patch);
                let _ = session.undo();
            }
            let out_bytes = session
                .export_pptx()
                .unwrap_or_else(|e| exit_err(&format!("export pptx failed: {}", e)));
            fs::write(&args[3], &out_bytes)
                .unwrap_or_else(|e| exit_err(&format!("write pptx failed: {}", e)));
            let svg = session
                .render_slide_svg(0)
                .unwrap_or_else(|e| exit_err(&format!("render svg failed: {}", e)));
            fs::write(&args[4], svg.as_bytes())
                .unwrap_or_else(|e| exit_err(&format!("write svg failed: {}", e)));
            println!(
                "ROUNDTRIP_OK pptx_bytes={} svg_bytes={}",
                out_bytes.len(),
                svg.len()
            );
        }
        other => {
            eprintln!("unknown command: {}", other);
            print_help();
            process::exit(2);
        }
    }
}
