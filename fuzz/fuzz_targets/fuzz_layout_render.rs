#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use pptx5_engine::{ArchiveLimits, PresentationSession};

fuzz_target!(|data: &[u8]| {
    let limits = ArchiveLimits {
        max_entries: 128,
        max_single_entry_bytes: 2 * 1024 * 1024,
        max_total_uncompressed_bytes: 8 * 1024 * 1024,
    };
    if let Ok(session) = PresentationSession::open(data, limits) {
        let count = session.slide_count().min(2);
        for slide_idx in 0..count {
            let _ = session.resolve_slide(slide_idx);
            let _ = session.query(slide_idx).full_render().run();
            let _ = session.render_slide_raster(slide_idx, 24.0);
            let _ = session.render_slide_svg(slide_idx);
        }
        if count > 0 {
            let _ = session.export_vector_pdf();
        }
    }
});
