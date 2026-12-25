//! Compiled scene graph data types shared between `pptx5-layout`, `pptx5-query`,
//! and `pptx5-raster` without creating a cross-layer `pptx5-raster -> pptx5-query` dependency.

use crate::CompiledTextLayout;
use pptx5_geom::ArenaPathRef;
use pptx5_model::{
    AabbEmu, Affine2D, Emu, ExtraShapeEffects, FillStyle, OuterShadowSpec, ParagraphModel,
    ShapeFlags, StrokeStyle, TextBodyProps, Transform2D,
};

/// A single compiled vector or text primitive belonging to a [`CompiledChart`].
#[derive(Debug, Clone)]
pub enum ChartPrimitive {
    /// A vector path referencing geometry in the slide's [`pptx5_geom::PathArena`].
    Path {
        /// Arena reference to the flattened/cubic path geometry.
        path_ref: ArenaPathRef,
        /// Fill style applied to the path interior.
        fill: FillStyle,
        /// Optional outline stroke style.
        stroke: Option<StrokeStyle>,
    },
    /// Positioned chart text (title, axis tick label, legend entry, or data label).
    Text {
        /// Horizontal offset in chart-local EMU.
        x_emu: i64,
        /// Vertical offset in chart-local EMU.
        y_emu: i64,
        /// Compiled rich text glyph layout.
        layout: CompiledTextLayout,
    },
}

/// Compiled DrawingML ChartML frame ready for SVG, PDF, Canvas2D, or WebGPU rendering.
#[derive(Debug, Clone)]
pub struct CompiledChart {
    /// Total chart frame width in EMU.
    pub total_w_emu: i64,
    /// Total chart frame height in EMU.
    pub total_h_emu: i64,
    /// Ordered list of vector and text primitives in painter's order.
    pub primitives: Vec<ChartPrimitive>,
    /// Number of series compiled across all plot groups.
    pub series_count: usize,
    /// Total number of plotted data points compiled.
    pub points_compiled: usize,
    /// Number of data points pruned by viewport culling.
    pub points_pruned_by_viewport: usize,
}

/// A single resolved anchor cell in a [`CompiledTable`].
#[derive(Debug, Clone)]
pub struct CompiledTableCell {
    /// Zero-based starting row index.
    pub row: u16,
    /// Zero-based starting column index.
    pub col: u16,
    /// Number of columns spanned by this cell (`>= 1`).
    pub grid_span: u16,
    /// Number of rows spanned by this cell (`>= 1`).
    pub row_span: u16,
    /// Cell left offset in table-local EMU.
    pub x_emu: i64,
    /// Cell top offset in table-local EMU.
    pub y_emu: i64,
    /// Cell width in EMU (across all spanned columns).
    pub w_emu: i64,
    /// Cell height in EMU (across all spanned rows).
    pub h_emu: i64,
    /// Resolved cell background fill after table style cascade.
    pub fill: FillStyle,
    /// Optional top-left to bottom-right diagonal border stroke.
    pub diag_tl_to_br: Option<StrokeStyle>,
    /// Optional bottom-left to top-right diagonal border stroke.
    pub diag_bl_to_tr: Option<StrokeStyle>,
    /// Compiled cell text layout, if the cell contains text.
    pub text_layout: Option<CompiledTextLayout>,
}

/// A resolved shared-edge border segment in a [`CompiledTable`].
#[derive(Debug, Clone, Copy)]
pub struct CompiledTableBorderSegment {
    /// Segment start X coordinate in table-local EMU.
    pub x0_emu: i64,
    /// Segment start Y coordinate in table-local EMU.
    pub y0_emu: i64,
    /// Segment end X coordinate in table-local EMU.
    pub x1_emu: i64,
    /// Segment end Y coordinate in table-local EMU.
    pub y1_emu: i64,
    /// Winning border stroke after ECMA-376 conflict resolution.
    pub stroke: StrokeStyle,
}

/// Compiled DrawingML table (`a:tbl`) with resolved row/column offsets, cells, and borders.
#[derive(Debug, Clone)]
pub struct CompiledTable {
    /// Total number of rows in the table grid.
    pub rows: usize,
    /// Total number of columns in the table grid.
    pub cols: usize,
    /// Total resolved table width in EMU.
    pub total_w_emu: i64,
    /// Total resolved table height in EMU.
    pub total_h_emu: i64,
    /// Prefix-sum column X offsets in EMU (`len == cols + 1`).
    pub col_x_offsets: Vec<i64>,
    /// Prefix-sum row Y offsets in EMU (`len == rows + 1`).
    pub row_y_offsets: Vec<i64>,
    /// Table-level background fill style.
    pub table_bg: FillStyle,
    /// Resolved non-continuation anchor cells visible in the query viewport.
    pub cells: Vec<CompiledTableCell>,
    /// Deduplicated shared-edge border segments.
    pub border_segments: Vec<CompiledTableBorderSegment>,
}

/// Fully resolved slide scene node emitted by the query engine and consumed by rasterizers and exporters.
#[derive(Debug, Clone)]
pub struct CompiledSceneNode {
    /// Unique shape identifier (`p:cNvPr/@id`) within the slide.
    pub id: u32,
    /// Painter's-order z-index on the resolved slide.
    pub z_order: u32,
    /// Shape name (`p:cNvPr/@name`).
    pub name: String,
    /// Packed shape capability and visibility flags.
    pub flags: ShapeFlags,
    /// Unrotated local shape width and height in EMU.
    pub local_size: (Emu, Emu),
    /// Local 2D transform (`a:xfrm`) before group nesting.
    pub local_xfrm: Transform2D,
    /// Composed slide-space affine transform matrix.
    pub world_affine: Affine2D,
    /// Slide-space axis-aligned bounding box in EMU.
    pub world_aabb: AabbEmu,
    /// OOXML preset geometry name (or `"custom"`, `"table"`, `"chart"`, `"smartArt"`).
    pub preset_name: String,
    /// Optional compiled vector path in the slide's [`pptx5_geom::PathArena`].
    pub path_ref: Option<ArenaPathRef>,
    /// Resolved shape interior fill style.
    pub fill: FillStyle,
    /// Optional resolved outline stroke style.
    pub stroke: Option<StrokeStyle>,
    /// Optional outer drop-shadow effect specification.
    pub shadow: Option<OuterShadowSpec>,
    /// Additional DrawingML effects (glow, soft edge, reflection, 3D bevel/camera).
    pub extra_effects: ExtraShapeEffects,
    /// Optional fill coordinate-space override for group-inherited fills (`grpFill`).
    pub fill_space_override: Option<(Affine2D, (Emu, Emu))>,
    /// Text body properties (`a:bodyPr`).
    pub body_props: TextBodyProps,
    /// Raw text paragraphs for text extraction and search indexing.
    pub paragraphs: Vec<ParagraphModel>,
    /// Compiled positioned glyph and decoration layout, if text was projected.
    pub text_layout: Option<CompiledTextLayout>,
    /// Compiled table geometry and cells, if this node is a graphic frame table.
    pub table: Option<CompiledTable>,
    /// Compiled chart primitives, if this node is a graphic frame chart.
    pub chart: Option<CompiledChart>,
}
