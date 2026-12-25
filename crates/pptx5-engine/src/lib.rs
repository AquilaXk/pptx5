#![forbid(unsafe_code)]
//! Pure-Rust ECMA-376 PresentationML (`.pptx`) Engine Core (Phase 5).
//! Unifies OPC lossless storage, 9-level Rich Text & Master/Layout/Slide inheritance,
//! Pure-Rust Dual SFNT (`glyf` + `CFF `) Vector Glyph Layout, 187 ECMA-376 Preset & Custom Geometries,
//! DrawingML Tables (`a:tbl` 13-region style cascade, cell merges, collapsed borders),
//! SmartArt (`dsp:drawing` + `dgm:dataModel` fallback), Native ChartML (`c:chart` 10 plot families),
//! 2D TeX-box Office MathML (`m:oMath` / `a14:m`), Rule+Cost-Based Query Optimizer,
//! Dual SVG + 4x4 Subpixel PNG Rasterizer, and Multi-Part Transactional DX Builders.
//!
//! ## Example
//!
//! ```
//! use pptx5_engine::{
//!     inspect_presentation, ArchiveLimits, EngineError, PresentationBuilder, PresentationSession,
//! };
//!
//! let bytes = PresentationBuilder::new_widescreen()?
//!     .slide(|s| {
//!         s.title("Engine Doctest")?;
//!         Ok(())
//!     })?
//!     .to_pptx_bytes()?;
//! let session = PresentationSession::open(&bytes, ArchiveLimits::default())?;
//! assert_eq!(inspect_presentation(&session)?.slide_count, 1);
//! # Ok::<(), EngineError>(())
//! ```

/// WCAG 2.1 accessibility auditing and Okapi BM25 full-text slide search.
pub mod accessibility_search;
/// SMIL animation evaluation and slide transition raster blending.
pub mod animation_transition;

pub use accessibility_search::{
    audit_presentation_accessibility, export_presentation_markdown_outline, A11yFinding,
    A11ySeverity, AccessibilityAuditReport, Bm25SearchHit, SlideBm25Index,
};
pub use pptx5_layout::{HeaderFooterVisibility, SharedFontDb, SlideFieldContext};
/// Fluent slide, shape, master, and media authoring helpers.
pub mod authoring;
/// Native ChartML XML serializer and 73-type Excel chart builder.
pub mod chart_authoring;
/// Group, ungroup, crop, mask, and embedded OLE object DOM operations.
pub mod dom_groups;
/// Slide master and standard 11-layout generator and resolver.
pub mod dom_masters;
/// Placeholder inheritance, headers/footers, and field resolution DOM helpers.
pub mod dom_placeholders;
/// Self-contained offline HTML5 slide player exporter.
pub mod html_player;
/// Modern PresentationML parts (comments, sections, custom shows, tags).
pub mod modern_parts;
/// OASIS OpenDocument Presentation (`.odp`) exporter.
pub mod odp_exporter;
/// Multi-page pure-Rust vector PDF 1.7 exporter adapter.
pub mod pdf_exporter;
/// Unified PDF 1.7 vector & searchable Unicode text layer writer.
pub mod pdf_vector_writer;
/// Core presentation part transactions, notes, and workbook embedding helpers.
pub mod presentation_parts;
/// ECMA-376 SMIL timing tree parser and keyframe animation evaluator.
pub mod smil_runtime;
/// Speaker storyboard, reading time estimation, and Markdown outline exporter.
pub mod speaker_script;
/// DrawingML table authoring, cell patching, and HTML table import.
pub mod table_authoring;
/// All 52 ECMA-376 PresentationML slide transition presets and pixel shaders.
pub mod transitions_52;
pub use html_player::HtmlPlayerExportOptions;
pub use modern_parts::{
    DrawingGuide, GuideOrientation, ModernCommentReply, ModernCommentThread, ShapeTransformOrient,
};
pub use odp_exporter::OdpExportOptions;
pub use pdf_vector_writer::{
    extract_pdf_searchable_text, write_vector_pdf_document, PdfVectorExportOptions,
};
pub use pptx5_query::{SearchSourceKind, TextSearchIndex, TextSearchMatch, TextSearchOptions};
pub use speaker_script::{
    audit_presentation_hyperlinks, build_presentation_storyboard, HyperlinkAuditRecord,
    PresentationStoryboard, SlideStoryboardEntry,
};

