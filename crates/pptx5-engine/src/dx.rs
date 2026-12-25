//! Developer-Experience (DX) Layer: Structured Diagnostics, Fluent Query DSL,
//! Atomic Multi-Property Shape, Rich Text, Office MathML (`m:oMath`), DrawingML Table (`a:tbl`),
//! and Native ChartML (`c:chart`) Builders, plus Subpath/Grid/Frame-Exact Hit Testing.

use crate::{EditCommand, EngineError, PresentationSession};
use pptx5_geom::{FlattenedContour, PathArena, PresetId, SubpathShade};
use pptx5_model::{
    AabbEmu, BulletMode, DashPreset, Emu, FillStyle, LegendPos, MathNode, RgbColor, StrikeKind,
    TableFlags, TextAlign, TextAnchor, UnderlineKind,
};
use pptx5_query::{CompiledSceneNode, ExplainPlan, Projection, QueryOutput, SceneQuery};
use std::fmt;

/// Severity level for a non-fatal presentation diagnostic.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagSeverity {
    Info,
    Warning,
}

/// Structured machine-readable diagnostic code emitted during slide resolution or validation.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagCode {
    MissingRelationship,
    UnsupportedMediaFormat,
    BrokenPlaceholderChain,
    EmptyGeometryPath,
    UnsafeHyperlinkBlocked,
}

/// Structured presentation diagnostic with part path, optional shape ID, and remediation hint.
#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub code: DiagCode,
    pub severity: DiagSeverity,
    pub part_path: String,
    pub shape_id: Option<u32>,
    pub message: String,
    pub hint: &'static str,
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.shape_id {
            Some(id) => write!(
                f,
                "[{:?}:{:?}] {} (shape #{}): {} | hint: {}",
                self.severity, self.code, self.part_path, id, self.message, self.hint
            ),
            None => write!(
                f,
                "[{:?}:{:?}] {}: {} | hint: {}",
                self.severity, self.code, self.part_path, self.message, self.hint
            ),
        }
    }
}

/// Fluent query builder for executing projected and viewport-culled slide scene queries.
pub struct SlideQueryBuilder<'a> {
    session: &'a PresentationSession,
    slide_index: usize,
    query: SceneQuery,
}

impl<'a> SlideQueryBuilder<'a> {
    pub(crate) fn new(session: &'a PresentationSession, slide_index: usize) -> Self {
        Self {
            session,
            slide_index,
            query: SceneQuery::full_render(),
        }
    }

    /// Restricts query execution to shapes intersecting the EMU rectangle `(x, y, w, h)`.
    pub fn in_rect_emu(mut self, x: i64, y: i64, w: i64, h: i64) -> Self {
        self.query.viewport = Some(AabbEmu::new(x, y, x.saturating_add(w), y.saturating_add(h)));
        self
    }

    /// Restricts query execution to shapes intersecting the 96-DPI pixel rectangle `(x, y, w, h)`.
    pub fn in_rect_px(self, x: f64, y: f64, w: f64, h: f64) -> Self {
        self.in_rect_emu(
            Emu::from_px(x).0,
            Emu::from_px(y).0,
            Emu::from_px(w).0,
            Emu::from_px(h).0,
        )
    }

    /// Selects [`Projection::BOUNDS_ONLY`] to skip geometry, fill, text, table, and chart compilation.
    pub fn bounds_only(mut self) -> Self {
        self.query.projection = Projection::BOUNDS_ONLY;
        self
    }

    /// Selects [`Projection::WIREFRAME`] to resolve bounds and vector paths only.
    pub fn wireframe(mut self) -> Self {
        self.query.projection = Projection::WIREFRAME;
        self
    }

    /// Selects [`Projection::HIT_TEST`] to resolve geometry, fills, tables, and charts for picking.
    pub fn hit_test_mode(mut self) -> Self {
        self.query.projection = Projection::HIT_TEST;
        self
    }

    /// Selects [`Projection::SHAPES_NO_TEXT`] to resolve all shapes without text glyph layout.
    pub fn shapes_without_text(mut self) -> Self {
        self.query.projection = Projection::SHAPES_NO_TEXT;
        self
    }

    /// Selects [`Projection::FULL_RENDER`] to resolve all visual, text, table, and chart layers.
    pub fn full_render(mut self) -> Self {
        self.query.projection = Projection::FULL_RENDER;
        self
    }

    /// Sets an explicit custom [`Projection`] bitmask.
    pub fn projection(mut self, proj: Projection) -> Self {
        self.query.projection = proj;
        self
    }

    /// Controls whether hidden shapes are included in the query output.
    pub fn include_hidden(mut self, include: bool) -> Self {
        self.query.include_hidden = include;
        self
    }

    /// Restricts query output to picture shapes (`p:pic`) only.
    pub fn only_pictures(mut self) -> Self {
        self.query.only_pictures = true;
        self
    }

    /// Filters query output to the single shape matching `shape_id`.
    pub fn only_shape(mut self, shape_id: u32) -> Self {
        self.query.shape_id_filter = Some(shape_id);
        self
    }

    /// Executes the configured slide query and returns its [`QueryOutput`].
    pub fn run(self) -> Result<QueryOutput, EngineError> {
        self.session.execute_query(self.slide_index, &self.query)
    }

    /// Executes the configured slide query and returns only its [`ExplainPlan`] telemetry.
    pub fn explain(self) -> Result<ExplainPlan, EngineError> {
        Ok(self.run()?.explain)
    }
}

