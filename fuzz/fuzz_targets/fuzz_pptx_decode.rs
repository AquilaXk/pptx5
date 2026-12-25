#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use pptx5_engine::{
    audit_presentation_accessibility, export_presentation_markdown_outline, inspect_presentation,
    validate_presentation, ArchiveLimits, PresentationSession, SlideBm25Index,
};

fuzz_target!(|data: &[u8]| {
    let limits = ArchiveLimits {
        max_entries: 128,
        max_single_entry_bytes: 2 * 1024 * 1024,
        max_total_uncompressed_bytes: 8 * 1024 * 1024,
    };
    if let Ok(session) = PresentationSession::open(data, limits) {
        let _ = inspect_presentation(&session);
        let _ = validate_presentation(&session);
        let _ = audit_presentation_accessibility(&session);
        let _ = export_presentation_markdown_outline(&session);
        let _ = SlideBm25Index::build(&session);
    }
});