pub use animation_transition::{
    AnimFilterKind, AnimPresetClass, SlideAnimEffect, SlideTimingTimeline, SlideTransitionSpec,
    TransitionDir, TransitionKind,
};
/// Developer-experience query DSL, patch builders, and hit-testing APIs.
pub mod dx;
/// Fluent widescreen/standard `PresentationBuilder` and `SlideBuilder`.
pub mod dx_builder;
/// Sub-2ms dirty-tile bitboard incremental slide editor.
pub mod incremental;
/// PresentationML Morph transition shape matcher and interpolator.
pub mod morph_engine;
mod session_edit;
mod session_resolve;
/// Standalone SVG 1.1 slide serializer with gradients, clips, and filters.
pub mod svg_writer;
/// Template placeholder substitution and multi-deck slide merge engine.
pub mod template_merge;
/// Embedded Excel `.xlsx` chart workbook synchronization helpers.
pub mod xlsx_sync;
mod xml_builders;
pub(crate) use xml_builders::{
    append_slide_relationship, find_shape_recursive_mut, find_shape_recursive_ref,
};

pub use template_merge::{
    discover_template_tokens, escape_xml_text, extract_slide_subset_pptx,
    merge_pptx_template_bytes, render_mustache_string, TemplateMergeReport,
};

pub use dx_builder::{
    build_sample_presentation, diff_presentations, explain_slide_cost_plan, inspect_presentation,
    validate_presentation, ContextualDiagnostic, PresentationBuilder, PresentationInspectReport,
    RenderConfig, SemanticDiffReport, SlideBuilder, SlideDiffEntry, ValidationIssue,
    ValidationReport,
};
pub use morph_engine::{
    composite_slide_transition, interpolate_morph_pair, match_morph_shapes,
    morph_polygons_resampled, MorphPair, MorphShapeItem, MotionPathSampler,
    SlideTransitionCompositorKind, TimingCurve,
};
pub use pptx5_query::{
    CostBasedQueryOptimizer, CostExplainPlan, CostModel, FlatRTree, MortonRangeIndex,
    OptimizationProfile, ShapeDependencyDag, SpatialLeafEntry, SpatialPlanKind, UniformSpatialGrid,
};
pub use pptx5_raster::{compute_canvas_dimensions, CanvasRoundingMode};