/// Specification for a single styled text run inside a [`RichParagraphSpec`].
#[derive(Debug, Clone)]
pub struct RichRunSpec {
    pub text: String,
    pub is_line_break: bool,
    pub font_size_hundredths_pt: Option<u32>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<UnderlineKind>,
    pub strike: Option<StrikeKind>,
    pub color: Option<RgbColor>,
    pub highlight: Option<RgbColor>,
    pub latin_font: Option<String>,
    pub ea_font: Option<String>,
    pub char_spacing_hundredths_pt: Option<i32>,
    pub baseline_100k: Option<i32>,
}

impl RichRunSpec {
    /// Creates a plain text run with default inherited styling.
    pub fn text(content: impl Into<String>) -> Self {
        Self {
            text: content.into(),
            is_line_break: false,
            font_size_hundredths_pt: None,
            bold: None,
            italic: None,
            underline: None,
            strike: None,
            color: None,
            highlight: None,
            latin_font: None,
            ea_font: None,
            char_spacing_hundredths_pt: None,
            baseline_100k: None,
        }
    }

    /// Creates an explicit soft line break (`a:br`) run.
    pub fn line_break() -> Self {
        let mut s = Self::text("\n");
        s.is_line_break = true;
        s
    }

    /// Sets the run font size in points.
    pub fn size_pt(mut self, pt: f64) -> Self {
        self.font_size_hundredths_pt = Some((pt * 100.0).round().clamp(100.0, 400_000.0) as u32);
        self
    }

    /// Sets bold weight on this run.
    pub fn bold(mut self, yes: bool) -> Self {
        self.bold = Some(yes);
        self
    }

    /// Sets italic slant on this run.
    pub fn italic(mut self, yes: bool) -> Self {
        self.italic = Some(yes);
        self
    }

    /// Sets the underline style for this run.
    pub fn underline(mut self, kind: UnderlineKind) -> Self {
        self.underline = Some(kind);
        self
    }

    /// Sets the strikethrough style for this run.
    pub fn strike(mut self, kind: StrikeKind) -> Self {
        self.strike = Some(kind);
        self
    }

    /// Sets the foreground text color from an [`RgbColor`].
    pub fn color_rgb(mut self, c: RgbColor) -> Self {
        self.color = Some(c);
        self
    }

    /// Sets the foreground text color from a 6-digit hex string.
    pub fn color_hex(mut self, hex: &str) -> Self {
        self.color = RgbColor::from_hex(hex);
        self
    }

    /// Sets the run background highlight color from a 6-digit hex string.
    pub fn highlight_hex(mut self, hex: &str) -> Self {
        self.highlight = RgbColor::from_hex(hex);
        self
    }

    /// Sets the Latin typeface (`a:latin`) for this run.
    pub fn font(mut self, latin: impl Into<String>) -> Self {
        self.latin_font = Some(latin.into());
        self
    }

    /// Sets the East Asian typeface (`a:ea`) for this run.
    pub fn east_asian_font(mut self, ea: impl Into<String>) -> Self {
        self.ea_font = Some(ea.into());
        self
    }

    /// Sets character tracking/letter-spacing in points.
    pub fn tracking_pt(mut self, pt: f64) -> Self {
        self.char_spacing_hundredths_pt = Some((pt * 100.0).round() as i32);
        self
    }

    /// Elevates the run baseline for superscript rendering (+30%).
    pub fn superscript(mut self) -> Self {
        self.baseline_100k = Some(30_000);
        self
    }

    /// Lowers the run baseline for subscript rendering (-25%).
    pub fn subscript(mut self) -> Self {
        self.baseline_100k = Some(-25_000);
        self
    }
}

/// Specification for a rich text paragraph including alignment, bullets, spacing, and runs.
#[derive(Debug, Clone)]
pub struct RichParagraphSpec {
    pub level: u8,
    pub align: Option<TextAlign>,
    pub mar_l: Option<Emu>,
    pub indent: Option<Emu>,
    pub line_spacing_pct_100k: Option<i32>,
    pub space_before_pts_100: Option<i32>,
    pub space_after_pts_100: Option<i32>,
    pub bullet: Option<BulletMode>,
    pub bullet_color: Option<RgbColor>,
    pub runs: Vec<RichRunSpec>,
}

impl Default for RichParagraphSpec {
    fn default() -> Self {
        Self::new()
    }
}

impl RichParagraphSpec {
    /// Creates an empty level-0 paragraph specification.
    pub fn new() -> Self {
        Self {
            level: 0,
            align: None,
            mar_l: None,
            indent: None,
            line_spacing_pct_100k: None,
            space_before_pts_100: None,
            space_after_pts_100: None,
            bullet: None,
            bullet_color: None,
            runs: Vec::new(),
        }
    }

    /// Sets the outline indentation level (`0..=8`).
    pub fn level(mut self, lvl: u8) -> Self {
        self.level = lvl.min(8);
        self
    }

