#![forbid(unsafe_code)]
//! `pptx5_cli` — Production CLI for ECMA-376 PresentationML (`.pptx`) Rendering, Inspection,
//! Semantic Diff, Validation, Cost-Based Query Optimization, Exporters, and Benchmarks.

use pptx5::engine::{
    build_sample_presentation, diff_presentations, explain_slide_cost_plan, inspect_presentation,
    validate_presentation, EditCommand, Emu, IncrementalSlideEditor, OptimizationProfile,
    PresentationSession, PresetId, Projection, RgbColor, ShapePatchBuilder,
};
use pptx5::model::{AabbEmu, PackedRgba, ShapeFlags};
use pptx5::opc::{audit_opc_package, ArchiveLimits, OpcPackage};
use pptx5::raster::swar_blend::{blend_premul_span_swar_2x, PremulRgba};
use pptx5::raster::{
    compare_raster_surfaces, decode_png_rgba, encode_png_rgba, CanvasRoundingMode, RasterSurface,
};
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
           init-sample -o <out.pptx>\n  \
           render <in.pptx> <slide_idx> <out.png> <out.svg> [dpi] [--rounding exact|pdf-ceil]\n  \
           render-diff <a.png> <b.png> [--threshold <pct>] [--diff-out <out.png>]\n  \
           inspect <in.pptx>\n  \
           diff <a.pptx> <b.pptx>\n  \
           validate <in.pptx>\n  \
           explain-query <in.pptx> <slide_idx> [profile] [vp_x vp_y vp_w vp_h]\n  \
           explain <in.pptx> <slide_idx> [vp_x vp_y vp_w vp_h]\n  \
           export-html <in.pptx> <out.html>\n  \
           export-odp <in.pptx> <out.odp>\n  \
           export-pdf <in.pptx> <out.pdf>\n  \
           roundtrip <in.pptx> <out.pptx> <slide0.svg>\n  \
           edit-roundtrip <in.pptx> <out.pptx> [marker]\n  \
           bench [<in.pptx>] [iterations] [--json]\n  \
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
        "init-sample" => {
            let mut out_path: Option<&str> = None;
            let mut i = 2usize;
            while i < args.len() {
                if (args[i] == "-o" || args[i] == "--output") && i + 1 < args.len() {
                    out_path = Some(&args[i + 1]);
                    i += 2;
                } else if !args[i].starts_with('-') && out_path.is_none() {
                    out_path = Some(&args[i]);
                    i += 1;
                } else {
                    exit_err("usage: pptx5_cli init-sample -o <out.pptx>");
                }
            }
            let out_path =
                out_path.unwrap_or_else(|| exit_err("usage: pptx5_cli init-sample -o <out.pptx>"));
            let session = build_sample_presentation()
                .unwrap_or_else(|e| exit_err(&format!("init-sample failed: {}", e)));
            let slides = session.slide_count();
            let bytes = session
                .export_pptx()
                .unwrap_or_else(|e| exit_err(&format!("export sample pptx failed: {}", e)));
            fs::write(out_path, &bytes)
                .unwrap_or_else(|e| exit_err(&format!("write '{}' failed: {}", out_path, e)));
            println!(
                "INIT_SAMPLE_OK slides={} bytes={} path={}",
                slides,
                bytes.len(),
                out_path
            );
        }
        "render-diff" => {
            if args.len() < 4 {
                exit_err(
                    "usage: pptx5_cli render-diff <a.png> <b.png> [--threshold <pct>] [--diff-out <out.png>]",
                );
            }
            let path_a = &args[2];
            let path_b = &args[3];
            let mut threshold: Option<f64> = None;
            let mut diff_out: Option<&str> = None;
            let mut i = 4usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--threshold" if i + 1 < args.len() => {
                        let v = args[i + 1].parse::<f64>().unwrap_or_else(|_| {
                            exit_err(&format!("invalid threshold '{}'", args[i + 1]))
                        });
                        if !v.is_finite() || v < 0.0 {
                            exit_err(&format!("invalid threshold '{}'", args[i + 1]));
                        }
                        threshold = Some(v);
                        i += 2;
                    }
                    "--diff-out" if i + 1 < args.len() => {
                        diff_out = Some(&args[i + 1]);
                        i += 2;
                    }
                    other => exit_err(&format!("unknown render-diff option '{}'", other)),
                }
            }

            let raw_a = read_bytes(path_a);
            let raw_b = read_bytes(path_b);
            let dec_a = decode_png_rgba(&raw_a)
                .unwrap_or_else(|| exit_err(&format!("failed to decode PNG '{}'", path_a)));
            let dec_b = decode_png_rgba(&raw_b)
                .unwrap_or_else(|| exit_err(&format!("failed to decode PNG '{}'", path_b)));

            let same_dims = dec_a.width == dec_b.width && dec_a.height == dec_b.height;
            let w = dec_a.width.min(dec_b.width) as usize;
            let h = dec_a.height.min(dec_b.height) as usize;
            let surf_a = RasterSurface {
                width: dec_a.width,
                height: dec_a.height,
                pixels: dec_a.pixels,
                scissor: pptx5::model::PixelScissor::full(dec_a.width, dec_a.height),
            };
            let surf_b = RasterSurface {
                width: dec_b.width,
                height: dec_b.height,
                pixels: dec_b.pixels,
                scissor: pptx5::model::PixelScissor::full(dec_b.width, dec_b.height),
            };
            let parity = compare_raster_surfaces(&surf_a, &surf_b);

            let total_pixels = (w * h).max(1);
            let mut mismatch_pixels = 0usize;
            let mut sum_sq = 0u64;
            let mut diff_pixels = if diff_out.is_some() {
                vec![PackedRgba::WHITE; w * h]
            } else {
                Vec::new()
            };

            for y in 0..h {
                let ra = y * (surf_a.width as usize);
                let rb = y * (surf_b.width as usize);
                let ro = y * w;
                for x in 0..w {
                    let pa = surf_a.pixels[ra + x];
                    let pb = surf_b.pixels[rb + x];
                    let dr = (pa.r() as i32 - pb.r() as i32).unsigned_abs();
                    let dg = (pa.g() as i32 - pb.g() as i32).unsigned_abs();
                    let db = (pa.b() as i32 - pb.b() as i32).unsigned_abs();
                    let da = (pa.a() as i32 - pb.a() as i32).unsigned_abs();
                    let mx = dr.max(dg).max(db).max(da);
                    sum_sq += (dr * dr + dg * dg + db * db) as u64;
                    if mx > 0 {
                        mismatch_pixels += 1;
                    }
                    if !diff_pixels.is_empty() {
                        if mx > 0 {
                            let boost = (mx.saturating_mul(4)).min(255) as u8;
                            diff_pixels[ro + x] = PackedRgba::new(
                                boost.max(180),
                                32u8.saturating_sub((mx / 8) as u8),
                                32u8.saturating_sub((mx / 8) as u8),
                                255,
                            );
                        } else {
                            let luma =
                                ((pa.r() as u32 * 77 + pa.g() as u32 * 150 + pa.b() as u32 * 29)
                                    >> 8) as u8;
                            let dim = (luma / 2).saturating_add(120);
                            diff_pixels[ro + x] = PackedRgba::new(dim, dim, dim, 255);
                        }
                    }
                }
            }

            if let Some(out_png) = diff_out {
                let encoded = encode_png_rgba(w as u32, h as u32, &diff_pixels)
                    .unwrap_or_else(|e| exit_err(&format!("encode diff PNG failed: {}", e)));
                fs::write(out_png, &encoded)
                    .unwrap_or_else(|e| exit_err(&format!("write '{}' failed: {}", out_png, e)));
            }

            let mismatch_percent = if !same_dims {
                100.0
            } else {
                (mismatch_pixels as f64) * 100.0 / (total_pixels as f64)
            };
            let rmse = ((sum_sq as f64) / ((total_pixels * 3) as f64)).sqrt();
            let passed = same_dims && threshold.map_or(true, |t| mismatch_percent <= t);
            let thresh_json = match threshold {
                Some(t) => format!("{:.4}", t),
                None => "null".to_string(),
            };

            println!(
                "{{\"width_a\":{},\"height_a\":{},\"width_b\":{},\"height_b\":{},\"same_dimensions\":{},\"mismatch_pixels\":{},\"total_pixels\":{},\"mismatch_percent\":{:.4},\"mae\":{:.4},\"rmse\":{:.4},\"psnr\":{:.4},\"ssim_approx\":{:.6},\"within16_percent\":{:.4},\"threshold\":{},\"passed\":{}}}",
                surf_a.width,
                surf_a.height,
                surf_b.width,
                surf_b.height,
                same_dims,
                mismatch_pixels,
                total_pixels,
                mismatch_percent,
                parity.mae,
                rmse,
                parity.psnr_db,
                parity.ssim,
                parity.within16_pct,
                thresh_json,
                passed
            );

            if !passed {
                process::exit(2);
            }
        }
        "render" => {
            if args.len() < 6 {
                exit_err("usage: pptx5_cli render <in.pptx> <slide_idx> <out.png> <out.svg> [dpi] [--rounding exact|pdf-ceil]");
            }
            let slide_idx = parse_usize(&args[3], "slide_idx");
            let mut dpi = 96.0f64;
            let mut rounding = CanvasRoundingMode::ExactOoxml;
            let mut i = 6usize;
            while i < args.len() {
                let arg = args[i].as_str();
                if arg == "--rounding" && i + 1 < args.len() {
                    rounding = match args[i + 1].as_str() {
                        "exact" | "exact-ooxml" => CanvasRoundingMode::ExactOoxml,
                        "pdf-ceil" | "pdf-100th-mm" => CanvasRoundingMode::PdfCeil100thMm,
                        other => exit_err(&format!(
                            "invalid rounding mode '{}' (expected exact|pdf-ceil)",
                            other
                        )),
                    };
                    i += 2;
                } else if let Some(val) = arg.strip_prefix("--rounding=") {
                    rounding = match val {
                        "exact" | "exact-ooxml" => CanvasRoundingMode::ExactOoxml,
                        "pdf-ceil" | "pdf-100th-mm" => CanvasRoundingMode::PdfCeil100thMm,
                        other => exit_err(&format!(
                            "invalid rounding mode '{}' (expected exact|pdf-ceil)",
                            other
                        )),
                    };
                    i += 1;
                } else if let Ok(v) = arg.parse::<f64>() {
                    dpi = v;
                    i += 1;
                } else {
                    exit_err(&format!("unknown render option '{}'", arg));
                }
            }
            let session = open_session(&args[2]);
            let png = session
                .render_slide_png_with_rounding(slide_idx, dpi, rounding)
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
            let mut json_mode = false;
            let mut positional: Vec<&str> = Vec::new();
            for arg in &args[2..] {
                if arg == "--json" {
                    json_mode = true;
                } else {
                    positional.push(arg.as_str());
                }
            }

            if json_mode {
                let mut deck_path: Option<&str> = None;
                let mut iters: usize = 10;
                for p in &positional {
                    if let Ok(n) = p.parse::<usize>() {
                        iters = n.max(1);
                    } else if deck_path.is_none() {
                        deck_path = Some(*p);
                    }
                }
                let (source_label, raw_bytes) = if let Some(p) = deck_path {
                    (p.to_string(), read_bytes(p))
                } else {
                    let s = build_sample_presentation()
                        .unwrap_or_else(|e| exit_err(&format!("sample build failed: {}", e)));
                    let b = s
                        .export_pptx()
                        .unwrap_or_else(|e| exit_err(&format!("sample export failed: {}", e)));
                    ("builtin:init-sample".to_string(), b)
                };

                let median_f64 = |vals: &mut Vec<f64>| -> f64 {
                    vals.sort_by(|a, b| a.total_cmp(b));
                    let n = vals.len();
                    if n == 0 {
                        0.0
                    } else if n % 2 == 1 {
                        vals[n / 2]
                    } else {
                        0.5 * (vals[n / 2 - 1] + vals[n / 2])
                    }
                };

                // Warm-up open + parse
                let warm_session = PresentationSession::open(&raw_bytes, ArchiveLimits::default())
                    .unwrap_or_else(|e| exit_err(&format!("bench warmup open failed: {}", e)));
                let _ = warm_session.query(0).full_render().run();
                let _ = warm_session
                    .query(0)
                    .in_rect_emu(0, 0, 2_286_000, 1_714_500)
                    .projection(Projection::BOUNDS_ONLY)
                    .run();
                let _ = warm_session.render_slide_png(0, 96.0);
                let _ = warm_session.render_slide_svg(0);
                let _ = warm_session.export_vector_pdf();

                let samples = iters.max(5);
                let mut parse_samples = Vec::with_capacity(samples);
                let mut last_slides = 0usize;
                for _ in 0..samples {
                    let t0 = Instant::now();
                    let s = PresentationSession::open(&raw_bytes, ArchiveLimits::default())
                        .unwrap_or_else(|e| exit_err(&format!("bench open failed: {}", e)));
                    last_slides = s.slide_count();
                    parse_samples.push(t0.elapsed().as_secs_f64() * 1000.0);
                }
                let parse_ms = median_f64(&mut parse_samples);

                let session = PresentationSession::open(&raw_bytes, ArchiveLimits::default())
                    .unwrap_or_else(|e| exit_err(&format!("bench open failed: {}", e)));

                let mut full_samples = Vec::with_capacity(samples);
                let mut full_rows = 0usize;
                for _ in 0..samples {
                    let t0 = Instant::now();
                    let out = session
                        .query(0)
                        .full_render()
                        .run()
                        .unwrap_or_else(|e| exit_err(&format!("bench full failed: {}", e)));
                    full_rows += out.nodes.len();
                    full_samples.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
                }
                let full_us = median_f64(&mut full_samples);

                // Batch inner calls for sub-microsecond query_opt_us stability
                let opt_inner = 200usize;
                let mut opt_samples = Vec::with_capacity(samples);
                let mut opt_rows = 0usize;
                for _ in 0..samples {
                    let t0 = Instant::now();
                    for _ in 0..opt_inner {
                        let out = session
                            .query(0)
                            .in_rect_emu(0, 0, 2_286_000, 1_714_500)
                            .projection(Projection::BOUNDS_ONLY)
                            .run()
                            .unwrap_or_else(|e| exit_err(&format!("bench opt failed: {}", e)));
                        opt_rows += out.nodes.len();
                    }
                    opt_samples
                        .push((t0.elapsed().as_secs_f64() * 1_000_000.0) / (opt_inner as f64));
                }
                let opt_us = median_f64(&mut opt_samples);

                let render_samples_n = samples.clamp(3, 7);
                let mut png_samples = Vec::with_capacity(render_samples_n);
                let mut png_bytes = 0usize;
                for _ in 0..render_samples_n {
                    let t0 = Instant::now();
                    let png = session
                        .render_slide_png(0, 96.0)
                        .unwrap_or_else(|e| exit_err(&format!("bench png failed: {}", e)));
                    png_bytes = png.len();
                    png_samples.push(t0.elapsed().as_secs_f64() * 1000.0);
                }
                let png_ms = median_f64(&mut png_samples);

                let mut svg_samples = Vec::with_capacity(render_samples_n);
                let mut svg_bytes = 0usize;
                for _ in 0..render_samples_n {
                    let t0 = Instant::now();
                    let svg = session
                        .render_slide_svg(0)
                        .unwrap_or_else(|e| exit_err(&format!("bench svg failed: {}", e)));
                    svg_bytes = svg.len();
                    svg_samples.push(t0.elapsed().as_secs_f64() * 1000.0);
                }
                let svg_ms = median_f64(&mut svg_samples);

                let mut pdf_samples = Vec::with_capacity(render_samples_n);
                let mut pdf_bytes = 0usize;
                for _ in 0..render_samples_n {
                    let t0 = Instant::now();
                    let pdf = session
                        .export_vector_pdf()
                        .unwrap_or_else(|e| exit_err(&format!("bench pdf failed: {}", e)));
                    pdf_bytes = pdf.len();
                    pdf_samples.push(t0.elapsed().as_secs_f64() * 1000.0);
                }
                let pdf_ms = median_f64(&mut pdf_samples);

                let escaped_source = source_label.replace('\\', "\\\\").replace('"', "\\\"");
                println!(
                    "{{\"source\":\"{}\",\"slides\":{},\"input_bytes\":{},\"iterations\":{},\"parse_ms\":{:.3},\"query_full_us\":{:.2},\"query_opt_us\":{:.2},\"query_speedup\":{:.2},\"full_rows\":{},\"opt_rows\":{},\"render_png_ms\":{:.3},\"png_bytes\":{},\"render_svg_ms\":{:.3},\"svg_bytes\":{},\"export_pdf_ms\":{:.3},\"pdf_bytes\":{}}}",
                    escaped_source,
                    last_slides,
                    raw_bytes.len(),
                    iters,
                    parse_ms,
                    full_us,
                    opt_us.max(0.01),
                    full_us / opt_us.max(0.01),
                    full_rows,
                    opt_rows,
                    png_ms,
                    png_bytes,
                    svg_ms,
                    svg_bytes,
                    pdf_ms,
                    pdf_bytes
                );
            } else {
                if positional.is_empty() {
                    exit_err("usage: pptx5_cli bench <in.pptx> [iterations] [--json]");
                }
                let iters = positional
                    .get(1)
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(20)
                    .max(1);
                let session = open_session(positional[0]);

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
        "edit-roundtrip" => {
            if args.len() < 4 {
                exit_err("usage: pptx5_cli edit-roundtrip <in.pptx> <out.pptx> [marker]");
            }
            let marker = args.get(4).map(String::as_str).unwrap_or("PPTX5_POST_EDIT");
            let mut session = open_session(&args[2]);
            let orig_slides = session.slide_count();
            let s0 = session
                .resolve_slide(0)
                .unwrap_or_else(|e| exit_err(&format!("resolve slide 0 failed: {}", e)));

            // Pick a real non-template slide shape to edit text, move, and recolor.
            let target_shape = s0
                .nodes
                .iter()
                .find(|n| {
                    !n.flags.has(ShapeFlags::IS_TEMPLATE_BG)
                        && n.table.is_none()
                        && n.chart.is_none()
                        && !n.flags.has(ShapeFlags::IS_PIC)
                        && n.id < 0x8000_0000
                        && !n.paragraphs.is_empty()
                })
                .or_else(|| {
                    s0.nodes.iter().find(|n| {
                        !n.flags.has(ShapeFlags::IS_TEMPLATE_BG)
                            && n.table.is_none()
                            && n.chart.is_none()
                            && n.id < 0x8000_0000
                    })
                });
            if let Some(sh) = target_shape {
                let mut existing_txt = String::new();
                for p in &sh.paragraphs {
                    for r in &p.runs {
                        existing_txt.push_str(&r.text);
                    }
                }
                let updated_txt = if existing_txt.trim().is_empty() {
                    format!("{}_EDITED", marker)
                } else {
                    format!("{} {}_EDITED", existing_txt.trim(), marker)
                };
                let _ = session.apply(EditCommand::SetShapeText {
                    slide_index: 0,
                    shape_id: sh.id,
                    text: updated_txt,
                });
                let _ = session.apply(EditCommand::MoveShape {
                    slide_index: 0,
                    shape_id: sh.id,
                    x: Emu((sh.local_xfrm.x.0 + 91_440).max(0)),
                    y: Emu((sh.local_xfrm.y.0 + 45_720).max(0)),
                });
                let _ = session.apply(EditCommand::SetShapeSolidFill {
                    slide_index: 0,
                    shape_id: sh.id,
                    color: RgbColor {
                        r: 235,
                        g: 245,
                        b: 255,
                    },
                });
            }

            let added_shape_text = format!("{}_ADDED_SHAPE", marker);
            session
                .add_preset_shape(
                    0,
                    PresetId::from_name("roundRect").unwrap_or(PresetId::RECT),
                    Emu(457_200),
                    Emu(5_800_000),
                    Emu(4_572_000),
                    Emu(685_800),
                    Some(RgbColor {
                        r: 30,
                        g: 136,
                        b: 229,
                    }),
                    Some(&added_shape_text),
                )
                .unwrap_or_else(|e| {
                    exit_err(&format!("add_preset_shape on slide 0 failed: {}", e))
                });

            let new_slide_idx = session
                .add_slide(1)
                .or_else(|_| session.duplicate_slide(0))
                .unwrap_or_else(|e| exit_err(&format!("add_slide failed: {}", e)));
            let added_slide_text = format!("{}_ADDED_SLIDE", marker);
            session
                .add_preset_shape(
                    new_slide_idx,
                    PresetId::RECT,
                    Emu(914_400),
                    Emu(1_828_800),
                    Emu(7_315_200),
                    Emu(1_371_600),
                    Some(RgbColor {
                        r: 46,
                        g: 125,
                        b: 50,
                    }),
                    Some(&added_slide_text),
                )
                .unwrap_or_else(|e| {
                    exit_err(&format!("add_preset_shape on new slide failed: {}", e))
                });

            let new_slides = session.slide_count();
            let out_bytes = session
                .export_pptx()
                .unwrap_or_else(|e| exit_err(&format!("export edited pptx failed: {}", e)));
            fs::write(&args[3], &out_bytes)
                .unwrap_or_else(|e| exit_err(&format!("write edited pptx failed: {}", e)));
            println!(
                "EDIT_ROUNDTRIP_OK orig_slides={} new_slides={} bytes={} marker={}",
                orig_slides,
                new_slides,
                out_bytes.len(),
                marker
            );
        }
        other => {
            eprintln!("unknown command: {}", other);
            print_help();
            process::exit(2);
        }
    }
}