pub use authoring::{
    sha1_digest_20, ConnectorBuilder, CoreProperties, FreeformBuilder, MasterFixedShapeSpec,
    SlideMasterSpec,
};
pub use chart_authoring::{
    build_bubble_chart_document_73, build_category_chart_document_73, build_combo_chart_document,
    build_xy_chart_document_73, BubbleChartData, BubbleSeriesAuthor, CategoryChartData,
    CategorySeriesAuthor, ChartAuthorLayoutOpts, ComboChartAuthorSpec, XlChartType, XyChartData,
    XySeriesAuthor, XL_CHART_TYPE_ALL_73,
};
pub use dom_groups::{
    EmbeddedOleInfo, GroupChildSpec, GroupHierarchyInfo, GroupShapeBuilder, ZOrderMoveKind,
};
pub use dom_masters::{
    CustomThemePaletteSpec, LayoutPlaceholderSlot, SlideLayoutInfo, SlideMasterInfo,
    StandardSlideLayoutKind,
};
pub use dom_placeholders::{compute_aspect_fill_crop_pct, PlaceholderKind, SlidePlaceholderInfo};
pub use pptx5_layout::{
    fit_paragraphs_font_size_hundredths_pt, fit_text_font_size_hundredths_pt,
    measure_multiline_block_at_size, FitBlockMeasurement, FitParagraphSpec, FitTextResult,
    FitTextSpec,
};
pub use pptx5_opc::{DecodedOle10Payload, OleObjectKind, OlePackageSpec};
pub use presentation_parts::{
    obfuscate_sfnt_to_odttf, ActionSetting, ActionTriggerKind, CommentAuthorInfo, CustomShowInfo,
    EmbeddedFontStyleSlot, PresentationShowProps, SlideCommentInfo, SlideSectionInfo,
};
pub use smil_runtime::{
    apply_smil_time_envelope, compile_smil_timing_element, evaluate_channels_at,
    interpolate_anim_color, ColorInterpSpace, CompiledMotionPath, CompiledSmilChannel,
    CompiledSmilProgram, EvaluatedShapeAnimState, MotionSegment, SmilBehaviorOp,
    SmilFormulaEvaluator, SmilShapeVars, TavKeyframe, TextBuildGranularity,
};
pub use table_authoring::{
    parse_html_table_rows, HtmlTableImportOpts, ParsedHtmlTableCell, TableCellBorderBox,
};
pub use transitions_52::{
    composite_transition_52_surfaces, parse_transition_52_element, MorphGranularity,
    SlideTransition52Spec, TransitionPreset52, TransitionSoundInfo, TRANSITION_PRESET_ALL_52,
};
pub use xlsx_sync::{
    build_embedded_chart_xlsx, read_xlsx_sheet1_cells, sync_chart_doc_to_xlsx_bytes,
};

pub use dx::{
    hit_test_compiled_scene, ChartBuilder, ChartKindSpec, ChartSeriesSpec, ChartSpec,
    ChartValuePatch, ChartValuePatchBuilder, DiagCode, DiagSeverity, Diagnostic, HitTestMatch,
    MathFormula, RichParagraphSpec, RichRunSpec, RichTextBodySpec, ShapePatchBuilder,
    SlideQueryBuilder, TableBuilder, TableCellPatch, TableCellPatchBuilder, TableCellSpec,
    TableSpec,
};
pub use incremental::{IncrementalFrameStats, IncrementalSlideEditor};
pub use pptx5_geom::{ArenaPathRef, PathArena, PresetId, PRESET_COUNT, PRESET_NAMES};
pub use pptx5_layout::{
    decode_embedded_font_bytes, deobfuscate_odttf_bytes, CompiledTextLayout, FontRegistry,
    PictureBulletQuad, PositionedGlyph, ShapedMathBox, SvgMathPath, SvgTextSpan,
};
pub use pptx5_model::{
    AabbEmu, Affine2D, Angle60k, ArrowEndKind, AutofitMode, AxisFlags, BlipFillSpec, BorderMask,
    BulletMode, CellFlags, ChartDataArena, ChartFlags, ChartSpaceModel, CropRectPct, DashPreset,
    DirtyTileBitboard, Emu, FillStyle, GradientKind, GradientStop, LegendPos, MathNode, PackedRgba,
    ParagraphModel, PixelScissor, PlotKind, PropMask, RgbColor, SeriesFlags, ShapeFlags,
    StrikeKind, StrokeStyle, TableFlags, TextAlign, TextAnchor, TextBodyProps, TextVerticalMode,
    Transform2D, UnderlineKind,
};
pub use pptx5_opc::{ArchiveLimits, OpcError, OpcPackage};
pub use pptx5_query::{
    ChartPrimitive, CompiledChart, CompiledSceneNode, CompiledTable, CompiledTableBorderSegment,
    CompiledTableCell, ExplainPlan, MortonSpatialIndex, PhysicalAccessPath, Projection,
    QueryOutput, SceneQuery,
};
pub use pptx5_raster::{
    compile_webgpu_batch, decode_image_rgba, decode_image_rgba_sized, decode_png_rgba,
    encode_png_rgba, rasterize_compiled_scene_into_scissor,
    rasterize_compiled_scene_with_bg_shader, DecodedImage, RasterSurface, WebGpuBatchBuffer,
    WGSL_SLIDE_SHADER,
};

