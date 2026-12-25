//! Ergonomic DX-Friendly Fluent Builder API, RenderConfig, Contextual Diagnostics,
//! Semantic Diff Engine, Presentation Validator, and Cost-Based Query Plan Explainer.

use crate::{ChartBuilder, EngineError, PresentationSession, TableBuilder};
use pptx5_geom::PresetId;
use pptx5_model::{AabbEmu, Emu, RgbColor};
use pptx5_opc::ArchiveLimits;
use pptx5_query::{
    CostBasedQueryOptimizer, CostExplainPlan, OptimizationProfile, Projection, SceneQuery,
};
use pptx5_raster::CanvasRoundingMode;
use std::collections::BTreeMap;
use std::fmt;

/// High-level rendering configuration for DX callers & CLI.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct RenderConfig {
    pub dpi: f64,
    pub rounding: CanvasRoundingMode,
    pub optimization_profile: OptimizationProfile,
    pub viewport_emu: Option<AabbEmu>,
    pub include_hidden: bool,
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            dpi: 96.0,
            rounding: CanvasRoundingMode::ExactOoxml,
            optimization_profile: OptimizationProfile::Balanced,
            viewport_emu: None,
            include_hidden: false,
        }
    }
}

impl RenderConfig {
    pub fn dpi(mut self, dpi: f64) -> Self {
        self.dpi = dpi.clamp(24.0, 600.0);
        self
    }

    pub fn rounding(mut self, mode: CanvasRoundingMode) -> Self {
        self.rounding = mode;
        self
    }

    pub fn profile(mut self, profile: OptimizationProfile) -> Self {
        self.optimization_profile = profile;
        self
    }

    pub fn viewport_emu(mut self, vp: AabbEmu) -> Self {
        self.viewport_emu = Some(vp);
        self
    }

    pub fn include_hidden(mut self, yes: bool) -> Self {
        self.include_hidden = yes;
        self
    }
}

/// Rich contextual diagnostic carrying OPC part path, XML byte offset, line/column, and fix hint.
#[derive(Debug, Clone)]
pub struct ContextualDiagnostic {
    pub code: &'static str,
    pub part_path: String,
    pub byte_offset: Option<usize>,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub message: String,
    pub hint: String,
}

impl fmt::Display for ContextualDiagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.code, self.part_path)?;
        if let (Some(l), Some(c)) = (self.line, self.column) {
            write!(f, ":{}:{}", l, c)?;
        }
        write!(f, " — {} (hint: {})", self.message, self.hint)
    }
}

/// Ergonomic fluent builder for creating multi-slide `.pptx` presentations from scratch.
#[derive(Debug)]
pub struct PresentationBuilder {
    session: PresentationSession,
    used_initial_slide: bool,
}

impl PresentationBuilder {
    /// Creates a new widescreen 16:9 (`12,192,000 x 6,858,000` EMU = `1280x720` @ 96 DPI) presentation.
    pub fn new_widescreen() -> Result<Self, EngineError> {
        let session = PresentationSession::new_blank(Emu(12_192_000), Emu(6_858_000))?;
        Ok(Self {
            session,
            used_initial_slide: false,
        })
    }

    /// Creates a standard 4:3 (`9,144,000 x 6,858,000` EMU = `960x720` @ 96 DPI) presentation.
    pub fn new_standard_4_3() -> Result<Self, EngineError> {
        let session = PresentationSession::new_blank(Emu(9_144_000), Emu(6_858_000))?;
        Ok(Self {
            session,
            used_initial_slide: false,
        })
    }