    /// Sets horizontal paragraph alignment.
    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = Some(align);
        self
    }

    /// Sets left margin and first-line indent in EMU.
    pub fn margins_emu(mut self, mar_l: i64, indent: i64) -> Self {
        self.mar_l = Some(Emu(mar_l.max(0)));
        self.indent = Some(Emu(indent));
        self
    }

    /// Sets proportional line spacing as a percentage (e.g. `120.0` for 1.2x).
    pub fn line_spacing_pct(mut self, pct: f64) -> Self {
        self.line_spacing_pct_100k = Some((pct * 1000.0).round() as i32);
        self
    }

    /// Sets space before the paragraph in points.
    pub fn space_before_pt(mut self, pt: f64) -> Self {
        self.space_before_pts_100 = Some((pt * 100.0).round().max(0.0) as i32);
        self
    }

    /// Sets space after the paragraph in points.
    pub fn space_after_pt(mut self, pt: f64) -> Self {
        self.space_after_pts_100 = Some((pt * 100.0).round().max(0.0) as i32);
        self
    }

    /// Assigns a character bullet glyph (e.g. `'•'`).
    pub fn bullet_char(mut self, ch: char) -> Self {
        self.bullet = Some(BulletMode::Char(ch));
        self
    }

    /// Assigns an OOXML auto-numbering scheme (e.g. `"arabicPeriod"`) starting at `start_at`.
    pub fn auto_number(mut self, scheme: impl Into<String>, start_at: u32) -> Self {
        self.bullet = Some(BulletMode::AutoNum {
            scheme: scheme.into(),
            start_at: start_at.max(1),
        });
        self
    }

    /// Explicitly disables bullets (`a:buNone`) on this paragraph.
    pub fn no_bullet(mut self) -> Self {
        self.bullet = Some(BulletMode::None);
        self
    }

    /// Sets the bullet glyph color from a 6-digit hex string.
    pub fn bullet_color_hex(mut self, hex: &str) -> Self {
        self.bullet_color = RgbColor::from_hex(hex);
        self
    }

    /// Appends a [`RichRunSpec`] to this paragraph.
    pub fn add_run(mut self, run: RichRunSpec) -> Self {
        self.runs.push(run);
        self
    }

    /// Appends a soft line break (`a:br`) to this paragraph.
    pub fn add_line_break(mut self) -> Self {
        self.runs.push(RichRunSpec::line_break());
        self
    }
}

/// Specification for an entire shape text body (`p:txBody`) used in rich text patches.
#[derive(Debug, Clone, Default)]
pub struct RichTextBodySpec {
    pub anchor: Option<TextAnchor>,
    pub insets_emu: Option<(Emu, Emu, Emu, Emu)>,
    pub autofit_font_scale_100k: Option<i32>,
    pub wrap: Option<bool>,
    pub paragraphs: Vec<RichParagraphSpec>,
}

/// Ergonomic constructors for recursive Office MathML (`m:oMath`) expression trees.
pub struct MathFormula;

impl MathFormula {
    /// Creates an italic mathematical variable run.
    pub fn var(text: impl Into<String>) -> MathNode {
        MathNode::Run {
            text: text.into(),
            plain_upright: false,
            bold: false,
            color: None,
            size_hundredths_pt: None,
        }
    }

    /// Creates a bold mathematical variable run.
    pub fn bold_var(text: impl Into<String>) -> MathNode {
        MathNode::Run {
            text: text.into(),
            plain_upright: false,
            bold: true,
            color: None,
            size_hundredths_pt: None,
        }
    }

    /// Creates an upright numeric literal math run.
    pub fn num(text: impl Into<String>) -> MathNode {
        MathNode::Run {
            text: text.into(),
            plain_upright: true,
            bold: false,
            color: None,
            size_hundredths_pt: None,
        }
    }

    /// Creates an upright mathematical operator run.
    pub fn op(text: impl Into<String>) -> MathNode {
        MathNode::Run {
            text: text.into(),
            plain_upright: true,
            bold: false,
            color: None,
            size_hundredths_pt: None,
        }
    }

    /// Creates an upright plain-text math run.
    pub fn text(text: impl Into<String>) -> MathNode {
        MathNode::Run {
            text: text.into(),
            plain_upright: true,
            bold: false,
            color: None,
            size_hundredths_pt: None,
        }
    }

    /// Creates a standard barred fraction node (`num / den`).
    pub fn frac(num: Vec<MathNode>, den: Vec<MathNode>) -> MathNode {
        MathNode::Fraction {
            num,
            den,
            no_bar: false,
        }
    }

    /// Creates a square-root radical node.
    pub fn sqrt(radicand: Vec<MathNode>) -> MathNode {
        MathNode::Radical {
            degree: None,
            radicand,
        }
    }

    /// Creates an nth-root radical node with explicit `degree`.
    pub fn root(degree: Vec<MathNode>, radicand: Vec<MathNode>) -> MathNode {
        MathNode::Radical {
            degree: Some(degree),
            radicand,
        }
    }

    /// Creates a superscript expression (`base^sup`).
    pub fn sup(base: Vec<MathNode>, sup: Vec<MathNode>) -> MathNode {
        MathNode::Script {
            base,
            sub: None,
            sup: Some(sup),
        }
    }

    /// Creates a subscript expression (`base_sub`).
    pub fn sub(base: Vec<MathNode>, sub: Vec<MathNode>) -> MathNode {
        MathNode::Script {
            base,
            sub: Some(sub),
            sup: None,
        }
    }

    /// Creates a combined subscript and superscript expression (`base_sub^sup`).
    pub fn subsup(base: Vec<MathNode>, sub: Vec<MathNode>, sup: Vec<MathNode>) -> MathNode {
        MathNode::Script {
            base,
            sub: Some(sub),
            sup: Some(sup),
        }
    }

    /// Creates an n-ary operator node (integral, summation, product) with optional limits.
    pub fn nary(
        chr: char,
        sub: Option<Vec<MathNode>>,
        sup: Option<Vec<MathNode>>,
        body: Vec<MathNode>,
        under_over: bool,
    ) -> MathNode {
        MathNode::Nary {
            chr,
            sub,
            sup,
            body,
            under_over,
        }
    }