use pptx5_model::{
    parse_leaf_shape, MasterTextStyles, NineLevelStyleSheet, RawSceneNode, RawShapeStyle,
    RawTableStylesXml, ThemePalette,
};
use pptx5_opc::{normalize_opc_path, rels_path_for};
use pptx5_xml::{parse_xml, XmlDocument, XmlElement, XmlError};
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// Default maximum number of parsed slide contexts retained in the session LRU cache.
pub const DEFAULT_MAX_CACHED_SLIDES: usize = 32;
/// Default maximum number of multi-part undo/redo transactions retained in memory.
pub const DEFAULT_MAX_UNDO_STEPS: usize = 128;

pub(crate) struct SyncCell<T>(RwLock<T>);

impl<T> SyncCell<T> {
    #[inline]
    pub(crate) fn new(val: T) -> Self {
        Self(RwLock::new(val))
    }

    #[inline]
    pub(crate) fn borrow(&self) -> RwLockReadGuard<'_, T> {
        self.0.read().unwrap_or_else(|e| e.into_inner())
    }

    #[inline]
    pub(crate) fn borrow_mut(&self) -> RwLockWriteGuard<'_, T> {
        self.0.write().unwrap_or_else(|e| e.into_inner())
    }
}

/// Structured error type for `PresentationSession` loading, editing, querying, and exporting.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    Opc(OpcError),
    Xml(XmlError),
    InvalidSlideIndex(usize),
    ShapeNotFound(u32),
    MissingStructure(&'static str),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Opc(e) => write!(f, "opc error: {}", e),
            Self::Xml(e) => write!(f, "xml error: {}", e),
            Self::InvalidSlideIndex(i) => write!(f, "slide index out of bounds: {}", i),
            Self::ShapeNotFound(id) => write!(f, "shape id not found: {}", id),
            Self::MissingStructure(msg) => write!(f, "missing structure: {}", msg),
        }
    }
}

impl std::error::Error for EngineError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Opc(e) => Some(e),
            Self::Xml(e) => Some(e),
            Self::InvalidSlideIndex(_) | Self::ShapeNotFound(_) | Self::MissingStructure(_) => None,
        }
    }
}

impl From<OpcError> for EngineError {
    fn from(e: OpcError) -> Self {
        Self::Opc(e)
    }
}

impl From<XmlError> for EngineError {
    fn from(e: XmlError) -> Self {
        Self::Xml(e)
    }
}

/// Fully resolved slide geometry, style, text, table, chart, and query-explain snapshot
/// ready for SVG, PDF, or raster rendering.
#[derive(Debug, Clone)]
pub struct ResolvedSlide {
    pub index: usize,
    pub part_path: String,
    pub width: Emu,
    pub height: Emu,
    pub background: RgbColor,
    pub background_fill: FillStyle,
    pub nodes: Vec<CompiledSceneNode>,
    pub arena: PathArena,
    pub explain: ExplainPlan,
    pub diagnostics: Vec<Diagnostic>,
}

