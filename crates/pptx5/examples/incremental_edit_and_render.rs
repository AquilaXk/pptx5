#![forbid(unsafe_code)]
//! Incremental edit & deterministic render example: apply dirty-tile shape mutations
//! via `IncrementalSlideEditor`, undo/redo, and verify 0-LSB deterministic PNG rendering.

use pptx5::model::DashPreset;
use pptx5::{
    build_sample_presentation, compare_raster_surfaces, decode_png_rgba, IncrementalSlideEditor,
    RasterSurface, ShapePatchBuilder,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut session = build_sample_presentation()?;
    let target_id = session.query(0).bounds_only().run()?.nodes[0].id;

    let mut editor = IncrementalSlideEditor::new(&session, 0, 96.0)?;
    let cmds = ShapePatchBuilder::on_slide(0, target_id)
        .move_px(120.0, 110.0)
        .fill_hex("1F4E79")
        .stroke_pt("0F2C4C", 1.5, DashPreset::Solid)
        .text("Updated via Dirty-Tile Editor")
        .into_commands();

    let stats = editor.apply_incremental(&mut session, &cmds)?;
    assert!(stats.dirty_tiles > 0);
    assert!(editor.undo_incremental(&mut session)?.is_some());
    assert!(editor.redo_incremental(&mut session)?.is_some());

    let png_a = session.render_slide_png(0, 72.0)?;
    let png_b = session.render_slide_png(0, 72.0)?;
    let dec_a = decode_png_rgba(&png_a).ok_or("decode png_a")?;
    let dec_b = decode_png_rgba(&png_b).ok_or("decode png_b")?;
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
    assert_eq!(parity.exact_0lsb_pct, 100.0);

    println!(
        "incremental_edit_ok dirty_tiles={} exact_0lsb_pct={:.3}",
        stats.dirty_tiles, parity.exact_0lsb_pct
    );
    Ok(())
}