    /// Wraps `inner` in stretchy parentheses `(...)`.
    pub fn parens(inner: Vec<MathNode>) -> MathNode {
        MathNode::Delimiter {
            beg_chr: '(',
            end_chr: ')',
            sep_chr: '\0',
            items: vec![inner],
        }
    }

    /// Wraps `inner` in stretchy square brackets `[...]`.
    pub fn brackets(inner: Vec<MathNode>) -> MathNode {
        MathNode::Delimiter {
            beg_chr: '[',
            end_chr: ']',
            sep_chr: '\0',
            items: vec![inner],
        }
    }

    /// Wraps `inner` in stretchy curly braces `{...}`.
    pub fn braces(inner: Vec<MathNode>) -> MathNode {
        MathNode::Delimiter {
            beg_chr: '{',
            end_chr: '}',
            sep_chr: '\0',
            items: vec![inner],
        }
    }

    /// Creates a 2D matrix math node from row-major cell trees.
    pub fn matrix(rows: Vec<Vec<Vec<MathNode>>>) -> MathNode {
        MathNode::Matrix { rows }
    }
}

/// High-level chart family selector for [`ChartBuilder`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartKindSpec {
    ClusteredColumn,
    HorizontalBar,
    StackedColumn,
    PercentStackedColumn,
    Line { smooth: bool },
    Area { stacked: bool },
    Pie { explosion_pct: u32 },
    Doughnut { hole_pct: u8 },
    Scatter { linear_trendline: bool },
    Radar { filled: bool },
}

/// Specification for one data series inside a [`ChartSpec`].
#[derive(Debug, Clone)]
pub struct ChartSeriesSpec {
    pub name: String,
    pub values: Vec<f64>,
    pub x_values: Option<Vec<f64>>,
    pub color: Option<RgbColor>,
    pub show_data_labels: bool,
}

impl ChartSeriesSpec {
    /// Creates a chart series with `name` and Y values.
    pub fn new(name: impl Into<String>, values: Vec<f64>) -> Self {
        Self {
            name: name.into(),
            values,
            x_values: None,
            color: None,
            show_data_labels: false,
        }
    }

    /// Attaches explicit X coordinates for scatter or bubble charts.
    pub fn with_x_values(mut self, x_values: Vec<f64>) -> Self {
        self.x_values = Some(x_values);
        self
    }

    /// Sets the series primary color from an [`RgbColor`].
    pub fn color_rgb(mut self, color: RgbColor) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets the series primary color from a 6-digit hex string.
    pub fn color_hex(mut self, hex: &str) -> Self {
        self.color = RgbColor::from_hex(hex);
        self
    }

    /// Toggles data value labels on this series.
    pub fn data_labels(mut self, show: bool) -> Self {
        self.show_data_labels = show;
        self
    }
}

/// Complete specification for authoring a native ChartML graphic frame.
#[derive(Debug, Clone)]
pub struct ChartSpec {
    pub name: String,
    pub x: Emu,
    pub y: Emu,
    pub cx: Emu,
    pub cy: Emu,
    pub kind: ChartKindSpec,
    pub title: Option<String>,
    pub legend_pos: Option<LegendPos>,
    pub categories: Vec<String>,
    pub series: Vec<ChartSeriesSpec>,
}

/// Fluent builder producing an [`EditCommand::AddChart`] command.
#[derive(Debug, Clone)]
pub struct ChartBuilder {
    slide_index: usize,
    shape_id: u32,
    spec: ChartSpec,
}

impl ChartBuilder {
    /// Starts a new chart builder targeting `slide_index` with `shape_id` and `kind`.
    pub fn on_slide(slide_index: usize, shape_id: u32, kind: ChartKindSpec) -> Self {
        Self {
            slide_index,
            shape_id,
            spec: ChartSpec {
                name: format!("Chart {}", shape_id),
                x: Emu(457_200),
                y: Emu(914_400),
                cx: Emu(4_572_000),
                cy: Emu(3_200_400),
                kind,
                title: None,
                legend_pos: Some(LegendPos::Bottom),
                categories: Vec::new(),
                series: Vec::new(),
            },
        }
    }

    /// Sets the chart graphic frame name (`p:cNvPr/@name`).
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.spec.name = name.into();
        self
    }

    /// Positions the chart top-left corner at `(x, y)` in EMU.
    pub fn at_emu(mut self, x: i64, y: i64) -> Self {
        self.spec.x = Emu(x);
        self.spec.y = Emu(y);
        self
    }

    /// Positions the chart top-left corner at `(x_px, y_px)` in 96-DPI pixels.
    pub fn at_px(self, x_px: f64, y_px: f64) -> Self {
        self.at_emu(Emu::from_px(x_px).0, Emu::from_px(y_px).0)
    }

    /// Sets the chart frame size `(cx, cy)` in EMU.
    pub fn size_emu(mut self, cx: i64, cy: i64) -> Self {
        self.spec.cx = Emu(cx.max(91_440));
        self.spec.cy = Emu(cy.max(91_440));
        self
    }

    /// Sets the chart frame size `(w_px, h_px)` in 96-DPI pixels.
    pub fn size_px(self, w_px: f64, h_px: f64) -> Self {
        self.size_emu(Emu::from_px(w_px).0, Emu::from_px(h_px).0)
    }

    /// Sets an explicit chart title string.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.spec.title = Some(title.into());
        self
    }

    /// Places the chart legend at `pos`.
    pub fn legend(mut self, pos: LegendPos) -> Self {
        self.spec.legend_pos = Some(pos);
        self
    }

    /// Hides the chart legend.
    pub fn no_legend(mut self) -> Self {
        self.spec.legend_pos = None;
        self
    }

    /// Sets the category axis labels for all series.
    pub fn categories<I, S>(mut self, cats: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.spec.categories = cats.into_iter().map(Into::into).collect();
        self
    }

    /// Appends a [`ChartSeriesSpec`] to the chart.
    pub fn add_series(mut self, series: ChartSeriesSpec) -> Self {
        self.spec.series.push(series);
        self
    }

    /// Consumes the builder and returns an [`EditCommand::AddChart`].
    pub fn into_command(self) -> EditCommand {
        EditCommand::AddChart {
            slide_index: self.slide_index,
            shape_id: self.shape_id,
            spec: self.spec,
        }
    }
}

