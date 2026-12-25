#![forbid(unsafe_code)]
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
//! Clean-room PowerPoint (.pptx) Engine Core (Phase 5).
//! Unifies OPC lossless storage, 9-level Rich Text & Master/Layout/Slide inheritance,
//! Pure-Rust Dual SFNT (`glyf` + `CFF `) Vector Glyph Layout, 187 ECMA-376 Preset & Custom Geometries,
//! DrawingML Tables (`a:tbl` 13-region style cascade, cell merges, collapsed borders),
//! SmartArt (`dsp:drawing` + `dgm:dataModel` fallback), Native ChartML (`c:chart` 10 plot families),
//! 2D TeX-box Office MathML (`m:oMath` / `a14:m`), Rule+Cost-Based Query Optimizer,
//! Dual SVG + 4x4 Subpixel PNG Rasterizer, and Multi-Part Transactional DX Builders.

pub mod accessibility_search;
pub mod animation_transition;

pub use accessibility_search::{
    audit_presentation_accessibility, export_presentation_markdown_outline, A11yFinding,
    A11ySeverity, AccessibilityAuditReport, Bm25SearchHit, SlideBm25Index,
};
pub use pptx5_layout::{HeaderFooterVisibility, SharedFontDb, SlideFieldContext};
pub mod authoring;
pub mod chart_authoring;
pub mod dom_groups;
pub mod dom_masters;
pub mod dom_placeholders;
pub mod html_player;
pub mod modern_parts;
pub mod odp_exporter;
pub mod pdf_exporter;
pub mod pdf_vector_writer;
pub mod presentation_parts;
pub mod smil_runtime;
pub mod speaker_script;
pub mod table_authoring;
pub mod transitions_52;
pub use html_player::HtmlPlayerExportOptions;
pub use modern_parts::{
    DrawingGuide, GuideOrientation, ModernCommentReply, ModernCommentThread, ShapeTransformOrient,
};
pub use odp_exporter::OdpExportOptions;
pub use pdf_vector_writer::{write_vector_pdf_document, PdfVectorExportOptions};
pub use pptx5_query::{SearchSourceKind, TextSearchIndex, TextSearchMatch, TextSearchOptions};
pub use speaker_script::{
    audit_presentation_hyperlinks, build_presentation_storyboard, HyperlinkAuditRecord,
    PresentationStoryboard, SlideStoryboardEntry,
};

pub use animation_transition::{
    AnimFilterKind, AnimPresetClass, SlideAnimEffect, SlideTimingTimeline, SlideTransitionSpec,
    TransitionDir, TransitionKind,
};
pub mod dx;
pub mod dx_builder;
pub mod incremental;
pub mod morph_engine;
pub mod svg_writer;
pub mod template_merge;
pub mod xlsx_sync;

pub use template_merge::{
    discover_template_tokens, escape_xml_text, extract_slide_subset_pptx,
    merge_pptx_template_bytes, render_mustache_string, TemplateMergeReport,
};

pub use dx_builder::{
    diff_presentations, explain_slide_cost_plan, inspect_presentation, validate_presentation,
    ContextualDiagnostic, PresentationBuilder, PresentationInspectReport, RenderConfig,
    SemanticDiffReport, SlideBuilder, SlideDiffEntry, ValidationIssue, ValidationReport,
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
    apply_color_map_override, extract_bg_fill, parse_chart_space_xml, parse_color_map,
    parse_graphic_frame, parse_leaf_shape, parse_non_placeholder_template_nodes,
    parse_scene_tree_children, parse_smartart_dsp_drawing, serialize_math_nodes_to_a14_xml,
    synthesize_smartart_from_data_model, ExtraShapeEffects, GeometrySource, MasterTextStyles,
    NineLevelStyleSheet, RawSceneNode, RawShapeStyle, RawSmartArtRef, RawTableStylesXml,
    ThemePalette,
};
use pptx5_opc::{normalize_opc_path, rels_path_for};
use pptx5_query::{execute_hierarchical_query_with_text, TextQueryContext};
use pptx5_xml::{
    canonicalize_ooxml_element, parse_xml, serialize_xml, XmlDocument, XmlElement, XmlError,
    XmlNode,
};
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

pub const DEFAULT_MAX_CACHED_SLIDES: usize = 32;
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

#[derive(Debug)]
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

impl std::error::Error for EngineError {}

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

