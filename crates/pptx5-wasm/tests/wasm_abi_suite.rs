//! Genuine behavioral tests for `pptx5-wasm` C-ABI exports (tested natively on host).

use pptx5_engine::PresentationBuilder;
use pptx5_wasm::dx_exports::{
    pptx5_export_pdf, pptx5_verify_bytes_staged, pptx5_wasm_audit_accessibility,
    pptx5_wasm_bm25_search_staged, pptx5_wasm_explain_cost_plan, pptx5_wasm_export_markdown,
    pptx5_wasm_export_storyboard_json, pptx5_wasm_inspect_json, pptx5_wasm_validate,
};
use pptx5_wasm::editor_abi::{
    pptx5_add_chart_73_staged, pptx5_add_preset_shape_staged, pptx5_import_html_table_staged,
    pptx5_reorder_shape_z, pptx5_search_text_staged, pptx5_set_notes_staged,
    pptx5_shape_bounds_emu,
};
use pptx5_wasm::{
    pptx5_dirty_pixels, pptx5_dirty_rect_count, pptx5_dirty_tiles, pptx5_edit_fill_rgb,
    pptx5_edit_move_shape, pptx5_edit_redo, pptx5_edit_resize_shape, pptx5_edit_undo,
    pptx5_editor_mount_slide, pptx5_export_html_player, pptx5_export_odp, pptx5_export_pptx,
    pptx5_export_svg, pptx5_fb_bgra_word_len, pptx5_fb_height, pptx5_fb_rgba_len, pptx5_fb_width,
    pptx5_hit_test_px, pptx5_register_font_staged, pptx5_session_close, pptx5_session_new_blank,
    pptx5_session_open_staged, pptx5_slide_add, pptx5_slide_count, pptx5_slide_delete,
    pptx5_slide_height_emu, pptx5_slide_width_emu, pptx5_staging_alloc, pptx5_staging_len,
    pptx5_webgpu_compile, pptx5_webgpu_indices_len, pptx5_webgpu_vertices_len,
    pptx5_webgpu_wgsl_len, MAX_WASM_STAGING_BYTES,
};

fn build_demo_deck() -> Vec<u8> {
    PresentationBuilder::new_widescreen()
        .expect("widescreen")
        .slide(|s| {
            s.title("WASM ABI Behavioral Suite")?;
            Ok(())
        })
        .expect("slide")
        .to_pptx_bytes()
        .expect("pptx bytes")
}

fn open_deck_via_blank_and_shape() -> u32 {
    let h = pptx5_session_new_blank(12_192_000, 6_858_000);
    assert!(h > 0);
    h
}

#[test]
fn wasm_staging_alloc_enforces_256mib_fail_closed_limit() {
    let ptr = pptx5_staging_alloc(MAX_WASM_STAGING_BYTES + 1);
    assert!(ptr.is_null(), "oversized staging alloc must return null");
    let ok_ptr = pptx5_staging_alloc(64);
    assert!(!ok_ptr.is_null());
    assert_eq!(pptx5_staging_len(), 64);
}

#[test]
fn wasm_blank_session_lifecycle_and_slide_crud() {
    let h = open_deck_via_blank_and_shape();
    assert_eq!(pptx5_slide_count(h), 1);
    assert_eq!(pptx5_slide_width_emu(h), 12_192_000);
    assert_eq!(pptx5_slide_height_emu(h), 6_858_000);
    assert_eq!(pptx5_slide_add(h, 0), 1);
    assert_eq!(pptx5_slide_count(h), 2);
    assert_eq!(pptx5_slide_delete(h, 1), 1);
    assert_eq!(pptx5_slide_count(h), 1);
    assert_eq!(pptx5_session_close(h), 1);
    assert_eq!(pptx5_session_close(h), 0);
    assert_eq!(pptx5_slide_count(h), 0);
}

#[test]
fn wasm_invalid_handles_fail_closed_across_all_exports() {
    let bad = 999_999u32;
    assert_eq!(pptx5_slide_count(bad), 0);
    assert_eq!(pptx5_editor_mount_slide(bad, 0, 96.0), 0);
    assert_eq!(pptx5_export_pptx(bad), 0);
    assert_eq!(pptx5_export_pdf(bad), 0);
    assert_eq!(pptx5_export_svg(bad, 0), 0);
    assert_eq!(pptx5_export_html_player(bad), 0);
    assert_eq!(pptx5_export_odp(bad), 0);
    assert_eq!(pptx5_wasm_validate(bad), 0);
    assert_eq!(pptx5_wasm_inspect_json(bad), 0);
    assert_eq!(pptx5_wasm_audit_accessibility(bad), u32::MAX);
}

