use crate::{refresh_dirty_flat, REGISTRY, STAGING_BUFFER};
use pptx5::engine::{
    CategoryChartData, CategorySeriesAuthor, ChartAuthorLayoutOpts, Emu, HtmlTableImportOpts,
    IncrementalSlideEditor, PresetId, RgbColor, TextSearchOptions, XlChartType, ZOrderMoveKind,
};

fn remount_if_active(slot: &mut crate::WasmSessionSlot) {
    if let Some((idx, dpi)) = slot.editor.as_ref().map(|e| (e.slide_index(), e.dpi())) {
        if idx < slot.session.slide_count() {
            if let Ok(rebuilt) = IncrementalSlideEditor::new(&slot.session, idx, dpi) {
                slot.editor = Some(rebuilt);
                refresh_dirty_flat(slot);
            }
        }
    }
}

fn split_nul_strings(raw: &[u8]) -> Vec<String> {
    raw.split(|&b| b == 0)
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .collect()
}

fn json_escape_wasm(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 4);
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(ch),
        }
    }
    out
}

/// Adds a preset shape from staged `preset\0text` payload at `(x_emu, y_emu, cx_emu, cy_emu)`.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_add_preset_shape_staged(
    handle: u32,
    slide_index: u32,
    x_emu: i64,
    y_emu: i64,
    cx_emu: i64,
    cy_emu: i64,
    has_fill: u32,
    rgb_hex24: u32,
) -> u32 {
    let (preset_str, opt_text) = STAGING_BUFFER.with(|cell| {
        let parts = split_nul_strings(&cell.borrow());
        let p = parts.first().cloned().unwrap_or_else(|| "rect".to_string());
        let t = parts.get(1).cloned().filter(|s| !s.is_empty());
        (p, t)
    });
    let preset = PresetId::from_name_or_rect(&preset_str);
    let fill = if has_fill != 0 {
        Some(RgbColor {
            r: ((rgb_hex24 >> 16) & 0xFF) as u8,
            g: ((rgb_hex24 >> 8) & 0xFF) as u8,
            b: (rgb_hex24 & 0xFF) as u8,
        })
    } else {
        None
    };

    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        let res = slot.session.add_preset_shape(
            slide_index as usize,
            preset,
            Emu(x_emu),
            Emu(y_emu),
            Emu(cx_emu),
            Emu(cy_emu),
            fill,
            opt_text.as_deref(),
        );
        match res {
            Ok(sid) => {
                remount_if_active(slot);
                sid
            }
            Err(_) => 0,
        }
    })
}

/// Embeds a picture from staged `ext\0<image-bytes>` onto `slide_index`, returning its shape ID.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_add_picture_staged(
    handle: u32,
    slide_index: u32,
    x_emu: i64,
    y_emu: i64,
    cx_emu: i64,
    cy_emu: i64,
) -> u32 {
    let payload = STAGING_BUFFER.with(|cell| {
        let raw = cell.borrow();
        let sep = raw.iter().position(|&b| b == 0)?;
        let ext = std::str::from_utf8(&raw[..sep]).ok()?.to_string();
        let img = raw[sep + 1..].to_vec();
        Some((ext, img))
    });
    let (ext, img_bytes) = match payload {
        Some(p) => p,
        None => return 0,
    };
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        match slot.session.add_picture(
            slide_index as usize,
            &img_bytes,
            &ext,
            Emu(x_emu),
            Emu(y_emu),
            Emu(cx_emu),
            Emu(cy_emu),
        ) {
            Ok(sid) => {
                remount_if_active(slot);
                sid
            }
            Err(_) => 0,
        }
    })
}

/// Deletes `shape_id` from `slide_index`, returning `1` on success or `0` on failure.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_delete_shape(handle: u32, slide_index: u32, shape_id: u32) -> u32 {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        if slot
            .session
            .delete_shape(slide_index as usize, shape_id)
            .is_ok()
        {
            remount_if_active(slot);
            1
        } else {
            0
        }
    })
}

/// Reorders `shape_id` in z-order (`0=forward, 1=backward, 2=front, 3=back`).
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_reorder_shape_z(
    handle: u32,
    slide_index: u32,
    shape_id: u32,
    mode_code: u32,
) -> u32 {
    let mode = match mode_code {
        0 => ZOrderMoveKind::BringForward,
        1 => ZOrderMoveKind::SendBackward,
        2 => ZOrderMoveKind::BringToFront,
        _ => ZOrderMoveKind::SendToBack,
    };
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        if slot
            .session
            .reorder_shape_z_order(slide_index as usize, shape_id, mode)
            .is_ok()
        {
            remount_if_active(slot);
            1
        } else {
            0
        }
    })
}

/// Writes little-endian `[x, y, cx, cy]` EMU `i64` bounds of `shape_id` into `export_buf`.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_shape_bounds_emu(handle: u32, slide_index: u32, shape_id: u32) -> usize {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        let resolved = match slot.session.resolve_slide(slide_index as usize) {
            Ok(r) => r,
            Err(_) => return 0,
        };
        let node = match resolved.nodes.iter().find(|n| n.id == shape_id) {
            Some(n) => n,
            None => return 0,
        };
        slot.export_buf.clear();
        slot.export_buf.reserve(32);
        slot.export_buf
            .extend_from_slice(&node.local_xfrm.x.0.to_le_bytes());
        slot.export_buf
            .extend_from_slice(&node.local_xfrm.y.0.to_le_bytes());
        slot.export_buf
            .extend_from_slice(&node.local_xfrm.cx.0.to_le_bytes());
        slot.export_buf
            .extend_from_slice(&node.local_xfrm.cy.0.to_le_bytes());
        slot.export_buf.len()
    })
}