fn parse_hf_from_root(root: &XmlElement, base: HeaderFooterVisibility) -> HeaderFooterVisibility {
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

fn filter_nodes_by_hf(nodes: Vec<RawSceneNode>, hf: HeaderFooterVisibility) -> Vec<RawSceneNode> {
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

fn extract_flat_placeholders(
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

fn extract_trailing_digits(stem_path: &str) -> Option<&str> {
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

fn collect_chart_refs(nodes: &[RawSceneNode], out: &mut Vec<(u32, String)>) {
    for n in nodes {
        match n {
            RawSceneNode::Chart(c) => out.push((c.id, c.rel_id.clone())),
            RawSceneNode::Group(g) => collect_chart_refs(&g.children, out),
            _ => {}
        }
    }
}

impl PresentationSession {
    pub fn open(bytes: &[u8], limits: ArchiveLimits) -> Result<Self, EngineError> {
        let package = OpcPackage::from_bytes(bytes, limits)?;
        let pres_xml = package.get_part_str("ppt/presentation.xml")?;
        let pres_doc = parse_xml(pres_xml)?;
        let pres_rels = read_rels_map(&package, "ppt/presentation.xml");

        let mut slide_width = Emu(9_144_000);
        let mut slide_height = Emu(6_858_000);
        if let Some(sz) = pres_doc.root.find_child("sldSz") {
            if let Some(cx) = sz.attr_i64("cx") {
                slide_width = Emu(cx);
            }
            if let Some(cy) = sz.attr_i64("cy") {
                slide_height = Emu(cy);
            }
        }

        let raw_default_text_style = pres_doc.root.find_child("defaultTextStyle").cloned();

        let table_styles_path = find_related_by_suffix(&pres_rels, "/tableStyles")
            .unwrap_or_else(|| "ppt/tableStyles.xml".to_string());
        let raw_table_styles = package
            .get_part_str(&table_styles_path)
            .ok()
            .and_then(|s| parse_xml(s).ok())
            .map(|doc| RawTableStylesXml::from_xml(&doc.root));

        let mut slide_paths = Vec::new();
        if let Some(id_lst) = pres_doc.root.find_child("sldIdLst") {
            for sld_id in id_lst.child_elements() {
                if sld_id.local_name() == "sldId" {
                    if let Some(rid) = sld_id.attr("r:id").or_else(|| sld_id.attr("id")) {
                        if let Some((_, target)) = pres_rels.get(rid) {
                            slide_paths.push(target.clone());
                        }
                    }
                }
            }
        }

        let mut font_reg = FontRegistry::new();
        if let Some(emb_lst) = pres_doc.root.find_child("embeddedFontLst") {
            for emb_font in emb_lst.child_elements() {
                if emb_font.local_name() != "embeddedFont" {
                    continue;
                }
                let typeface = emb_font
                    .find_child("font")
                    .and_then(|f| f.attr("typeface"))
                    .unwrap_or("")
                    .trim();
                if typeface.is_empty() {
                    continue;
                }
                for &(tag, is_b, is_i) in &[
                    ("regular", false, false),
                    ("bold", true, false),
                    ("italic", false, true),
                    ("boldItalic", true, true),
                ] {
                    if let Some(face_el) = emb_font.find_child(tag) {
                        if let Some(rid) = face_el.attr("r:id").or_else(|| face_el.attr("id")) {
                            if let Some((_, target)) = pres_rels.get(rid) {
                                if let Some(raw_fnt) = package.get_part(target) {
                                    if let Some(sfnt) = decode_embedded_font_bytes(&raw_fnt, target)
                                    {
                                        let _ = font_reg
                                            .register_font_bytes(typeface, 0, is_b, is_i, sfnt);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(Self {
            package,
            slide_width,
            slide_height,
            slide_paths,
            raw_default_text_style,
            raw_table_styles,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_undo_steps: DEFAULT_MAX_UNDO_STEPS,
            max_cached_slides: DEFAULT_MAX_CACHED_SLIDES,
            slide_cache: SyncCell::new(HashMap::new()),
            live_slide_docs: SyncCell::new(HashMap::new()),
            dirty_slide_xml: SyncCell::new(HashMap::new()),
            font_registry: SyncCell::new(font_reg),
        })
    }

    pub fn slide_count(&self) -> usize {
        self.slide_paths.len()
    }

    pub fn slide_dimensions(&self) -> (Emu, Emu) {
        (self.slide_width, self.slide_height)
    }

    pub fn package(&self) -> &OpcPackage {
        &self.package
    }

    pub fn register_font_bytes(
        &self,
        family_hint: &str,
        face_index: usize,
        bold: bool,
        italic: bool,
        bytes: Vec<u8>,
    ) -> bool {
        let ok = self
            .font_registry
            .borrow_mut()
            .register_font_bytes(family_hint, face_index, bold, italic, bytes)
            .is_some();
        if ok {
            self.slide_cache.borrow_mut().clear();
        }
        ok
    }

    pub fn set_shared_font_db(&self, db: Arc<dyn SharedFontDb>) {
        self.font_registry.borrow_mut().set_shared_font_db(db);
        self.slide_cache.borrow_mut().clear();
    }

    pub fn set_max_undo_steps(&mut self, max_steps: usize) {
        self.max_undo_steps = max_steps.max(1);
        if self.undo_stack.len() > self.max_undo_steps {
            let excess = self.undo_stack.len() - self.max_undo_steps;
            self.undo_stack.drain(0..excess);
        }
    }

    pub(crate) fn push_undo_entry(&mut self, entry: UndoEntry) {
        if self.undo_stack.len() >= self.max_undo_steps {
            let excess = self.undo_stack.len() + 1 - self.max_undo_steps;
            self.undo_stack.drain(0..excess);
        }
        self.undo_stack.push(entry);
    }

    pub(crate) fn slide_background_color(&self, index: usize) -> Result<RgbColor, EngineError> {
        Ok(self.get_cached_slide_context(index)?.background)
    }

    pub fn slide_background_fill(&self, index: usize) -> Result<FillStyle, EngineError> {
        Ok(self
            .get_cached_slide_context(index)?
            .background_fill
            .clone())
    }

    pub fn slide_background_shader(
        &self,
        index: usize,
    ) -> Result<pptx5_raster::SlideBackgroundShader, EngineError> {
        let ctx = self.get_cached_slide_context(index)?;
        Ok(pptx5_raster::SlideBackgroundShader::new(
            ctx.background_fill.clone(),
            ctx.background,
            self.slide_width,
            self.slide_height,
        ))
    }

    pub fn slide_header_footer(&self, index: usize) -> Result<HeaderFooterVisibility, EngineError> {
        Ok(self.get_cached_slide_context(index)?.header_footer)
    }

    pub fn set_slide_header_footer(
        &mut self,
        index: usize,
        visibility: HeaderFooterVisibility,
    ) -> Result<(), EngineError> {
        self.ensure_live_slide_doc(index)?;
        {
            let mut docs = self.live_slide_docs.borrow_mut();
            let doc = docs
                .get_mut(&index)
                .ok_or(EngineError::InvalidSlideIndex(index))?;
            doc.root
                .children
                .retain(|n| !matches!(n, XmlNode::Element(e) if e.local_name() == "hf"));
            let attrs = visibility.to_ooxml_hf_attributes();
            if !attrs.is_empty() {
                let mut hf_el = XmlElement::new("p:hf");
                for (k, v) in attrs {
                    hf_el.set_attr(k, v);
                }
                doc.root.children.push(XmlNode::Element(hf_el));
                canonicalize_ooxml_element(&mut doc.root);
            }
        }
        self.dirty_slide_xml.borrow_mut().insert(index, true);
        self.slide_cache.borrow_mut().remove(&index);
        self.flush_dirty_slide_docs();
        Ok(())
    }

    pub(crate) fn resolve_slide_rel_bytes(&self, index: usize, rel_id: &str) -> Option<Vec<u8>> {
        let ctx = self.get_cached_slide_context(index).ok()?;
        let (_, target_path) = ctx.slide_rels.get(rel_id)?;
        self.package.get_part(target_path).map(|b| b.to_vec())
    }

    #[allow(dead_code)]
    pub(crate) fn decode_slide_media_map(
        &self,
        index: usize,
    ) -> Result<HashMap<String, DecodedImage>, EngineError> {
        self.decode_slide_media_map_at_dpi(index, 96.0)
    }

    pub(crate) fn decode_slide_media_map_at_dpi(
        &self,
        index: usize,
        dpi: f64,
    ) -> Result<HashMap<String, DecodedImage>, EngineError> {
        let ctx = self.get_cached_slide_context(index)?;
        let out = self.run_render_query_with_ctx(&ctx, &SceneQuery::full_render());
        self.decode_slide_media_for_nodes(&ctx, &out.nodes, dpi)
    }

    fn decode_slide_media_for_nodes(
        &self,
        ctx: &SlideContextData,
        nodes: &[pptx5_query::CompiledSceneNode],
        dpi: f64,
    ) -> Result<HashMap<String, DecodedImage>, EngineError> {
        let safe_dpi = if dpi.is_finite() && dpi > 0.0 {
            dpi.clamp(1.0, 2_400.0)
        } else {
            96.0
        };
        let emu_to_px = safe_dpi / 914_400.0;
        let emu_box_to_target_px = |w_emu: i64, h_emu: i64| -> u32 {
            let max_emu = w_emu.abs().max(h_emu.abs()).max(91_440) as f64;
            ((max_emu * emu_to_px).ceil() as u32).clamp(64, 2048)
        };

        let mut rids: Vec<(String, Option<String>, u32)> = Vec::new();
        if let FillStyle::Blip(ref b) = ctx.background_fill {
            rids.push((
                b.rel_id.clone(),
                b.svg_rel_id.clone(),
                emu_box_to_target_px(self.slide_width.0, self.slide_height.0),
            ));
        }
        for node in nodes {
            let node_target_px = emu_box_to_target_px(
                node.world_aabb
                    .max_x
                    .saturating_sub(node.world_aabb.min_x)
                    .max(node.local_size.0 .0),
                node.world_aabb
                    .max_y
                    .saturating_sub(node.world_aabb.min_y)
                    .max(node.local_size.1 .0),
            );
            if let FillStyle::Blip(ref b) = node.fill {
                rids.push((b.rel_id.clone(), b.svg_rel_id.clone(), node_target_px));
            }
            if let Some(ref tl) = node.text_layout {
                for pb in &tl.pic_bullets {
                    let pb_px = emu_box_to_target_px(pb.w_emu as i64, pb.h_emu as i64);
                    rids.push((pb.rel_id.clone(), None, pb_px));
                }
            }
            if let Some(ref tbl) = node.table {
                if let FillStyle::Blip(ref b) = tbl.table_bg {
                    rids.push((b.rel_id.clone(), b.svg_rel_id.clone(), node_target_px));
                }
                for cell in &tbl.cells {
                    let cell_px = emu_box_to_target_px(cell.w_emu, cell.h_emu);
                    if let FillStyle::Blip(ref b) = cell.fill {
                        rids.push((b.rel_id.clone(), b.svg_rel_id.clone(), cell_px));
                    }
                    if let Some(ref tl) = cell.text_layout {
                        for pb in &tl.pic_bullets {
                            let pb_px = emu_box_to_target_px(pb.w_emu as i64, pb.h_emu as i64);
                            rids.push((pb.rel_id.clone(), None, pb_px));
                        }
                    }
                }
            }
        }

        let mut max_px_by_key: HashMap<String, (String, Option<String>, u32)> = HashMap::new();
        for (primary_rid, svg_rid_opt, target_px) in rids {
            let key = if !primary_rid.is_empty() {
                primary_rid.clone()
            } else if let Some(ref sr) = svg_rid_opt {
                sr.clone()
            } else {
                continue;
            };
            let entry = max_px_by_key
                .entry(key)
                .or_insert_with(|| (primary_rid.clone(), svg_rid_opt.clone(), target_px));
            if target_px > entry.2 {
                entry.2 = target_px;
            }
            if entry.1.is_none() && svg_rid_opt.is_some() {
                entry.1 = svg_rid_opt;
            }
        }

        let mut decoded_media = HashMap::with_capacity(max_px_by_key.len());
        for (key, (primary_rid, svg_rid_opt, target_px)) in max_px_by_key {
            let mut decoded = None;
            if let Some(ref sr) = svg_rid_opt {
                if let Some((_, svg_target)) = ctx.slide_rels.get(sr) {
                    if let Some(svg_bytes) = self.package.get_part(svg_target) {
                        decoded = decode_image_rgba_sized(&svg_bytes, target_px);
                    }
                }
            }
            if decoded.is_none() && !primary_rid.is_empty() {
                if let Some((_, target_path)) = ctx.slide_rels.get(&primary_rid) {
                    if let Some(bytes) = self.package.get_part(target_path) {
                        decoded = decode_image_rgba_sized(&bytes, target_px);
                    }
                }
            }
            if let Some(img) = decoded {
                decoded_media.insert(key, img);
            }
        }
        Ok(decoded_media)
    }

    pub(crate) fn ensure_live_slide_doc(&self, index: usize) -> Result<(), EngineError> {
        if self.live_slide_docs.borrow().contains_key(&index) {
            return Ok(());
        }
        let slide_path = self
            .slide_paths
            .get(index)
            .ok_or(EngineError::InvalidSlideIndex(index))?;
        let slide_xml = self.package.get_part_str(slide_path)?;
        let doc = parse_xml(slide_xml)?;
        let dirty_snapshot: Vec<usize> = self
            .dirty_slide_xml
            .borrow()
            .iter()
            .filter_map(|(&k, &v)| if v { Some(k) } else { None })
            .collect();
        let mut docs = self.live_slide_docs.borrow_mut();
        if docs.len() >= self.max_cached_slides {
            if let Some(&evict_k) = docs
                .keys()
                .find(|&&k| k != index && !dirty_snapshot.contains(&k))
            {
                docs.remove(&evict_k);
            }
        }
        docs.insert(index, doc);
        Ok(())
    }

    pub(crate) fn flush_dirty_slide_docs(&mut self) {
        let dirty_indices: Vec<usize> = self
            .dirty_slide_xml
            .borrow()
            .iter()
            .filter_map(|(&idx, &d)| if d { Some(idx) } else { None })
            .collect();
        if dirty_indices.is_empty() {
            return;
        }
        let docs = self.live_slide_docs.borrow();
        for idx in dirty_indices {
            if let (Some(slide_path), Some(doc)) = (self.slide_paths.get(idx), docs.get(&idx)) {
                self.package
                    .set_part(slide_path, serialize_xml(doc).into_bytes());
            }
        }
        self.dirty_slide_xml.borrow_mut().clear();
    }

    pub(crate) fn resolve_slide_raw_xml_hash(
        &self,
        index: usize,
    ) -> Result<HashMap<u32, u64>, EngineError> {
        self.ensure_live_slide_doc(index)?;
        let slide_path = self
            .slide_paths
            .get(index)
            .ok_or(EngineError::InvalidSlideIndex(index))?;
        let docs = self.live_slide_docs.borrow();
        let doc = docs
            .get(&index)
            .ok_or(EngineError::InvalidSlideIndex(index))?;
        let mut map = HashMap::new();
        if let Some(sp_tree) = doc
            .root
            .find_child("cSld")
            .and_then(|c| c.find_child("spTree"))
        {
            hash_shapes_in_element(
                sp_tree,
                &self.package,
                &read_rels_map(&self.package, slide_path),
                &mut map,
            );
        }
        Ok(map)
    }

    pub fn query(&self, slide_index: usize) -> SlideQueryBuilder<'_> {
        SlideQueryBuilder::new(self, slide_index)
    }

    pub(crate) fn get_cached_slide_context(
        &self,
        index: usize,
    ) -> Result<Arc<SlideContextData>, EngineError> {
        if let Some(hit) = self.slide_cache.borrow().get(&index) {
            return Ok(Arc::clone(hit));
        }
        let built = Arc::new(self.parse_slide_context(index)?);
        let mut cache = self.slide_cache.borrow_mut();
        if cache.len() >= self.max_cached_slides {
            if let Some(&evict_k) = cache.keys().find(|&&k| k != index) {
                cache.remove(&evict_k);
            }
        }
        cache.insert(index, Arc::clone(&built));
        Ok(built)
    }

    pub(crate) fn invalidate_part_cache(&self, part_path: &str) {
        if let Some(idx) = self.slide_paths.iter().position(|p| p == part_path) {
            self.slide_cache.borrow_mut().remove(&idx);
            self.live_slide_docs.borrow_mut().remove(&idx);
            self.dirty_slide_xml.borrow_mut().remove(&idx);
        } else {
            self.slide_cache.borrow_mut().clear();
            self.live_slide_docs.borrow_mut().clear();
            self.dirty_slide_xml.borrow_mut().clear();
        }
    }

    fn resolve_smartart_node(
        &self,
        sa: &RawSmartArtRef,
        slide_rels: &BTreeMap<String, (String, String)>,
        theme: &ThemePalette,
        color_map: &BTreeMap<String, String>,
    ) -> Option<RawSceneNode> {
        let dm_path = sa
            .dm_rel_id
            .as_deref()
            .and_then(|rid| slide_rels.get(rid))
            .map(|(_, t)| t.clone())
            .or_else(|| find_related_by_suffix(slide_rels, "/diagramData"));

        let mut candidate_drawing_paths: Vec<String> = Vec::new();
        if let Some(ref dr_rid) = sa.drawing_rel_id {
            if let Some((_, target)) = slide_rels.get(dr_rid) {
                candidate_drawing_paths.push(target.clone());
            }
        }
        if let Some(ref dp) = dm_path {
            if let Some(num) = extract_trailing_digits(dp) {
                let paired = format!("ppt/diagrams/drawing{}.xml", num);
                if !candidate_drawing_paths.contains(&paired) {
                    candidate_drawing_paths.push(paired);
                }
            }
        }
        if let Some(any_drw) = find_related_by_suffix(slide_rels, "/diagramDrawing") {
            if !candidate_drawing_paths.contains(&any_drw) {
                candidate_drawing_paths.push(any_drw);
            }
        }

        for drw_path in &candidate_drawing_paths {
            if let Ok(drw_xml) = self.package.get_part_str(drw_path) {
                if let Ok(drw_doc) = parse_xml(drw_xml) {
                    if let Some(grp) = parse_smartart_dsp_drawing(
                        &drw_doc.root,
                        sa.id,
                        &sa.name,
                        sa.flags,
                        sa.xfrm,
                        theme,
                        color_map,
                    ) {
                        return Some(RawSceneNode::Group(grp));
                    }
                }
            }
        }

        let lo_doc = sa
            .lo_rel_id
            .as_deref()
            .and_then(|rid| slide_rels.get(rid))
            .map(|(_, t)| t.clone())
            .or_else(|| find_related_by_suffix(slide_rels, "/diagramLayout"))
            .and_then(|p| self.package.get_part_str(&p).ok())
            .and_then(|x| parse_xml(x).ok());
        let cs_doc = sa
            .cs_rel_id
            .as_deref()
            .and_then(|rid| slide_rels.get(rid))
            .map(|(_, t)| t.clone())
            .or_else(|| find_related_by_suffix(slide_rels, "/diagramColors"))
            .and_then(|p| self.package.get_part_str(&p).ok())
            .and_then(|x| parse_xml(x).ok());

        if let Some(ref dp) = dm_path {
            if let Ok(dm_xml) = self.package.get_part_str(dp) {
                if let Ok(dm_doc) = parse_xml(dm_xml) {
                    if let Some(grp) = pptx5_layout::compile_smartart_diagram(
                        &dm_doc.root,
                        lo_doc.as_ref().map(|d| &d.root),
                        cs_doc.as_ref().map(|d| &d.root),
                        sa.id,
                        &sa.name,
                        sa.flags,
                        sa.xfrm,
                        theme,
                        color_map,
                    ) {
                        return Some(RawSceneNode::Group(grp));
                    }
                    if let Some(grp) = synthesize_smartart_from_data_model(
                        &dm_doc.root,
                        sa.id,
                        &sa.name,
                        sa.flags,
                        sa.xfrm,
                        theme,
                        color_map,
                    ) {
                        return Some(RawSceneNode::Group(grp));
                    }
                }
            }
        }

        None
    }

    fn materialize_smartart_tree(
        &self,
        nodes: Vec<RawSceneNode>,
        slide_rels: &BTreeMap<String, (String, String)>,
        theme: &ThemePalette,
        color_map: &BTreeMap<String, String>,
    ) -> Vec<RawSceneNode> {
        let mut out = Vec::with_capacity(nodes.len());
        for node in nodes {
            match node {
                RawSceneNode::SmartArt(sa) => {
                    if let Some(expanded) =
                        self.resolve_smartart_node(&sa, slide_rels, theme, color_map)
                    {
                        out.push(expanded);
                    } else {
                        out.push(RawSceneNode::SmartArt(sa));
                    }
                }
                RawSceneNode::Group(mut grp) => {
                    grp.children =
                        self.materialize_smartart_tree(grp.children, slide_rels, theme, color_map);
                    out.push(RawSceneNode::Group(grp));
                }
                other => out.push(other),
            }
        }
        out
    }

    fn parse_slide_context(&self, index: usize) -> Result<SlideContextData, EngineError> {
        let slide_path = self
            .slide_paths
            .get(index)
            .ok_or(EngineError::InvalidSlideIndex(index))?
            .clone();
        self.ensure_live_slide_doc(index)?;
        let live_docs_guard = self.live_slide_docs.borrow();
        let slide_doc = live_docs_guard
            .get(&index)
            .ok_or(EngineError::InvalidSlideIndex(index))?;
        let slide_rels = read_rels_map(&self.package, &slide_path);
        let mut diagnostics = Vec::new();

        let layout_path = find_related_by_suffix(&slide_rels, "/slideLayout");
        if layout_path.is_none() {
            diagnostics.push(Diagnostic {
                code: DiagCode::BrokenPlaceholderChain,
                severity: DiagSeverity::Warning,
                part_path: slide_path.clone(),
                shape_id: None,
                message: "slide has no slideLayout relationship".to_string(),
                hint: "Add a slideLayout relationship in ppt/slides/_rels/slideN.xml.rels",
            });
        }
        let layout_doc = layout_path
            .as_deref()
            .and_then(|p| self.package.get_part_str(p).ok())
            .and_then(|s| parse_xml(s).ok());
        let layout_rels = layout_path
            .as_deref()
            .map(|p| read_rels_map(&self.package, p))
            .unwrap_or_default();

        let master_path = find_related_by_suffix(&layout_rels, "/slideMaster");
        let master_doc = master_path
            .as_deref()
            .and_then(|p| self.package.get_part_str(p).ok())
            .and_then(|s| parse_xml(s).ok());
        let master_rels = master_path
            .as_deref()
            .map(|p| read_rels_map(&self.package, p))
            .unwrap_or_default();

        let mut slide_rels = slide_rels;
        for (k, v) in &master_rels {
            slide_rels.insert(format!("master::{}", k), v.clone());
        }
        for (k, v) in &layout_rels {
            slide_rels.insert(format!("layout::{}", k), v.clone());
        }

        let theme_path = find_related_by_suffix(&master_rels, "/theme")
            .or_else(|| find_related_by_suffix(&layout_rels, "/theme"))
            .or_else(|| find_related_by_suffix(&slide_rels, "/theme"));
        let mut theme = theme_path
            .as_deref()
            .and_then(|p| self.package.get_part_str(p).ok())
            .and_then(|s| parse_xml(s).ok())
            .map(|d| ThemePalette::from_theme_xml(&d.root))
            .unwrap_or_default();
        if let Some(ovr_p) = find_related_by_suffix(&layout_rels, "/themeOverride") {
            if let Ok(ovr_xml) = self.package.get_part_str(&ovr_p) {
                if let Ok(ovr_doc) = parse_xml(ovr_xml) {
                    theme.apply_theme_override(&ovr_doc.root);
                }
            }
        }
        if let Some(ovr_p) = find_related_by_suffix(&slide_rels, "/themeOverride") {
            if let Ok(ovr_xml) = self.package.get_part_str(&ovr_p) {
                if let Ok(ovr_doc) = parse_xml(ovr_xml) {
                    theme.apply_theme_override(&ovr_doc.root);
                }
            }
        }

        let master_clr_map = parse_color_map(
            master_doc
                .as_ref()
                .and_then(|d| d.root.find_child("clrMap")),
        );
        let layout_clr_map = apply_color_map_override(
            &master_clr_map,
            layout_doc
                .as_ref()
                .and_then(|d| d.root.find_child("clrMapOvr")),
        );
        let color_map =
            apply_color_map_override(&layout_clr_map, slide_doc.root.find_child("clrMapOvr"));

        let default_text_style = self
            .raw_default_text_style
            .as_ref()
            .map(|el| NineLevelStyleSheet::from_style_container(Some(el), &theme, &color_map));
        let master_tx_styles = master_doc
            .as_ref()
            .map(|d| MasterTextStyles::from_master_xml(&d.root, &theme, &color_map));

        let master_shapes = master_doc
            .as_ref()
            .map(|d| extract_flat_placeholders(d, &theme, &master_clr_map))
            .unwrap_or_default();
        let layout_shapes = layout_doc
            .as_ref()
            .map(|d| extract_flat_placeholders(d, &theme, &layout_clr_map))
            .unwrap_or_default();

        let slide_show_master = slide_doc.root.attr_bool("showMasterSp").unwrap_or(true);
        let layout_show_master = layout_doc
            .as_ref()
            .map(|d| d.root.attr_bool("showMasterSp").unwrap_or(true))
            .unwrap_or(true);

        let mut combined_raw_tree: Vec<RawSceneNode> = Vec::new();

        let resolved_bg_fill = extract_bg_fill(&slide_doc.root, &theme, &color_map)
            .or_else(|| {
                layout_doc.as_ref().and_then(|d| {
                    let mut f = extract_bg_fill(&d.root, &theme, &layout_clr_map)?;
                    f.prefix_rel_ids("layout");
                    Some(f)
                })
            })
            .or_else(|| {
                master_doc.as_ref().and_then(|d| {
                    let mut f = extract_bg_fill(&d.root, &theme, &master_clr_map)?;
                    f.prefix_rel_ids("master");
                    Some(f)
                })
            });

        let default_bg = theme
            .resolve_slot("bg1", &color_map)
            .unwrap_or(RgbColor::WHITE);

        let background_fill = resolved_bg_fill
            .clone()
            .unwrap_or_else(|| FillStyle::solid_opaque(default_bg));
        let background = match resolved_bg_fill {
            Some(FillStyle::Solid { color, alpha: 255 }) => color,
            Some(FillStyle::None) | None => default_bg,
            Some(rich_bg) => {
                let mut bg_mask = PropMask::default();
                bg_mask.set(PropMask::XFRM | PropMask::GEOM | PropMask::FILL | PropMask::STROKE);
                let mut bg_flags = ShapeFlags::default();
                bg_flags.set(ShapeFlags::NO_STROKE, true);
                bg_flags.set(ShapeFlags::IS_TEMPLATE_BG, true);
                combined_raw_tree.push(RawSceneNode::Leaf(RawShapeStyle {
                    id: 0xFFFF_FFFE,
                    name: "__slide_bg__".to_string(),
                    prop_mask: bg_mask,
                    flags: bg_flags,
                    placeholder: None,
                    xfrm: Some(Transform2D {
                        x: Emu(0),
                        y: Emu(0),
                        cx: self.slide_width,
                        cy: self.slide_height,
                        rot: Angle60k(0),
                        flip_h: false,
                        flip_v: false,
                    }),
                    geom: Some(GeometrySource::Preset {
                        preset: PresetId::RECT,
                        adjustments: Vec::new(),
                    }),
                    fill: Some(rich_bg),
                    stroke: None,
                    shadow: None,
                    extra_effects: ExtraShapeEffects::default(),
                    style_font_color: None,
                    style_font_family: None,
                    body_props: None,
                    lst_style: None,
                    paragraphs: Vec::new(),
                }));
                default_bg
            }
        };

        if slide_show_master && layout_show_master {
            if let Some(ref md) = master_doc {
                combined_raw_tree.extend(parse_non_placeholder_template_nodes(
                    &md.root,
                    &theme,
                    &master_clr_map,
                    "master",
                    0x8000_0000,
                ));
            }
        }
        if slide_show_master {
            if let Some(ref ld) = layout_doc {
                combined_raw_tree.extend(parse_non_placeholder_template_nodes(
                    &ld.root,
                    &theme,
                    &layout_clr_map,
                    "layout",
                    0x4000_0000,
                ));
            }
        }

        let mut header_footer = HeaderFooterVisibility::ALL_VISIBLE;
        if let Some(ref md) = master_doc {
            header_footer = parse_hf_from_root(&md.root, header_footer);
        }
        if let Some(ref ld) = layout_doc {
            header_footer = parse_hf_from_root(&ld.root, header_footer);
        }
        header_footer = parse_hf_from_root(&slide_doc.root, header_footer);

        let template_tree =
            self.materialize_smartart_tree(combined_raw_tree, &slide_rels, &theme, &color_map);
        let slide_raw_tree = slide_doc
            .root
            .find_child("cSld")
            .and_then(|c| c.find_child("spTree"))
            .map(|sp_tree| {
                filter_nodes_by_hf(
                    parse_scene_tree_children(sp_tree, &theme, &color_map),
                    header_footer,
                )
            })
            .unwrap_or_default();
        let tree = self.materialize_smartart_tree(slide_raw_tree, &slide_rels, &theme, &color_map);

        let mut chart_refs = Vec::new();
        collect_chart_refs(&tree, &mut chart_refs);
        let mut chart_models = HashMap::new();
        for (shape_id, rid) in chart_refs {
            if rid.is_empty() {
                continue;
            }
            if chart_models.contains_key(&rid) {
                continue;
            }
            match slide_rels.get(&rid) {
                Some((_, target_path)) => match self.package.get_part_str(target_path) {
                    Ok(chart_xml) => {
                        if let Ok(chart_doc) = parse_xml(chart_xml) {
                            if let Some(model) =
                                parse_chart_space_xml(&chart_doc.root, &theme, &color_map)
                            {
                                chart_models.insert(rid, model);
                            }
                        }
                    }
                    Err(_) => {
                        diagnostics.push(Diagnostic {
                            code: DiagCode::MissingRelationship,
                            severity: DiagSeverity::Warning,
                            part_path: slide_path.clone(),
                            shape_id: Some(shape_id),
                            message: format!("missing chart part {}", target_path),
                            hint: "Ensure c:chart relationship target exists in ppt/charts/",
                        });
                    }
                },
                None => {
                    diagnostics.push(Diagnostic {
                        code: DiagCode::MissingRelationship,
                        severity: DiagSeverity::Warning,
                        part_path: slide_path.clone(),
                        shape_id: Some(shape_id),
                        message: format!("missing chart relationship {}", rid),
                        hint: "Ensure c:chart r:id points to a Relationship in slide rels",
                    });
                }
            }
        }

        Ok(SlideContextData {
            slide_number: (index + 1) as u32,
            slide_path,
            slide_rels,
            chart_models,
            background,
            background_fill,
            theme,
            color_map,
            default_text_style,
            master_tx_styles,
            template_tree,
            tree,
            header_footer,
            layout_shapes,
            master_shapes,
            diagnostics,
        })
    }

    pub(crate) fn execute_render_query(
        &self,
        index: usize,
        query: &SceneQuery,
    ) -> Result<QueryOutput, EngineError> {
        let ctx = self.get_cached_slide_context(index)?;
        Ok(self.run_render_query_with_ctx(&ctx, query))
    }

    fn run_render_query_with_ctx(&self, ctx: &SlideContextData, query: &SceneQuery) -> QueryOutput {
        if ctx.template_tree.is_empty() || query.shape_id_filter.is_some() {
            return self.run_query_with_ctx(ctx, query);
        }
        let mut combined = Vec::with_capacity(ctx.template_tree.len() + ctx.tree.len());
        combined.extend(ctx.template_tree.iter().cloned());
        combined.extend(ctx.tree.iter().cloned());
        let mut fonts = self.font_registry.borrow_mut();
        let mut tctx = TextQueryContext {
            slide_number: ctx.slide_number,
            default_text_style: ctx.default_text_style.as_ref(),
            master_tx_styles: ctx.master_tx_styles.as_ref(),
            slide_rels: Some(&ctx.slide_rels),
            chart_models: Some(&ctx.chart_models),
            table_styles: self.raw_table_styles.as_ref(),
            theme: Some(&ctx.theme),
            color_map: Some(&ctx.color_map),
            theme_minor_font: &ctx.theme.minor_font,
            theme_major_font: &ctx.theme.major_font,
            fonts: &mut fonts,
        };
        execute_hierarchical_query_with_text(
            (self.slide_width, self.slide_height),
            &combined,
            &ctx.layout_shapes,
            &ctx.master_shapes,
            query,
            Some(&mut tctx),
        )
    }

    fn run_query_with_ctx(&self, ctx: &SlideContextData, query: &SceneQuery) -> QueryOutput {
        let mut fonts = self.font_registry.borrow_mut();
        let mut tctx = TextQueryContext {
            slide_number: ctx.slide_number,
            default_text_style: ctx.default_text_style.as_ref(),
            master_tx_styles: ctx.master_tx_styles.as_ref(),
            slide_rels: Some(&ctx.slide_rels),
            chart_models: Some(&ctx.chart_models),
            table_styles: self.raw_table_styles.as_ref(),
            theme: Some(&ctx.theme),
            color_map: Some(&ctx.color_map),
            theme_minor_font: &ctx.theme.minor_font,
            theme_major_font: &ctx.theme.major_font,
            fonts: &mut fonts,
        };
        execute_hierarchical_query_with_text(
            (self.slide_width, self.slide_height),
            &ctx.tree,
            &ctx.layout_shapes,
            &ctx.master_shapes,
            query,
            Some(&mut tctx),
        )
    }

    pub fn execute_query(
        &self,
        index: usize,
        query: &SceneQuery,
    ) -> Result<QueryOutput, EngineError> {
        let ctx = self.get_cached_slide_context(index)?;
        Ok(self.run_query_with_ctx(&ctx, query))
    }

    pub fn resolve_slide(&self, index: usize) -> Result<ResolvedSlide, EngineError> {
        let ctx = self.get_cached_slide_context(index)?;
        let mut diags = ctx.diagnostics.clone();
        let out = self.run_query_with_ctx(&ctx, &SceneQuery::full_render());

        for node in &out.nodes {
            if let FillStyle::Blip(ref b) = node.fill {
                if !ctx.slide_rels.contains_key(&b.rel_id) {
                    diags.push(Diagnostic {
                        code: DiagCode::MissingRelationship,
                        severity: DiagSeverity::Warning,
                        part_path: ctx.slide_path.clone(),
                        shape_id: Some(node.id),
                        message: format!("missing blip relationship {}", b.rel_id),
                        hint: "Ensure r:embed points to an existing Relationship Id in slide rels",
                    });
                }
            }
        }

        Ok(ResolvedSlide {
            index,
            part_path: ctx.slide_path.clone(),
            width: self.slide_width,
            height: self.slide_height,
            background: ctx.background,
            background_fill: ctx.background_fill.clone(),
            nodes: out.nodes,
            arena: out.arena,
            explain: out.explain,
            diagnostics: diags,
        })
    }

    pub fn hit_test(
        &self,
        slide_index: usize,
        world_x: Emu,
        world_y: Emu,
    ) -> Result<Option<HitTestMatch>, EngineError> {
        let eps = 25_400i64;
        let out = self
            .query(slide_index)
            .in_rect_emu(world_x.0 - eps, world_y.0 - eps, eps * 2, eps * 2)
            .hit_test_mode()
            .run()?;
        Ok(hit_test_compiled_scene(
            &out.nodes, &out.arena, world_x.0, world_y.0,
        ))
    }

    pub fn build_spatial_index(
        &self,
        slide_index: usize,
    ) -> Result<MortonSpatialIndex, EngineError> {
        let out = self.query(slide_index).bounds_only().run()?;
        Ok(MortonSpatialIndex::build(
            (self.slide_width, self.slide_height),
            &out.nodes,
        ))
    }

    pub fn render_slide_svg(&self, index: usize) -> Result<String, EngineError> {
        let ctx = self.get_cached_slide_context(index)?;
        let out = self.run_render_query_with_ctx(&ctx, &SceneQuery::full_render());
        let mut raw_media = HashMap::new();
        let mut svg_rids: Vec<(String, Option<String>)> = Vec::new();
        if let FillStyle::Blip(ref b) = ctx.background_fill {
            svg_rids.push((b.rel_id.clone(), b.svg_rel_id.clone()));
        }
        for node in &out.nodes {
            if let FillStyle::Blip(ref b) = node.fill {
                svg_rids.push((b.rel_id.clone(), b.svg_rel_id.clone()));
            }
            if let Some(ref tl) = node.text_layout {
                for pb in &tl.pic_bullets {
                    svg_rids.push((pb.rel_id.clone(), None));
                }
            }
            if let Some(ref tbl) = node.table {
                if let FillStyle::Blip(ref b) = tbl.table_bg {
                    svg_rids.push((b.rel_id.clone(), b.svg_rel_id.clone()));
                }
                for cell in &tbl.cells {
                    if let FillStyle::Blip(ref b) = cell.fill {
                        svg_rids.push((b.rel_id.clone(), b.svg_rel_id.clone()));
                    }
                    if let Some(ref tl) = cell.text_layout {
                        for pb in &tl.pic_bullets {
                            svg_rids.push((pb.rel_id.clone(), None));
                        }
                    }
                }
            }
        }
        for (primary_rid, svg_rid_opt) in svg_rids {
            let key = if !primary_rid.is_empty() {
                primary_rid.clone()
            } else if let Some(ref sr) = svg_rid_opt {
                sr.clone()
            } else {
                continue;
            };
            if raw_media.contains_key(&key) {
                continue;
            }
            let chosen_rid = svg_rid_opt
                .as_ref()
                .filter(|sr| ctx.slide_rels.contains_key(*sr))
                .unwrap_or(&primary_rid);
            if let Some((_, target_path)) = ctx.slide_rels.get(chosen_rid) {
                if let Some(bytes) = self.package.get_part(target_path) {
                    let lower = target_path.to_ascii_lowercase();
                    if lower.ends_with(".emf")
                        || lower.ends_with(".wmf")
                        || lower.ends_with(".tif")
                        || lower.ends_with(".tiff")
                    {
                        if let Some(dec) = decode_image_rgba_sized(&bytes, 1024) {
                            if let Ok(png_bytes) =
                                encode_png_rgba(dec.width, dec.height, &dec.pixels)
                            {
                                raw_media.insert(key, ("image/png".to_string(), png_bytes));
                                continue;
                            }
                        }
                    }
                    raw_media.insert(
                        key,
                        (mime_for_media_path(target_path).to_string(), bytes.to_vec()),
                    );
                }
            }
        }
        Ok(svg_writer::render_compiled_scene_to_svg(
            (self.slide_width, self.slide_height),
            ctx.background,
            &out.nodes,
            &out.arena,
            &raw_media,
        ))
    }

    pub fn render_slide_png(&self, index: usize, dpi: f64) -> Result<Vec<u8>, EngineError> {
        let surface = self.render_slide_raster(index, dpi)?;
        Ok(surface.to_png_bytes()?)
    }

    pub fn render_slide_raster(
        &self,
        index: usize,
        dpi: f64,
    ) -> Result<RasterSurface, EngineError> {
        let ctx = self.get_cached_slide_context(index)?;
        let out = self.run_render_query_with_ctx(&ctx, &SceneQuery::full_render());
        let decoded_media = self.decode_slide_media_for_nodes(&ctx, &out.nodes, dpi)?;
        let bg_shader = pptx5_raster::SlideBackgroundShader::new(
            ctx.background_fill.clone(),
            ctx.background,
            self.slide_width,
            self.slide_height,
        );
        Ok(rasterize_compiled_scene_with_bg_shader(
            (self.slide_width, self.slide_height),
            &bg_shader,
            &out.nodes,
            &out.arena,
            &decoded_media,
            dpi,
        ))
    }

    pub fn apply(&mut self, cmd: EditCommand) -> Result<(), EngineError> {
        self.apply_batch(std::slice::from_ref(&cmd))
    }

    pub fn apply_patch(&mut self, patch: ShapePatchBuilder) -> Result<(), EngineError> {
        let cmds = patch.into_commands();
        self.apply_batch(&cmds)
    }

    pub fn apply_table(&mut self, table: TableBuilder) -> Result<(), EngineError> {
        self.apply(table.into_command())
    }

    pub fn apply_table_cell_patch(
        &mut self,
        patch: TableCellPatchBuilder,
    ) -> Result<(), EngineError> {
        self.apply(patch.into_command())
    }

    pub fn apply_chart(&mut self, chart: ChartBuilder) -> Result<(), EngineError> {
        self.apply(chart.into_command())
    }

    pub fn apply_chart_value_patch(
        &mut self,
        patch: ChartValuePatchBuilder,
    ) -> Result<(), EngineError> {
        self.apply(patch.into_command())
    }

    fn sync_cached_shapes_from_elements<'a, I>(&self, slide_idx: usize, pairs: I)
    where
        I: IntoIterator<Item = (u32, &'a XmlElement)>,
    {
        let mut cache = self.slide_cache.borrow_mut();
        let rc_ctx = match cache.get_mut(&slide_idx) {
            Some(c) => c,
            None => return,
        };
        let ctx = Arc::make_mut(rc_ctx);
        for (sid, xml_el) in pairs {
            let updated_node = match xml_el.local_name() {
                "sp" | "cxnSp" | "pic" => {
                    parse_leaf_shape(xml_el, &ctx.theme, &ctx.color_map).map(RawSceneNode::Leaf)
                }
                "graphicFrame" => parse_graphic_frame(xml_el, &ctx.theme, &ctx.color_map),
                _ => None,
            };
            match updated_node {
                Some(node) => {
                    if !replace_raw_node_by_id(&mut ctx.tree, sid, node) {
                        cache.remove(&slide_idx);
                        return;
                    }
                }
                None => {
                    cache.remove(&slide_idx);
                    return;
                }
            }
        }
    }

    pub fn apply_batch(&mut self, cmds: &[EditCommand]) -> Result<(), EngineError> {
        if cmds.is_empty() {
            return Ok(());
        }
        let slide_idx = cmds[0].slide_index();
        let slide_path = self
            .slide_paths
            .get(slide_idx)
            .ok_or(EngineError::InvalidSlideIndex(slide_idx))?
            .clone();

        for cmd in cmds {
            if cmd.slide_index() != slide_idx {
                return Err(EngineError::MissingStructure(
                    "apply_batch requires commands on the same slide",
                ));
            }
        }

        let all_in_slide_leaf_or_table = cmds.iter().all(|c| {
            !matches!(
                c,
                EditCommand::AddTable { .. }
                    | EditCommand::AddChart { .. }
                    | EditCommand::PatchChartValue { .. }
            )
        });

        if all_in_slide_leaf_or_table {
            self.ensure_live_slide_doc(slide_idx)?;
            let mut deltas: Vec<ShapeXmlDelta> = Vec::with_capacity(cmds.len());
            {
                let mut docs = self.live_slide_docs.borrow_mut();
                let doc = docs
                    .get_mut(&slide_idx)
                    .ok_or(EngineError::InvalidSlideIndex(slide_idx))?;
                let sp_tree = doc
                    .root
                    .find_child_mut("cSld")
                    .and_then(|c| c.find_child_mut("spTree"))
                    .ok_or(EngineError::MissingStructure("missing p:spTree"))?;

                for cmd in cmds {
                    let sid = cmd.shape_id();
                    if find_shape_recursive_ref(sp_tree, sid).is_none() {
                        return Err(EngineError::ShapeNotFound(sid));
                    }
                }

                for cmd in cmds {
                    let sid = cmd.shape_id();
                    let target_sp = find_shape_recursive_mut(sp_tree, sid)
                        .ok_or(EngineError::ShapeNotFound(sid))?;
                    if let Some(existing) = deltas.iter_mut().find(|d| d.shape_id == sid) {
                        apply_cmd_to_element(target_sp, cmd)?;
                        existing.after_el = target_sp.clone();
                    } else {
                        let before_el = target_sp.clone();
                        apply_cmd_to_element(target_sp, cmd)?;
                        let after_el = target_sp.clone();
                        deltas.push(ShapeXmlDelta {
                            shape_id: sid,
                            before_el,
                            after_el,
                        });
                    }
                }
            }
            let was_dirty_before = self
                .dirty_slide_xml
                .borrow()
                .get(&slide_idx)
                .copied()
                .unwrap_or(false);
            self.sync_cached_shapes_from_elements(
                slide_idx,
                deltas.iter().map(|d| (d.shape_id, &d.after_el)),
            );
            self.dirty_slide_xml.borrow_mut().insert(slide_idx, true);
            self.push_undo_entry(UndoEntry::FastSlideShapes {
                slide_index: slide_idx,
                was_dirty_before,
                deltas,
            });
            self.redo_stack.clear();
            return Ok(());
        }

        self.flush_dirty_slide_docs();

        let mut tx = PartTransaction::new();
        let slide_before = self
            .package
            .get_part(&slide_path)
            .ok_or_else(|| EngineError::Opc(OpcError::PartNotFound(slide_path.clone())))?
            .to_vec();
        let slide_before_str = std::str::from_utf8(&slide_before)
            .map_err(|_| EngineError::MissingStructure("non-utf8 slide xml"))?;
        let mut doc = parse_xml(slide_before_str)?;

        let mut live_rels = read_rels_map(&self.package, &slide_path);

        for cmd in cmds {
            match *cmd {
                EditCommand::AddTable {
                    shape_id, ref spec, ..
                } => {
                    let sp_tree = doc
                        .root
                        .find_child_mut("cSld")
                        .and_then(|c| c.find_child_mut("spTree"))
                        .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
                    let gf_el = build_table_graphic_frame_xml(shape_id, spec);
                    sp_tree.children.push(XmlNode::Element(gf_el));
                }
                EditCommand::AddChart {
                    shape_id, ref spec, ..
                } => {
                    let chart_idx = next_available_chart_index(&self.package, &tx);
                    let chart_part_path = format!("ppt/charts/chart{}.xml", chart_idx);
                    let rel_target = format!("../charts/chart{}.xml", chart_idx);
                    let rid = append_slide_relationship(
                        &self.package,
                        &mut tx,
                        &slide_path,
                        &mut live_rels,
                        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart",
                        &rel_target,
                        &chart_part_path,
                    )?;
                    ensure_chart_content_type(&self.package, &mut tx, &chart_part_path)?;
                    let mut chart_doc = build_chart_space_document(spec);
                    let xlsx_part_path =
                        format!("ppt/embeddings/Microsoft_Excel_Worksheet{}.xlsx", chart_idx);
                    let xlsx_bytes = sync_chart_doc_to_xlsx_bytes(&chart_doc.root)?;
                    tx.write_part(&self.package, &xlsx_part_path, xlsx_bytes);
                    let chart_rels_xml = format!(
                        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n  <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/package\" Target=\"../embeddings/Microsoft_Excel_Worksheet{}.xlsx\"/>\n</Relationships>",
                        chart_idx
                    );
                    tx.write_part(
                        &self.package,
                        &rels_path_for(&chart_part_path),
                        chart_rels_xml.into_bytes(),
                    );
                    let mut ext_data = XmlElement::new("c:externalData");
                    ext_data.set_attr("r:id", "rId1");
                    ext_data
                        .children
                        .push(XmlNode::Element(c_val_el("c:autoUpdate", "0")));
                    chart_doc.root.children.push(XmlNode::Element(ext_data));
                    canonicalize_ooxml_element(&mut chart_doc.root);
                    let chart_bytes = serialize_xml(&chart_doc).into_bytes();
                    tx.write_part(&self.package, &chart_part_path, chart_bytes);

                    let sp_tree = doc
                        .root
                        .find_child_mut("cSld")
                        .and_then(|c| c.find_child_mut("spTree"))
                        .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
                    let gf_el = build_chart_graphic_frame_xml(shape_id, spec, &rid);
                    sp_tree.children.push(XmlNode::Element(gf_el));
                }
                EditCommand::PatchChartValue {
                    shape_id,
                    ref patch,
                    ..
                } => {
                    let sp_tree = doc
                        .root
                        .find_child_mut("cSld")
                        .and_then(|c| c.find_child_mut("spTree"))
                        .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
                    let gf = find_shape_recursive_mut(sp_tree, shape_id)
                        .ok_or(EngineError::ShapeNotFound(shape_id))?;
                    let rid = extract_chart_rel_id(gf)
                        .ok_or(EngineError::MissingStructure("target is not a c:chart"))?;
                    let (_, chart_part_path) = live_rels
                        .get(&rid)
                        .cloned()
                        .ok_or(EngineError::MissingStructure("missing chart relationship"))?;
                    let chart_raw = tx
                        .read_current(&self.package, &chart_part_path)
                        .ok_or_else(|| {
                            EngineError::Opc(OpcError::PartNotFound(chart_part_path.clone()))
                        })?
                        .to_vec();
                    let chart_str = std::str::from_utf8(&chart_raw)
                        .map_err(|_| EngineError::MissingStructure("non-utf8 chart xml"))?;
                    let mut chart_doc = parse_xml(chart_str)?;
                    apply_chart_value_patch_to_doc(&mut chart_doc.root, patch)?;
                    let chart_rels_path = rels_path_for(&chart_part_path);
                    if let Some(crels_raw) = tx.read_current(&self.package, &chart_rels_path) {
                        if let Ok(crels_str) = std::str::from_utf8(&crels_raw) {
                            if let Ok(crels_doc) = parse_xml(crels_str) {
                                let mut target_xlsx: Option<String> = None;
                                for rel in crels_doc.root.child_elements() {
                                    if rel.local_name() == "Relationship" {
                                        if let Some(tgt) = rel.attr("Target") {
                                            if tgt.to_ascii_lowercase().ends_with(".xlsx") {
                                                target_xlsx =
                                                    Some(normalize_opc_path(&chart_part_path, tgt));
                                                break;
                                            }
                                        }
                                    }
                                }
                                if let Some(xp) = target_xlsx {
                                    let synced_xlsx =
                                        sync_chart_doc_to_xlsx_bytes(&chart_doc.root)?;
                                    tx.write_part(&self.package, &xp, synced_xlsx);
                                }
                            }
                        }
                    }
                    let updated_chart = serialize_xml(&chart_doc).into_bytes();
                    tx.write_part(&self.package, &chart_part_path, updated_chart);
                }
                ref other_cmd => {
                    let sp_tree = doc
                        .root
                        .find_child_mut("cSld")
                        .and_then(|c| c.find_child_mut("spTree"))
                        .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
                    let target_sp = find_shape_recursive_mut(sp_tree, other_cmd.shape_id())
                        .ok_or_else(|| EngineError::ShapeNotFound(other_cmd.shape_id()))?;
                    apply_cmd_to_element(target_sp, other_cmd)?;
                }
            }
        }

        let slide_after = serialize_xml(&doc).into_bytes();
        tx.write_part(&self.package, &slide_path, slide_after);
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        match self.undo_stack.pop() {
            Some(UndoEntry::FastSlideShapes {
                slide_index,
                was_dirty_before,
                deltas,
            }) => {
                {
                    let mut docs = self.live_slide_docs.borrow_mut();
                    if let Some(doc) = docs.get_mut(&slide_index) {
                        if let Some(sp_tree) = doc
                            .root
                            .find_child_mut("cSld")
                            .and_then(|c| c.find_child_mut("spTree"))
                        {
                            for d in deltas.iter().rev() {
                                if let Some(slot) = find_shape_recursive_mut(sp_tree, d.shape_id) {
                                    *slot = d.before_el.clone();
                                }
                            }
                        }
                    }
                }
                self.sync_cached_shapes_from_elements(
                    slide_index,
                    deltas.iter().map(|d| (d.shape_id, &d.before_el)),
                );
                if was_dirty_before {
                    self.dirty_slide_xml.borrow_mut().insert(slide_index, true);
                } else {
                    self.dirty_slide_xml.borrow_mut().remove(&slide_index);
                }
                self.redo_stack.push(UndoEntry::FastSlideShapes {
                    slide_index,
                    was_dirty_before,
                    deltas,
                });
                true
            }
            Some(UndoEntry::Parts(snaps)) => {
                self.flush_dirty_slide_docs();
                let mut touches_slide_list = false;
                for snap in snaps.iter().rev() {
                    if snap.part_path.contains("presentation.xml")
                        || snap.part_path.starts_with("ppt/slides/")
                    {
                        touches_slide_list = true;
                    }
                    match snap.before {
                        Some(ref bytes) => self.package.set_part(&snap.part_path, bytes.clone()),
                        None => {
                            self.package.remove_part(&snap.part_path);
                        }
                    }
                    self.invalidate_part_cache(&snap.part_path);
                }
                if touches_slide_list {
                    let _ = self.rebuild_slide_paths_from_presentation();
                }
                self.redo_stack.push(UndoEntry::Parts(snaps));
                true
            }
            None => false,
        }
    }

    pub fn redo(&mut self) -> bool {
        match self.redo_stack.pop() {
            Some(UndoEntry::FastSlideShapes {
                slide_index,
                was_dirty_before,
                deltas,
            }) => {
                {
                    let mut docs = self.live_slide_docs.borrow_mut();
                    if let Some(doc) = docs.get_mut(&slide_index) {
                        if let Some(sp_tree) = doc
                            .root
                            .find_child_mut("cSld")
                            .and_then(|c| c.find_child_mut("spTree"))
                        {
                            for d in &deltas {
                                if let Some(slot) = find_shape_recursive_mut(sp_tree, d.shape_id) {
                                    *slot = d.after_el.clone();
                                }
                            }
                        }
                    }
                }
                self.sync_cached_shapes_from_elements(
                    slide_index,
                    deltas.iter().map(|d| (d.shape_id, &d.after_el)),
                );
                self.dirty_slide_xml.borrow_mut().insert(slide_index, true);
                self.push_undo_entry(UndoEntry::FastSlideShapes {
                    slide_index,
                    was_dirty_before,
                    deltas,
                });
                true
            }
            Some(UndoEntry::Parts(snaps)) => {
                self.flush_dirty_slide_docs();
                let mut touches_slide_list = false;
                for snap in &snaps {
                    if snap.part_path.contains("presentation.xml")
                        || snap.part_path.starts_with("ppt/slides/")
                    {
                        touches_slide_list = true;
                    }
                    match snap.after {
                        Some(ref bytes) => self.package.set_part(&snap.part_path, bytes.clone()),
                        None => {
                            self.package.remove_part(&snap.part_path);
                        }
                    }
                    self.invalidate_part_cache(&snap.part_path);
                }
                if touches_slide_list {
                    let _ = self.rebuild_slide_paths_from_presentation();
                }
                self.push_undo_entry(UndoEntry::Parts(snaps));
                true
            }
            None => false,
        }
    }

    pub fn export_pptx(&self) -> Result<Vec<u8>, EngineError> {
        let dirty = self.dirty_slide_xml.borrow();
        if dirty.is_empty() {
            return Ok(self.package.to_bytes()?);
        }
        let docs = self.live_slide_docs.borrow();
        let mut overrides = BTreeMap::new();
        for (&idx, &is_dirty) in dirty.iter() {
            if is_dirty {
                if let (Some(path), Some(doc)) = (self.slide_paths.get(idx), docs.get(&idx)) {
                    overrides.insert(
                        path.trim_start_matches('/').to_string(),
                        serialize_xml(doc).into_bytes(),
                    );
                }
            }
        }
        Ok(self.package.to_bytes_with_overrides(&overrides)?)
    }
}

fn next_available_chart_index(pkg: &OpcPackage, tx: &PartTransaction) -> usize {
    let mut k = 1usize;
    loop {
        let candidate = format!("ppt/charts/chart{}.xml", k);
        if tx.read_current(pkg, &candidate).is_none() {
            return k;
        }
        k += 1;
    }
}

pub(crate) fn append_slide_relationship(
    pkg: &OpcPackage,
    tx: &mut PartTransaction,
    slide_path: &str,
    live_rels: &mut BTreeMap<String, (String, String)>,
    rel_type: &str,
    rel_target: &str,
    normalized_target: &str,
) -> Result<String, EngineError> {
    let rpath = rels_path_for(slide_path);
    let mut doc = match tx.read_current(pkg, &rpath) {
        Some(bytes) => {
            let s = std::str::from_utf8(&bytes)
                .map_err(|_| EngineError::MissingStructure("non-utf8 rels xml"))?;
            parse_xml(s)?
        }
        None => {
            let mut root = XmlElement::new("Relationships");
            root.set_attr(
                "xmlns",
                "http://schemas.openxmlformats.org/package/2006/relationships",
            );
            XmlDocument {
                declaration: Some(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>".to_string(),
                ),
                root,
            }
        }
    };

    let mut idx = 1usize;
    let rid = loop {
        let cand = format!("rId{}", idx);
        if !live_rels.contains_key(&cand) {
            break cand;
        }
        idx += 1;
    };

    let mut rel_el = XmlElement::new("Relationship");
    rel_el.set_attr("Id", rid.clone());
    rel_el.set_attr("Type", rel_type.to_string());
    rel_el.set_attr("Target", rel_target.to_string());
    doc.root.children.push(XmlNode::Element(rel_el));

    let serialized = serialize_xml(&doc).into_bytes();
    tx.write_part(pkg, &rpath, serialized);
    live_rels.insert(
        rid.clone(),
        (rel_type.to_string(), normalized_target.to_string()),
    );
    Ok(rid)
}

fn ensure_chart_content_type(
    pkg: &OpcPackage,
    tx: &mut PartTransaction,
    chart_part_path: &str,
) -> Result<(), EngineError> {
    let ct_path = "[Content_Types].xml";
    let raw = match tx.read_current(pkg, ct_path) {
        Some(b) => b.to_vec(),
        None => return Ok(()),
    };
    let s = std::str::from_utf8(&raw)
        .map_err(|_| EngineError::MissingStructure("non-utf8 [Content_Types].xml"))?;
    let mut doc = parse_xml(s)?;
    let part_name = format!("/{}", chart_part_path);
    let exists = doc.root.child_elements().any(|el| {
        el.local_name() == "Override"
            && el
                .attr("PartName")
                .map_or(false, |v| v.eq_ignore_ascii_case(&part_name))
    });
    let has_xlsx_default = doc.root.child_elements().any(|el| {
        el.local_name() == "Default"
            && el
                .attr("Extension")
                .map_or(false, |v| v.eq_ignore_ascii_case("xlsx"))
    });
    let mut dirty_ct = false;
    if !has_xlsx_default {
        let mut def_xlsx = XmlElement::new("Default");
        def_xlsx.set_attr("Extension", "xlsx");
        def_xlsx.set_attr(
            "ContentType",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        );
        doc.root.children.insert(0, XmlNode::Element(def_xlsx));
        dirty_ct = true;
    }
    if !exists {
        let mut ov = XmlElement::new("Override");
        ov.set_attr("PartName", part_name);
        ov.set_attr(
            "ContentType",
            "application/vnd.openxmlformats-officedocument.drawingml.chart+xml",
        );
        doc.root.children.push(XmlNode::Element(ov));
        dirty_ct = true;
    }
    if dirty_ct {
        tx.write_part(pkg, ct_path, serialize_xml(&doc).into_bytes());
    }
    Ok(())
}

fn build_chart_graphic_frame_xml(shape_id: u32, spec: &ChartSpec, rel_id: &str) -> XmlElement {
    let mut gf = XmlElement::new("p:graphicFrame");

    let mut nv = XmlElement::new("p:nvGraphicFramePr");
    let mut c_nv = XmlElement::new("p:cNvPr");
    c_nv.set_attr("id", shape_id.to_string());
    c_nv.set_attr("name", spec.name.clone());
    nv.children.push(XmlNode::Element(c_nv));
    let mut c_nv_gf = XmlElement::new("p:cNvGraphicFramePr");
    let mut locks = XmlElement::new("a:graphicFrameLocks");
    locks.set_attr("noGrp", "1");
    c_nv_gf.children.push(XmlNode::Element(locks));
    nv.children.push(XmlNode::Element(c_nv_gf));
    nv.children
        .push(XmlNode::Element(XmlElement::new("p:nvPr")));
    gf.children.push(XmlNode::Element(nv));

    let mut xfrm = XmlElement::new("p:xfrm");
    let mut off = XmlElement::new("a:off");
    off.set_attr("x", spec.x.0.to_string());
    off.set_attr("y", spec.y.0.to_string());
    xfrm.children.push(XmlNode::Element(off));
    let mut ext = XmlElement::new("a:ext");
    ext.set_attr("cx", spec.cx.0.to_string());
    ext.set_attr("cy", spec.cy.0.to_string());
    xfrm.children.push(XmlNode::Element(ext));
    gf.children.push(XmlNode::Element(xfrm));

    let mut graphic = XmlElement::new("a:graphic");
    let mut g_data = XmlElement::new("a:graphicData");
    g_data.set_attr(
        "uri",
        "http://schemas.openxmlformats.org/drawingml/2006/chart",
    );
    let mut c_chart = XmlElement::new("c:chart");
    c_chart.set_attr(
        "xmlns:c",
        "http://schemas.openxmlformats.org/drawingml/2006/chart",
    );
    c_chart.set_attr(
        "xmlns:r",
        "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
    );
    c_chart.set_attr("r:id", rel_id.to_string());
    g_data.children.push(XmlNode::Element(c_chart));
    graphic.children.push(XmlNode::Element(g_data));
    gf.children.push(XmlNode::Element(graphic));
    gf
}

fn c_val_el(tag: &str, val: impl Into<String>) -> XmlElement {
    let mut el = XmlElement::new(tag);
    el.set_attr("val", val.into());
    el
}

fn build_str_cache_xml(wrapper_tag: &str, items: &[String]) -> XmlElement {
    let mut wrap = XmlElement::new(wrapper_tag);
    let mut lit = XmlElement::new("c:strLit");
    lit.children.push(XmlNode::Element(c_val_el(
        "c:ptCount",
        items.len().to_string(),
    )));
    for (i, s) in items.iter().enumerate() {
        let mut pt = XmlElement::new("c:pt");
        pt.set_attr("idx", i.to_string());
        let mut v = XmlElement::new("c:v");
        v.children.push(XmlNode::Text(s.clone()));
        pt.children.push(XmlNode::Element(v));
        lit.children.push(XmlNode::Element(pt));
    }
    wrap.children.push(XmlNode::Element(lit));
    wrap
}

fn build_num_cache_xml(wrapper_tag: &str, vals: &[f64]) -> XmlElement {
    let mut wrap = XmlElement::new(wrapper_tag);
    let mut lit = XmlElement::new("c:numLit");
    let mut fmt = XmlElement::new("c:formatCode");
    fmt.children.push(XmlNode::Text("General".to_string()));
    lit.children.push(XmlNode::Element(fmt));
    lit.children.push(XmlNode::Element(c_val_el(
        "c:ptCount",
        vals.len().to_string(),
    )));
    for (i, val) in vals.iter().enumerate() {
        let mut pt = XmlElement::new("c:pt");
        pt.set_attr("idx", i.to_string());
        let mut v = XmlElement::new("c:v");
        v.children.push(XmlNode::Text(format!("{}", val)));
        pt.children.push(XmlNode::Element(v));
        lit.children.push(XmlNode::Element(pt));
    }
    wrap.children.push(XmlNode::Element(lit));
    wrap
}

fn build_chart_space_document(spec: &ChartSpec) -> XmlDocument {
    let mut cs = XmlElement::new("c:chartSpace");
    cs.set_attr(
        "xmlns:c",
        "http://schemas.openxmlformats.org/drawingml/2006/chart",
    );
    cs.set_attr(
        "xmlns:a",
        "http://schemas.openxmlformats.org/drawingml/2006/main",
    );
    cs.set_attr(
        "xmlns:r",
        "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
    );
    cs.children
        .push(XmlNode::Element(c_val_el("c:roundedCorners", "0")));

    let mut chart = XmlElement::new("c:chart");
    if let Some(ref title_text) = spec.title {
        let mut title = XmlElement::new("c:title");
        let mut tx = XmlElement::new("c:tx");
        let mut rich = XmlElement::new("c:rich");
        rich.children
            .push(XmlNode::Element(XmlElement::new("a:bodyPr")));
        rich.children
            .push(XmlNode::Element(XmlElement::new("a:lstStyle")));
        let mut p = XmlElement::new("a:p");
        let mut r = XmlElement::new("a:r");
        let mut rpr = XmlElement::new("a:rPr");
        rpr.set_attr("sz", "1400");
        rpr.set_attr("b", "1");
        r.children.push(XmlNode::Element(rpr));
        let mut t = XmlElement::new("a:t");
        t.children.push(XmlNode::Text(title_text.clone()));
        r.children.push(XmlNode::Element(t));
        p.children.push(XmlNode::Element(r));
        rich.children.push(XmlNode::Element(p));
        tx.children.push(XmlNode::Element(rich));
        title.children.push(XmlNode::Element(tx));
        title
            .children
            .push(XmlNode::Element(c_val_el("c:overlay", "0")));
        chart.children.push(XmlNode::Element(title));
        chart
            .children
            .push(XmlNode::Element(c_val_el("c:autoTitleDeleted", "0")));
    } else {
        chart
            .children
            .push(XmlNode::Element(c_val_el("c:autoTitleDeleted", "1")));
    }

    let mut plot_area = XmlElement::new("c:plotArea");
    plot_area
        .children
        .push(XmlNode::Element(XmlElement::new("c:layout")));

    let plot_tag = match spec.kind {
        ChartKindSpec::ClusteredColumn
        | ChartKindSpec::HorizontalBar
        | ChartKindSpec::StackedColumn
        | ChartKindSpec::PercentStackedColumn => "c:barChart",
        ChartKindSpec::Line { .. } => "c:lineChart",
        ChartKindSpec::Area { .. } => "c:areaChart",
        ChartKindSpec::Pie { .. } => "c:pieChart",
        ChartKindSpec::Doughnut { .. } => "c:doughnutChart",
        ChartKindSpec::Scatter { .. } => "c:scatterChart",
        ChartKindSpec::Radar { .. } => "c:radarChart",
    };

    let mut plot_el = XmlElement::new(plot_tag);
    match spec.kind {
        ChartKindSpec::ClusteredColumn => {
            plot_el
                .children
                .push(XmlNode::Element(c_val_el("c:barDir", "col")));
            plot_el
                .children
                .push(XmlNode::Element(c_val_el("c:grouping", "clustered")));
        }
        ChartKindSpec::HorizontalBar => {
            plot_el
                .children
                .push(XmlNode::Element(c_val_el("c:barDir", "bar")));
            plot_el
                .children
                .push(XmlNode::Element(c_val_el("c:grouping", "clustered")));
        }
        ChartKindSpec::StackedColumn => {
            plot_el
                .children
                .push(XmlNode::Element(c_val_el("c:barDir", "col")));
            plot_el
                .children
                .push(XmlNode::Element(c_val_el("c:grouping", "stacked")));
            plot_el
                .children
                .push(XmlNode::Element(c_val_el("c:overlap", "100")));
        }
        ChartKindSpec::PercentStackedColumn => {
            plot_el
                .children
                .push(XmlNode::Element(c_val_el("c:barDir", "col")));
            plot_el
                .children
                .push(XmlNode::Element(c_val_el("c:grouping", "percentStacked")));
            plot_el
                .children
                .push(XmlNode::Element(c_val_el("c:overlap", "100")));
        }
        ChartKindSpec::Line { .. } => {
            plot_el
                .children
                .push(XmlNode::Element(c_val_el("c:grouping", "standard")));
        }
        ChartKindSpec::Area { stacked } => {
            plot_el.children.push(XmlNode::Element(c_val_el(
                "c:grouping",
                if stacked { "stacked" } else { "standard" },
            )));
        }
        ChartKindSpec::Pie { .. } | ChartKindSpec::Doughnut { .. } => {
            plot_el
                .children
                .push(XmlNode::Element(c_val_el("c:varyColors", "1")));
        }
        ChartKindSpec::Scatter { .. } => {
            plot_el
                .children
                .push(XmlNode::Element(c_val_el("c:scatterStyle", "lineMarker")));
        }
        ChartKindSpec::Radar { filled } => {
            plot_el.children.push(XmlNode::Element(c_val_el(
                "c:radarStyle",
                if filled { "filled" } else { "marker" },
            )));
        }
    }

    let is_pie_family = matches!(
        spec.kind,
        ChartKindSpec::Pie { .. } | ChartKindSpec::Doughnut { .. }
    );
    let is_scatter = matches!(spec.kind, ChartKindSpec::Scatter { .. });

    for (s_idx, ser) in spec.series.iter().enumerate() {
        let mut ser_el = XmlElement::new("c:ser");
        ser_el
            .children
            .push(XmlNode::Element(c_val_el("c:idx", s_idx.to_string())));
        ser_el
            .children
            .push(XmlNode::Element(c_val_el("c:order", s_idx.to_string())));

        let mut tx = XmlElement::new("c:tx");
        let mut v = XmlElement::new("c:v");
        v.children.push(XmlNode::Text(ser.name.clone()));
        tx.children.push(XmlNode::Element(v));
        ser_el.children.push(XmlNode::Element(tx));

        if let Some(clr) = ser.color {
            let mut sp_pr = XmlElement::new("c:spPr");
            if matches!(
                spec.kind,
                ChartKindSpec::Line { .. } | ChartKindSpec::Scatter { .. }
            ) {
                let mut ln = XmlElement::new("a:ln");
                ln.set_attr("w", "28575");
                if matches!(spec.kind, ChartKindSpec::Scatter { .. }) {
                    ln.children
                        .push(XmlNode::Element(XmlElement::new("a:noFill")));
                } else {
                    let mut sf = XmlElement::new("a:solidFill");
                    let mut srgb = XmlElement::new("a:srgbClr");
                    srgb.set_attr("val", clr.to_hex_upper());
                    sf.children.push(XmlNode::Element(srgb));
                    ln.children.push(XmlNode::Element(sf));
                }
                sp_pr.children.push(XmlNode::Element(ln));
            } else {
                let mut sf = XmlElement::new("a:solidFill");
                let mut srgb = XmlElement::new("a:srgbClr");
                srgb.set_attr("val", clr.to_hex_upper());
                sf.children.push(XmlNode::Element(srgb));
                sp_pr.children.push(XmlNode::Element(sf));
            }
            ser_el.children.push(XmlNode::Element(sp_pr));
        }

        if let ChartKindSpec::Pie { explosion_pct } = spec.kind {
            if explosion_pct > 0 {
                ser_el.children.push(XmlNode::Element(c_val_el(
                    "c:explosion",
                    explosion_pct.to_string(),
                )));
            }
        }

        if ser.show_data_labels {
            let mut dl = XmlElement::new("c:dLbls");
            dl.children
                .push(XmlNode::Element(c_val_el("c:showVal", "1")));
            ser_el.children.push(XmlNode::Element(dl));
        }

        if let ChartKindSpec::Scatter {
            linear_trendline: true,
        } = spec.kind
        {
            let mut tl = XmlElement::new("c:trendline");
            tl.children
                .push(XmlNode::Element(c_val_el("c:trendlineType", "linear")));
            ser_el.children.push(XmlNode::Element(tl));
        }

        if is_scatter {
            let xs: Vec<f64> = match ser.x_values {
                Some(ref xv) => xv.clone(),
                None => (0..ser.values.len()).map(|i| (i + 1) as f64).collect(),
            };
            ser_el
                .children
                .push(XmlNode::Element(build_num_cache_xml("c:xVal", &xs)));
            ser_el
                .children
                .push(XmlNode::Element(build_num_cache_xml("c:yVal", &ser.values)));
        } else {
            if !spec.categories.is_empty() {
                ser_el.children.push(XmlNode::Element(build_str_cache_xml(
                    "c:cat",
                    &spec.categories,
                )));
            }
            ser_el
                .children
                .push(XmlNode::Element(build_num_cache_xml("c:val", &ser.values)));
        }

        if let ChartKindSpec::Line { smooth } = spec.kind {
            ser_el.children.push(XmlNode::Element(c_val_el(
                "c:smooth",
                if smooth { "1" } else { "0" },
            )));
        }

        plot_el.children.push(XmlNode::Element(ser_el));
    }

    if let ChartKindSpec::Doughnut { hole_pct } = spec.kind {
        plot_el.children.push(XmlNode::Element(c_val_el(
            "c:holeSize",
            hole_pct.clamp(10, 90).to_string(),
        )));
    }

    if !is_pie_family {
        plot_el
            .children
            .push(XmlNode::Element(c_val_el("c:axId", "101")));
        plot_el
            .children
            .push(XmlNode::Element(c_val_el("c:axId", "102")));
    }

    plot_area.children.push(XmlNode::Element(plot_el));

    if !is_pie_family {
        if is_scatter {
            let mut x_ax = XmlElement::new("c:valAx");
            x_ax.children
                .push(XmlNode::Element(c_val_el("c:axId", "101")));
            let mut sc = XmlElement::new("c:scaling");
            sc.children
                .push(XmlNode::Element(c_val_el("c:orientation", "minMax")));
            x_ax.children.push(XmlNode::Element(sc));
            x_ax.children
                .push(XmlNode::Element(c_val_el("c:delete", "0")));
            x_ax.children
                .push(XmlNode::Element(c_val_el("c:axPos", "b")));
            x_ax.children
                .push(XmlNode::Element(XmlElement::new("c:majorGridlines")));
            x_ax.children
                .push(XmlNode::Element(c_val_el("c:crossAx", "102")));
            plot_area.children.push(XmlNode::Element(x_ax));
        } else {
            let mut cat_ax = XmlElement::new("c:catAx");
            cat_ax
                .children
                .push(XmlNode::Element(c_val_el("c:axId", "101")));
            let mut sc = XmlElement::new("c:scaling");
            sc.children
                .push(XmlNode::Element(c_val_el("c:orientation", "minMax")));
            cat_ax.children.push(XmlNode::Element(sc));
            cat_ax
                .children
                .push(XmlNode::Element(c_val_el("c:delete", "0")));
            cat_ax.children.push(XmlNode::Element(c_val_el(
                "c:axPos",
                if matches!(spec.kind, ChartKindSpec::HorizontalBar) {
                    "l"
                } else {
                    "b"
                },
            )));
            cat_ax
                .children
                .push(XmlNode::Element(c_val_el("c:crossAx", "102")));
            plot_area.children.push(XmlNode::Element(cat_ax));
        }

        let mut val_ax = XmlElement::new("c:valAx");
        val_ax
            .children
            .push(XmlNode::Element(c_val_el("c:axId", "102")));
        let mut sc = XmlElement::new("c:scaling");
        sc.children
            .push(XmlNode::Element(c_val_el("c:orientation", "minMax")));
        val_ax.children.push(XmlNode::Element(sc));
        val_ax
            .children
            .push(XmlNode::Element(c_val_el("c:delete", "0")));
        val_ax.children.push(XmlNode::Element(c_val_el(
            "c:axPos",
            if matches!(spec.kind, ChartKindSpec::HorizontalBar) {
                "b"
            } else {
                "l"
            },
        )));
        val_ax
            .children
            .push(XmlNode::Element(XmlElement::new("c:majorGridlines")));
        val_ax
            .children
            .push(XmlNode::Element(c_val_el("c:crossAx", "101")));
        plot_area.children.push(XmlNode::Element(val_ax));
    }

    chart.children.push(XmlNode::Element(plot_area));

    if let Some(lpos) = spec.legend_pos {
        let mut leg = XmlElement::new("c:legend");
        let pos_str = match lpos {
            LegendPos::Bottom => "b",
            LegendPos::Right => "r",
            LegendPos::Top => "t",
            LegendPos::Left => "l",
            LegendPos::TopRight => "tr",
        };
        leg.children
            .push(XmlNode::Element(c_val_el("c:legendPos", pos_str)));
        leg.children
            .push(XmlNode::Element(c_val_el("c:overlay", "0")));
        chart.children.push(XmlNode::Element(leg));
    }

    chart
        .children
        .push(XmlNode::Element(c_val_el("c:plotVisOnly", "1")));
    cs.children.push(XmlNode::Element(chart));

    XmlDocument {
        declaration: Some(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>".to_string(),
        ),
        root: cs,
    }
}

fn extract_chart_rel_id(gf: &XmlElement) -> Option<String> {
    let chart_el = gf
        .find_child("graphic")?
        .find_child("graphicData")?
        .find_child("chart")?;
    chart_el
        .attr("r:id")
        .or_else(|| chart_el.attr("id"))
        .map(|s| s.to_string())
}

fn patch_numeric_pt_in_wrapper(wrapper: &mut XmlElement, point_index: usize, new_val: f64) -> bool {
    let cache = if wrapper.find_child("numRef").is_some() {
        wrapper
            .find_child_mut("numRef")
            .and_then(|nr| nr.find_child_mut("numCache"))
    } else {
        wrapper.find_child_mut("numLit")
    };
    let cache_el = match cache {
        Some(c) => c,
        None => return false,
    };

    let idx_str = point_index.to_string();
    let val_str = format!("{}", new_val);
    let mut updated = false;
    for node in &mut cache_el.children {
        if let XmlNode::Element(pt) = node {
            if pt.local_name() == "pt" && pt.attr("idx") == Some(idx_str.as_str()) {
                let v = pt.ensure_child_mut("c:v");
                v.children.clear();
                v.children.push(XmlNode::Text(val_str.clone()));
                updated = true;
                break;
            }
        }
    }
    if !updated {
        let mut pt = XmlElement::new("c:pt");
        pt.set_attr("idx", idx_str);
        let mut v = XmlElement::new("c:v");
        v.children.push(XmlNode::Text(val_str));
        pt.children.push(XmlNode::Element(v));
        cache_el.children.push(XmlNode::Element(pt));

        let pt_count = cache_el
            .child_elements()
            .filter(|e| e.local_name() == "pt")
            .count();
        if let Some(pc) = cache_el.find_child_mut("ptCount") {
            pc.set_attr("val", pt_count.max(point_index + 1).to_string());
        }
    }
    true
}

fn apply_chart_value_patch_to_doc(
    chart_space: &mut XmlElement,
    patch: &ChartValuePatch,
) -> Result<(), EngineError> {
    let plot_area = chart_space
        .find_child_mut("chart")
        .and_then(|c| c.find_child_mut("plotArea"))
        .ok_or(EngineError::MissingStructure("missing c:plotArea"))?;

    let mut seen_ser = 0usize;
    for node in &mut plot_area.children {
        if let XmlNode::Element(plot_el) = node {
            if !plot_el.local_name().ends_with("Chart") {
                continue;
            }
            for s_node in &mut plot_el.children {
                if let XmlNode::Element(ser_el) = s_node {
                    if ser_el.local_name() != "ser" {
                        continue;
                    }
                    if seen_ser == patch.series_index {
                        let y_patched = if let Some(val_wrap) = ser_el.find_child_mut("val") {
                            patch_numeric_pt_in_wrapper(
                                val_wrap,
                                patch.point_index,
                                patch.new_value,
                            )
                        } else if let Some(y_wrap) = ser_el.find_child_mut("yVal") {
                            patch_numeric_pt_in_wrapper(y_wrap, patch.point_index, patch.new_value)
                        } else {
                            false
                        };
                        if !y_patched {
                            return Err(EngineError::MissingStructure(
                                "target series has no c:val or c:yVal cache",
                            ));
                        }
                        if let Some(xv) = patch.new_x_value {
                            if let Some(x_wrap) = ser_el.find_child_mut("xVal") {
                                patch_numeric_pt_in_wrapper(x_wrap, patch.point_index, xv);
                            }
                        }
                        return Ok(());
                    }
                    seen_ser += 1;
                }
            }
        }
    }
    Err(EngineError::MissingStructure(
        "chart series index out of bounds",
    ))
}

fn build_table_graphic_frame_xml(shape_id: u32, spec: &TableSpec) -> XmlElement {
    let mut gf = XmlElement::new("p:graphicFrame");

    let mut nv = XmlElement::new("p:nvGraphicFramePr");
    let mut c_nv = XmlElement::new("p:cNvPr");
    c_nv.set_attr("id", shape_id.to_string());
    c_nv.set_attr("name", spec.name.clone());
    nv.children.push(XmlNode::Element(c_nv));
    let mut c_nv_gf = XmlElement::new("p:cNvGraphicFramePr");
    let mut locks = XmlElement::new("a:graphicFrameLocks");
    locks.set_attr("noGrp", "1");
    c_nv_gf.children.push(XmlNode::Element(locks));
    nv.children.push(XmlNode::Element(c_nv_gf));
    nv.children
        .push(XmlNode::Element(XmlElement::new("p:nvPr")));
    gf.children.push(XmlNode::Element(nv));

    let total_w: i64 = spec.col_widths.iter().map(|w| w.0).sum();
    let total_h: i64 = spec.row_heights.iter().map(|h| h.0.max(228_600)).sum();
    let mut xfrm = XmlElement::new("p:xfrm");
    let mut off = XmlElement::new("a:off");
    off.set_attr("x", spec.x.0.to_string());
    off.set_attr("y", spec.y.0.to_string());
    xfrm.children.push(XmlNode::Element(off));
    let mut ext = XmlElement::new("a:ext");
    ext.set_attr("cx", total_w.to_string());
    ext.set_attr("cy", total_h.to_string());
    xfrm.children.push(XmlNode::Element(ext));
    gf.children.push(XmlNode::Element(xfrm));

    let mut graphic = XmlElement::new("a:graphic");
    let mut g_data = XmlElement::new("a:graphicData");
    g_data.set_attr(
        "uri",
        "http://schemas.openxmlformats.org/drawingml/2006/table",
    );

    let mut tbl = XmlElement::new("a:tbl");
    let mut tpr = XmlElement::new("a:tblPr");
    if spec.table_flags.has(TableFlags::FIRST_ROW) {
        tpr.set_attr("firstRow", "1");
    }
    if spec.table_flags.has(TableFlags::LAST_ROW) {
        tpr.set_attr("lastRow", "1");
    }
    if spec.table_flags.has(TableFlags::FIRST_COL) {
        tpr.set_attr("firstCol", "1");
    }
    if spec.table_flags.has(TableFlags::LAST_COL) {
        tpr.set_attr("lastCol", "1");
    }
    if spec.table_flags.has(TableFlags::BAND_ROW) {
        tpr.set_attr("bandRow", "1");
    }
    if spec.table_flags.has(TableFlags::BAND_COL) {
        tpr.set_attr("bandCol", "1");
    }
    if let Some(ref sid) = spec.style_id {
        let mut sid_el = XmlElement::new("a:tableStyleId");
        sid_el.children.push(XmlNode::Text(sid.clone()));
        tpr.children.push(XmlNode::Element(sid_el));
    }
    tbl.children.push(XmlNode::Element(tpr));

    let mut grid = XmlElement::new("a:tblGrid");
    for cw in &spec.col_widths {
        let mut gc = XmlElement::new("a:gridCol");
        gc.set_attr("w", cw.0.to_string());
        grid.children.push(XmlNode::Element(gc));
    }
    tbl.children.push(XmlNode::Element(grid));

    let cols = spec.col_widths.len();
    for (r, rh) in spec.row_heights.iter().enumerate() {
        let mut tr = XmlElement::new("a:tr");
        tr.set_attr("h", rh.0.to_string());
        for c in 0..cols {
            let cs = &spec.cells[r * cols + c];
            let mut tc = XmlElement::new("a:tc");
            if cs.grid_span > 1 {
                tc.set_attr("gridSpan", cs.grid_span.to_string());
            }
            if cs.row_span > 1 {
                tc.set_attr("rowSpan", cs.row_span.to_string());
            }
            if cs.h_merge {
                tc.set_attr("hMerge", "1");
            }
            if cs.v_merge {
                tc.set_attr("vMerge", "1");
            }

            let mut tx_body = XmlElement::new("a:txBody");
            tx_body
                .children
                .push(XmlNode::Element(XmlElement::new("a:bodyPr")));
            tx_body
                .children
                .push(XmlNode::Element(XmlElement::new("a:lstStyle")));
            let mut p_el = XmlElement::new("a:p");
            if let Some(algn) = cs.align {
                let mut p_pr = XmlElement::new("a:pPr");
                let av = match algn {
                    TextAlign::Left => "l",
                    TextAlign::Center => "ctr",
                    TextAlign::Right => "r",
                    TextAlign::Justify => "just",
                    TextAlign::Distributed => "dist",
                };
                p_pr.set_attr("algn", av);
                p_el.children.push(XmlNode::Element(p_pr));
            }
            if !cs.text.is_empty() {
                let mut r_el = XmlElement::new("a:r");
                let mut r_pr = XmlElement::new("a:rPr");
                r_pr.set_attr("lang", "ko-KR");
                if let Some(sz) = cs.font_size_hundredths_pt {
                    r_pr.set_attr("sz", sz.to_string());
                }
                if let Some(b) = cs.bold {
                    r_pr.set_attr("b", if b { "1" } else { "0" });
                }
                if let Some(tc_clr) = cs.text_color {
                    let mut sf = XmlElement::new("a:solidFill");
                    let mut srgb = XmlElement::new("a:srgbClr");
                    srgb.set_attr("val", tc_clr.to_hex_upper());
                    sf.children.push(XmlNode::Element(srgb));
                    r_pr.children.push(XmlNode::Element(sf));
                }
                r_el.children.push(XmlNode::Element(r_pr));
                let mut t_el = XmlElement::new("a:t");
                t_el.children.push(XmlNode::Text(cs.text.clone()));
                r_el.children.push(XmlNode::Element(t_el));
                p_el.children.push(XmlNode::Element(r_el));
            }
            tx_body.children.push(XmlNode::Element(p_el));
            tc.children.push(XmlNode::Element(tx_body));

            let mut tc_pr = XmlElement::new("a:tcPr");
            if let Some(anc) = cs.anchor {
                tc_pr.set_attr(
                    "anchor",
                    match anc {
                        TextAnchor::Top => "t",
                        TextAnchor::Middle => "ctr",
                        TextAnchor::Bottom => "b",
                    },
                );
            }
            if let Some(fc) = cs.fill {
                let mut sf = XmlElement::new("a:solidFill");
                let mut srgb = XmlElement::new("a:srgbClr");
                srgb.set_attr("val", fc.to_hex_upper());
                sf.children.push(XmlNode::Element(srgb));
                tc_pr.children.push(XmlNode::Element(sf));
            }
            tc.children.push(XmlNode::Element(tc_pr));
            tr.children.push(XmlNode::Element(tc));
        }
        tbl.children.push(XmlNode::Element(tr));
    }

    g_data.children.push(XmlNode::Element(tbl));
    graphic.children.push(XmlNode::Element(g_data));
    gf.children.push(XmlNode::Element(graphic));
    gf
}

fn find_nth_child_mut<'a>(
    parent: &'a mut XmlElement,
    local_name: &str,
    target_idx: usize,
) -> Option<&'a mut XmlElement> {
    let mut cur = 0usize;
    for node in &mut parent.children {
        if let XmlNode::Element(el) = node {
            if el.local_name() == local_name {
                if cur == target_idx {
                    return Some(el);
                }
                cur += 1;
            }
        }
    }
    None
}

fn apply_table_cell_patch(gf: &mut XmlElement, patch: &TableCellPatch) -> Result<(), EngineError> {
    let tbl = gf
        .find_child_mut("graphic")
        .and_then(|g| g.find_child_mut("graphicData"))
        .and_then(|gd| gd.find_child_mut("tbl"))
        .ok_or(EngineError::MissingStructure("target is not an a:tbl"))?;

    if let Some((rs, cs)) = patch.merge_span {
        for dr in 0..(rs as usize) {
            for dc in 0..(cs as usize) {
                if let Some(tr) = find_nth_child_mut(tbl, "tr", patch.row + dr) {
                    if let Some(tc) = find_nth_child_mut(tr, "tc", patch.col + dc) {
                        if dr == 0 && dc == 0 {
                            if cs > 1 {
                                tc.set_attr("gridSpan", cs.to_string());
                            }
                            if rs > 1 {
                                tc.set_attr("rowSpan", rs.to_string());
                            }
                        } else {
                            if dc > 0 {
                                tc.set_attr("hMerge", "1");
                            }
                            if dr > 0 {
                                tc.set_attr("vMerge", "1");
                            }
                        }
                    }
                }
            }
        }
    }

    let tr = find_nth_child_mut(tbl, "tr", patch.row).ok_or(EngineError::MissingStructure(
        "table row index out of range",
    ))?;
    let tc = find_nth_child_mut(tr, "tc", patch.col).ok_or(EngineError::MissingStructure(
        "table col index out of range",
    ))?;

    if let Some(ref text) = patch.text {
        let tx_body = tc.ensure_child_mut("a:txBody");
        tx_body.ensure_child_mut("a:bodyPr");
        tx_body.ensure_child_mut("a:lstStyle");
        tx_body.children.retain(|n| match n {
            XmlNode::Element(el) => el.local_name() != "p",
            XmlNode::Text(_) => true,
        });
        let mut p = XmlElement::new("a:p");
        let mut r = XmlElement::new("a:r");
        let mut t = XmlElement::new("a:t");
        t.children.push(XmlNode::Text(text.clone()));
        r.children.push(XmlNode::Element(t));
        p.children.push(XmlNode::Element(r));
        tx_body.children.push(XmlNode::Element(p));
    }

    if let Some(ref rspec) = patch.rich_text {
        apply_rich_text_spec_to_container(tc, "a:txBody", rspec);
    }

    if patch.fill.is_some() || patch.anchor.is_some() || patch.margins_emu.is_some() {
        let tc_pr = tc.ensure_child_mut("a:tcPr");
        if let Some(anc) = patch.anchor {
            tc_pr.set_attr(
                "anchor",
                match anc {
                    TextAnchor::Top => "t",
                    TextAnchor::Middle => "ctr",
                    TextAnchor::Bottom => "b",
                },
            );
        }
        if let Some((ml, mt, mr, mb)) = patch.margins_emu {
            tc_pr.set_attr("marL", ml.0.to_string());
            tc_pr.set_attr("marT", mt.0.to_string());
            tc_pr.set_attr("marR", mr.0.to_string());
            tc_pr.set_attr("marB", mb.0.to_string());
        }
        if let Some(color) = patch.fill {
            tc_pr.children.retain(|n| match n {
                XmlNode::Element(el) => !matches!(
                    el.local_name(),
                    "noFill" | "solidFill" | "gradFill" | "pattFill"
                ),
                XmlNode::Text(_) => true,
            });
            let mut solid = XmlElement::new("a:solidFill");
            let mut srgb = XmlElement::new("a:srgbClr");
            srgb.set_attr("val", color.to_hex_upper());
            solid.children.push(XmlNode::Element(srgb));
            tc_pr.children.push(XmlNode::Element(solid));
        }
    }

    Ok(())
}

fn apply_cmd_to_element(target_sp: &mut XmlElement, cmd: &EditCommand) -> Result<(), EngineError> {
    let is_gf = target_sp.local_name() == "graphicFrame";
    match cmd {
        EditCommand::MoveShape { x, y, .. } => {
            let xfrm = if is_gf {
                target_sp.ensure_child_mut("p:xfrm")
            } else {
                target_sp
                    .ensure_child_mut("p:spPr")
                    .ensure_child_mut("a:xfrm")
            };
            let off = xfrm.ensure_child_mut("a:off");
            off.set_attr("x", x.0.to_string());
            off.set_attr("y", y.0.to_string());
        }
        EditCommand::ResizeShape { cx, cy, .. } => {
            let xfrm = if is_gf {
                target_sp.ensure_child_mut("p:xfrm")
            } else {
                target_sp
                    .ensure_child_mut("p:spPr")
                    .ensure_child_mut("a:xfrm")
            };
            let ext = xfrm.ensure_child_mut("a:ext");
            ext.set_attr("cx", cx.0.to_string());
            ext.set_attr("cy", cy.0.to_string());
        }
        EditCommand::SetShapePreset { preset, .. } => {
            let sp_pr = target_sp.ensure_child_mut("p:spPr");
            sp_pr.children.retain(|n| match n {
                XmlNode::Element(el) => el.local_name() != "custGeom",
                XmlNode::Text(_) => true,
            });
            let prst = sp_pr.ensure_child_mut("a:prstGeom");
            prst.set_attr("prst", preset.as_str());
            prst.ensure_child_mut("a:avLst");
        }
        EditCommand::SetShapeSolidFill { color, .. } => {
            let sp_pr = target_sp.ensure_child_mut("p:spPr");
            sp_pr.children.retain(|n| match n {
                XmlNode::Element(el) => !matches!(
                    el.local_name(),
                    "noFill" | "solidFill" | "gradFill" | "pattFill"
                ),
                XmlNode::Text(_) => true,
            });
            let mut solid = XmlElement::new("a:solidFill");
            let mut srgb = XmlElement::new("a:srgbClr");
            srgb.set_attr("val", color.to_hex_upper());
            solid.children.push(XmlNode::Element(srgb));
            sp_pr.children.push(XmlNode::Element(solid));
        }
        EditCommand::SetShapeStroke {
            color, width, dash, ..
        } => {
            let sp_pr = target_sp.ensure_child_mut("p:spPr");
            let ln = sp_pr.ensure_child_mut("a:ln");
            ln.set_attr("w", width.0.to_string());
            ln.children.clear();
            let mut solid = XmlElement::new("a:solidFill");
            let mut srgb = XmlElement::new("a:srgbClr");
            srgb.set_attr("val", color.to_hex_upper());
            solid.children.push(XmlNode::Element(srgb));
            ln.children.push(XmlNode::Element(solid));
            let dash_val = match dash {
                DashPreset::Solid => "solid",
                DashPreset::Dot => "dot",
                DashPreset::Dash => "dash",
                DashPreset::LgDash => "lgDash",
                DashPreset::DashDot => "dashDot",
                DashPreset::LgDashDot => "lgDashDot",
                DashPreset::LgDashDotDot => "lgDashDotDot",
                DashPreset::SysDot => "sysDot",
                DashPreset::SysDash => "sysDash",
                DashPreset::SysDashDot => "sysDashDot",
                DashPreset::SysDashDotDot => "sysDashDotDot",
                DashPreset::Custom(_, _) | DashPreset::Compound(_) => "solid",
            };
            let mut prst_dash = XmlElement::new("a:prstDash");
            prst_dash.set_attr("val", dash_val);
            ln.children.push(XmlNode::Element(prst_dash));
        }
        EditCommand::SetShapeText { text, .. } => {
            let tx_body = target_sp.ensure_child_mut("p:txBody");
            tx_body.ensure_child_mut("a:bodyPr");
            tx_body.ensure_child_mut("a:lstStyle");
            tx_body.children.retain(|n| match n {
                XmlNode::Element(el) => el.local_name() != "p",
                XmlNode::Text(_) => true,
            });
            let mut p = XmlElement::new("a:p");
            let mut r = XmlElement::new("a:r");
            let mut t = XmlElement::new("a:t");
            t.children.push(XmlNode::Text(text.clone()));
            r.children.push(XmlNode::Element(t));
            p.children.push(XmlNode::Element(r));
            tx_body.children.push(XmlNode::Element(p));
        }
        EditCommand::SetShapeRichText { spec, .. } => {
            apply_rich_text_spec_to_container(target_sp, "p:txBody", spec);
        }
        EditCommand::SetShapeMath {
            nodes,
            size_hundredths_pt,
            color,
            ..
        } => {
            let tx_body = target_sp.ensure_child_mut("p:txBody");
            tx_body.ensure_child_mut("a:bodyPr");
            tx_body.ensure_child_mut("a:lstStyle");
            tx_body.children.retain(|n| match n {
                XmlNode::Element(el) => el.local_name() != "p",
                XmlNode::Text(_) => true,
            });
            let mut p = XmlElement::new("a:p");
            let mut p_pr = XmlElement::new("a:pPr");
            p_pr.set_attr("algn", "ctr");
            p.children.push(XmlNode::Element(p_pr));
            let a14_m = serialize_math_nodes_to_a14_xml(nodes, *size_hundredths_pt, *color);
            p.children.push(XmlNode::Element(a14_m));
            tx_body.children.push(XmlNode::Element(p));
        }
        EditCommand::PatchTableCell { patch, .. } => {
            apply_table_cell_patch(target_sp, patch)?;
        }
        EditCommand::AddTable { .. }
        | EditCommand::AddChart { .. }
        | EditCommand::PatchChartValue { .. } => {}
    }
    Ok(())
}

fn apply_rich_text_spec_to_container(
    target_sp: &mut XmlElement,
    tx_tag: &str,
    spec: &RichTextBodySpec,
) {
    let tx_body = target_sp.ensure_child_mut(tx_tag);
    {
        let body_pr = tx_body.ensure_child_mut("a:bodyPr");
        if let Some(anc) = spec.anchor {
            let anc_str = match anc {
                TextAnchor::Top => "t",
                TextAnchor::Middle => "ctr",
                TextAnchor::Bottom => "b",
            };
            body_pr.set_attr("anchor", anc_str);
        }
        if let Some((l, t, r, b)) = spec.insets_emu {
            body_pr.set_attr("lIns", l.0.to_string());
            body_pr.set_attr("tIns", t.0.to_string());
            body_pr.set_attr("rIns", r.0.to_string());
            body_pr.set_attr("bIns", b.0.to_string());
        }
        if let Some(wrap) = spec.wrap {
            body_pr.set_attr("wrap", if wrap { "square" } else { "none" });
        }
        if let Some(scale_100k) = spec.autofit_font_scale_100k {
            body_pr.children.retain(|n| match n {
                XmlNode::Element(el) => {
                    !matches!(el.local_name(), "noAutofit" | "normAutofit" | "spAutoFit")
                }
                XmlNode::Text(_) => true,
            });
            let mut naf = XmlElement::new("a:normAutofit");
            if scale_100k < 100_000 {
                naf.set_attr("fontScale", scale_100k.to_string());
            }
            body_pr.children.push(XmlNode::Element(naf));
        }
    }
    tx_body.ensure_child_mut("a:lstStyle");
    tx_body.children.retain(|n| match n {
        XmlNode::Element(el) => el.local_name() != "p",
        XmlNode::Text(_) => true,
    });

    for p_spec in &spec.paragraphs {
        let mut p_el = XmlElement::new("a:p");
        let mut p_pr = XmlElement::new("a:pPr");
        let mut has_ppr = false;
        if p_spec.level > 0 {
            p_pr.set_attr("lvl", p_spec.level.to_string());
            has_ppr = true;
        }
        if let Some(algn) = p_spec.align {
            let av = match algn {
                TextAlign::Left => "l",
                TextAlign::Center => "ctr",
                TextAlign::Right => "r",
                TextAlign::Justify => "just",
                TextAlign::Distributed => "dist",
            };
            p_pr.set_attr("algn", av);
            has_ppr = true;
        }
        if let Some(ml) = p_spec.mar_l {
            p_pr.set_attr("marL", ml.0.to_string());
            has_ppr = true;
        }
        if let Some(ind) = p_spec.indent {
            p_pr.set_attr("indent", ind.0.to_string());
            has_ppr = true;
        }
        if let Some(ls_pct) = p_spec.line_spacing_pct_100k {
            let mut ln_spc = XmlElement::new("a:lnSpc");
            let mut spc_pct = XmlElement::new("a:spcPct");
            spc_pct.set_attr("val", ls_pct.to_string());
            ln_spc.children.push(XmlNode::Element(spc_pct));
            p_pr.children.push(XmlNode::Element(ln_spc));
            has_ppr = true;
        }
        if let Some(sb) = p_spec.space_before_pts_100 {
            let mut spc_bef = XmlElement::new("a:spcBef");
            let mut spc_pts = XmlElement::new("a:spcPts");
            spc_pts.set_attr("val", sb.to_string());
            spc_bef.children.push(XmlNode::Element(spc_pts));
            p_pr.children.push(XmlNode::Element(spc_bef));
            has_ppr = true;
        }
        if let Some(sa) = p_spec.space_after_pts_100 {
            let mut spc_aft = XmlElement::new("a:spcAft");
            let mut spc_pts = XmlElement::new("a:spcPts");
            spc_pts.set_attr("val", sa.to_string());
            spc_aft.children.push(XmlNode::Element(spc_pts));
            p_pr.children.push(XmlNode::Element(spc_aft));
            has_ppr = true;
        }
        if let Some(bc) = p_spec.bullet_color {
            let mut bu_clr = XmlElement::new("a:buClr");
            let mut srgb = XmlElement::new("a:srgbClr");
            srgb.set_attr("val", bc.to_hex_upper());
            bu_clr.children.push(XmlNode::Element(srgb));
            p_pr.children.push(XmlNode::Element(bu_clr));
            has_ppr = true;
        }
        if let Some(ref bm) = p_spec.bullet {
            match bm {
                BulletMode::None => {
                    p_pr.children
                        .push(XmlNode::Element(XmlElement::new("a:buNone")));
                }
                BulletMode::Char(ch) => {
                    let mut bu_ch = XmlElement::new("a:buChar");
                    bu_ch.set_attr("char", ch.to_string());
                    p_pr.children.push(XmlNode::Element(bu_ch));
                }
                BulletMode::AutoNum { scheme, start_at } => {
                    let mut ban = XmlElement::new("a:buAutoNum");
                    ban.set_attr("type", scheme.clone());
                    if *start_at > 1 {
                        ban.set_attr("startAt", start_at.to_string());
                    }
                    p_pr.children.push(XmlNode::Element(ban));
                }
                BulletMode::Picture { rel_id } => {
                    let mut bb = XmlElement::new("a:buBlip");
                    let mut bl = XmlElement::new("a:blip");
                    bl.set_attr("r:embed", rel_id.clone());
                    bb.children.push(XmlNode::Element(bl));
                    p_pr.children.push(XmlNode::Element(bb));
                }
            }
            has_ppr = true;
        }
        if has_ppr {
            p_el.children.push(XmlNode::Element(p_pr));
        }

        for r_spec in &p_spec.runs {
            if r_spec.is_line_break {
                p_el.children
                    .push(XmlNode::Element(XmlElement::new("a:br")));
                continue;
            }
            let mut r_el = XmlElement::new("a:r");
            let mut r_pr = XmlElement::new("a:rPr");
            r_pr.set_attr("lang", "ko-KR");
            if let Some(sz) = r_spec.font_size_hundredths_pt {
                r_pr.set_attr("sz", sz.to_string());
            }
            if let Some(b) = r_spec.bold {
                r_pr.set_attr("b", if b { "1" } else { "0" });
            }
            if let Some(i) = r_spec.italic {
                r_pr.set_attr("i", if i { "1" } else { "0" });
            }
            if let Some(u) = r_spec.underline {
                let uv = match u {
                    UnderlineKind::None => "none",
                    UnderlineKind::Single => "sng",
                    UnderlineKind::Double => "dbl",
                    UnderlineKind::Heavy => "heavy",
                    UnderlineKind::Dotted => "dotted",
                    UnderlineKind::Dash => "dash",
                    UnderlineKind::Wavy => "wavy",
                };
                r_pr.set_attr("u", uv);
            }
            if let Some(st) = r_spec.strike {
                let sv = match st {
                    StrikeKind::None => "noStrike",
                    StrikeKind::Single => "sngStrike",
                    StrikeKind::Double => "dblStrike",
                };
                r_pr.set_attr("strike", sv);
            }
            if let Some(spc) = r_spec.char_spacing_hundredths_pt {
                r_pr.set_attr("spc", spc.to_string());
            }
            if let Some(bl) = r_spec.baseline_100k {
                r_pr.set_attr("baseline", bl.to_string());
            }
            if let Some(c) = r_spec.color {
                let mut sf = XmlElement::new("a:solidFill");
                let mut srgb = XmlElement::new("a:srgbClr");
                srgb.set_attr("val", c.to_hex_upper());
                sf.children.push(XmlNode::Element(srgb));
                r_pr.children.push(XmlNode::Element(sf));
            }
            if let Some(hlc) = r_spec.highlight {
                let mut hl = XmlElement::new("a:highlight");
                let mut srgb = XmlElement::new("a:srgbClr");
                srgb.set_attr("val", hlc.to_hex_upper());
                hl.children.push(XmlNode::Element(srgb));
                r_pr.children.push(XmlNode::Element(hl));
            }
            if let Some(ref lf) = r_spec.latin_font {
                let mut lat = XmlElement::new("a:latin");
                lat.set_attr("typeface", lf.clone());
                r_pr.children.push(XmlNode::Element(lat));
            }
            if let Some(ref ef) = r_spec.ea_font {
                let mut ea = XmlElement::new("a:ea");
                ea.set_attr("typeface", ef.clone());
                r_pr.children.push(XmlNode::Element(ea));
            }
            r_el.children.push(XmlNode::Element(r_pr));
            let mut t_el = XmlElement::new("a:t");
            t_el.children.push(XmlNode::Text(r_spec.text.clone()));
            r_el.children.push(XmlNode::Element(t_el));
            p_el.children.push(XmlNode::Element(r_el));
        }

        tx_body.children.push(XmlNode::Element(p_el));
    }
}

pub(crate) fn find_shape_recursive_ref<'a>(
    container: &'a XmlElement,
    shape_id: u32,
) -> Option<&'a XmlElement> {
    for node in &container.children {
        if let XmlNode::Element(el) = node {
            match el.local_name() {
                "sp" | "cxnSp" | "pic" | "graphicFrame" => {
                    let nv = el
                        .find_child("nvSpPr")
                        .or_else(|| el.find_child("nvCxnSpPr"))
                        .or_else(|| el.find_child("nvPicPr"))
                        .or_else(|| el.find_child("nvGraphicFramePr"));
                    let id_opt = nv
                        .and_then(|n| n.find_child("cNvPr"))
                        .and_then(|c| c.attr_u32("id"));
                    if id_opt == Some(shape_id) {
                        return Some(el);
                    }
                }
                "grpSp" => {
                    if let Some(found) = find_shape_recursive_ref(el, shape_id) {
                        return Some(found);
                    }
                }
                _ => {}
            }
        }
    }
    None
}

fn replace_raw_node_by_id(
    nodes: &mut [RawSceneNode],
    shape_id: u32,
    replacement: RawSceneNode,
) -> bool {
    for slot in nodes.iter_mut() {
        let matched = match slot {
            RawSceneNode::Leaf(s) => s.id == shape_id,
            RawSceneNode::Table(t) => t.id == shape_id,
            RawSceneNode::Chart(c) => c.id == shape_id,
            RawSceneNode::SmartArt(sa) => sa.id == shape_id,
            RawSceneNode::Group(_) => false,
        };
        if matched {
            *slot = replacement;
            return true;
        }
        if let RawSceneNode::Group(g) = slot {
            if replace_raw_node_by_id(&mut g.children, shape_id, replacement.clone()) {
                return true;
            }
        }
    }
    false
}

pub(crate) fn find_shape_recursive_mut<'a>(
    container: &'a mut XmlElement,
    shape_id: u32,
) -> Option<&'a mut XmlElement> {
    for node in &mut container.children {
        if let XmlNode::Element(el) = node {
            match el.local_name() {
                "sp" | "cxnSp" | "pic" | "graphicFrame" => {
                    let nv = el
                        .find_child("nvSpPr")
                        .or_else(|| el.find_child("nvCxnSpPr"))
                        .or_else(|| el.find_child("nvPicPr"))
                        .or_else(|| el.find_child("nvGraphicFramePr"));
                    let id_opt = nv
                        .and_then(|n| n.find_child("cNvPr"))
                        .and_then(|c| c.attr_u32("id"));
                    if id_opt == Some(shape_id) {
                        return Some(el);
                    }
                }
                "grpSp" => {
                    if let Some(found) = find_shape_recursive_mut(el, shape_id) {
                        return Some(found);
                    }
                }
                _ => {}
            }
        }
    }
    None
}

fn fnv1a_bytes(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

fn fnv1a_xml(mut h: u64, el: &XmlElement) -> u64 {
    h = fnv1a_bytes(h, el.name.as_bytes());
    for (k, v) in &el.attrs {
        h = fnv1a_bytes(h, k.as_bytes());
        h = fnv1a_bytes(h, v.as_bytes());
    }
    for ch in &el.children {
        match ch {
            XmlNode::Element(sub) => h = fnv1a_xml(h, sub),
            XmlNode::Text(t) => h = fnv1a_bytes(h, t.as_bytes()),
        }
    }
    h
}

fn hash_shapes_in_element(
    container: &XmlElement,
    pkg: &OpcPackage,
    rels: &BTreeMap<String, (String, String)>,
    out: &mut HashMap<u32, u64>,
) {
    for node in &container.children {
        if let XmlNode::Element(el) = node {
            match el.local_name() {
                "sp" | "cxnSp" | "pic" | "graphicFrame" => {
                    let nv = el
                        .find_child("nvSpPr")
                        .or_else(|| el.find_child("nvCxnSpPr"))
                        .or_else(|| el.find_child("nvPicPr"))
                        .or_else(|| el.find_child("nvGraphicFramePr"));
                    if let Some(id) = nv
                        .and_then(|n| n.find_child("cNvPr"))
                        .and_then(|c| c.attr_u32("id"))
                    {
                        let mut h = fnv1a_xml(0xCBF2_9CE4_8422_2325, el);
                        if el.local_name() == "graphicFrame" {
                            if let Some(rid) = extract_chart_rel_id(el) {
                                if let Some((_, cpath)) = rels.get(&rid) {
                                    if let Some(cbytes) = pkg.get_part(cpath) {
                                        h = fnv1a_bytes(h, &cbytes);
                                    }
                                }
                            }
                        }
                        out.insert(id, h);
                    }
                }
                "grpSp" => hash_shapes_in_element(el, pkg, rels, out),
                _ => {}
            }
        }
    }
}
