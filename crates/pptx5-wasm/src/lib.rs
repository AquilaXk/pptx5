#![cfg_attr(not(target_arch = "wasm32"), forbid(unsafe_code))]
#![cfg_attr(target_arch = "wasm32", allow(unsafe_code))]
#![allow(
    unknown_lints,
    clippy::chunks_exact_to_as_chunks,
    clippy::collapsible_match,
    clippy::comparison_chain,
    clippy::derivable_impls,
    clippy::derive_partial_eq_without_eq,
    clippy::field_reassign_with_default,
    clippy::format_push_string,
    clippy::large_enum_variant,
    clippy::manual_contains,
    clippy::manual_div_ceil,
    clippy::manual_flatten,
    clippy::manual_ignore_case_cmp,
    clippy::manual_is_multiple_of,
    clippy::manual_range_patterns,
    clippy::manual_slice_fill,
    clippy::missing_const_for_thread_local,
    clippy::needless_lifetimes,
    clippy::needless_range_loop,
    clippy::or_fun_call,
    clippy::question_mark,
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::unnecessary_map_or,
    clippy::unnecessary_unwrap,
    clippy::vec_init_then_push
)]
//! Phase 6 Zero-Copy WebAssembly (`wasm32-unknown-unknown`) Bridge for Canvas2D & WebGPU:
//! Exposes direct linear-memory pointers for `ImageData` RGBA8, WebGPU `bgra8unorm` textures,
//! flat NDC `Float32`/`Uint32` triangle batches, 64-bit `DirtyTileBitboard` disjoint rect spans,
//! sub-2ms incremental dirty-rect editing, hit-testing, and lossless `.pptx` round-trip export.

use pptx5_engine::{
    ChartValuePatchBuilder, EditCommand, Emu, IncrementalSlideEditor, PresentationSession,
    RgbColor, WGSL_SLIDE_SHADER,
};
use pptx5_opc::ArchiveLimits;
use std::cell::RefCell;
use std::collections::HashMap;

pub mod dx_exports;
pub mod editor_abi;

pub(crate) struct WasmSessionSlot {
    pub(crate) session: PresentationSession,
    pub(crate) editor: Option<IncrementalSlideEditor>,
    pub(crate) dirty_rects_flat: Vec<u32>,
    pub(crate) export_buf: Vec<u8>,
    pub(crate) preview_rgba: Vec<u8>,
    pub(crate) preview_w: u32,
    pub(crate) preview_h: u32,
}

pub(crate) struct WasmRegistry {
    pub(crate) next_handle: u32,
    pub(crate) slots: HashMap<u32, WasmSessionSlot>,
}

impl WasmRegistry {
    fn new() -> Self {
        Self {
            next_handle: 1,
            slots: HashMap::new(),
        }
    }
}

thread_local! {
    pub(crate) static STAGING_BUFFER: RefCell<Vec<u8>> = RefCell::new(Vec::new());
    pub(crate) static REGISTRY: RefCell<WasmRegistry> = RefCell::new(WasmRegistry::new());
}

pub(crate) fn refresh_dirty_flat(slot: &mut WasmSessionSlot) {
    slot.dirty_rects_flat.clear();
    if let Some(ref ed) = slot.editor {
        for sc in &ed.last_stats().disjoint_rects {
            slot.dirty_rects_flat
                .extend_from_slice(&[sc.min_x, sc.min_y, sc.width(), sc.height()]);
        }
    }
}

