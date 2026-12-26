#![forbid(unsafe_code)]
//! # `pptx5` — Pure-Rust ECMA-376 PresentationML (`.pptx`) Engine Facade
//!
//! Top-level public facade crate uniting the layered `pptx5` workspace:
//!
//! - [`opc`]: Fail-closed ZIP / Open Packaging Conventions reader & writer (`pptx5-opc`).
//! - [`xml`]: Zero-dependency SWAR-accelerated streaming XML parser & serializer (`pptx5-xml`).
//! - [`geom`]: All 187 OOXML preset geometries, 41 WordArt text warps, and 3D transforms (`pptx5-geom`).
//! - [`model`]: DrawingML / PresentationML / ChartML / Table / SmartArt / Color domain types (`pptx5-model`).
//! - [`layout`]: Typography, UAX #9 BiDi, JIS X 4051 Kinsoku, OpenType variable fonts, SmartArt (`pptx5-layout`).
//! - [`query`]: Trade-off-aware cost-based query optimizer, spatial indices, and chart/table compilers (`pptx5-query`).
//! - [`raster`]: 4x4 MSAA software rasterizer, dirty-tile bitboard, DrawingML effects, WebGPU batching (`pptx5-raster`).
//! - [`engine`]: Stateful `PresentationSession`, fluent authoring builders, PDF/HTML/ODP/SVG exporters, and DX tools (`pptx5-engine`).
//!
//! ## Cargo features
//!
//! `opc`, `xml`, `geom`, and `model` are always available. The heavier layers are optional and
//! all enabled by default (`default = ["engine"]`):
//!
//! | Feature  | Enables                                  | Implies             |
//! |----------|------------------------------------------|---------------------|
//! | `layout` | `pptx5::layout`                          | —                   |
//! | `query`  | `pptx5::query`                           | `layout`            |
//! | `raster` | `pptx5::raster` and the PNG helpers      | `layout`            |
//! | `engine` | `pptx5::engine` and the session facade   | `query`, `raster`   |
//!
//! A host that only needs the fail-closed package and XML layers can depend on
//! `pptx5 = { version = "0.9", default-features = false }`.
//! The examples below use the default feature set.
//!
//! ## Examples
//!
//! ### 1. Build and Reopen a Presentation
//!
//! ```
//! # #[cfg(feature = "engine")] {
//! use pptx5::{ArchiveLimits, PresentationBuilder, PresentationSession};
//!
//! let bytes = PresentationBuilder::new_widescreen()
//!     .expect("widescreen deck")
//!     .slide(|s| {
//!         s.title("Hello pptx5")?;
//!         Ok(())
//!     })
//!     .expect("slide")
//!     .to_pptx_bytes()
//!     .expect("pptx bytes");
//! let session = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
//! assert_eq!(session.slide_count(), 1);
//! # }
//! ```
//!
//! ### 2. Generate the Rich Multi-Slide Sample, Validate, and Export Deterministic PDF
//!
//! ```
//! # #[cfg(feature = "engine")] {
//! use pptx5::{build_sample_presentation, inspect_presentation, validate_presentation};
//!
//! let session = build_sample_presentation().expect("sample deck");
//! let report = inspect_presentation(&session).expect("inspect");
//! assert_eq!(report.slide_count, 3);
//! assert!(report.total_tables >= 1);
//! assert!(report.total_charts >= 1);
//! assert!(validate_presentation(&session).expect("validate").valid);
//!
//! let pdf_a = session.export_vector_pdf().expect("pdf a");
//! let pdf_b = session.export_vector_pdf().expect("pdf b");
//! assert_eq!(pdf_a, pdf_b);
//! assert!(pdf_a.starts_with(b"%PDF-1."));
//! # }
//! ```
//!
//! ### 3. Cost-Based Query Plan & BM25 Full-Text Search
//!
//! ```
//! # #[cfg(feature = "engine")] {
//! use pptx5::{
//!     build_sample_presentation, explain_slide_cost_plan, OptimizationProfile, Projection,
//!     SlideBm25Index,
//! };
//!
//! let session = build_sample_presentation().expect("sample deck");
//! let plan = explain_slide_cost_plan(
//!     &session,
//!     0,
//!     OptimizationProfile::Balanced,
//!     None,
//!     Projection::FULL_RENDER,
//! )
//! .expect("cost plan");
//! assert!(!plan.format_detailed().is_empty());
//!
//! let index = SlideBm25Index::build(&session).expect("bm25 index");
//! let hits = index.search("Quarterly Metrics", 3);
//! assert!(!hits.is_empty());
//! assert_eq!(hits[0].slide_index, 1);
//! # }
//! ```
//!
//! ### 4. Render PNG & Verify Exact 0-LSB Surface Parity
//!
//! ```
//! # #[cfg(feature = "engine")] {
//! use pptx5::{
//!     build_sample_presentation, compare_raster_surfaces, decode_png_rgba, RasterSurface,
//! };
//!
//! let session = build_sample_presentation().expect("sample deck");
//! let png_a = session.render_slide_png(0, 72.0).expect("render a");
//! let png_b = session.render_slide_png(0, 72.0).expect("render b");
//! let dec_a = decode_png_rgba(&png_a).expect("decode a");
//! let dec_b = decode_png_rgba(&png_b).expect("decode b");
//! let surf_a = RasterSurface {
//!     width: dec_a.width,
//!     height: dec_a.height,
//!     pixels: dec_a.pixels,
//!     scissor: pptx5::model::PixelScissor::full(dec_a.width, dec_a.height),
//! };
//! let surf_b = RasterSurface {
//!     width: dec_b.width,
//!     height: dec_b.height,
//!     pixels: dec_b.pixels,
//!     scissor: pptx5::model::PixelScissor::full(dec_b.width, dec_b.height),
//! };
//! let metrics = compare_raster_surfaces(&surf_a, &surf_b);
//! assert_eq!(metrics.exact_0lsb_pct, 100.0);
//! # }
//! ```