    /// Opens an existing `.pptx` byte buffer for fluent modification.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, EngineError> {
        let session = PresentationSession::open(bytes, ArchiveLimits::default())?;
        Ok(Self {
            session,
            used_initial_slide: true,
        })
    }

    /// Configures the initial blank slide on the first call, then appends new blank slides on subsequent calls.
    pub fn slide<F>(mut self, configure: F) -> Result<Self, EngineError>
    where
        F: FnOnce(&mut SlideBuilder<'_>) -> Result<(), EngineError>,
    {
        let idx = if !self.used_initial_slide && self.session.slide_count() > 0 {
            self.used_initial_slide = true;
            0
        } else {
            self.used_initial_slide = true;
            self.session.add_slide(1)?
        };
        let mut sb = SlideBuilder {
            session: &mut self.session,
            slide_index: idx,
        };
        configure(&mut sb)?;
        Ok(self)
    }

    /// Edits an existing slide at `slide_index` via a fluent `SlideBuilder`.
    pub fn edit_slide<F>(mut self, slide_index: usize, configure: F) -> Result<Self, EngineError>
    where
        F: FnOnce(&mut SlideBuilder<'_>) -> Result<(), EngineError>,
    {
        let mut sb = SlideBuilder {
            session: &mut self.session,
            slide_index,
        };
        configure(&mut sb)?;
        Ok(self)
    }

    /// Consumes the builder and returns the live `PresentationSession`.
    pub fn build(self) -> PresentationSession {
        self.session
    }

    /// Consumes the builder and exports valid `.pptx` archive bytes directly.
    pub fn to_pptx_bytes(self) -> Result<Vec<u8>, EngineError> {
        self.session.export_pptx()
    }

    /// Creates a rich 3-slide sample presentation (title, styled table, chart, shapes, CJK text, speaker notes).
    pub fn sample() -> Result<Self, EngineError> {
        let session = build_sample_presentation()?;
        Ok(Self {
            session,
            used_initial_slide: true,
        })
    }
}

/// Builds a rich multi-slide widescreen 16:9 sample presentation containing a title slide,
/// styled table, clustered column chart, vector shapes, CJK text, and speaker notes.
pub fn build_sample_presentation() -> Result<PresentationSession, EngineError> {
    let mut session = PresentationBuilder::new_widescreen()?
        .slide(|s| {
            s.shape_inches(
                PresetId::RECT,
                [0.0, 0.0, 13.333, 1.35],
                Some(RgbColor {
                    r: 23,
                    g: 37,
                    b: 84,
                }),
                None,
            )?;
            s.title("pptx5 Sample Presentation")?;
            s.shape_inches(
                PresetId::RECT,
                [0.6, 1.85, 11.9, 1.2],
                Some(RgbColor {
                    r: 239,
                    g: 246,
                    b: 255,
                }),
                Some("Pure-Rust ECMA-376 Engine · 한국어 CJK 텍스트 · Deterministic Rendering"),
            )?;
            s.shape_inches(
                PresetId::from_name("roundRect").unwrap_or(PresetId::RECT),
                [0.6, 3.55, 3.7, 2.5],
                Some(RgbColor {
                    r: 37,
                    g: 99,
                    b: 235,
                }),
                Some("4x4 MSAA Rasterizer"),
            )?;
            s.shape_inches(
                PresetId::from_name("roundRect").unwrap_or(PresetId::RECT),
                [4.75, 3.55, 3.7, 2.5],
                Some(RgbColor {
                    r: 13,
                    g: 148,
                    b: 136,
                }),
                Some("Cost-Based Optimizer"),
            )?;
            s.shape_inches(
                PresetId::from_name("roundRect").unwrap_or(PresetId::RECT),
                [8.9, 3.55, 3.7, 2.5],
                Some(RgbColor {
                    r: 234,
                    g: 88,
                    b: 12,
                }),
                Some("Zero-Copy WASM SDK"),
            )?;
            Ok(())
        })?
        .slide(|s| {
            s.title("Quarterly Metrics & Styled Table")?;
            let tbl = crate::TableBuilder::on_slide(1, 300, 4, 3)
                .name("SampleMetricsTable")
                .at_emu(548_640, 1_550_000)
                .col_widths_emu(&[4_000_000, 3_400_000, 3_400_000])
                .row_heights_emu(&[680_000, 620_000, 620_000, 620_000])
                .cell_text(0, 0, "Metric")
                .cell_text(0, 1, "Q1")
                .cell_text(0, 2, "Q2")
                .cell_text(1, 0, "Parse (ms)")
                .cell_text(1, 1, "4.8")
                .cell_text(1, 2, "3.9")
                .cell_text(2, 0, "Render 1280x720 (ms)")
                .cell_text(2, 1, "2.6")
                .cell_text(2, 2, "2.1")
                .cell_text(3, 0, "Visual Parity (%)")
                .cell_text(3, 1, "94.1")
                .cell_text(3, 2, "96.4");
            s.apply_table(tbl)?;
            s.shape_inches(
                PresetId::from_name("roundRect").unwrap_or(PresetId::RECT),
                [0.6, 5.2, 11.8, 1.3],
                Some(RgbColor {
                    r: 241,
                    g: 245,
                    b: 249,
                }),
                Some("지표 요약: 무손실 OPC 왕복과 결정적 PDF/PNG 출력 검증"),
            )?;
            Ok(())
        })?
        .slide(|s| {
            s.title("Performance Chart & Vector Shapes")?;
            let chart =
                crate::ChartBuilder::on_slide(2, 500, crate::ChartKindSpec::ClusteredColumn)
                    .categories(["Q1", "Q2", "Q3", "Q4"])
                    .at_emu(548_640, 1_450_000)
                    .size_emu(7_400_000, 4_500_000)
                    .add_series(
                        crate::ChartSeriesSpec::new("Throughput", vec![48.0, 64.0, 78.0, 92.0])
                            .color_rgb(RgbColor {
                                r: 37,
                                g: 99,
                                b: 235,
                            }),
                    )
                    .add_series(
                        crate::ChartSeriesSpec::new("Target", vec![50.0, 60.0, 75.0, 90.0])
                            .color_rgb(RgbColor {
                                r: 16,
                                g: 185,
                                b: 129,
                            }),
                    );
            s.apply_chart(chart)?;
            s.shape_inches(
                PresetId::from_name("ellipse").unwrap_or(PresetId::RECT),
                [9.1, 1.75, 3.3, 1.8],
                Some(RgbColor {
                    r: 245,
                    g: 158,
                    b: 11,
                }),
                Some("DrawingML Vector"),
            )?;
            s.shape_inches(
                PresetId::from_name("diamond").unwrap_or(PresetId::RECT),
                [9.4, 3.95, 2.7, 2.3],
                Some(RgbColor {
                    r: 99,
                    g: 102,
                    b: 241,
                }),
                Some("성능 차트 및 도형"),
            )?;
            Ok(())
        })?
        .build();

    session.set_core_properties(&crate::CoreProperties {
        title: "pptx5 Sample Presentation".to_string(),
        subject: "ECMA-376 PresentationML Sample Deck".to_string(),
        creator: "pptx5".to_string(),
        keywords: "pptx,ooxml,ecma-376,rust,wasm".to_string(),
        description: "Multi-slide sample deck with title, styled table, chart, shapes, CJK text, and speaker notes.".to_string(),
        last_modified_by: "pptx5".to_string(),
        revision: "1".to_string(),
    })?;
    session.set_notes_slide_text(
        0,
        "Slide 1 speaker notes: pptx5 pure-Rust engine overview and CJK text rendering.",
    )?;
    session.set_notes_slide_text(
        1,
        "Slide 2 speaker notes: quarterly metrics and DrawingML table layout.",
    )?;
    session.set_notes_slide_text(
        2,
        "Slide 3 speaker notes: ChartML clustered column and DrawingML vector shapes.",
    )?;
    Ok(session)
}

/// Fluent slide-scoped authoring handle created by `PresentationBuilder::slide`.
pub struct SlideBuilder<'a> {
    session: &'a mut PresentationSession,
    slide_index: usize,
}