/// Patch payload updating a single numeric chart data point.
#[derive(Debug, Clone)]
pub struct ChartValuePatch {
    pub series_index: usize,
    pub point_index: usize,
    pub new_value: f64,
    pub new_x_value: Option<f64>,
}

/// Fluent builder producing an [`EditCommand::PatchChartValue`] command.
#[derive(Debug, Clone)]
pub struct ChartValuePatchBuilder {
    slide_index: usize,
    shape_id: u32,
    patch: ChartValuePatch,
}

impl ChartValuePatchBuilder {
    /// Targets point `(series_index, point_index)` of `chart_shape_id` on `slide_index`.
    pub fn on_slide(
        slide_index: usize,
        chart_shape_id: u32,
        series_index: usize,
        point_index: usize,
        new_value: f64,
    ) -> Self {
        Self {
            slide_index,
            shape_id: chart_shape_id,
            patch: ChartValuePatch {
                series_index,
                point_index,
                new_value,
                new_x_value: None,
            },
        }
    }

    /// Also updates the X coordinate for scatter/bubble charts.
    pub fn with_x_value(mut self, x_val: f64) -> Self {
        self.patch.new_x_value = Some(x_val);
        self
    }

    /// Consumes the builder and returns an [`EditCommand::PatchChartValue`].
    pub fn into_command(self) -> EditCommand {
        EditCommand::PatchChartValue {
            slide_index: self.slide_index,
            shape_id: self.shape_id,
            patch: self.patch,
        }
    }
}

/// Specification for a single cell inside a [`TableSpec`].
#[derive(Debug, Clone)]
pub struct TableCellSpec {
    pub text: String,
    pub fill: Option<RgbColor>,
    pub text_color: Option<RgbColor>,
    pub font_size_hundredths_pt: Option<u32>,
    pub bold: Option<bool>,
    pub align: Option<TextAlign>,
    pub anchor: Option<TextAnchor>,
    pub grid_span: u16,
    pub row_span: u16,
    pub h_merge: bool,
    pub v_merge: bool,
}

impl Default for TableCellSpec {
    fn default() -> Self {
        Self {
            text: String::new(),
            fill: None,
            text_color: None,
            font_size_hundredths_pt: None,
            bold: None,
            align: None,
            anchor: None,
            grid_span: 1,
            row_span: 1,
            h_merge: false,
            v_merge: false,
        }
    }
}

/// Complete specification for authoring a DrawingML table (`a:tbl`) graphic frame.
#[derive(Debug, Clone)]
pub struct TableSpec {
    pub name: String,
    pub x: Emu,
    pub y: Emu,
    pub table_flags: TableFlags,
    pub style_id: Option<String>,
    pub col_widths: Vec<Emu>,
    pub row_heights: Vec<Emu>,
    pub cells: Vec<TableCellSpec>,
}

/// Fluent builder producing an [`EditCommand::AddTable`] command.
#[derive(Debug, Clone)]
pub struct TableBuilder {
    slide_index: usize,
    shape_id: u32,
    spec: TableSpec,
}

impl TableBuilder {
    /// Starts a new `rows x cols` table builder on `slide_index` with `shape_id`.
    pub fn on_slide(slide_index: usize, shape_id: u32, rows: usize, cols: usize) -> Self {
        let r = rows.max(1);
        let c = cols.max(1);
        let mut tf = TableFlags::default();
        tf.set(TableFlags::FIRST_ROW | TableFlags::BAND_ROW, true);
        Self {
            slide_index,
            shape_id,
            spec: TableSpec {
                name: format!("Table {}", shape_id),
                x: Emu(457_200),
                y: Emu(914_400),
                table_flags: tf,
                style_id: Some("{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}".to_string()),
                col_widths: vec![Emu(1_371_600); c],
                row_heights: vec![Emu(370_840); r],
                cells: vec![TableCellSpec::default(); r * c],
            },
        }
    }