#[test]
fn wasm_mount_invalid_dpi_and_oob_slide_fail_closed() {
    let h = open_deck_via_blank_and_shape();
    assert_eq!(pptx5_editor_mount_slide(h, 0, f64::NAN), 0);
    assert_eq!(pptx5_editor_mount_slide(h, 0, -10.0), 0);
    assert_eq!(pptx5_editor_mount_slide(h, 99, 96.0), 0);
    assert_eq!(pptx5_editor_mount_slide(h, 0, 96.0), 1);
    assert_eq!(pptx5_fb_width(h), 1280);
    assert_eq!(pptx5_fb_height(h), 720);
    assert_eq!(pptx5_fb_rgba_len(h), 1280 * 720 * 4);
    assert_eq!(pptx5_fb_bgra_word_len(h), 1280 * 720);
    assert_eq!(pptx5_session_close(h), 1);
}

#[test]
fn wasm_all_exporters_pptx_pdf_html_odp_svg_markdown_storyboard() {
    let h = open_deck_via_blank_and_shape();
    assert_eq!(pptx5_wasm_validate(h), 1);
    assert!(pptx5_export_pptx(h) > 512);
    assert!(pptx5_export_pdf(h) > 100);
    assert!(pptx5_export_svg(h, 0) > 64);
    assert!(pptx5_export_html_player(h) > 256);
    assert!(pptx5_export_odp(h) > 256);
    assert!(pptx5_wasm_export_markdown(h) > 0);
    assert!(pptx5_wasm_export_storyboard_json(h, 130) > 10);
    assert!(pptx5_wasm_inspect_json(h) > 20);
    assert!(pptx5_wasm_explain_cost_plan(h, 0, 0) > 10);
    assert_ne!(pptx5_wasm_audit_accessibility(h), u32::MAX);
    assert_eq!(pptx5_session_close(h), 1);
}

#[test]
fn wasm_webgpu_compile_and_wgsl_source_non_empty() {
    let h = open_deck_via_blank_and_shape();
    assert_eq!(pptx5_editor_mount_slide(h, 0, 96.0), 1);
    let _draws = pptx5_webgpu_compile(h);
    assert!(pptx5_webgpu_wgsl_len() > 100);
    let _v = pptx5_webgpu_vertices_len(h);
    let _i = pptx5_webgpu_indices_len(h);
    assert_eq!(pptx5_session_close(h), 1);
}

#[test]
fn wasm_multiple_concurrent_sessions_are_isolated() {
    let h1 = pptx5_session_new_blank(12_192_000, 6_858_000);
    let h2 = pptx5_session_new_blank(9_144_000, 6_858_000);
    assert_ne!(h1, h2);
    assert_eq!(pptx5_slide_add(h1, 0), 1);
    assert_eq!(pptx5_slide_count(h1), 2);
    assert_eq!(pptx5_slide_count(h2), 1);
    assert_eq!(pptx5_slide_width_emu(h1), 12_192_000);
    assert_eq!(pptx5_slide_width_emu(h2), 9_144_000);
    assert_eq!(pptx5_session_close(h1), 1);
    assert_eq!(pptx5_slide_count(h2), 1);
    assert_eq!(pptx5_session_close(h2), 1);
}

#[test]
fn wasm_register_font_rejects_malformed_payload_fail_closed() {
    let h = open_deck_via_blank_and_shape();
    let _ = pptx5_staging_alloc(8);
    assert_eq!(pptx5_register_font_staged(h, 0, 0, 0), 0);
    assert_eq!(pptx5_session_close(h), 1);
}

#[test]
fn wasm_verify_bytes_staged_rejects_garbage_and_open_staged_rejects_garbage() {
    let _ = pptx5_staging_alloc(16);
    assert_eq!(pptx5_verify_bytes_staged(), 0);
    assert_eq!(pptx5_session_open_staged(), 0);
}

#[test]
fn wasm_editor_abi_symbols_link_and_fail_closed_on_bad_handle() {
    let _ = build_demo_deck();
    assert_eq!(pptx5_add_preset_shape_staged(0, 0, 0, 0, 100, 100, 0, 0), 0);
    assert_eq!(pptx5_shape_bounds_emu(0, 0, 1), 0);
    assert_eq!(pptx5_reorder_shape_z(0, 0, 1, 0), 0);
    assert_eq!(pptx5_add_chart_73_staged(0, 0, 1, 0, 0, 100, 100), 0);
    assert_eq!(pptx5_set_notes_staged(0, 0), 0);
    assert_eq!(pptx5_import_html_table_staged(0, 0, 0, 0, 100, 100), 0);
    assert_eq!(pptx5_search_text_staged(0, 0, 0, 1), 0);
    assert_eq!(pptx5_wasm_bm25_search_staged(0, 5), 0);
    assert_eq!(pptx5_hit_test_px(0, 10.0, 10.0), 0);
    assert_eq!(pptx5_edit_move_shape(0, 1, 0, 0), u32::MAX);
    assert_eq!(pptx5_edit_resize_shape(0, 1, 100, 100), u32::MAX);
    assert_eq!(pptx5_edit_fill_rgb(0, 1, 0xFF0000), u32::MAX);
    assert_eq!(pptx5_edit_undo(0), 0);
    assert_eq!(pptx5_edit_redo(0), 0);
    assert_eq!(pptx5_dirty_tiles(0), 0);
    assert_eq!(pptx5_dirty_pixels(0), 0);
    assert_eq!(pptx5_dirty_rect_count(0), 0);
}
