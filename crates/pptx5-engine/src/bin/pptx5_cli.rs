use pptx5_engine::{
    EditCommand, Emu, IncrementalSlideEditor, PresentationSession, Projection, RgbColor,
    ShapePatchBuilder,
};
use pptx5_opc::ArchiveLimits;
use std::env;
use std::fs;
use std::time::Instant;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 || args[1] == "--help" || args[1] == "-h" {
        eprintln!(
            "usage:\n  \
             pptx5_cli roundtrip <input.pptx> <output.pptx> <slide0.svg>\n  \
             pptx5_cli render <input.pptx> <slide_idx> <out.png> <out.svg> [dpi]\n  \
             pptx5_cli explain <input.pptx> <slide_idx> [vp_x vp_y vp_w vp_h]\n  \
             pptx5_cli bench <input.pptx> <iterations>\n  \
             pptx5_cli bench_table <input.pptx> <iterations>\n  \
             pptx5_cli bench_chart <input.pptx> <iterations>\n  \
             pptx5_cli bench_dirty <input.pptx> <iterations>"
        );
        std::process::exit(if args.len() >= 2 { 0 } else { 2 });
    }

    match args[1].as_str() {
        "render" => {
            let input_path = &args[2];
            let slide_idx: usize = args[3].parse().expect("invalid slide_idx");
            let png_path = &args[4];
            let svg_path = &args[5];
            let dpi: f64 = args.get(6).and_then(|s| s.parse().ok()).unwrap_or(96.0);

            let raw = fs::read(input_path).expect("failed to read input pptx");
            let session =
                PresentationSession::open(&raw, ArchiveLimits::default()).expect("open failed");
            let png = session
                .render_slide_png(slide_idx, dpi)
                .expect("png render failed");
            fs::write(png_path, &png).expect("write png failed");
            let svg = session
                .render_slide_svg(slide_idx)
                .expect("svg render failed");
            fs::write(svg_path, svg.as_bytes()).expect("write svg failed");
            println!(
                "RENDER_OK slide={} dpi={} png_bytes={} svg_bytes={}",
                slide_idx,
                dpi,
                png.len(),
                svg.len()
            );
        }
        "explain" => {
            let input_path = &args[2];
            let slide_idx: usize = args[3].parse().expect("invalid slide_idx");
            let raw = fs::read(input_path).expect("failed to read input pptx");
            let session =
                PresentationSession::open(&raw, ArchiveLimits::default()).expect("open failed");
            let mut qb = session.query(slide_idx).full_render();
            if args.len() >= 8 {
                let x: i64 = args[4].parse().unwrap();
                let y: i64 = args[5].parse().unwrap();
                let w: i64 = args[6].parse().unwrap();
                let h: i64 = args[7].parse().unwrap();
                qb = qb.in_rect_emu(x, y, w, h);
            }
            let plan = qb.explain().expect("explain failed");
            println!("{}", plan);
        }
        "bench" => {
            let input_path = &args[2];
            let iters: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(20);
            let raw = fs::read(input_path).expect("failed to read input pptx");
            let session =
                PresentationSession::open(&raw, ArchiveLimits::default()).expect("open failed");

            let t0 = Instant::now();
            let mut full_rows = 0usize;
            for _ in 0..iters {
                let out = session.query(0).full_render().run().unwrap();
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
                    .unwrap();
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
            let input_path = &args[2];
            let iters: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(50);
            let raw = fs::read(input_path).expect("failed to read input pptx");
            let session =
                PresentationSession::open(&raw, ArchiveLimits::default()).expect("open failed");

            let t0 = Instant::now();
            let mut full_cells = 0usize;
            for _ in 0..iters {
                let out = session.query(0).full_render().run().unwrap();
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
                    .unwrap();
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
            let input_path = &args[2];
            let iters: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(80);
            let raw = fs::read(input_path).expect("failed to read input pptx");
            let session =
                PresentationSession::open(&raw, ArchiveLimits::default()).expect("open failed");

            let t0 = Instant::now();
            let mut full_pts = 0usize;
            for _ in 0..iters {
                let out = session.query(0).full_render().run().unwrap();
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
                    .unwrap();
                tile_pts += out.explain.chart_points_compiled;
                pruned_pts += out.explain.chart_points_pruned_by_viewport;
            }
            let tile_us = t1.elapsed().as_micros() as f64 / (iters as f64);

            let t2 = Instant::now();
            let mut skipped_charts = 0usize;
            for _ in 0..iters {
                let out = session.query(0).bounds_only().run().unwrap();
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
            let input_path = &args[2];
            let iters: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(40);
            let raw = fs::read(input_path).expect("failed to read input pptx");

            let mut session_full =
                PresentationSession::open(&raw, ArchiveLimits::default()).expect("open failed");
            let s0 = session_full.resolve_slide(0).unwrap();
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
                session_full.apply(cmd).unwrap();
                let surf = session_full.render_slide_raster(0, 96.0).unwrap();
                full_px_acc += surf.pixels.len();
            }
            let full_us = t0.elapsed().as_micros() as f64 / (iters as f64);

            let mut session_inc =
                PresentationSession::open(&raw, ArchiveLimits::default()).expect("open failed");
            let mut editor = IncrementalSlideEditor::new(&session_inc, 0, 96.0).unwrap();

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
                let stats = editor.apply_incremental(&mut session_inc, &[cmd]).unwrap();
                dirty_px_acc += stats.dirty_pixels as usize;
                dirty_tiles_last = stats.dirty_tiles;
            }
            let inc_us = t1.elapsed().as_micros() as f64 / (iters as f64);

            let oracle_surf = session_inc.render_slide_raster(0, 96.0).unwrap();
            let mismatches = editor
                .surface()
                .pixels
                .iter()
                .zip(oracle_surf.pixels.iter())
                .filter(|&(a, b)| a != b)
                .count();
            assert_eq!(mismatches, 0, "incremental dirty-rect surface drifted from full raster");

            println!(
                "BENCH_DIRTY iters={} full_raster_us={:.2} dirty_inc_us={:.2} speedup={:.2}x dirty_tiles={} dirty_px_avg={} full_px={} mismatches={}",
                iters,
                full_us,
                inc_us.max(0.01),
                full_us / inc_us.max(0.01),
                dirty_tiles_last,
                dirty_px_acc / iters.max(1),
                full_px_acc / iters.max(1),
                mismatches
            );
        }
        _ => {
            let need = if args[1] == "roundtrip" { 5 } else { 4 };
            if args.len() < need {
                eprintln!("insufficient arguments; run with --help for usage");
                std::process::exit(2);
            }
            let (input_path, output_path, svg_path) = if args[1] == "roundtrip" {
                (&args[2], &args[3], &args[4])
            } else {
                (&args[1], &args[2], &args[3])
            };
            let raw = fs::read(input_path).expect("failed to read input pptx");
            let mut session = PresentationSession::open(&raw, ArchiveLimits::default())
                .expect("failed to open pptx");

            let count = session.slide_count();
            let (w, h) = session.slide_dimensions();
            println!("slides={} width_emu={} height_emu={}", count, w.0, h.0);

            let slide0 = session.resolve_slide(0).expect("failed to resolve slide 0");
            println!("slide0_shapes={}", slide0.nodes.len());

            if let Some(first) = slide0.nodes.first() {
                let target_id = first.id;
                let orig_x = first.local_xfrm.x;

                session
                    .apply(EditCommand::MoveShape {
                        slide_index: 0,
                        shape_id: target_id,
                        x: Emu(1_828_800),
                        y: Emu(914_400),
                    })
                    .expect("move failed");
                assert!(session.undo(), "undo should succeed");
                let after_undo = session.resolve_slide(0).unwrap();
                assert_eq!(after_undo.nodes[0].local_xfrm.x, orig_x);
                assert!(session.redo(), "redo should succeed");

                let patch = ShapePatchBuilder::on_slide(0, target_id)
                    .fill_rgb(RgbColor {
                        r: 0x1E,
                        g: 0x88,
                        b: 0xE5,
                    })
                    .text("pptx5 Rust Clean-Room Verified");
                session.apply_patch(patch).expect("patch failed");
            }

            let svg = session.render_slide_svg(0).expect("svg render failed");
            fs::write(svg_path, svg.as_bytes()).expect("failed to write svg");

            let out_bytes = session.export_pptx().expect("failed to export pptx");
            fs::write(output_path, &out_bytes).expect("failed to write output pptx");
            println!("exported_bytes={}", out_bytes.len());
        }
    }
}