    /// Sets the table graphic frame name.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.spec.name = name.into();
        self
    }

    /// Positions the table top-left corner at `(x, y)` in EMU.
    pub fn at_emu(mut self, x: i64, y: i64) -> Self {
        self.spec.x = Emu(x);
        self.spec.y = Emu(y);
        self
    }

    /// Positions the table top-left corner at `(x_px, y_px)` in 96-DPI pixels.
    pub fn at_px(self, x_px: f64, y_px: f64) -> Self {
        self.at_emu(Emu::from_px(x_px).0, Emu::from_px(y_px).0)
    }

    /// Assigns an Office table style GUID to the table.
    pub fn style_id(mut self, guid: impl Into<String>) -> Self {
        self.spec.style_id = Some(guid.into());
        self
    }

    /// Configures header/banding table flags (`firstRow`, `bandRow`, `firstCol`, `lastRow`).
    pub fn flags(
        mut self,
        first_row: bool,
        band_row: bool,
        first_col: bool,
        last_row: bool,
    ) -> Self {
        self.spec.table_flags.set(TableFlags::FIRST_ROW, first_row);
        self.spec.table_flags.set(TableFlags::BAND_ROW, band_row);
        self.spec.table_flags.set(TableFlags::FIRST_COL, first_col);
        self.spec.table_flags.set(TableFlags::LAST_ROW, last_row);
        self
    }

    /// Sets explicit grid column widths in EMU.
    pub fn col_widths_emu(mut self, widths: &[i64]) -> Self {
        if widths.len() == self.spec.col_widths.len() {
            self.spec.col_widths = widths.iter().map(|&w| Emu(w.max(12_700))).collect();
        }
        self
    }

    /// Sets explicit row heights in EMU (`0` enables automatic content-height expansion).
    pub fn row_heights_emu(mut self, heights: &[i64]) -> Self {
        if heights.len() == self.spec.row_heights.len() {
            self.spec.row_heights = heights.iter().map(|&h| Emu(h.max(0))).collect();
        }
        self
    }

    /// Sets plain text content for cell `(row, col)`.
    pub fn cell_text(mut self, row: usize, col: usize, text: impl Into<String>) -> Self {
        let cols = self.spec.col_widths.len();
        let rows = self.spec.row_heights.len();
        if row < rows && col < cols {
            self.spec.cells[row * cols + col].text = text.into();
        }
        self
    }

    /// Sets an explicit solid hex fill color for cell `(row, col)`.
    pub fn cell_fill_hex(mut self, row: usize, col: usize, hex: &str) -> Self {
        let cols = self.spec.col_widths.len();
        let rows = self.spec.row_heights.len();
        if row < rows && col < cols {
            self.spec.cells[row * cols + col].fill = RgbColor::from_hex(hex);
        }
        self
    }

    /// Sets vertical text anchor alignment for cell `(row, col)`.
    pub fn cell_anchor(mut self, row: usize, col: usize, anchor: TextAnchor) -> Self {
        let cols = self.spec.col_widths.len();
        let rows = self.spec.row_heights.len();
        if row < rows && col < cols {
            self.spec.cells[row * cols + col].anchor = Some(anchor);
        }
        self
    }

    /// Merges a rectangular cell block starting at `(row, col)` spanning `(row_span, col_span)`.
    pub fn merge_cells(mut self, row: usize, col: usize, row_span: usize, col_span: usize) -> Self {
        let rows = self.spec.row_heights.len();
        let cols = self.spec.col_widths.len();
        if row >= rows || col >= cols {
            return self;
        }
        let rs = row_span.clamp(1, rows - row);
        let cs = col_span.clamp(1, cols - col);
        let anchor_idx = row * cols + col;
        self.spec.cells[anchor_idx].row_span = rs as u16;
        self.spec.cells[anchor_idx].grid_span = cs as u16;
        for dr in 0..rs {
            for dc in 0..cs {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let idx = (row + dr) * cols + (col + dc);
                if dc > 0 {
                    self.spec.cells[idx].h_merge = true;
                }
                if dr > 0 {
                    self.spec.cells[idx].v_merge = true;
                }
            }
        }
        self
    }

    /// Consumes the builder and returns an [`EditCommand::AddTable`].
    pub fn into_command(self) -> EditCommand {
        EditCommand::AddTable {
            slide_index: self.slide_index,
            shape_id: self.shape_id,
            spec: self.spec,
        }
    }
}

/// Patch payload modifying a single table cell's text, fill, margins, or merge span.
#[derive(Debug, Clone)]
pub struct TableCellPatch {
    pub row: usize,
    pub col: usize,
    pub text: Option<String>,
    pub rich_text: Option<RichTextBodySpec>,
    pub fill: Option<RgbColor>,
    pub anchor: Option<TextAnchor>,
    pub margins_emu: Option<(Emu, Emu, Emu, Emu)>,
    pub merge_span: Option<(u16, u16)>,
}

/// Fluent builder producing an [`EditCommand::PatchTableCell`] command.
#[derive(Debug, Clone)]
pub struct TableCellPatchBuilder {
    slide_index: usize,
    shape_id: u32,
    patch: TableCellPatch,
}

impl TableCellPatchBuilder {
    /// Targets cell `(row, col)` of `table_shape_id` on `slide_index`.
    pub fn on_slide(slide_index: usize, table_shape_id: u32, row: usize, col: usize) -> Self {
        Self {
            slide_index,
            shape_id: table_shape_id,
            patch: TableCellPatch {
                row,
                col,
                text: None,
                rich_text: None,
                fill: None,
                anchor: None,
                margins_emu: None,
                merge_span: None,
            },
        }
    }

    /// Replaces cell plain text.
    pub fn text(mut self, content: impl Into<String>) -> Self {
        self.patch.text = Some(content.into());
        self
    }

    /// Replaces cell text body with a structured [`RichTextBodySpec`].
    pub fn rich_text(mut self, spec: RichTextBodySpec) -> Self {
        self.patch.rich_text = Some(spec);
        self
    }

    /// Sets cell solid fill color from an [`RgbColor`].
    pub fn fill_rgb(mut self, color: RgbColor) -> Self {
        self.patch.fill = Some(color);
        self
    }

    /// Sets cell solid fill color from a 6-digit hex string.
    pub fn fill_hex(mut self, hex: &str) -> Self {
        self.patch.fill = RgbColor::from_hex(hex);
        self
    }