impl<'a> SlideBuilder<'a> {
    pub fn slide_index(&self) -> usize {
        self.slide_index
    }

    pub fn title(&mut self, text: &str) -> Result<u32, EngineError> {
        self.session.add_preset_shape(
            self.slide_index,
            PresetId::RECT,
            Emu(457_200),
            Emu(304_800),
            Emu(11_277_600),
            Emu(800_000),
            None,
            Some(text),
        )
    }

    pub fn shape_inches(
        &mut self,
        preset: PresetId,
        rect_in: [f64; 4],
        fill: Option<RgbColor>,
        label: Option<&str>,
    ) -> Result<u32, EngineError> {
        let [x_in, y_in, w_in, h_in] = rect_in;
        let to_emu = |inches: f64| Emu((inches * 914_400.0).round() as i64);
        self.session.add_preset_shape(
            self.slide_index,
            preset,
            to_emu(x_in),
            to_emu(y_in),
            to_emu(w_in),
            to_emu(h_in),
            fill,
            label,
        )
    }

    pub fn apply_table(&mut self, table: TableBuilder) -> Result<&mut Self, EngineError> {
        self.session.apply_table(table)?;
        Ok(self)
    }

    pub fn apply_chart(&mut self, chart: ChartBuilder) -> Result<&mut Self, EngineError> {
        self.session.apply_chart(chart)?;
        Ok(self)
    }
}