/// Atomic, undoable presentation editing commands applied via [`PresentationSession::apply`].
#[non_exhaustive]
#[derive(Debug, Clone)]
pub enum EditCommand {
    MoveShape {
        slide_index: usize,
        shape_id: u32,
        x: Emu,
        y: Emu,
    },
    ResizeShape {
        slide_index: usize,
        shape_id: u32,
        cx: Emu,
        cy: Emu,
    },
    SetShapePreset {
        slide_index: usize,
        shape_id: u32,
        preset: PresetId,
    },
    SetShapeSolidFill {
        slide_index: usize,
        shape_id: u32,
        color: RgbColor,
    },
    SetShapeStroke {
        slide_index: usize,
        shape_id: u32,
        color: RgbColor,
        width: Emu,
        dash: DashPreset,
    },
    SetShapeText {
        slide_index: usize,
        shape_id: u32,
        text: String,
    },
    SetShapeRichText {
        slide_index: usize,
        shape_id: u32,
        spec: RichTextBodySpec,
    },
    SetShapeMath {
        slide_index: usize,
        shape_id: u32,
        nodes: Vec<MathNode>,
        size_hundredths_pt: u32,
        color: Option<RgbColor>,
    },
    AddTable {
        slide_index: usize,
        shape_id: u32,
        spec: TableSpec,
    },
    PatchTableCell {
        slide_index: usize,
        shape_id: u32,
        patch: TableCellPatch,
    },
    AddChart {
        slide_index: usize,
        shape_id: u32,
        spec: ChartSpec,
    },
    PatchChartValue {
        slide_index: usize,
        shape_id: u32,
        patch: ChartValuePatch,
    },
}

impl EditCommand {
    pub fn slide_index(&self) -> usize {
        match *self {
            Self::MoveShape { slide_index, .. }
            | Self::ResizeShape { slide_index, .. }
            | Self::SetShapePreset { slide_index, .. }
            | Self::SetShapeSolidFill { slide_index, .. }
            | Self::SetShapeStroke { slide_index, .. }
            | Self::SetShapeText { slide_index, .. }
            | Self::SetShapeRichText { slide_index, .. }
            | Self::SetShapeMath { slide_index, .. }
            | Self::AddTable { slide_index, .. }
            | Self::PatchTableCell { slide_index, .. }
            | Self::AddChart { slide_index, .. }
            | Self::PatchChartValue { slide_index, .. } => slide_index,
        }
    }