pub const MAX_WASM_STAGING_BYTES: usize = 256 * 1024 * 1024;

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_staging_alloc(byte_len: usize) -> *mut u8 {
    if byte_len > MAX_WASM_STAGING_BYTES {
        return std::ptr::null_mut();
    }
    STAGING_BUFFER.with(|cell| {
        let mut buf = cell.borrow_mut();
        buf.clear();
        buf.resize(byte_len, 0);
        buf.as_mut_ptr()
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_staging_len() -> usize {
    STAGING_BUFFER.with(|cell| cell.borrow().len())
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_session_open_staged() -> u32 {
    let opened = STAGING_BUFFER.with(|cell| {
        let bytes = cell.borrow();
        PresentationSession::open(&bytes, ArchiveLimits::default()).ok()
    });
    let session = match opened {
        Some(s) => s,
        None => return 0,
    };
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let h = reg.next_handle;
        reg.next_handle = reg.next_handle.wrapping_add(1).max(1);
        reg.slots.insert(
            h,
            WasmSessionSlot {
                session,
                editor: None,
                dirty_rects_flat: Vec::new(),
                export_buf: Vec::new(),
                preview_rgba: Vec::new(),
                preview_w: 0,
                preview_h: 0,
            },
        );
        h
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_session_close(handle: u32) -> u32 {
    REGISTRY.with(|rc| {
        if rc.borrow_mut().slots.remove(&handle).is_some() {
            1
        } else {
            0
        }
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_slide_count(handle: u32) -> u32 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .map(|s| s.session.slide_count() as u32)
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_slide_width_emu(handle: u32) -> i64 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .map(|s| s.session.slide_dimensions().0 .0)
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_slide_height_emu(handle: u32) -> i64 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .map(|s| s.session.slide_dimensions().1 .0)
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_register_font_staged(
    handle: u32,
    face_index: u32,
    bold: u32,
    italic: u32,
) -> u32 {
    let parsed_payload = STAGING_BUFFER.with(|cell| {
        let raw = cell.borrow();
        let sep = raw.iter().position(|&b| b == 0)?;
        let family = std::str::from_utf8(&raw[..sep]).ok()?.to_string();
        let font_bytes = raw[sep + 1..].to_vec();
        Some((family, font_bytes))
    });
    let (family, font_bytes) = match parsed_payload {
        Some(p) => p,
        None => return 0,
    };
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        let ok = slot.session.register_font_bytes(
            &family,
            face_index as usize,
            bold != 0,
            italic != 0,
            font_bytes,
        );
        if !ok {
            return 0;
        }
        if let Some((idx, dpi)) = slot.editor.as_ref().map(|e| (e.slide_index(), e.dpi())) {
            if let Ok(rebuilt) = IncrementalSlideEditor::new(&slot.session, idx, dpi) {
                slot.editor = Some(rebuilt);
                refresh_dirty_flat(slot);
            }
        }
        1
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_editor_mount_slide(handle: u32, slide_index: u32, dpi: f64) -> u32 {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        if !dpi.is_finite() || dpi <= 0.0 {
            return 0;
        }
        match IncrementalSlideEditor::new(
            &slot.session,
            slide_index as usize,
            dpi.clamp(12.0, 600.0),
        ) {
            Ok(ed) => {
                slot.editor = Some(ed);
                refresh_dirty_flat(slot);
                1
            }
            Err(_) => 0,
        }
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_fb_width(handle: u32) -> u32 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .and_then(|s| s.editor.as_ref())
            .map(|e| e.width())
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_fb_height(handle: u32) -> u32 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .and_then(|s| s.editor.as_ref())
            .map(|e| e.height())
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_fb_rgba_ptr(handle: u32) -> *const u8 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .and_then(|s| s.editor.as_ref())
            .map(|e| e.rgba_bytes().as_ptr())
            .unwrap_or(std::ptr::null())
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_fb_rgba_len(handle: u32) -> usize {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .and_then(|s| s.editor.as_ref())
            .map(|e| e.rgba_bytes().len())
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_fb_bgra_ptr(handle: u32) -> *const u32 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .and_then(|s| s.editor.as_ref())
            .map(|e| e.bgra_words().as_ptr() as *const u32)
            .unwrap_or(std::ptr::null())
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_fb_bgra_word_len(handle: u32) -> usize {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .and_then(|s| s.editor.as_ref())
            .map(|e| e.bgra_words().len())
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_dirty_bitboard(handle: u32) -> u64 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .and_then(|s| s.editor.as_ref())
            .map(|e| e.last_stats().dirty_bitboard.0)
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_dirty_tiles(handle: u32) -> u32 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .and_then(|s| s.editor.as_ref())
            .map(|e| e.last_stats().dirty_tiles)
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_dirty_pixels(handle: u32) -> u32 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .and_then(|s| s.editor.as_ref())
            .map(|e| e.last_stats().dirty_pixels)
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_dirty_rect_count(handle: u32) -> u32 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .map(|s| (s.dirty_rects_flat.len() / 4) as u32)
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_dirty_rects_ptr(handle: u32) -> *const u32 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .map(|s| s.dirty_rects_flat.as_ptr())
            .unwrap_or(std::ptr::null())
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_hit_test_px(handle: u32, x_px: f64, y_px: f64) -> u32 {
    REGISTRY.with(|rc| {
        let reg = rc.borrow();
        let slot = match reg.slots.get(&handle) {
            Some(s) => s,
            None => return 0,
        };
        let ed = match slot.editor.as_ref() {
            Some(e) => e,
            None => return 0,
        };
        let px_to_emu = 914_400.0 / ed.dpi().max(1.0);
        let wx = Emu((x_px * px_to_emu).round() as i64);
        let wy = Emu((y_px * px_to_emu).round() as i64);
        slot.session
            .hit_test(ed.slide_index(), wx, wy)
            .ok()
            .flatten()
            .map(|m| m.shape_id)
            .unwrap_or(0)
    })
}

fn apply_single_cmd(handle: u32, build_fn: impl FnOnce(usize) -> EditCommand) -> u32 {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return u32::MAX,
        };
        let s_idx = match slot.editor.as_ref() {
            Some(e) => e.slide_index(),
            None => return u32::MAX,
        };
        let cmd = build_fn(s_idx);
        let res = match slot.editor.as_mut() {
            Some(ed) => ed.apply_incremental(&mut slot.session, &[cmd]),
            None => return u32::MAX,
        };
        match res {
            Ok(stats) => {
                let tiles = stats.dirty_tiles;
                refresh_dirty_flat(slot);
                tiles
            }
            Err(_) => u32::MAX,
        }
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_edit_move_shape(handle: u32, shape_id: u32, x_emu: i64, y_emu: i64) -> u32 {
    apply_single_cmd(handle, |slide_index| EditCommand::MoveShape {
        slide_index,
        shape_id,
        x: Emu(x_emu),
        y: Emu(y_emu),
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_edit_resize_shape(
    handle: u32,
    shape_id: u32,
    cx_emu: i64,
    cy_emu: i64,
) -> u32 {
    apply_single_cmd(handle, |slide_index| EditCommand::ResizeShape {
        slide_index,
        shape_id,
        cx: Emu(cx_emu),
        cy: Emu(cy_emu),
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_edit_fill_rgb(handle: u32, shape_id: u32, rgb_hex24: u32) -> u32 {
    let color = RgbColor {
        r: ((rgb_hex24 >> 16) & 0xFF) as u8,
        g: ((rgb_hex24 >> 8) & 0xFF) as u8,
        b: (rgb_hex24 & 0xFF) as u8,
    };
    apply_single_cmd(handle, |slide_index| EditCommand::SetShapeSolidFill {
        slide_index,
        shape_id,
        color,
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_edit_text_staged(handle: u32, shape_id: u32) -> u32 {
    let text_opt = STAGING_BUFFER.with(|cell| {
        let raw = cell.borrow();
        std::str::from_utf8(&raw).ok().map(|s| s.to_string())
    });
    let text = match text_opt {
        Some(t) => t,
        None => return u32::MAX,
    };
    apply_single_cmd(handle, |slide_index| EditCommand::SetShapeText {
        slide_index,
        shape_id,
        text,
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_edit_chart_value(
    handle: u32,
    chart_shape_id: u32,
    series_index: u32,
    point_index: u32,
    new_value: f64,
) -> u32 {
    apply_single_cmd(handle, |slide_index| {
        ChartValuePatchBuilder::on_slide(
            slide_index,
            chart_shape_id,
            series_index as usize,
            point_index as usize,
            new_value,
        )
        .into_command()
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_edit_undo(handle: u32) -> u32 {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        let undone = match slot.editor.as_mut() {
            Some(ed) => ed
                .undo_incremental(&mut slot.session)
                .ok()
                .flatten()
                .is_some(),
            None => slot.session.undo(),
        };
        if undone {
            refresh_dirty_flat(slot);
            1
        } else {
            0
        }
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_edit_redo(handle: u32) -> u32 {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        let redone = match slot.editor.as_mut() {
            Some(ed) => ed
                .redo_incremental(&mut slot.session)
                .ok()
                .flatten()
                .is_some(),
            None => slot.session.redo(),
        };
        if redone {
            refresh_dirty_flat(slot);
            1
        } else {
            0
        }
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_webgpu_compile(handle: u32) -> u32 {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        let ed = match slot.editor.as_mut() {
            Some(e) => e,
            None => return 0,
        };
        ed.build_webgpu_batch(&slot.session)
            .map(|b| b.draw_call_count() as u32)
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_webgpu_vertices_ptr(handle: u32) -> *const f32 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .and_then(|s| s.editor.as_ref())
            .and_then(|e| e.cached_webgpu_batch())
            .map(|b| b.vertices_f32.as_ptr())
            .unwrap_or(std::ptr::null())
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_webgpu_vertices_len(handle: u32) -> usize {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .and_then(|s| s.editor.as_ref())
            .and_then(|e| e.cached_webgpu_batch())
            .map(|b| b.vertices_f32.len())
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_webgpu_indices_ptr(handle: u32) -> *const u32 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .and_then(|s| s.editor.as_ref())
            .and_then(|e| e.cached_webgpu_batch())
            .map(|b| b.indices_u32.as_ptr())
            .unwrap_or(std::ptr::null())
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_webgpu_indices_len(handle: u32) -> usize {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .and_then(|s| s.editor.as_ref())
            .and_then(|e| e.cached_webgpu_batch())
            .map(|b| b.indices_u32.len())
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_webgpu_draws_ptr(handle: u32) -> *const u32 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .and_then(|s| s.editor.as_ref())
            .and_then(|e| e.cached_webgpu_batch())
            .map(|b| b.draw_cmds_u32.as_ptr())
            .unwrap_or(std::ptr::null())
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_webgpu_draws_len(handle: u32) -> usize {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .and_then(|s| s.editor.as_ref())
            .and_then(|e| e.cached_webgpu_batch())
            .map(|b| b.draw_cmds_u32.len())
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_webgpu_wgsl_ptr() -> *const u8 {
    WGSL_SLIDE_SHADER.as_ptr()
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_webgpu_wgsl_len() -> usize {
    WGSL_SLIDE_SHADER.len()
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_export_pptx(handle: u32) -> usize {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        match slot.session.export_pptx() {
            Ok(bytes) => {
                let len = bytes.len();
                slot.export_buf = bytes;
                len
            }
            Err(_) => 0,
        }
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_export_svg(handle: u32, slide_index: u32) -> usize {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        match slot.session.render_slide_svg(slide_index as usize) {
            Ok(svg) => {
                let bytes = svg.into_bytes();
                let len = bytes.len();
                slot.export_buf = bytes;
                len
            }
            Err(_) => 0,
        }
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_export_ptr(handle: u32) -> *const u8 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .map(|s| s.export_buf.as_ptr())
            .unwrap_or(std::ptr::null())
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_session_new_blank(width_emu: i64, height_emu: i64) -> u32 {
    let session = match PresentationSession::new_blank(Emu(width_emu), Emu(height_emu)) {
        Ok(s) => s,
        Err(_) => return 0,
    };
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let h = reg.next_handle;
        reg.next_handle = reg.next_handle.wrapping_add(1).max(1);
        reg.slots.insert(
            h,
            WasmSessionSlot {
                session,
                editor: None,
                dirty_rects_flat: Vec::new(),
                export_buf: Vec::new(),
                preview_rgba: Vec::new(),
                preview_w: 0,
                preview_h: 0,
            },
        );
        h
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_slide_add(handle: u32, layout_index: u32) -> u32 {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return u32::MAX,
        };
        match slot.session.add_slide(layout_index as usize) {
            Ok(idx) => idx as u32,
            Err(_) => u32::MAX,
        }
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_slide_delete(handle: u32, slide_index: u32) -> u32 {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        if slot.session.delete_slide(slide_index as usize).is_ok() {
            1
        } else {
            0
        }
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_anim_step_count(handle: u32, slide_index: u32) -> u32 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .and_then(|s| s.session.animation_step_count(slide_index as usize).ok())
            .map(|n| n as u32)
            .unwrap_or(0)
    })
}

fn store_surface_rgba(slot: &mut WasmSessionSlot, surf: &pptx5_engine::RasterSurface) -> usize {
    slot.preview_w = surf.width;
    slot.preview_h = surf.height;
    slot.preview_rgba.clear();
    slot.preview_rgba.reserve(surf.pixels.len() * 4);
    for px in &surf.pixels {
        slot.preview_rgba.extend_from_slice(&px.to_rgba_bytes());
    }
    slot.preview_rgba.len()
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_anim_seek_rgba(
    handle: u32,
    slide_index: u32,
    click_step: u32,
    elapsed_ms: u32,
    dpi: f64,
) -> usize {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        match slot.session.seek_animation_raster(
            slide_index as usize,
            click_step as usize,
            elapsed_ms,
            dpi.max(12.0),
        ) {
            Ok(surf) => store_surface_rgba(slot, &surf),
            Err(_) => 0,
        }
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_transition_preview_rgba(
    handle: u32,
    from_slide: u32,
    to_slide: u32,
    progress: f64,
    dpi: f64,
) -> usize {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        match slot.session.preview_transition_raster(
            from_slide as usize,
            to_slide as usize,
            progress,
            dpi.max(12.0),
        ) {
            Ok(surf) => store_surface_rgba(slot, &surf),
            Err(_) => 0,
        }
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_preview_rgba_ptr(handle: u32) -> *const u8 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .map(|s| s.preview_rgba.as_ptr())
            .unwrap_or(std::ptr::null())
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_preview_rgba_len(handle: u32) -> usize {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .map(|s| s.preview_rgba.len())
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_preview_width(handle: u32) -> u32 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .map(|s| s.preview_w)
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_preview_height(handle: u32) -> u32 {
    REGISTRY.with(|rc| {
        rc.borrow()
            .slots
            .get(&handle)
            .map(|s| s.preview_h)
            .unwrap_or(0)
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_export_html_player(handle: u32) -> usize {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        match slot.session.export_standalone_html_player() {
            Ok(html) => {
                let bytes = html.into_bytes();
                let len = bytes.len();
                slot.export_buf = bytes;
                len
            }
            Err(_) => 0,
        }
    })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_export_odp(handle: u32) -> usize {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        match slot.session.export_odp_bytes() {
            Ok(bytes) => {
                let len = bytes.len();
                slot.export_buf = bytes;
                len
            }
            Err(_) => 0,
        }
    })
}