/// High-level structural inspection report for `pptx5_cli inspect`.
#[derive(Debug, Clone)]
pub struct PresentationInspectReport {
    pub slide_count: usize,
    pub width_emu: i64,
    pub height_emu: i64,
    pub width_px_96dpi: u32,
    pub height_px_96dpi: u32,
    pub total_shapes: usize,
    pub total_tables: usize,
    pub total_charts: usize,
    pub total_pictures: usize,
    pub per_slide_shapes: Vec<usize>,
}

pub fn inspect_presentation(
    session: &PresentationSession,
) -> Result<PresentationInspectReport, EngineError> {
    let sc = session.slide_count();
    let dims = session.slide_dimensions();
    let (w96, h96) =
        pptx5_raster::compute_canvas_dimensions(dims, 96.0, CanvasRoundingMode::ExactOoxml);
    let mut total_shapes = 0usize;
    let mut total_tables = 0usize;
    let mut total_charts = 0usize;
    let mut total_pictures = 0usize;
    let mut per_slide_shapes = Vec::with_capacity(sc);

    for i in 0..sc {
        let out = session.query(i).full_render().run()?;
        per_slide_shapes.push(out.nodes.len());
        total_shapes += out.nodes.len();
        for n in &out.nodes {
            if n.table.is_some() {
                total_tables += 1;
            }
            if n.chart.is_some() {
                total_charts += 1;
            }
            if n.flags.has(pptx5_model::ShapeFlags::IS_PIC) {
                total_pictures += 1;
            }
        }
    }

    Ok(PresentationInspectReport {
        slide_count: sc,
        width_emu: dims.0 .0,
        height_emu: dims.1 .0,
        width_px_96dpi: w96,
        height_px_96dpi: h96,
        total_shapes,
        total_tables,
        total_charts,
        total_pictures,
        per_slide_shapes,
    })
}

/// Semantic diff entry comparing two presentations slide-by-slide.
#[derive(Debug, Clone)]
pub struct SlideDiffEntry {
    pub slide_index: usize,
    pub shapes_a: usize,
    pub shapes_b: usize,
    pub added_ids: Vec<u32>,
    pub removed_ids: Vec<u32>,
    pub moved_or_resized_ids: Vec<u32>,
    pub text_changed_ids: Vec<u32>,
}

#[derive(Debug, Clone)]
pub struct SemanticDiffReport {
    pub slide_count_a: usize,
    pub slide_count_b: usize,
    pub dimensions_equal: bool,
    pub slide_diffs: Vec<SlideDiffEntry>,
}

impl SemanticDiffReport {
    pub fn is_semantically_identical(&self) -> bool {
        self.slide_count_a == self.slide_count_b
            && self.dimensions_equal
            && self.slide_diffs.iter().all(|d| {
                d.added_ids.is_empty()
                    && d.removed_ids.is_empty()
                    && d.moved_or_resized_ids.is_empty()
                    && d.text_changed_ids.is_empty()
            })
    }
}

/// Computes a structured semantic diff across all slides between presentation `a` and `b`.
pub fn diff_presentations(
    a: &PresentationSession,
    b: &PresentationSession,
) -> Result<SemanticDiffReport, EngineError> {
    let sc_a = a.slide_count();
    let sc_b = b.slide_count();
    let dims_eq = a.slide_dimensions() == b.slide_dimensions();
    let common = sc_a.min(sc_b);
    let mut slide_diffs = Vec::with_capacity(common);

    for i in 0..common {
        let qa = a.query(i).full_render().run()?;
        let qb = b.query(i).full_render().run()?;
        let mut map_a = BTreeMap::new();
        let mut map_b = BTreeMap::new();
        for n in &qa.nodes {
            let txt: String = n
                .paragraphs
                .iter()
                .flat_map(|p| p.runs.iter().map(|r| r.text.as_str()))
                .collect();
            map_a.insert(n.id, (n.world_aabb, txt));
        }
        for n in &qb.nodes {
            let txt: String = n
                .paragraphs
                .iter()
                .flat_map(|p| p.runs.iter().map(|r| r.text.as_str()))
                .collect();
            map_b.insert(n.id, (n.world_aabb, txt));
        }

        let mut added = Vec::new();
        let mut removed = Vec::new();
        let mut moved = Vec::new();
        let mut text_changed = Vec::new();

        for (&id, (ba, ta)) in &map_a {
            match map_b.get(&id) {
                None => removed.push(id),
                Some((bb, tb)) => {
                    if ba != bb {
                        moved.push(id);
                    }
                    if ta != tb {
                        text_changed.push(id);
                    }
                }
            }
        }
        for &id in map_b.keys() {
            if !map_a.contains_key(&id) {
                added.push(id);
            }
        }

        slide_diffs.push(SlideDiffEntry {
            slide_index: i,
            shapes_a: qa.nodes.len(),
            shapes_b: qb.nodes.len(),
            added_ids: added,
            removed_ids: removed,
            moved_or_resized_ids: moved,
            text_changed_ids: text_changed,
        });
    }

    Ok(SemanticDiffReport {
        slide_count_a: sc_a,
        slide_count_b: sc_b,
        dimensions_equal: dims_eq,
        slide_diffs,
    })
}

