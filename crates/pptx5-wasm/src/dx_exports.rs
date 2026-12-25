//! Extended Zero-Copy WASM Exports for DX Inspection, Cost-Based Query Explain,
//! WCAG 2.1 Accessibility Audit, Okapi BM25 Full-Text Search, and Markdown Outline Export.

use crate::{REGISTRY, STAGING_BUFFER};
use pptx5_engine::{
    audit_presentation_accessibility, build_presentation_storyboard, explain_slide_cost_plan,
    export_presentation_markdown_outline, inspect_presentation, validate_presentation,
    OptimizationProfile, Projection, SlideBm25Index,
};

/// Writes a UTF-8 string into the session's `export_buf` and returns its byte length.
fn write_export_str(handle: u32, text: String) -> u32 {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        slot.export_buf = text.into_bytes();
        slot.export_buf.len() as u32
    })
}

/// Exports a JSON inspection report for `handle` into `export_buf` and returns byte length.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_wasm_inspect_json(handle: u32) -> u32 {
    let res = REGISTRY.with(|rc| {
        let reg = rc.borrow();
        let slot = reg.slots.get(&handle)?;
        let rep = inspect_presentation(&slot.session).ok()?;
        Some(format!(
            "{{\"slides\":{},\"width_emu\":{},\"height_emu\":{},\"width_96\":{},\"height_96\":{},\"shapes\":{},\"tables\":{},\"charts\":{},\"pictures\":{}}}",
            rep.slide_count,
            rep.width_emu,
            rep.height_emu,
            rep.width_px_96dpi,
            rep.height_px_96dpi,
            rep.total_shapes,
            rep.total_tables,
            rep.total_charts,
            rep.total_pictures
        ))
    });
    match res {
        Some(json) => write_export_str(handle, json),
        None => 0,
    }
}

/// Runs structural validation on `handle`; returns `1` if valid, `0` if invalid or bad handle.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_wasm_validate(handle: u32) -> u32 {
    REGISTRY.with(|rc| {
        let reg = rc.borrow();
        let slot = match reg.slots.get(&handle) {
            Some(s) => s,
            None => return 0,
        };
        match validate_presentation(&slot.session) {
            Ok(rep) if rep.valid => 1,
            _ => 0,
        }
    })
}

/// Explains the cost-based query plan for `slide_idx` under `profile_code`
/// (`0=Balanced, 1=LowLatency, 2=LowMemory, 3=InteractiveTile`) into `export_buf`.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_wasm_explain_cost_plan(
    handle: u32,
    slide_idx: u32,
    profile_code: u32,
) -> u32 {
    let profile = match profile_code {
        1 => OptimizationProfile::LowLatency,
        2 => OptimizationProfile::LowMemory,
        3 => OptimizationProfile::InteractiveTile,
        _ => OptimizationProfile::Balanced,
    };
    let text = REGISTRY.with(|rc| {
        let reg = rc.borrow();
        let slot = reg.slots.get(&handle)?;
        let plan = explain_slide_cost_plan(
            &slot.session,
            slide_idx as usize,
            profile,
            None,
            Projection::FULL_RENDER,
        )
        .ok()?;
        Some(plan.format_detailed())
    });
    match text {
        Some(t) => write_export_str(handle, t),
        None => 0,
    }
}

/// Exports the presentation's structured Markdown outline into `export_buf`.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_wasm_export_markdown(handle: u32) -> u32 {
    let text = REGISTRY.with(|rc| {
        let reg = rc.borrow();
        let slot = reg.slots.get(&handle)?;
        export_presentation_markdown_outline(&slot.session).ok()
    });
    match text {
        Some(t) => write_export_str(handle, t),
        None => 0,
    }
}

/// Exports the presentation storyboard & speaking duration JSON into `export_buf`.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_wasm_export_storyboard_json(handle: u32, wpm: u32) -> u32 {
    let text = REGISTRY.with(|rc| {
        let reg = rc.borrow();
        let slot = reg.slots.get(&handle)?;
        let sb = build_presentation_storyboard(&slot.session, wpm.max(60) as f64).ok()?;
        Some(sb.to_json())
    });
    match text {
        Some(t) => write_export_str(handle, t),
        None => 0,
    }
}

/// Runs WCAG 2.1 accessibility audit and returns packed `(errors << 16) | warnings` (`u32::MAX` on error).
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_wasm_audit_accessibility(handle: u32) -> u32 {
    REGISTRY.with(|rc| {
        let reg = rc.borrow();
        let slot = match reg.slots.get(&handle) {
            Some(s) => s,
            None => return u32::MAX,
        };
        match audit_presentation_accessibility(&slot.session) {
            Ok(rep) => {
                let errs = (rep.errors.min(0xFFFF)) as u32;
                let warns = (rep.warnings.min(0xFFFF)) as u32;
                (errs << 16) | warns
            }
            Err(_) => u32::MAX,
        }
    })
}