/// Duplicates `source_index` slide and returns the newly inserted slide index (`u32::MAX` on error).
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_slide_duplicate(handle: u32, source_index: u32) -> u32 {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return u32::MAX,
        };
        match slot.session.duplicate_slide(source_index as usize) {
            Ok(idx) => idx as u32,
            Err(_) => u32::MAX,
        }
    })
}

/// Replaces speaker notes text on `slide_index` using UTF-8 text from the staging buffer.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_set_notes_staged(handle: u32, slide_index: u32) -> u32 {
    let notes = STAGING_BUFFER.with(|cell| String::from_utf8_lossy(&cell.borrow()).into_owned());
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        if slot
            .session
            .set_notes_slide_text(slide_index as usize, &notes)
            .is_ok()
        {
            1
        } else {
            0
        }
    })
}

/// Exports speaker notes UTF-8 text for `slide_index` into `export_buf`, returning byte length.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_get_notes(handle: u32, slide_index: u32) -> usize {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        let txt = slot
            .session
            .notes_slide_text(slide_index as usize)
            .unwrap_or_default();
        slot.export_buf = txt.into_bytes();
        slot.export_buf.len()
    })
}

/// Imports a staged HTML `<table>` snippet across one or more slides, returning created slide count.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_import_html_table_staged(
    handle: u32,
    layout_number: u32,
    x_emu: i64,
    y_emu: i64,
    width_emu: i64,
    max_height_emu: i64,
) -> u32 {
    let html = STAGING_BUFFER.with(|cell| String::from_utf8_lossy(&cell.borrow()).into_owned());
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        let opts = HtmlTableImportOpts {
            layout_number: (layout_number as usize).max(1),
            x: Emu(x_emu),
            y: Emu(y_emu),
            width: Emu(width_emu.max(365_760)),
            max_height_per_slide: Emu(max_height_emu.max(914_400)),
            ..Default::default()
        };
        match slot.session.import_html_table_to_slides(&html, &opts) {
            Ok(created) => {
                remount_if_active(slot);
                created.len() as u32
            }
            Err(_) => 0,
        }
    })
}

/// Authors a ChartML chart of `xl_chart_code` from staged TSV data onto `slide_index`.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_add_chart_73_staged(
    handle: u32,
    slide_index: u32,
    xl_chart_code: i32,
    x_emu: i64,
    y_emu: i64,
    cx_emu: i64,
    cy_emu: i64,
) -> u32 {
    let raw_spec = STAGING_BUFFER.with(|cell| String::from_utf8_lossy(&cell.borrow()).into_owned());
    let chart_type =
        XlChartType::from_xl_code(xl_chart_code).unwrap_or(XlChartType::ColumnClustered);
    let mut lines = raw_spec.lines();
    let title_line = lines.next().unwrap_or("").trim();
    let cats_line = lines.next().unwrap_or("");
    let categories: Vec<String> = cats_line
        .split('\t')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();
    let mut data = CategoryChartData::new(categories);
    for sline in lines {
        if sline.trim().is_empty() {
            continue;
        }
        let mut cols = sline.split('\t');
        let sname = cols.next().unwrap_or("Series").to_string();
        let vals: Vec<f64> = cols.filter_map(|v| v.trim().parse::<f64>().ok()).collect();
        data = data.add_series(CategorySeriesAuthor::new(sname, vals));
    }
    let mut opts = ChartAuthorLayoutOpts::default();
    if !title_line.is_empty() {
        opts.title = Some(title_line.to_string());
    }

    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        match slot.session.add_chart_73(
            slide_index as usize,
            chart_type,
            &data,
            &opts,
            Emu(x_emu),
            Emu(y_emu),
            Emu(cx_emu),
            Emu(cy_emu),
        ) {
            Ok(sid) => {
                remount_if_active(slot);
                sid
            }
            Err(_) => 0,
        }
    })
}

/// Searches all slides (and optionally notes) for the staged query string, emitting JSON hits into `export_buf`.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_search_text_staged(
    handle: u32,
    case_sensitive: u32,
    whole_word: u32,
    include_notes: u32,
) -> usize {
    let query = STAGING_BUFFER.with(|cell| String::from_utf8_lossy(&cell.borrow()).into_owned());
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        let opts = TextSearchOptions {
            case_sensitive: case_sensitive != 0,
            whole_word: whole_word != 0,
            include_notes: include_notes != 0,
            max_results: 250,
        };
        let hits = match slot.session.search_presentation_text(&query, opts) {
            Ok(h) => h,
            Err(_) => return 0,
        };
        let mut json = String::from("[");
        for (i, h) in hits.iter().enumerate() {
            if i > 0 {
                json.push(',');
            }
            json.push_str(&format!(
                "{{\"slide\":{},\"shapeId\":{},\"matched\":\"{}\",\"box\":[{},{},{},{}]}}",
                h.slide_index,
                h.shape_id,
                json_escape_wasm(&h.matched_text),
                h.highlight_aabb.min_x,
                h.highlight_aabb.min_y,
                h.highlight_aabb.max_x,
                h.highlight_aabb.max_y,
            ));
        }
        json.push(']');
        slot.export_buf = json.into_bytes();
        slot.export_buf.len()
    })
}
