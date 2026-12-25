#![forbid(unsafe_code)]
//! Chart & Table authoring example: construct a styled DrawingML table and
//! clustered column chart, inspect compiled primitives, and render to SVG/PNG.

use pptx5::model::{LegendPos, TextAnchor};
use pptx5::{
    inspect_presentation, validate_presentation, ArchiveLimits, ChartBuilder, ChartKindSpec,
    ChartSeriesSpec, PresentationBuilder, PresentationSession, TableBuilder,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let table = TableBuilder::on_slide(0, 501, 2, 3)
        .name("QuarterlyKpis")
        .at_px(60.0, 140.0)
        .col_widths_emu(&[2_000_000, 1_800_000, 1_800_000])
        .row_heights_emu(&[480_000, 480_000])
        .cell_text(0, 0, "Metric")
        .cell_text(0, 1, "Q1")
        .cell_text(0, 2, "Q2")
        .cell_text(1, 0, "Throughput")
        .cell_text(1, 1, "1.8M/s")
        .cell_text(1, 2, "2.4M/s")
        .cell_fill_hex(0, 0, "1F4E79")
        .cell_anchor(1, 2, TextAnchor::Middle);

    let chart = ChartBuilder::on_slide(1, 601, ChartKindSpec::ClusteredColumn)
        .name("GrowthChart")
        .at_px(80.0, 120.0)
        .size_px(760.0, 420.0)
        .title("Regional Bookings")
        .legend(LegendPos::Bottom)
        .categories(["APAC", "EMEA", "AMER"])
        .add_series(
            ChartSeriesSpec::new("FY26", vec![18.0, 24.0, 31.0])
                .color_hex("2B579A")
                .data_labels(true),
        );

    let bytes = PresentationBuilder::new_widescreen()?
        .slide(|s| {
            s.title("Styled Table Slide")?;
            s.apply_table(table)?;
            Ok(())
        })?
        .slide(|s| {
            s.title("Native Chart Slide")?;
            s.apply_chart(chart)?;
            Ok(())
        })?
        .to_pptx_bytes()?;

    let session = PresentationSession::open(&bytes, ArchiveLimits::default())?;
    assert!(validate_presentation(&session)?.valid);
    let report = inspect_presentation(&session)?;
    let svg = session.render_slide_svg(1)?;
    let png = session.render_slide_png(1, 72.0)?;
    assert!(svg.contains("<svg"));
    assert!(png.starts_with(b"\x89PNG"));

    println!(
        "chart_and_table_ok tables={} charts={} svg_bytes={} png_bytes={}",
        report.total_tables,
        report.total_charts,
        svg.len(),
        png.len()
    );
    Ok(())
}
