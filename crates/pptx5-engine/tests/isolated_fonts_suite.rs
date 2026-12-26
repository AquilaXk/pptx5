//! Tests for host-isolated font injection (`FontRegistry::new_isolated`, `OpenOptions::with_isolated_fonts`,
//! and `PresentationSession::set_isolated_fonts`) ensuring zero filesystem probing across
//! layout, rasterization, and PDF export.

use pptx5_engine::{
    extract_pdf_searchable_text, FontRegistry, OpenOptions, PresentationBuilder,
    PresentationSession, SharedFontDb,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

struct CountingFontDb {
    bytes: Arc<[u8]>,
    queries: AtomicUsize,
}

impl CountingFontDb {
    fn from_bundled_carlito() -> Arc<Self> {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/fonts/Carlito-Regular.ttf");
        let raw = std::fs::read(&path).expect("bundled Carlito-Regular.ttf");
        Arc::new(Self {
            bytes: Arc::from(raw.into_boxed_slice()),
            queries: AtomicUsize::new(0),
        })
    }

    fn query_count(&self) -> usize {
        self.queries.load(Ordering::SeqCst)
    }
}

impl SharedFontDb for CountingFontDb {
    fn query_font(&self, _family: &str, _bold: bool, _italic: bool) -> Option<(Arc<[u8]>, usize)> {
        self.queries.fetch_add(1, Ordering::SeqCst);
        Some((Arc::clone(&self.bytes), 0))
    }
}

#[test]
fn isolated_font_registry_never_probes_filesystem() {
    let mut reg = FontRegistry::new_isolated();
    assert!(reg.is_isolated());
    assert_eq!(reg.active_font_count(), 0);

    let m = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert_eq!(m.font_id, None, "must not load OS or bundled fonts on disk");
    assert_eq!(reg.active_font_count(), 0);

    let db = CountingFontDb::from_bundled_carlito();
    reg.set_shared_font_db(Arc::clone(&db) as Arc<dyn SharedFontDb>);
    let m2 = reg.resolve_char('A', "Calibri", None, None, false, false);
    let fid = m2.font_id.expect("host SharedFontDb must satisfy query");
    assert!(db.query_count() >= 1);
    assert!(reg.font_by_id(fid).is_some());
    assert!(reg.font_by_id(fid).expect("sfnt").is_truetype());
}

#[test]
fn isolated_session_uses_host_fonts_for_layout_raster_and_pdf() {
    let deck = PresentationBuilder::new_widescreen()
        .expect("widescreen")
        .slide(|s| {
            s.title("Isolated Font Title")?;
            Ok(())
        })
        .expect("slide")
        .to_pptx_bytes()
        .expect("pptx");

    // 1. Isolated without SharedFontDb: resolves via fallback strokes only, zero disk fonts.
    let no_db = PresentationSession::open_with_options(
        &deck,
        &OpenOptions::default().with_isolated_fonts(true),
    )
    .expect("open isolated without db");
    assert!(no_db.is_isolated_fonts());
    let png_fallback = no_db.render_slide_png(0, 72.0).expect("raster fallback");
    assert!(png_fallback.starts_with(b"\x89PNG"));
    let pdf_fallback = no_db.export_vector_pdf().expect("pdf fallback");
    assert!(extract_pdf_searchable_text(&pdf_fallback).contains("Isolated Font Title"));

    // 2. Isolated WITH host SharedFontDb: renders real SFNT outlines from host bytes.
    let db = CountingFontDb::from_bundled_carlito();
    let with_db = PresentationSession::open_with_options(
        &deck,
        &OpenOptions::default()
            .with_isolated_fonts(true)
            .with_shared_font_db(Arc::clone(&db) as Arc<dyn SharedFontDb>),
    )
    .expect("open isolated with db");
    assert!(with_db.is_isolated_fonts());
    let png_host = with_db.render_slide_png(0, 72.0).expect("raster host");
    assert!(png_host.starts_with(b"\x89PNG"));
    assert!(db.query_count() >= 1, "host SharedFontDb must be queried");
    assert_ne!(
        png_fallback, png_host,
        "SFNT outlines from host font bytes must differ from stick fallback strokes"
    );

    let pdf_host = with_db.export_vector_pdf().expect("pdf host");
    assert!(pdf_host.starts_with(b"%PDF-1.7"));
    assert!(extract_pdf_searchable_text(&pdf_host).contains("Isolated Font Title"));
}

#[test]
fn toggling_isolated_mode_evicts_filesystem_fonts_but_keeps_registered_bytes() {
    let mut reg = FontRegistry::new();
    let db = CountingFontDb::from_bundled_carlito();
    let reg_id = reg
        .register_font_arc("HostOnlyFont", 0, false, false, Arc::clone(&db.bytes))
        .expect("register in-memory font");

    reg.set_isolated_fonts(true);
    assert!(reg.is_isolated());
    assert!(reg.font_by_id(reg_id).is_some());
    assert_eq!(reg.active_font_count(), 1);

    let resolved = reg.resolve_char('H', "HostOnlyFont", None, None, false, false);
    assert_eq!(resolved.font_id, Some(reg_id));
}