    /// Sets cell vertical text anchor alignment.
    pub fn anchor(mut self, anchor: TextAnchor) -> Self {
        self.patch.anchor = Some(anchor);
        self
    }

    /// Sets cell left, top, right, and bottom margins in EMU.
    pub fn margins_emu(mut self, mar_l: i64, mar_t: i64, mar_r: i64, mar_b: i64) -> Self {
        self.patch.margins_emu = Some((
            Emu(mar_l.max(0)),
            Emu(mar_t.max(0)),
            Emu(mar_r.max(0)),
            Emu(mar_b.max(0)),
        ));
        self
    }

    /// Updates the cell's `(row_span, col_span)` merge dimensions.
    pub fn merge_span(mut self, row_span: u16, col_span: u16) -> Self {
        self.patch.merge_span = Some((row_span.max(1), col_span.max(1)));
        self
    }

    /// Consumes the builder and returns an [`EditCommand::PatchTableCell`].
    pub fn into_command(self) -> EditCommand {
        EditCommand::PatchTableCell {
            slide_index: self.slide_index,
            shape_id: self.shape_id,
            patch: self.patch,
        }
    }
}

/// Fluent multi-property patch builder generating atomic [`EditCommand`] batches for one shape.
#[derive(Debug, Clone)]
pub struct ShapePatchBuilder {
    slide_index: usize,
    shape_id: u32,
    commands: Vec<EditCommand>,
}

impl ShapePatchBuilder {
    /// Starts a patch batch targeting `shape_id` on `slide_index`.
    pub fn on_slide(slide_index: usize, shape_id: u32) -> Self {
        Self {
            slide_index,
            shape_id,
            commands: Vec::new(),
        }
    }

    /// Moves the shape origin to `(x, y)` in EMU.
    pub fn move_emu(mut self, x: i64, y: i64) -> Self {
        self.commands.push(EditCommand::MoveShape {
            slide_index: self.slide_index,
            shape_id: self.shape_id,
            x: Emu(x),
            y: Emu(y),
        });
        self
    }

    /// Moves the shape origin to `(x_px, y_px)` in 96-DPI pixels.
    pub fn move_px(self, x_px: f64, y_px: f64) -> Self {
        self.move_emu(Emu::from_px(x_px).0, Emu::from_px(y_px).0)
    }

    /// Resizes the shape bounding box to `(cx, cy)` in EMU.
    pub fn resize_emu(mut self, cx: i64, cy: i64) -> Self {
        self.commands.push(EditCommand::ResizeShape {
            slide_index: self.slide_index,
            shape_id: self.shape_id,
            cx: Emu(cx),
            cy: Emu(cy),
        });
        self
    }

    /// Resizes the shape bounding box to `(w_px, h_px)` in 96-DPI pixels.
    pub fn resize_px(self, w_px: f64, h_px: f64) -> Self {
        self.resize_emu(Emu::from_px(w_px).0, Emu::from_px(h_px).0)
    }

    /// Switches the shape geometry to OOXML preset `preset_name`.
    pub fn preset(mut self, preset_name: &str) -> Self {
        let pid = PresetId::from_name_or_rect(preset_name);
        self.commands.push(EditCommand::SetShapePreset {
            slide_index: self.slide_index,
            shape_id: self.shape_id,
            preset: pid,
        });
        self
    }

    /// Sets the shape solid fill color from an [`RgbColor`].
    pub fn fill_rgb(mut self, color: RgbColor) -> Self {
        self.commands.push(EditCommand::SetShapeSolidFill {
            slide_index: self.slide_index,
            shape_id: self.shape_id,
            color,
        });
        self
    }

    /// Sets the shape solid fill color from a 6-digit hex string.
    pub fn fill_hex(self, hex: &str) -> Self {
        if let Some(c) = RgbColor::from_hex(hex) {
            self.fill_rgb(c)
        } else {
            self
        }
    }

    /// Sets the shape outline stroke color, width in points, and dash preset.
    pub fn stroke_pt(mut self, hex: &str, width_pt: f64, dash: DashPreset) -> Self {
        if let Some(color) = RgbColor::from_hex(hex) {
            self.commands.push(EditCommand::SetShapeStroke {
                slide_index: self.slide_index,
                shape_id: self.shape_id,
                color,
                width: Emu::from_pt(width_pt),
                dash,
            });
        }
        self
    }

    /// Replaces the shape's plain text content.
    pub fn text(mut self, content: impl Into<String>) -> Self {
        self.commands.push(EditCommand::SetShapeText {
            slide_index: self.slide_index,
            shape_id: self.shape_id,
            text: content.into(),
        });
        self
    }

    /// Replaces the shape's text body with a structured [`RichTextBodySpec`].
    pub fn rich_text(mut self, spec: RichTextBodySpec) -> Self {
        self.commands.push(EditCommand::SetShapeRichText {
            slide_index: self.slide_index,
            shape_id: self.shape_id,
            spec,
        });
        self
    }

    /// Replaces the shape's text body with an Office MathML (`m:oMath`) equation tree.
    pub fn math_formula(
        mut self,
        nodes: Vec<MathNode>,
        font_size_pt: f64,
        color: Option<RgbColor>,
    ) -> Self {
        let size_hundredths_pt = (font_size_pt * 100.0).round().clamp(400.0, 400_000.0) as u32;
        self.commands.push(EditCommand::SetShapeMath {
            slide_index: self.slide_index,
            shape_id: self.shape_id,
            nodes,
            size_hundredths_pt,
            color,
        });
        self
    }