#[cfg(feature = "engine")]
pub use pptx5_engine as engine;
pub use pptx5_geom as geom;
#[cfg(feature = "layout")]
pub use pptx5_layout as layout;
pub use pptx5_model as model;
pub use pptx5_opc as opc;
#[cfg(feature = "query")]
pub use pptx5_query as query;
#[cfg(feature = "raster")]
pub use pptx5_raster as raster;
pub use pptx5_xml as xml;

#[cfg(feature = "engine")]
pub use pptx5_engine::{
    audit_presentation_accessibility, build_presentation_storyboard, build_sample_presentation,
    diff_presentations, explain_slide_cost_plan, export_presentation_markdown_outline,
    extract_pdf_searchable_text, inspect_presentation, is_legacy_ppt_bytes, is_odp_bytes,
    parse_theme_xml_package, read_thmx_bytes, validate_presentation, write_thmx_bytes,
    AccessibilityAuditReport, ChartBuilder, ChartKindSpec, ChartSeriesSpec, ChartValuePatchBuilder,
    EditCommand, Emu, EngineError, IncrementalSlideEditor, OpenOptions, OptimizationProfile,
    PdfColorMode, PdfFontEmbeddingMode, PdfHandoutCount, PdfLayoutMode, PdfVectorExportOptions,
    PresentationBuilder, PresentationSession, Projection, RenderConfig, ResolvedSlide, RgbColor,
    ShapePatchBuilder, SharedFontDb, SlideBm25Index, SlideBuilder, TableBuilder,
    TableCellPatchBuilder, ThemePackage,
};
pub use pptx5_opc::{
    audit_opc_package, ArchiveLimits, ExternalRelationshipPolicy, ExternalTargetKind, OpcError,
    OpcPackage, QuarantinedRelationship, ZipSecurityPolicy,
};
#[cfg(feature = "raster")]
pub use pptx5_raster::{
    compare_raster_surfaces, compute_canvas_dimensions, decode_png_rgba, encode_png_rgba,
    rasterize_compiled_scene, CanvasRoundingMode, RasterSurface, SurfaceParityMetrics,
};
pub use pptx5_xml::{prescan_xml_swar, XmlDocument, XmlElement, XmlError};

/// Returns the workspace crate version string.
#[must_use]
pub const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod core_layer_tests {
    use super::*;

    #[test]
    fn core_layers_work_without_optional_features() {
        let mut pkg = OpcPackage::new_empty();
        pkg.set_part("[Content_Types].xml", b"<Types/>".to_vec());
        let bytes = pkg.to_bytes().expect("zip bytes");
        let reopened = OpcPackage::from_bytes(&bytes, ArchiveLimits::default()).expect("reopen");
        let xml = reopened
            .get_part_str("[Content_Types].xml")
            .expect("content types");
        let doc: XmlDocument = pptx5_xml::parse_xml(&*xml).expect("parse");
        assert_eq!(doc.root.name, "Types");
    }
}

#[cfg(all(test, feature = "engine"))]
mod tests {
    use super::*;

    #[test]
    fn facade_roundtrip_smoke() {
        assert!(!version().is_empty());
        let bytes = PresentationBuilder::new_widescreen()
            .expect("widescreen")
            .slide(|s| {
                s.title("Facade Test Slide")?;
                Ok(())
            })
            .expect("slide")
            .to_pptx_bytes()
            .expect("bytes");
        let session = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
        assert_eq!(session.slide_count(), 1);
        let report = inspect_presentation(&session).expect("inspect");
        assert_eq!(report.slide_count, 1);
        let validation = validate_presentation(&session).expect("validate");
        assert!(validation.valid);
    }

    #[test]
    fn engine_error_exposes_wrapped_source() {
        use std::error::Error as _;
        let opc_err = EngineError::from(OpcError::PartNotFound("ppt/slide1.xml".to_string()));
        assert!(opc_err.source().is_some());
        let xml_err = EngineError::from(XmlError::UnexpectedEof("tag"));
        assert!(xml_err.source().is_some());
        let idx_err = EngineError::InvalidSlideIndex(99);
        assert!(idx_err.source().is_none());
    }
}
