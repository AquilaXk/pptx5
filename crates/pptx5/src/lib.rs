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
//! ## Example
//!
//! ```no_run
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
//! ```

pub use pptx5_engine as engine;
pub use pptx5_geom as geom;
pub use pptx5_layout as layout;
pub use pptx5_model as model;
pub use pptx5_opc as opc;
pub use pptx5_query as query;
pub use pptx5_raster as raster;
pub use pptx5_xml as xml;

pub use pptx5_engine::{
    audit_presentation_accessibility, build_presentation_storyboard, diff_presentations,
    explain_slide_cost_plan, export_presentation_markdown_outline, inspect_presentation,
    validate_presentation, AccessibilityAuditReport, ChartBuilder, ChartKindSpec, ChartSeriesSpec,
    ChartValuePatchBuilder, EditCommand, Emu, EngineError, IncrementalSlideEditor,
    OptimizationProfile, PresentationBuilder, PresentationSession, Projection, RenderConfig,
    ResolvedSlide, RgbColor, ShapePatchBuilder, SlideBm25Index, SlideBuilder, TableBuilder,
    TableCellPatchBuilder,
};
pub use pptx5_opc::{audit_opc_package, ArchiveLimits, OpcError, OpcPackage};
pub use pptx5_raster::{
    compute_canvas_dimensions, rasterize_compiled_scene, CanvasRoundingMode, RasterSurface,
};
pub use pptx5_xml::{prescan_xml_swar, XmlDocument, XmlElement, XmlError};

/// Returns the workspace crate version string.
#[must_use]
pub const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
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
}