    /// Consumes the builder and returns the accumulated [`EditCommand`] sequence.
    pub fn into_commands(self) -> Vec<EditCommand> {
        self.commands
    }
}

/// Exact topmost hit-test result returned by [`hit_test_compiled_scene`].
#[derive(Debug, Clone, PartialEq)]
pub struct HitTestMatch {
    pub shape_id: u32,
    pub z_order: u32,
    pub name: String,
    pub preset_name: String,
    pub local_point_emu: (f64, f64),
}

/// Performs exact painter's-order hit-testing against compiled shapes, tables, and charts at `(world_x_emu, world_y_emu)`.
pub fn hit_test_compiled_scene(
    nodes: &[CompiledSceneNode],
    arena: &PathArena,
    world_x_emu: i64,
    world_y_emu: i64,
) -> Option<HitTestMatch> {
    let wx = world_x_emu as f64;
    let wy = world_y_emu as f64;

    for node in nodes.iter().rev() {
        if node.flags.has(pptx5_model::ShapeFlags::IS_TEMPLATE_BG) {
            continue;
        }
        if !node.world_aabb.contains_point(world_x_emu, world_y_emu) {
            continue;
        }
        let inv = match node.world_affine.invert() {
            Some(m) => m,
            None => continue,
        };
        let (lx, ly) = inv.apply(wx, wy);

        if let Some(ref tbl) = node.table {
            if lx >= 0.0
                && ly >= 0.0
                && lx <= (tbl.total_w_emu as f64)
                && ly <= (tbl.total_h_emu as f64)
            {
                return Some(HitTestMatch {
                    shape_id: node.id,
                    z_order: node.z_order,
                    name: node.name.clone(),
                    preset_name: node.preset_name.clone(),
                    local_point_emu: (lx, ly),
                });
            }
            continue;
        }

        if let Some(ref cht) = node.chart {
            if lx >= 0.0
                && ly >= 0.0
                && lx <= (cht.total_w_emu as f64)
                && ly <= (cht.total_h_emu as f64)
            {
                return Some(HitTestMatch {
                    shape_id: node.id,
                    z_order: node.z_order,
                    name: node.name.clone(),
                    preset_name: node.preset_name.clone(),
                    local_point_emu: (lx, ly),
                });
            }
            continue;
        }

        let pref = match node.path_ref {
            Some(p) => p,
            None => continue,
        };

        let has_fill = !matches!(node.fill, FillStyle::None);
        let stroke_tol = node
            .stroke
            .as_ref()
            .map(|s| (s.width.0 as f64 * 0.5).max(19_050.0))
            .unwrap_or(19_050.0);

        for &span in arena.subpaths_of(pref) {
            let contours = arena.flatten_subpath(span, 1.0, 2_500.0);
            if has_fill
                && span.flags.shade() != SubpathShade::None
                && point_in_contours(lx, ly, &contours, span.flags.is_even_odd())
            {
                return Some(HitTestMatch {
                    shape_id: node.id,
                    z_order: node.z_order,
                    name: node.name.clone(),
                    preset_name: node.preset_name.clone(),
                    local_point_emu: (lx, ly),
                });
            }
            if span.flags.is_stroked()
                && node.stroke.is_some()
                && point_near_contour_stroke(lx, ly, &contours, stroke_tol)
            {
                return Some(HitTestMatch {
                    shape_id: node.id,
                    z_order: node.z_order,
                    name: node.name.clone(),
                    preset_name: node.preset_name.clone(),
                    local_point_emu: (lx, ly),
                });
            }
        }
    }
    None
}

fn point_in_contours(px: f64, py: f64, contours: &[FlattenedContour], even_odd: bool) -> bool {
    let mut winding = 0i32;
    let mut crossings = 0u32;
    for c in contours {
        if c.points.len() < 3 {
            continue;
        }
        let n = c.points.len();
        for i in 0..n {
            let (x0, y0) = c.points[i];
            let (x1, y1) = c.points[(i + 1) % n];
            if (y0 <= py && y1 > py) || (y1 <= py && y0 > py) {
                let vt = (py - y0) / (y1 - y0);
                let ix = x0 + vt * (x1 - x0);
                if px < ix {
                    crossings += 1;
                    if y1 > y0 {
                        winding += 1;
                    } else {
                        winding -= 1;
                    }
                }
            }
        }
    }
    if even_odd {
        (crossings & 1) != 0
    } else {
        winding != 0
    }
}

fn point_near_contour_stroke(px: f64, py: f64, contours: &[FlattenedContour], tol: f64) -> bool {
    let tol2 = tol * tol;
    for c in contours {
        for win in c.points.windows(2) {
            if dist_sq_to_segment((px, py), win[0], win[1]) <= tol2 {
                return true;
            }
        }
    }
    false
}

fn dist_sq_to_segment(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let vx = b.0 - a.0;
    let vy = b.1 - a.1;
    let wx = p.0 - a.0;
    let wy = p.1 - a.1;
    let c1 = wx * vx + wy * vy;
    if c1 <= 0.0 {
        return wx * wx + wy * wy;
    }
    let c2 = vx * vx + vy * vy;
    if c2 <= c1 {
        let dx = p.0 - b.0;
        let dy = p.1 - b.1;
        return dx * dx + dy * dy;
    }
    let t = c1 / c2;
    let dx = p.0 - (a.0 + t * vx);
    let dy = p.1 - (a.1 + t * vy);
    dx * dx + dy * dy
}
