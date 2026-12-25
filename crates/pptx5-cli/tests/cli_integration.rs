//! End-to-end integration tests for the `pptx5_cli` binary covering every subcommand
//! (`--help`, `inspect`, `validate`, `render`, `diff`, `explain-query`, `explain`,
//! `export-html`, `export-odp`, `export-pdf`, `roundtrip`, `bench`, `bench_table`,
//! `bench_chart`, `bench_dirty`, `bench-swar`) as well as Fail-Closed error paths.

use pptx5::geom::PresetId;
use pptx5::{PresentationBuilder, RgbColor};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempWorkspace {
    dir: PathBuf,
}

impl TempWorkspace {
    fn new(tag: &str) -> Self {
        let id = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "pptx5_cli_test_{}_{}_{}",
            std::process::id(),
            tag,
            id
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        Self { dir }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn cli_bin() -> &'static str {
    env!("CARGO_BIN_EXE_pptx5_cli")
}

fn run_cli(args: &[&str]) -> Output {
    Command::new(cli_bin())
        .args(args)
        .output()
        .expect("spawn pptx5_cli")
}

fn stdout_str(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr_str(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn fixture_path(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("tests/fixtures")
        .join(rel)
}

fn rgb(r: u8, g: u8, b: u8) -> RgbColor {
    RgbColor { r, g, b }
}

fn build_sample_deck(title: &str, body: &str, accent: RgbColor) -> Vec<u8> {
    PresentationBuilder::new_widescreen()
        .expect("widescreen builder")
        .slide(|s| {
            s.title(title)?;
            s.shape_inches(PresetId::RECT, [0.5, 1.7, 9.0, 2.0], None, Some(body))?;
            s.shape_inches(PresetId::RECT, [0.5, 4.0, 3.0, 1.5], Some(accent), None)?;
            Ok(())
        })
        .expect("slide 0")
        .slide(|s| {
            s.title("Second Slide")?;
            s.shape_inches(
                PresetId::RECT,
                [1.0, 2.0, 4.0, 2.0],
                Some(rgb(40, 140, 90)),
                None,
            )?;
            Ok(())
        })
        .expect("slide 1")
        .to_pptx_bytes()
        .expect("build synthetic deck")
}

fn write_deck(ws: &TempWorkspace, name: &str, bytes: &[u8]) -> PathBuf {
    let p = ws.path(name);
    fs::write(&p, bytes).expect("write deck");
    p
}

#[test]
fn cli_help_flag_and_no_args_exit_codes() {
    let help = run_cli(&["--help"]);
    assert!(help.status.success(), "expected exit 0 for --help");
    let text = stdout_str(&help);
    assert!(text.contains("render <in.pptx>"));
    assert!(text.contains("inspect <in.pptx>"));
    assert!(text.contains("validate <in.pptx>"));
    assert!(text.contains("export-pdf <in.pptx>"));
    assert!(text.contains("bench-swar"));

    let short_help = run_cli(&["-h"]);
    assert!(short_help.status.success());
    assert_eq!(stdout_str(&short_help), text);

    let no_args = run_cli(&[]);
    assert_eq!(
        no_args.status.code(),
        Some(2),
        "no-args invocation must exit with usage code 2"
    );
    assert!(stdout_str(&no_args).contains("COMMANDS:"));
}

#[test]
fn cli_unknown_subcommand_fails_closed() {
    let out = run_cli(&["nonexistent-subcommand"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr_str(&out).contains("unknown command:"));
}

#[test]
fn cli_inspect_reports_slide_count_dimensions_and_shapes() {
    let ws = TempWorkspace::new("inspect");
    let deck = write_deck(
        &ws,
        "sample.pptx",
        &build_sample_deck("CLI Inspect", "Body line", rgb(20, 80, 200)),
    );
    let out = run_cli(&["inspect", deck.to_str().unwrap()]);
    assert!(out.status.success(), "inspect failed: {}", stderr_str(&out));
    let s = stdout_str(&out);
    assert!(s.contains("INSPECT_OK"));
    assert!(s.contains("slides=2"));
    assert!(s.contains("size_96dpi="));
    assert!(s.contains("shapes="));
}

#[test]
fn cli_validate_passes_valid_deck_and_rejects_corrupt_zip() {
    let ws = TempWorkspace::new("validate");
    let deck = write_deck(
        &ws,
        "valid.pptx",
        &build_sample_deck("Validate Me", "Clean OPC", rgb(30, 90, 160)),
    );
    let ok = run_cli(&["validate", deck.to_str().unwrap()]);
    assert!(ok.status.success(), "validate failed: {}", stderr_str(&ok));
    let s = stdout_str(&ok);
    assert!(s.contains("VALIDATE=PASS"), "got: {}", s);
    assert!(s.contains("dangling=0"), "got: {}", s);
    assert!(s.contains("issues=0"), "got: {}", s);

    let corrupt = ws.path("corrupt.pptx");
    fs::write(&corrupt, b"PK\x03\x04not_a_real_pptx_archive").expect("write corrupt");
    let bad = run_cli(&["validate", corrupt.to_str().unwrap()]);
    assert!(!bad.status.success(), "corrupt ZIP must fail closed");
    assert!(stderr_str(&bad).contains("error:"));
}

#[test]
fn cli_render_produces_valid_png_and_svg_outputs() {
    let ws = TempWorkspace::new("render");
    let deck = write_deck(
        &ws,
        "render.pptx",
        &build_sample_deck("Render Slide", "Raster + SVG", rgb(180, 40, 60)),
    );
    let png_path = ws.path("slide0.png");
    let svg_path = ws.path("slide0.svg");
    let out = run_cli(&[
        "render",
        deck.to_str().unwrap(),
        "0",
        png_path.to_str().unwrap(),
        svg_path.to_str().unwrap(),
        "96",
    ]);
    assert!(out.status.success(), "render failed: {}", stderr_str(&out));
    let s = stdout_str(&out);
    assert!(s.contains("RENDER_OK slide=0 dpi=96"));

    let png_bytes = fs::read(&png_path).expect("read png");
    assert!(png_bytes.len() > 100);
    assert_eq!(
        &png_bytes[0..8],
        &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A],
        "output PNG must begin with PNG signature"
    );

    let svg_text = fs::read_to_string(&svg_path).expect("read svg");
    assert!(svg_text.contains("<svg"));
    assert!(svg_text.contains("</svg>"));
}

#[test]
fn cli_render_out_of_bounds_slide_index_fails_closed() {
    let ws = TempWorkspace::new("render_oob");
    let deck = write_deck(
        &ws,
        "one.pptx",
        &build_sample_deck("Bounds", "Only 2 slides", RgbColor::BLACK),
    );
    let png_path = ws.path("oob.png");
    let svg_path = ws.path("oob.svg");
    let out = run_cli(&[
        "render",
        deck.to_str().unwrap(),
        "99",
        png_path.to_str().unwrap(),
        svg_path.to_str().unwrap(),
    ]);
    assert!(!out.status.success(), "slide index 99 must fail");
    assert!(stderr_str(&out).contains("error:"));
}

#[test]
fn cli_diff_detects_identical_and_divergent_decks() {
    let ws = TempWorkspace::new("diff");
    let deck_a = write_deck(
        &ws,
        "a.pptx",
        &build_sample_deck("Alpha", "Same body", rgb(10, 40, 120)),
    );
    let deck_b = write_deck(
        &ws,
        "b.pptx",
        &build_sample_deck("Beta Changed", "Different body", rgb(200, 40, 10)),
    );

    let same = run_cli(&["diff", deck_a.to_str().unwrap(), deck_a.to_str().unwrap()]);
    assert!(same.status.success());
    assert!(stdout_str(&same).contains("DIFF_OK identical=true"));

    let changed = run_cli(&["diff", deck_a.to_str().unwrap(), deck_b.to_str().unwrap()]);
    assert!(changed.status.success());
    let out = stdout_str(&changed);
    assert!(out.contains("DIFF_OK identical=false"));
    assert!(out.contains("text_changed="));
}

#[test]
fn cli_explain_query_supports_all_four_profiles_and_viewport() {
    let ws = TempWorkspace::new("explain_query");
    let deck = write_deck(
        &ws,
        "plan.pptx",
        &build_sample_deck("Query Plan", "Cost optimizer", rgb(30, 100, 180)),
    );
    for profile in ["balanced", "low-latency", "low-memory", "interactive"] {
        let out = run_cli(&[
            "explain-query",
            deck.to_str().unwrap(),
            "0",
            profile,
            "0",
            "0",
            "4572000",
            "3429000",
        ]);
        assert!(
            out.status.success(),
            "explain-query {} failed: {}",
            profile,
            stderr_str(&out)
        );
        let s = stdout_str(&out);
        assert!(
            !s.trim().is_empty(),
            "explain-query {} emitted empty plan",
            profile
        );
    }
}

#[test]
fn cli_explain_outputs_scene_query_plan_with_optional_viewport() {
    let ws = TempWorkspace::new("explain");
    let deck = write_deck(
        &ws,
        "explain.pptx",
        &build_sample_deck("Explain", "Pushdown", rgb(50, 90, 140)),
    );
    let full = run_cli(&["explain", deck.to_str().unwrap(), "0"]);
    assert!(
        full.status.success(),
        "explain failed: {}",
        stderr_str(&full)
    );
    assert!(!stdout_str(&full).trim().is_empty());

    let cropped = run_cli(&[
        "explain",
        deck.to_str().unwrap(),
        "0",
        "0",
        "0",
        "2000000",
        "2000000",
    ]);
    assert!(cropped.status.success());
    assert!(!stdout_str(&cropped).trim().is_empty());
}

#[test]
fn cli_export_html_generates_standalone_player() {
    let ws = TempWorkspace::new("html");
    let deck = write_deck(
        &ws,
        "player.pptx",
        &build_sample_deck("HTML Player", "Standalone export", rgb(15, 75, 160)),
    );
    let out_html = ws.path("deck.html");
    let out = run_cli(&[
        "export-html",
        deck.to_str().unwrap(),
        out_html.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "export-html failed: {}",
        stderr_str(&out)
    );
    assert!(stdout_str(&out).contains("EXPORT_HTML_OK"));
    let html = fs::read_to_string(&out_html).expect("read html");
    assert!(html.contains("<!DOCTYPE html>") || html.contains("<html"));
    assert!(html.contains("<svg"));
}

#[test]
fn cli_export_odp_produces_valid_zip_with_mimetype_and_content_xml() {
    let ws = TempWorkspace::new("odp");
    let deck = write_deck(
        &ws,
        "odp_src.pptx",
        &build_sample_deck("ODP Export", "OpenDocument test", rgb(70, 50, 150)),
    );
    let out_odp = ws.path("deck.odp");
    let out = run_cli(&[
        "export-odp",
        deck.to_str().unwrap(),
        out_odp.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "export-odp failed: {}",
        stderr_str(&out)
    );
    assert!(stdout_str(&out).contains("EXPORT_ODP_OK"));
    let odp_bytes = fs::read(&out_odp).expect("read odp");
    assert_eq!(&odp_bytes[0..2], b"PK", "ODP must be a ZIP archive");
    let pkg = pptx5::opc::OpcPackage::from_bytes(&odp_bytes, pptx5::opc::ArchiveLimits::default())
        .expect("parse ODP zip");
    assert!(pkg.get_part("mimetype").is_some());
    assert!(pkg.get_part("content.xml").is_some());
}

#[test]
fn cli_export_pdf_produces_valid_pdf_header_and_eof() {
    let ws = TempWorkspace::new("pdf");
    let deck = write_deck(
        &ws,
        "pdf_src.pptx",
        &build_sample_deck("PDF Export", "Vector PDF", rgb(120, 30, 80)),
    );
    let out_pdf = ws.path("deck.pdf");
    let out = run_cli(&[
        "export-pdf",
        deck.to_str().unwrap(),
        out_pdf.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "export-pdf failed: {}",
        stderr_str(&out)
    );
    assert!(stdout_str(&out).contains("EXPORT_PDF_OK"));
    let pdf = fs::read(&out_pdf).expect("read pdf");
    assert!(
        pdf.starts_with(b"%PDF-"),
        "PDF must start with %PDF- header"
    );
    let tail = String::from_utf8_lossy(&pdf[pdf.len().saturating_sub(32)..]);
    assert!(tail.contains("%%EOF"), "PDF must terminate with %%EOF");
}

#[test]
fn cli_roundtrip_writes_valid_pptx_and_svg() {
    let ws = TempWorkspace::new("roundtrip");
    let src = write_deck(
        &ws,
        "rt_in.pptx",
        &build_sample_deck("RoundTrip", "Preserve structure", rgb(20, 120, 80)),
    );
    let out_pptx = ws.path("rt_out.pptx");
    let out_svg = ws.path("rt_slide0.svg");
    let out = run_cli(&[
        "roundtrip",
        src.to_str().unwrap(),
        out_pptx.to_str().unwrap(),
        out_svg.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "roundtrip failed: {}",
        stderr_str(&out)
    );
    assert!(out_pptx.exists());
    assert!(out_svg.exists());

    // Re-validate the round-tripped deck through the CLI
    let val = run_cli(&["validate", out_pptx.to_str().unwrap()]);
    assert!(
        val.status.success(),
        "round-tripped deck failed validate: {}",
        stderr_str(&val)
    );
    assert!(stdout_str(&val).contains("VALIDATE=PASS"));
}

#[test]
fn cli_bench_and_bench_dirty_and_bench_swar_execute_cleanly() {
    let ws = TempWorkspace::new("bench");
    let deck = write_deck(
        &ws,
        "bench.pptx",
        &build_sample_deck("Bench Deck", "Timing test", rgb(40, 80, 160)),
    );

    let b1 = run_cli(&["bench", deck.to_str().unwrap(), "2"]);
    assert!(b1.status.success(), "bench failed: {}", stderr_str(&b1));
    assert!(stdout_str(&b1).contains("BENCH iters=2"));

    let b2 = run_cli(&["bench_dirty", deck.to_str().unwrap(), "2"]);
    assert!(
        b2.status.success(),
        "bench_dirty failed: {}",
        stderr_str(&b2)
    );
    assert!(stdout_str(&b2).contains("BENCH_DIRTY"));

    let b3 = run_cli(&["bench-swar", "10"]);
    assert!(
        b3.status.success(),
        "bench-swar failed: {}",
        stderr_str(&b3)
    );
    assert!(stdout_str(&b3).contains("BENCH_SWAR"));
}

#[test]
fn cli_bench_table_and_bench_chart_run_on_real_corpus_fixtures() {
    let table_deck = fixture_path("apache-poi/table-test.pptx");
    if table_deck.exists() {
        let bt = run_cli(&["bench_table", table_deck.to_str().unwrap(), "2"]);
        assert!(
            bt.status.success(),
            "bench_table failed: {}",
            stderr_str(&bt)
        );
        assert!(stdout_str(&bt).contains("BENCH_TABLE"));
    }

    let chart_deck = fixture_path("apache-poi/line-chart.pptx");
    if chart_deck.exists() {
        let bc = run_cli(&["bench_chart", chart_deck.to_str().unwrap(), "2"]);
        assert!(
            bc.status.success(),
            "bench_chart failed: {}",
            stderr_str(&bc)
        );
        assert!(stdout_str(&bc).contains("BENCH_CHART"));

        let ins = run_cli(&["inspect", chart_deck.to_str().unwrap()]);
        assert!(ins.status.success());
        assert!(stdout_str(&ins).contains("charts=1"));
    }
}

#[test]
fn cli_missing_file_and_missing_args_fail_closed_for_every_command() {
    let missing = "/nonexistent_pptx5_cli_path_999999.pptx";
    for args in [
        vec!["inspect"],
        vec!["inspect", missing],
        vec!["validate"],
        vec!["validate", missing],
        vec!["diff", missing],
        vec!["render", missing, "0"],
        vec!["explain", missing],
        vec!["explain-query", missing],
        vec!["export-html", missing],
        vec!["export-odp", missing],
        vec!["export-pdf", missing],
        vec!["roundtrip", missing],
    ] {
        let out = run_cli(&args);
        assert!(
            !out.status.success(),
            "expected failure for args {:?}",
            args
        );
        assert!(
            stderr_str(&out).contains("error:"),
            "expected structured error message for args {:?}",
            args
        );
    }
}

#[test]
fn cli_invalid_numeric_arguments_fail_closed() {
    let ws = TempWorkspace::new("bad_num");
    let deck = write_deck(
        &ws,
        "ok.pptx",
        &build_sample_deck("Numeric Arg", "Validation", RgbColor::BLACK),
    );
    let png = ws.path("out.png");
    let svg = ws.path("out.svg");

    let bad_slide = run_cli(&[
        "render",
        deck.to_str().unwrap(),
        "not_a_number",
        png.to_str().unwrap(),
        svg.to_str().unwrap(),
    ]);
    assert!(!bad_slide.status.success());
    assert!(stderr_str(&bad_slide).contains("invalid slide_idx"));

    let bad_vp = run_cli(&[
        "explain",
        deck.to_str().unwrap(),
        "0",
        "bad_x",
        "0",
        "100",
        "100",
    ]);
    assert!(!bad_vp.status.success());
    assert!(stderr_str(&bad_vp).contains("invalid vp_x"));
}

#[test]
fn cli_render_high_dpi_scales_canvas_proportionally() {
    let ws = TempWorkspace::new("hi_dpi");
    let deck = write_deck(
        &ws,
        "dpi.pptx",
        &build_sample_deck("DPI Test", "96 vs 144", rgb(10, 90, 170)),
    );
    let png96 = ws.path("d96.png");
    let svg96 = ws.path("d96.svg");
    let png144 = ws.path("d144.png");
    let svg144 = ws.path("d144.svg");

    let r1 = run_cli(&[
        "render",
        deck.to_str().unwrap(),
        "0",
        png96.to_str().unwrap(),
        svg96.to_str().unwrap(),
        "96",
    ]);
    let r2 = run_cli(&[
        "render",
        deck.to_str().unwrap(),
        "0",
        png144.to_str().unwrap(),
        svg144.to_str().unwrap(),
        "144",
    ]);
    assert!(r1.status.success() && r2.status.success());
    let img96 = pptx5::raster::decode_png_rgba(&fs::read(&png96).expect("png96")).expect("dec96");
    let img144 =
        pptx5::raster::decode_png_rgba(&fs::read(&png144).expect("png144")).expect("dec144");
    assert!(
        img144.width > img96.width && img144.height > img96.height,
        "144 DPI render ({}x{}) must be larger than 96 DPI ({}x{})",
        img144.width,
        img144.height,
        img96.width,
        img96.height
    );
}

#[test]
fn cli_init_sample_roundtrip_render_diff_and_deterministic_pdf() {
    let ws = TempWorkspace::new("init_sample_diff");
    let sample_pptx = ws.path("sample.pptx");
    let rt_pptx = ws.path("sample_rt.pptx");
    let rt_svg = ws.path("sample_rt.svg");
    let png_a = ws.path("a.png");
    let svg_a = ws.path("a.svg");
    let png_b = ws.path("b.png");
    let svg_b = ws.path("b.svg");
    let pdf_a = ws.path("a.pdf");
    let pdf_b = ws.path("b.pdf");

    let init = run_cli(&["init-sample", "-o", sample_pptx.to_str().unwrap()]);
    assert!(
        init.status.success(),
        "init-sample failed: {}",
        stderr_str(&init)
    );
    assert!(stdout_str(&init).contains("INIT_SAMPLE_OK slides=3"));

    let val = run_cli(&["validate", sample_pptx.to_str().unwrap()]);
    assert!(
        val.status.success(),
        "validate failed: {}",
        stderr_str(&val)
    );
    assert!(stdout_str(&val).contains("VALIDATE=PASS slides=3"));

    let rt = run_cli(&[
        "roundtrip",
        sample_pptx.to_str().unwrap(),
        rt_pptx.to_str().unwrap(),
        rt_svg.to_str().unwrap(),
    ]);
    assert!(rt.status.success(), "roundtrip failed: {}", stderr_str(&rt));

    let r_a = run_cli(&[
        "render",
        sample_pptx.to_str().unwrap(),
        "0",
        png_a.to_str().unwrap(),
        svg_a.to_str().unwrap(),
        "96",
    ]);
    let r_b = run_cli(&[
        "render",
        rt_pptx.to_str().unwrap(),
        "0",
        png_b.to_str().unwrap(),
        svg_b.to_str().unwrap(),
        "96",
    ]);
    assert!(r_a.status.success() && r_b.status.success());

    let diff_ok = run_cli(&[
        "render-diff",
        png_a.to_str().unwrap(),
        png_b.to_str().unwrap(),
        "--threshold",
        "2.0",
    ]);
    assert!(
        diff_ok.status.success(),
        "render-diff should pass on roundtrip: stdout={} stderr={}",
        stdout_str(&diff_ok),
        stderr_str(&diff_ok)
    );
    let diff_json = stdout_str(&diff_ok);
    assert!(
        diff_json.contains("\"mismatch_percent\":0.0000"),
        "{}",
        diff_json
    );
    assert!(
        diff_json.contains("\"ssim_approx\":1.000000"),
        "{}",
        diff_json
    );
    assert!(diff_json.contains("\"passed\":true"), "{}", diff_json);

    let p1 = run_cli(&[
        "export-pdf",
        sample_pptx.to_str().unwrap(),
        pdf_a.to_str().unwrap(),
    ]);
    let p2 = run_cli(&[
        "export-pdf",
        sample_pptx.to_str().unwrap(),
        pdf_b.to_str().unwrap(),
    ]);
    assert!(p1.status.success() && p2.status.success());
    assert_eq!(
        fs::read(&pdf_a).expect("pdf a"),
        fs::read(&pdf_b).expect("pdf b"),
        "export-pdf must be byte-for-byte deterministic"
    );
}

#[test]
fn cli_render_diff_exits_2_over_threshold_and_writes_diff_png() {
    let ws = TempWorkspace::new("render_diff_fail");
    let png_a = ws.path("red.png");
    let png_b = ws.path("blue.png");
    let diff_png = ws.path("diff.png");

    let red = vec![pptx5::model::PackedRgba::new(220, 40, 40, 255); 16 * 16];
    let blue = vec![pptx5::model::PackedRgba::new(40, 80, 220, 255); 16 * 16];
    fs::write(
        &png_a,
        pptx5::raster::encode_png_rgba(16, 16, &red).expect("red"),
    )
    .expect("write red");
    fs::write(
        &png_b,
        pptx5::raster::encode_png_rgba(16, 16, &blue).expect("blue"),
    )
    .expect("write blue");

    let out = run_cli(&[
        "render-diff",
        png_a.to_str().unwrap(),
        png_b.to_str().unwrap(),
        "--threshold",
        "1.0",
        "--diff-out",
        diff_png.to_str().unwrap(),
    ]);
    assert_eq!(
        out.status.code(),
        Some(2),
        "expected exit code 2 when mismatch exceeds threshold"
    );
    let json = stdout_str(&out);
    assert!(json.contains("\"mismatch_percent\":100.0000"), "{}", json);
    assert!(json.contains("\"passed\":false"), "{}", json);
    let diff_dec = pptx5::raster::decode_png_rgba(&fs::read(&diff_png).expect("diff png"))
        .expect("decode diff png");
    assert_eq!((diff_dec.width, diff_dec.height), (16, 16));
}

#[test]
fn cli_bench_json_outputs_structured_metrics() {
    let out = run_cli(&["bench", "--json", "2"]);
    assert!(
        out.status.success(),
        "bench --json failed: {}",
        stderr_str(&out)
    );
    let json = stdout_str(&out);
    assert!(
        json.contains("\"source\":\"builtin:init-sample\""),
        "{}",
        json
    );
    assert!(json.contains("\"slides\":3"), "{}", json);
    assert!(json.contains("\"parse_ms\":"), "{}", json);
    assert!(json.contains("\"render_png_ms\":"), "{}", json);
    assert!(json.contains("\"export_pdf_ms\":"), "{}", json);
}