/// Runs an Okapi BM25 ranked search using the UTF-8 query staged in `STAGING_BUFFER`,
/// writing the top-K matching slide indices & scores as JSON into `export_buf`.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_wasm_bm25_search_staged(handle: u32, top_k: u32) -> u32 {
    let query_str = STAGING_BUFFER.with(|sb| String::from_utf8_lossy(&sb.borrow()).into_owned());
    let json = REGISTRY.with(|rc| {
        let reg = rc.borrow();
        let slot = reg.slots.get(&handle)?;
        let idx = SlideBm25Index::build(&slot.session).ok()?;
        let hits = idx.search(&query_str, top_k.max(1) as usize);
        let mut s = String::from("[");
        for (i, h) in hits.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"slide\":{},\"score\":{:.4},\"matched_terms\":{}}}",
                h.slide_index, h.score, h.matched_terms
            ));
        }
        s.push(']');
        Some(s)
    });
    match json {
        Some(j) => write_export_str(handle, j),
        None => 0,
    }
}

/// Exports the presentation as a multi-page vector PDF 1.4 document into `export_buf`,
/// returning the byte length (`0` on error).
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_export_pdf(handle: u32) -> u32 {
    REGISTRY.with(|rc| {
        let mut reg = rc.borrow_mut();
        let slot = match reg.slots.get_mut(&handle) {
            Some(s) => s,
            None => return 0,
        };
        match slot.session.export_vector_pdf() {
            Ok(bytes) => {
                slot.export_buf = bytes;
                slot.export_buf.len() as u32
            }
            Err(_) => 0,
        }
    })
}

/// Validates staged `.pptx` bytes Fail-Closed without allocating a persistent session handle.
/// Returns `1` if the archive opens and passes structural validation, `0` otherwise.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn pptx5_verify_bytes_staged() -> u32 {
    STAGING_BUFFER.with(|sb| {
        let raw = sb.borrow();
        let session = match pptx5_engine::PresentationSession::open(
            &raw,
            pptx5_opc::ArchiveLimits::default(),
        ) {
            Ok(s) => s,
            Err(_) => return 0,
        };
        match validate_presentation(&session) {
            Ok(rep) if rep.valid => 1,
            _ => 0,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        pptx5_editor_mount_slide, pptx5_export_pptx, pptx5_fb_height, pptx5_fb_width,
        pptx5_session_close, pptx5_session_open_staged, pptx5_slide_count,
    };
    use pptx5_engine::PresentationBuilder;

    #[test]
    fn wasm_dx_exports_inspect_validate_explain_markdown_storyboard_a11y_and_bm25() {
        let bytes = PresentationBuilder::new_widescreen()
            .expect("widescreen builder")
            .slide(|s| {
                s.title("WASM Runtime Verification Slide")?;
                Ok(())
            })
            .expect("slide build")
            .to_pptx_bytes()
            .expect("export bytes");

        STAGING_BUFFER.with(|sb| {
            let mut buf = sb.borrow_mut();
            buf.clear();
            buf.extend_from_slice(&bytes);
        });
        let handle = pptx5_session_open_staged();
        assert!(handle > 0);
        assert_eq!(pptx5_slide_count(handle), 1);
        assert_eq!(pptx5_wasm_validate(handle), 1);

        assert_eq!(pptx5_editor_mount_slide(handle, 0, 96.0), 1);
        assert_eq!(pptx5_fb_width(handle), 1280);
        assert_eq!(pptx5_fb_height(handle), 720);

        let inspect_len = pptx5_wasm_inspect_json(handle);
        assert!(inspect_len > 20);

        let explain_len = pptx5_wasm_explain_cost_plan(handle, 0, 3);
        assert!(explain_len > 10);

        let md_len = pptx5_wasm_export_markdown(handle);
        assert!(md_len > 10);

        let sb_len = pptx5_wasm_export_storyboard_json(handle, 130);
        assert!(sb_len > 10);

        let a11y = pptx5_wasm_audit_accessibility(handle);
        assert_ne!(a11y, u32::MAX);

        STAGING_BUFFER.with(|sb| {
            let mut buf = sb.borrow_mut();
            buf.clear();
            buf.extend_from_slice(b"Verification");
        });
        let bm25_len = pptx5_wasm_bm25_search_staged(handle, 5);
        assert!(bm25_len > 5);

        assert!(pptx5_export_pptx(handle) > 512);
        assert_eq!(pptx5_session_close(handle), 1);
        assert_eq!(pptx5_wasm_validate(handle), 0);
    }
}