    pub fn shape_id(&self) -> u32 {
        match *self {
            Self::MoveShape { shape_id, .. }
            | Self::ResizeShape { shape_id, .. }
            | Self::SetShapePreset { shape_id, .. }
            | Self::SetShapeSolidFill { shape_id, .. }
            | Self::SetShapeStroke { shape_id, .. }
            | Self::SetShapeText { shape_id, .. }
            | Self::SetShapeRichText { shape_id, .. }
            | Self::SetShapeMath { shape_id, .. }
            | Self::AddTable { shape_id, .. }
            | Self::PatchTableCell { shape_id, .. }
            | Self::AddChart { shape_id, .. }
            | Self::PatchChartValue { shape_id, .. } => shape_id,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct PartSnapshot {
    part_path: String,
    before: Option<Vec<u8>>,
    after: Option<Vec<u8>>,
}

pub(crate) struct PartTransaction {
    order: Vec<String>,
    snaps: BTreeMap<String, PartSnapshot>,
}

impl PartTransaction {
    pub(crate) fn new() -> Self {
        Self {
            order: Vec::new(),
            snaps: BTreeMap::new(),
        }
    }

    pub(crate) fn read_current<'a>(
        &'a self,
        pkg: &'a OpcPackage,
        path: &str,
    ) -> Option<std::borrow::Cow<'a, [u8]>> {
        if let Some(snap) = self.snaps.get(path) {
            snap.after.as_deref().map(std::borrow::Cow::Borrowed)
        } else {
            pkg.get_part(path)
        }
    }

    pub(crate) fn write_part(&mut self, pkg: &OpcPackage, path: &str, bytes: Vec<u8>) {
        if !self.snaps.contains_key(path) {
            let before = pkg.get_part(path).map(|b| b.to_vec());
            self.order.push(path.to_string());
            self.snaps.insert(
                path.to_string(),
                PartSnapshot {
                    part_path: path.to_string(),
                    before,
                    after: Some(bytes),
                },
            );
        } else if let Some(snap) = self.snaps.get_mut(path) {
            snap.after = Some(bytes);
        }
    }

    pub(crate) fn finish(mut self, pkg: &mut OpcPackage) -> Vec<PartSnapshot> {
        let mut out = Vec::with_capacity(self.order.len());
        for p in self.order {
            if let Some(snap) = self.snaps.remove(&p) {
                match snap.after {
                    Some(ref bytes) => pkg.set_part(&snap.part_path, bytes.clone()),
                    None => {
                        pkg.remove_part(&snap.part_path);
                    }
                }
                out.push(snap);
            }
        }
        out
    }
}

pub(crate) struct ShapeXmlDelta {
    shape_id: u32,
    before_el: XmlElement,
    after_el: XmlElement,
}

pub(crate) enum UndoEntry {
    Parts(Vec<PartSnapshot>),
    FastSlideShapes {
        slide_index: usize,
        was_dirty_before: bool,
        deltas: Vec<ShapeXmlDelta>,
    },
}

/// Stateful ECMA-376 `.pptx` session supporting lazy queries, lossless editing, undo/redo, and multi-format export.
pub struct PresentationSession {
    pub(crate) package: OpcPackage,
    pub(crate) slide_width: Emu,
    pub(crate) slide_height: Emu,
    pub(crate) slide_paths: Vec<String>,
    pub(crate) raw_default_text_style: Option<XmlElement>,
    pub(crate) raw_table_styles: Option<RawTableStylesXml>,
    pub(crate) undo_stack: Vec<UndoEntry>,
    pub(crate) redo_stack: Vec<UndoEntry>,
    pub(crate) max_undo_steps: usize,
    pub(crate) max_cached_slides: usize,
    pub(crate) slide_cache: SyncCell<HashMap<usize, Arc<SlideContextData>>>,
    pub(crate) live_slide_docs: SyncCell<HashMap<usize, XmlDocument>>,
    pub(crate) dirty_slide_xml: SyncCell<HashMap<usize, bool>>,
    pub(crate) font_registry: SyncCell<FontRegistry>,
}

impl fmt::Debug for PresentationSession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PresentationSession")
            .field("slide_count", &self.slide_paths.len())
            .field("slide_width", &self.slide_width)
            .field("slide_height", &self.slide_height)
            .field("undo_depth", &self.undo_stack.len())
            .field("redo_depth", &self.redo_stack.len())
            .finish()
    }
}

const _: fn() = || {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<PresentationSession>();
};

#[derive(Clone)]
pub(crate) struct SlideContextData {
    slide_number: u32,
    slide_path: String,
    slide_rels: BTreeMap<String, (String, String)>,
    chart_models: HashMap<String, ChartSpaceModel>,
    background: RgbColor,
    background_fill: FillStyle,
    theme: ThemePalette,
    color_map: BTreeMap<String, String>,
    default_text_style: Option<NineLevelStyleSheet>,
    master_tx_styles: Option<MasterTextStyles>,
    template_tree: Vec<RawSceneNode>,
    tree: Vec<RawSceneNode>,
    header_footer: HeaderFooterVisibility,
    layout_shapes: Vec<RawShapeStyle>,
    master_shapes: Vec<RawShapeStyle>,
    diagnostics: Vec<Diagnostic>,
}

pub(crate) fn parse_hf_from_root(
    root: &XmlElement,
    base: HeaderFooterVisibility,
) -> HeaderFooterVisibility {
    if let Some(hf) = root.find_child("hf") {
        base.apply_override(
            hf.attr_bool("sldNum"),
            hf.attr_bool("dt"),
            hf.attr_bool("hdr"),
            hf.attr_bool("ftr"),
        )
    } else {
        base
    }
}