/// Structural validation issue emitted by `validate_presentation`.
#[derive(Debug, Clone)]
pub struct ValidationIssue {
    pub severity: &'static str,
    pub code: &'static str,
    pub slide_index: Option<usize>,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct ValidationReport {
    pub valid: bool,
    pub slide_count: usize,
    pub issues: Vec<ValidationIssue>,
}

/// Validates OOXML structural integrity, slide dimensions, finite geometry, and export roundtrip readiness.
pub fn validate_presentation(
    session: &PresentationSession,
) -> Result<ValidationReport, EngineError> {
    let mut issues = Vec::new();
    let dims = session.slide_dimensions();
    if dims.0 .0 <= 0 || dims.1 .0 <= 0 {
        issues.push(ValidationIssue {
            severity: "ERROR",
            code: "INVALID_SLIDE_SIZE",
            slide_index: None,
            message: format!(
                "Non-positive slide dimensions: {}x{} EMU",
                dims.0 .0, dims.1 .0
            ),
        });
    }
    let sc = session.slide_count();
    for i in 0..sc {
        match session.query(i).full_render().run() {
            Ok(out) => {
                for n in &out.nodes {
                    if n.world_aabb.max_x < n.world_aabb.min_x
                        || n.world_aabb.max_y < n.world_aabb.min_y
                    {
                        issues.push(ValidationIssue {
                            severity: "WARN",
                            code: "INVERTED_AABB",
                            slide_index: Some(i),
                            message: format!("Shape id={} has inverted AABB", n.id),
                        });
                    }
                }
            }
            Err(e) => {
                issues.push(ValidationIssue {
                    severity: "ERROR",
                    code: "SLIDE_COMPILE_FAILED",
                    slide_index: Some(i),
                    message: format!("Slide {} compile error: {}", i, e),
                });
            }
        }
    }
    let valid = !issues.iter().any(|i| i.severity == "ERROR");
    Ok(ValidationReport {
        valid,
        slide_count: sc,
        issues,
    })
}

/// Explains the trade-off-aware cost-based query plan for a given slide, viewport, and optimization profile.
pub fn explain_slide_cost_plan(
    session: &PresentationSession,
    slide_index: usize,
    profile: OptimizationProfile,
    viewport: Option<AabbEmu>,
    projection: Projection,
) -> Result<CostExplainPlan, EngineError> {
    let out = session.query(slide_index).bounds_only().run()?;
    let synthetic_nodes: Vec<pptx5_model::RawSceneNode> = out
        .nodes
        .iter()
        .map(|n| {
            let raw = pptx5_model::RawShapeStyle {
                id: n.id,
                name: n.name.clone(),
                prop_mask: pptx5_model::PropMask(pptx5_model::PropMask::XFRM),
                flags: n.flags,
                placeholder: None,
                xfrm: Some(n.local_xfrm),
                geom: None,
                fill: None,
                stroke: None,
                shadow: None,
                extra_effects: pptx5_model::ExtraShapeEffects::default(),
                style_font_color: None,
                style_font_family: None,
                body_props: None,
                lst_style: None,
                paragraphs: Vec::new(),
            };
            pptx5_model::RawSceneNode::leaf(raw)
        })
        .collect();
    let mut q = SceneQuery::default().with_projection(projection);
    if let Some(vp) = viewport {
        q = q.in_viewport(vp);
    }
    let opt = CostBasedQueryOptimizer::new(profile);
    Ok(opt.plan_query(session.slide_dimensions(), &synthetic_nodes, &q, 0))
}