pub(crate) fn filter_nodes_by_hf(
    nodes: Vec<RawSceneNode>,
    hf: HeaderFooterVisibility,
) -> Vec<RawSceneNode> {
    let mut out = Vec::with_capacity(nodes.len());
    for node in nodes {
        match node {
            RawSceneNode::Leaf(leaf) => {
                if hf.allows_placeholder_ref(leaf.placeholder.as_ref()) {
                    out.push(RawSceneNode::Leaf(leaf));
                }
            }
            RawSceneNode::Group(mut g) => {
                g.children = filter_nodes_by_hf(g.children, hf);
                out.push(RawSceneNode::Group(g));
            }
            other => out.push(other),
        }
    }
    out
}

pub(crate) fn read_rels_map(
    pkg: &OpcPackage,
    owner_part: &str,
) -> BTreeMap<String, (String, String)> {
    let mut map = BTreeMap::new();
    let rpath = rels_path_for(owner_part);
    if let Ok(raw) = pkg.get_part_str(&rpath) {
        if let Ok(doc) = parse_xml(raw) {
            for rel in doc.root.child_elements() {
                if rel.local_name() == "Relationship" {
                    if let (Some(id), Some(rtype), Some(target)) =
                        (rel.attr("Id"), rel.attr("Type"), rel.attr("Target"))
                    {
                        let target_mode = rel.attr("TargetMode").unwrap_or("");
                        let norm = if target_mode.eq_ignore_ascii_case("External")
                            || target.contains("://")
                            || target.starts_with("mailto:")
                            || target.starts_with("javascript:")
                            || target.starts_with("data:")
                            || target.starts_with('#')
                        {
                            target.to_string()
                        } else {
                            normalize_opc_path(owner_part, target)
                        };
                        map.insert(id.to_string(), (rtype.to_string(), norm));
                    }
                }
            }
        }
    }
    map
}

pub(crate) fn find_related_by_suffix(
    rels: &BTreeMap<String, (String, String)>,
    type_suffix: &str,
) -> Option<String> {
    for (rtype, target) in rels.values() {
        if rtype.ends_with(type_suffix) {
            return Some(target.clone());
        }
    }
    None
}

pub(crate) fn extract_flat_placeholders(
    doc: &XmlDocument,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Vec<RawShapeStyle> {
    let mut out = Vec::new();
    if let Some(csld) = doc.root.find_child("cSld") {
        if let Some(tree) = csld.find_child("spTree") {
            for el in tree.effective_children() {
                if el.local_name() == "sp" {
                    if let Some(parsed) = parse_leaf_shape(el, theme, color_map) {
                        out.push(parsed);
                    }
                }
            }
        }
    }
    out
}

pub(crate) fn mime_for_media_path(path: &str) -> &'static str {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg"
    } else if lower.ends_with(".gif") {
        "image/gif"
    } else if lower.ends_with(".svg") {
        "image/svg+xml"
    } else if lower.ends_with(".bmp") {
        "image/bmp"
    } else if lower.ends_with(".tif") || lower.ends_with(".tiff") {
        "image/tiff"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else {
        "application/octet-stream"
    }
}

pub(crate) fn extract_trailing_digits(stem_path: &str) -> Option<&str> {
    let fname = stem_path.rsplit('/').next()?;
    let stem = fname.strip_suffix(".xml")?;
    let start = stem
        .char_indices()
        .rev()
        .take_while(|&(_, ch)| ch.is_ascii_digit())
        .last()
        .map(|(idx, _)| idx)?;
    Some(&stem[start..])
}

pub(crate) fn collect_chart_refs(nodes: &[RawSceneNode], out: &mut Vec<(u32, String)>) {
    for n in nodes {
        match n {
            RawSceneNode::Chart(c) => out.push((c.id, c.rel_id.clone())),
            RawSceneNode::Group(g) => collect_chart_refs(&g.children, out),
            _ => {}
        }
    }
}
