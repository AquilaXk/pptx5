//! Phase 5 Bit-Packed DrawingML ChartML (`c:chartSpace` / `c:chart`) Domain Model,
//! Flat Contiguous `ChartDataArena`, Multi-Plot Combo Support (Bar/Column/Stacked/100%,
//! Line, Area, Pie/Doughnut, Scatter, Bubble, Radar, Stock), Error Bars, and OLS Trendlines.

/// Hard Fail-Closed upper bound on data points per chart space.
pub const MAX_CHART_POINTS: usize = 100_000;

use crate::{
    parse_fill_from_container, parse_stroke_element, resolve_color_container, Emu, FillStyle,
    RgbColor, ShapeFlags, StrokeStyle, ThemePalette, Transform2D,
};
use pptx5_xml::XmlElement;
use std::collections::BTreeMap;

/// Compact bitflags for chart-level display options (`c:chartSpace` / `c:chart`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct ChartFlags(pub u16);

impl ChartFlags {
    /// Render the outer chart frame with rounded corners.
    pub const ROUNDED_CORNERS: u16 = 1 << 0;
    /// Suppress automatic single-series title generation (`c:autoTitleDeleted`).
    pub const AUTO_TITLE_DELETED: u16 = 1 << 1;
    /// Chart contains a visible legend (`c:legend`).
    pub const HAS_LEGEND: u16 = 1 << 2;
    /// Allow the legend to overlap the plot area (`c:overlay`).
    pub const LEGEND_OVERLAY: u16 = 1 << 3;
    /// Render an inline data table beneath the category axis (`c:dTable`).
    pub const SHOW_DATA_TABLE: u16 = 1 << 4;
    /// Plot only visible worksheet cells (`c:plotVisOnly`).
    pub const PLOT_VIS_ONLY: u16 = 1 << 5;
    /// Show horizontal cell borders inside `c:dTable` (`c:showHorzBorder`).
    pub const DATA_TABLE_HORZ_BORDER: u16 = 1 << 6;
    /// Show vertical cell borders inside `c:dTable` (`c:showVertBorder`).
    pub const DATA_TABLE_VERT_BORDER: u16 = 1 << 7;
    /// Show outer frame outline around `c:dTable` (`c:showOutline`).
    pub const DATA_TABLE_OUTLINE: u16 = 1 << 8;
    /// Show series legend key swatches inside `c:dTable` (`c:showKeys`).
    pub const DATA_TABLE_KEYS: u16 = 1 << 9;
    /// Explicit `c:dTable` option flags were parsed from XML (distinguishes all-false from unset).
    pub const DATA_TABLE_FLAGS_SET: u16 = 1 << 10;

    /// Returns `true` when the specified chart flag bit is set.
    #[inline(always)]
    pub const fn has(self, bit: u16) -> bool {
        (self.0 & bit) != 0
    }

    /// Sets or clears the specified chart flag bit.
    #[inline(always)]
    pub fn set(&mut self, bit: u16, on: bool) {
        if on {
            self.0 |= bit;
        } else {
            self.0 &= !bit;
        }
    }
}

/// Compact bitflags storing per-series smoothing, data-label, and line options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct SeriesFlags(pub u16);

impl SeriesFlags {
    /// Render line/scatter segments with Catmull-Rom spline smoothing.
    pub const SMOOTH: u16 = 1 << 0;
    /// Display numeric values in series data labels.
    pub const SHOW_VAL: u16 = 1 << 1;
    /// Display percentage shares in pie/doughnut data labels.
    pub const SHOW_PERCENT: u16 = 1 << 2;
    /// Display category names in series data labels.
    pub const SHOW_CAT_NAME: u16 = 1 << 3;
    /// Display series names in series data labels.
    pub const SHOW_SER_NAME: u16 = 1 << 4;
    /// Series carries at least one linear trendline.
    pub const HAS_LINEAR_TRENDLINE: u16 = 1 << 5;
    /// Invert bar fill when value is negative (`c:invertIfNegative`).
    pub const INVERT_IF_NEGATIVE: u16 = 1 << 6;
    /// Series line stroke was explicitly set to `a:noFill` (marker-only scatter/line).
    pub const EXPLICIT_NO_LINE: u16 = 1 << 7;
    /// Draw leader lines from displaced pie labels to slices.
    pub const SHOW_LEADER_LINES: u16 = 1 << 8;
    /// Place data labels outside the end of bars or slices.
    pub const DLBL_OUTSIDE_END: u16 = 1 << 9;

    /// Returns `true` when the specified chart flag bit is set.
    #[inline(always)]
    pub const fn has(self, bit: u16) -> bool {
        (self.0 & bit) != 0
    }

    /// Sets or clears the specified chart flag bit.
    #[inline(always)]
    pub fn set(&mut self, bit: u16, on: bool) {
        if on {
            self.0 |= bit;
        } else {
            self.0 &= !bit;
        }
    }
}

/// Compact bitflags for chart axis visibility, scale, gridlines, and crossing mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct AxisFlags(pub u8);

impl AxisFlags {
    /// Axis is hidden (`c:delete val="1"`).
    pub const DELETED: u8 = 1 << 0;
    /// Axis runs in reverse (`maxMin`) orientation.
    pub const REVERSE_ORDER: u8 = 1 << 1;
    /// Axis uses logarithmic scaling (`c:logBase`).
    pub const LOG_SCALE: u8 = 1 << 2;
    /// Render major gridlines perpendicular to this axis.
    pub const MAJOR_GRIDLINES: u8 = 1 << 3;
    /// Render minor gridlines perpendicular to this axis.
    pub const MINOR_GRIDLINES: u8 = 1 << 4;
    /// Axis represents continuous numeric values (`c:valAx`) rather than categories.
    pub const IS_VALUE_AXIS: u8 = 1 << 5;
    /// Axis tick labels format values as percentages.
    pub const PERCENT_FORMAT: u8 = 1 << 6;
    /// Categories sit between tick marks (`c:crossBetween val="between"`).
    pub const CROSS_BETWEEN_BETWEEN: u8 = 1 << 7;

    /// Returns `true` when the specified axis flag bit is set.
    #[inline(always)]
    pub const fn has(self, bit: u8) -> bool {
        (self.0 & bit) != 0
    }

    /// Sets or clears the specified axis flag bit.
    #[inline(always)]
    pub fn set(&mut self, bit: u8, on: bool) {
        if on {
            self.0 |= bit;
        } else {
            self.0 &= !bit;
        }
    }
}

/// Half-open `(start, len)` index range into a `ChartDataArena` buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ArenaSlice {
    pub start: u32,
    pub len: u32,
}

/// Contiguous flat arena storing all numeric values and category labels across a chart space.
#[derive(Debug, Clone, Default)]
pub struct ChartDataArena {
    pub values: Vec<f64>,
    pub categories: Vec<String>,
}

impl ChartDataArena {
    /// Appends a numeric slice into the arena and returns its `ArenaSlice` handle.
    pub fn push_values(&mut self, vals: &[f64]) -> ArenaSlice {
        let start = self.values.len() as u32;
        self.values.extend_from_slice(vals);
        ArenaSlice {
            start,
            len: vals.len() as u32,
        }
    }

    /// Appends category label strings into the arena and returns its `ArenaSlice` handle.
    pub fn push_categories(&mut self, cats: &[String]) -> ArenaSlice {
        let start = self.categories.len() as u32;
        self.categories.extend_from_slice(cats);
        ArenaSlice {
            start,
            len: cats.len() as u32,
        }
    }

    /// Returns the numeric values referenced by `sl` (or empty slice if out of bounds).
    #[inline]
    pub fn values_of(&self, sl: ArenaSlice) -> &[f64] {
        let s = sl.start as usize;
        let e = (s + sl.len as usize).min(self.values.len());
        &self.values[s.min(e)..e]
    }

    /// Returns the category strings referenced by `sl` (or empty slice if out of bounds).
    #[inline]
    pub fn categories_of(&self, sl: ArenaSlice) -> &[String] {
        let s = sl.start as usize;
        let e = (s + sl.len as usize).min(self.categories.len());
        &self.categories[s.min(e)..e]
    }
}

/// Bar/column/area stacking mode (`Clustered`, `Stacked`, `PercentStacked`, `Standard`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarGrouping {
    Clustered,
    Stacked,
    PercentStacked,
    Standard,
}

/// Chart legend placement relative to the plot area (`c:legendPos`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegendPos {
    Bottom,
    Right,
    Top,
    Left,
    TopRight,
}

/// Edge placement of a chart axis (`Left`, `Right`, `Top`, `Bottom`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AxisPos {
    Bottom,
    Left,
    Top,
    Right,
}

/// Data-point marker glyph shape (`Circle`, `Diamond`, `Square`, `Triangle`, `X`, `Plus`, `Star`, `Dash`, `Dot`, `None`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkerSymbol {
    None,
    Auto,
    Circle,
    Square,
    Diamond,
    Triangle,
    Cross,
}

/// Data-point marker symbol, size in points, fill, and outline stroke.
#[derive(Debug, Clone)]
pub struct MarkerSpec {
    pub symbol: MarkerSymbol,
    pub size_pt: f64,
    pub fill: Option<FillStyle>,
    pub stroke: Option<StrokeStyle>,
}

impl Default for MarkerSpec {
    fn default() -> Self {
        Self {
            symbol: MarkerSymbol::Auto,
            size_pt: 5.5,
            fill: None,
            stroke: None,
        }
    }
}

/// Error bar orientation (`X` horizontal or `Y` vertical).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorBarDir {
    Both,
    Plus,
    Minus,
}

/// Error bar magnitude formula (`FixedVal`, `Percentage`, `StdDev`, `StdErr`, `Custom`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ErrorBarAmount {
    Fixed(f64),
    Percentage(f64),
    StdDev(f64),
}

/// Parsed `c:errBars` configuration for a chart series.
#[derive(Debug, Clone)]
pub struct ErrorBarSpec {
    pub dir: ErrorBarDir,
    pub amount: ErrorBarAmount,
    pub end_cap: bool,
    pub stroke: Option<StrokeStyle>,
}

/// 3D bar geometry extrusion profile (`Box`, `Cone`, `Cylinder`, `Pyramid`, etc.).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bar3DShape {
    Box,
    Cylinder,
    Cone,
    ConeToMax,
    Pyramid,
    PyramidToMax,
}

impl Bar3DShape {
    pub fn from_xml(s: Option<&str>) -> Self {
        match s.map(|v| v.trim()) {
            Some("cylinder") => Self::Cylinder,
            Some("cone") => Self::Cone,
            Some("coneToMax") => Self::ConeToMax,
            Some("pyramid") => Self::Pyramid,
            Some("pyramidToMax") => Self::PyramidToMax,
            _ => Self::Box,
        }
    }
}

/// Secondary plot type for pie-of-pie or bar-of-pie charts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfPieKind {
    PieOfPie,
    BarOfPie,
}

/// Rule dividing primary and secondary slices in an of-pie chart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfPieSplitType {
    Auto,
    Position,
    Value,
    Percent,
    Custom,
}

/// 3D chart camera rotation, perspective, and axis elevation (`c:view3D`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View3DSpec {
    pub rot_x_deg: i16,
    pub rot_y_deg: i16,
    pub perspective_deg: u16,
    pub depth_pct: u16,
    pub height_pct: u16,
    pub right_angle_axes: bool,
}

impl Default for View3DSpec {
    fn default() -> Self {
        Self {
            rot_x_deg: 15,
            rot_y_deg: 20,
            perspective_deg: 30,
            depth_pct: 100,
            height_pct: 100,
            right_angle_axes: true,
        }
    }
}

/// Statistical regression model for `c:trendline` (linear, polynomial, log, exp, power, moving average).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrendlineKind {
    Linear,
    Polynomial,
    Exponential,
    Logarithmic,
    Power,
    MovingAverage,
}

/// Parsed `c:trendline` regression configuration, forecast spans, and styling.
#[derive(Debug, Clone)]
pub struct TrendlineSpec {
    pub kind: TrendlineKind,
    pub order: u8,
    pub period: u16,
    pub forward: f64,
    pub backward: f64,
    pub intercept: Option<f64>,
    pub disp_eq: bool,
    pub disp_r_sq: bool,
    pub name: Option<String>,
    pub stroke: Option<StrokeStyle>,
}

/// Specific OOXML or ChartEx (`cx:`) plot family and its plot-level parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlotKind {
    Bar {
        horizontal: bool,
        grouping: BarGrouping,
        gap_width_pct: u16,
        overlap_pct: i16,
    },
    Line {
        grouping: BarGrouping,
    },
    Area {
        grouping: BarGrouping,
    },
    Pie {
        hole_size_pct: u8,
        first_slice_deg: f64,
    },
    Scatter {
        has_lines: bool,
        smooth: bool,
    },
    Bubble {
        scale_pct: u16,
    },
    Radar {
        filled: bool,
        has_markers: bool,
    },
    Stock,
    Waterfall,
    Treemap,
    Funnel,
    Sunburst,
    BoxWhisker,
    Histogram {
        bin_count: Option<u16>,
    },
    Bar3D {
        horizontal: bool,
        grouping: BarGrouping,
        gap_width_pct: u16,
        shape: Bar3DShape,
    },
    Pie3D {
        first_slice_deg: f64,
    },
    Line3D {
        grouping: BarGrouping,
    },
    Area3D {
        grouping: BarGrouping,
    },
    Surface {
        wireframe: bool,
    },
    OfPie {
        sub_kind: OfPieKind,
        split_type: OfPieSplitType,
        split_pos: f64,
        second_pie_scale_pct: u16,
    },
}

/// Single chart data series with arena slices, formatting, markers, error bars, and trendlines.
#[derive(Debug, Clone)]
pub struct ChartSeriesModel {
    pub idx: u32,
    pub order: u32,
    pub name: String,
    pub flags: SeriesFlags,
    pub fill: Option<FillStyle>,
    pub stroke: Option<StrokeStyle>,
    pub marker: MarkerSpec,
    pub cat_slice: ArenaSlice,
    pub x_slice: ArenaSlice,
    pub y_slice: ArenaSlice,
    pub bubble_slice: ArenaSlice,
    pub x_bounds: (f64, f64),
    pub y_bounds: (f64, f64),
    pub max_bubble: f64,
    pub monotonic_x: bool,
    pub err_bars: Option<ErrorBarSpec>,
    pub trendline_name: Option<String>,
    pub trendline_stroke: Option<StrokeStyle>,
    pub trendlines: Vec<TrendlineSpec>,
    pub dlbl_num_fmt: Option<String>,
    pub dlbl_separator: Option<String>,
    pub point_explosions: Vec<(u32, f64)>,
    pub point_fills: Vec<(u32, FillStyle)>,
    pub subtotal_indices: Vec<u32>,
}

/// Parsed `c:upDownBars` open/close candlestick bar styling (ECMA-376 §21.2.2.218).
#[derive(Debug, Clone, Default)]
pub struct UpDownBarsSpec {
    pub gap_width_pct: u16,
    pub up_fill: Option<FillStyle>,
    pub up_stroke: Option<StrokeStyle>,
    pub down_fill: Option<FillStyle>,
    pub down_stroke: Option<StrokeStyle>,
}

/// Plot group combining a `PlotKind` with its member series and referenced axis IDs.
#[derive(Debug, Clone)]
pub struct ChartPlotGroup {
    pub kind: PlotKind,
    pub vary_colors: bool,
    pub axis_ids: Vec<u32>,
    pub series: Vec<ChartSeriesModel>,
    /// Optional vertical drop lines (`c:dropLines`) from data points to the category axis.
    pub drop_lines: Option<StrokeStyle>,
    /// Optional vertical high-low lines (`c:hiLowLines`) connecting max/min series values per category.
    pub hi_low_lines: Option<StrokeStyle>,
    /// Optional open-close up/down bars (`c:upDownBars`) between first and last series.
    pub up_down_bars: Option<UpDownBarsSpec>,
}

/// Parsed category, value, date, or series axis specification (`c:catAx`, `c:valAx`, `c:dateAx`, `c:serAx`).
#[derive(Debug, Clone)]
pub struct ChartAxisModel {
    pub id: u32,
    pub pos: AxisPos,
    pub flags: AxisFlags,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub major_unit: Option<f64>,
    pub log_base: f64,
    pub title: Option<String>,
    pub num_fmt: Option<String>,
    pub line_stroke: Option<StrokeStyle>,
    pub grid_stroke: Option<StrokeStyle>,
}

/// Optional normalized `0.0..=1.0` manual bounding box parsed from `c:manualLayout`.
#[derive(Debug, Clone, Copy)]
pub struct ManualLayoutNorm {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Chart or axis title text, font size, color, overlay flag, and optional manual layout.
#[derive(Debug, Clone)]
pub struct ChartTitleModel {
    pub text: String,
    pub font_size_hundredths_pt: u32,
    pub bold: bool,
    pub color: Option<RgbColor>,
}

/// Complete parsed `c:chartSpace` or `cx:chartSpace` model ready for layout and compilation.
#[derive(Debug, Clone)]
pub struct ChartSpaceModel {
    pub flags: ChartFlags,
    pub style_id: u16,
    pub default_font_size_100pt: Option<u32>,
    pub title: Option<ChartTitleModel>,
    pub legend_pos: LegendPos,
    pub chart_bg: Option<FillStyle>,
    pub chart_border: Option<StrokeStyle>,
    pub plot_bg: Option<FillStyle>,
    pub plot_border: Option<StrokeStyle>,
    pub manual_plot_rect: Option<ManualLayoutNorm>,
    pub view3d: Option<View3DSpec>,
    pub plots: Vec<ChartPlotGroup>,
    pub axes: Vec<ChartAxisModel>,
    pub arena: ChartDataArena,
}

/// Reference linking a slide `p:graphicFrame` to its chart part OPC relationship ID.
#[derive(Debug, Clone)]
pub struct RawChartRef {
    pub id: u32,
    pub name: String,
    pub flags: ShapeFlags,
    pub xfrm: Transform2D,
    pub rel_id: String,
}

fn extract_tx_pr_style(
    parent: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> (Option<u32>, Option<bool>, Option<RgbColor>) {
    let tp = match parent.find_child("txPr") {
        Some(t) => t,
        None => return (None, None, None),
    };
    let mut sz = None;
    let mut bold = None;
    let mut clr = None;
    for p in tp.child_elements().filter(|e| e.local_name() == "p") {
        if let Some(def_rpr) = p.find_child("pPr").and_then(|pp| pp.find_child("defRPr")) {
            if sz.is_none() {
                sz = def_rpr.attr_u32("sz");
            }
            if bold.is_none() {
                bold = def_rpr.attr_bool("b");
            }
            if clr.is_none() {
                clr = def_rpr
                    .find_child("solidFill")
                    .and_then(|sf| resolve_color_container(sf, theme, color_map));
            }
        }
        for r in p.child_elements().filter(|e| e.local_name() == "r") {
            if let Some(rpr) = r.find_child("rPr") {
                if sz.is_none() {
                    sz = rpr.attr_u32("sz");
                }
                if bold.is_none() {
                    bold = rpr.attr_bool("b");
                }
                if clr.is_none() {
                    clr = rpr
                        .find_child("solidFill")
                        .and_then(|sf| resolve_color_container(sf, theme, color_map));
                }
            }
        }
    }
    (sz, bold, clr)
}

fn parse_plot_analytics_elements(
    el: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> (
    Option<StrokeStyle>,
    Option<StrokeStyle>,
    Option<UpDownBarsSpec>,
) {
    let drop_lines = el.find_child("dropLines").map(|dl| {
        let (_, st, _) = parse_sp_pr_fill_stroke(dl.find_child("spPr"), theme, color_map);
        st.unwrap_or(StrokeStyle {
            color: RgbColor {
                r: 120,
                g: 120,
                b: 120,
            },
            alpha: 255,
            width: Emu(9_525),
            dash: crate::DashPreset::Solid,
            head_end: crate::ArrowEndKind::None,
            tail_end: crate::ArrowEndKind::None,
        })
    });
    let hi_low_lines = el.find_child("hiLowLines").map(|hl| {
        let (_, st, _) = parse_sp_pr_fill_stroke(hl.find_child("spPr"), theme, color_map);
        st.unwrap_or(StrokeStyle {
            color: RgbColor {
                r: 64,
                g: 64,
                b: 64,
            },
            alpha: 255,
            width: Emu(12_700),
            dash: crate::DashPreset::Solid,
            head_end: crate::ArrowEndKind::None,
            tail_end: crate::ArrowEndKind::None,
        })
    });
    let up_down_bars = el.find_child("upDownBars").map(|udb| {
        let gap_width_pct = child_val_u32(udb, "gapWidth").unwrap_or(150).clamp(0, 500) as u16;
        let (up_fill, up_stroke, _) = udb
            .find_child("upBars")
            .map(|u| parse_sp_pr_fill_stroke(u.find_child("spPr"), theme, color_map))
            .unwrap_or((None, None, false));
        let (down_fill, down_stroke, _) = udb
            .find_child("downBars")
            .map(|d| parse_sp_pr_fill_stroke(d.find_child("spPr"), theme, color_map))
            .unwrap_or((None, None, false));
        UpDownBarsSpec {
            gap_width_pct,
            up_fill,
            up_stroke,
            down_fill,
            down_stroke,
        }
    });
    (drop_lines, hi_low_lines, up_down_bars)
}

fn extract_tx_pr_font_size(tx_pr: Option<&XmlElement>) -> Option<u32> {
    let tp = tx_pr?;
    for p in tp.child_elements().filter(|e| e.local_name() == "p") {
        if let Some(sz) = p
            .find_child("pPr")
            .and_then(|pp| pp.find_child("defRPr"))
            .and_then(|dr| dr.attr_u32("sz"))
        {
            return Some(sz);
        }
        for r in p.child_elements().filter(|e| e.local_name() == "r") {
            if let Some(sz) = r.find_child("rPr").and_then(|rp| rp.attr_u32("sz")) {
                return Some(sz);
            }
        }
    }
    if let Some(lst) = tp.find_child("lstStyle") {
        if let Some(sz) = lst
            .find_child("lvl1pPr")
            .and_then(|lp| lp.find_child("defRPr"))
            .and_then(|dr| dr.attr_u32("sz"))
        {
            return Some(sz);
        }
    }
    None
}

fn child_val_str<'a>(parent: &'a XmlElement, child_tag: &str) -> Option<&'a str> {
    parent.find_child(child_tag).and_then(|c| c.attr("val"))
}

fn child_val_f64(parent: &XmlElement, child_tag: &str) -> Option<f64> {
    child_val_str(parent, child_tag).and_then(|s| s.trim().parse::<f64>().ok())
}

fn child_val_u32(parent: &XmlElement, child_tag: &str) -> Option<u32> {
    child_val_str(parent, child_tag).and_then(|s| s.trim().parse::<u32>().ok())
}

fn child_val_bool(parent: &XmlElement, child_tag: &str, default_val: bool) -> bool {
    match child_val_str(parent, child_tag) {
        Some("1") | Some("true") | Some("on") => true,
        Some("0") | Some("false") | Some("off") => false,
        Some(_) => default_val,
        None => default_val,
    }
}

type ExtractedRichText = (String, Option<u32>, Option<bool>, Option<RgbColor>);

fn extract_rich_or_v_text(
    tx_parent: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<ExtractedRichText> {
    let tx = if tx_parent.local_name() == "tx" {
        tx_parent
    } else {
        tx_parent.find_child("tx")?
    };

    if let Some(rich) = tx.find_child("rich") {
        let mut buf = String::new();
        let mut sz = None;
        let mut bold = None;
        let mut clr = None;
        for (pi, p) in rich
            .child_elements()
            .filter(|e| e.local_name() == "p")
            .enumerate()
        {
            if pi > 0 && !buf.is_empty() {
                buf.push(' ');
            }
            if let Some(def_rpr) = p.find_child("pPr").and_then(|pr| pr.find_child("defRPr")) {
                if sz.is_none() {
                    sz = def_rpr.attr_u32("sz");
                }
                if bold.is_none() {
                    bold = def_rpr.attr_bool("b");
                }
                if clr.is_none() {
                    clr = def_rpr
                        .find_child("solidFill")
                        .and_then(|sf| resolve_color_container(sf, theme, color_map));
                }
            }
            for r in p.child_elements().filter(|e| e.local_name() == "r") {
                if let Some(rpr) = r.find_child("rPr") {
                    if sz.is_none() {
                        sz = rpr.attr_u32("sz");
                    }
                    if bold.is_none() {
                        bold = rpr.attr_bool("b");
                    }
                    if clr.is_none() {
                        clr = rpr
                            .find_child("solidFill")
                            .and_then(|sf| resolve_color_container(sf, theme, color_map));
                    }
                }
                if let Some(t) = r.find_child("t") {
                    buf.push_str(&t.text_content());
                }
            }
        }
        let trimmed = buf.trim().to_string();
        if !trimmed.is_empty() {
            return Some((trimmed, sz, bold, clr));
        }
    }

    if let Some(v) = tx.find_child("v") {
        let s = v.text_content().trim().to_string();
        if !s.is_empty() {
            return Some((s, None, None, None));
        }
    }

    if let Some(sr) = tx.find_child("strRef") {
        if let Some(sc) = sr.find_child("strCache") {
            for pt in sc.child_elements().filter(|e| e.local_name() == "pt") {
                if let Some(v) = pt.find_child("v") {
                    let s = v.text_content().trim().to_string();
                    if !s.is_empty() {
                        return Some((s, None, None, None));
                    }
                }
            }
        }
    }

    None
}

fn strip_format_decorations(fmt: &str) -> String {
    let mut out = String::with_capacity(fmt.len());
    let mut chars = fmt.chars().peekable();
    let mut in_quotes = false;
    let mut in_brackets = false;
    while let Some(ch) = chars.next() {
        if ch == ';' {
            break;
        }
        if in_quotes {
            if ch == '"' {
                in_quotes = false;
            }
            continue;
        }
        if in_brackets {
            if ch == ']' {
                in_brackets = false;
            }
            continue;
        }
        match ch {
            '"' => in_quotes = true,
            '[' => in_brackets = true,
            '\\' => {
                if let Some(esc) = chars.next() {
                    out.push(esc);
                }
            }
            '_' | '*' => {
                let _ = chars.next();
            }
            _ => out.push(ch),
        }
    }
    out
}

fn is_ooxml_date_format_code(fmt: &str) -> bool {
    let cleaned = strip_format_decorations(fmt).to_ascii_lowercase();
    if cleaned.is_empty() || cleaned == "general" || cleaned.contains('%') {
        return false;
    }
    let has_y = cleaned.contains('y');
    let has_d = cleaned.contains('d');
    let has_m = cleaned.contains('m');
    let has_time = cleaned.contains('h') || cleaned.contains('s');
    let date_tokens = usize::from(has_y) + usize::from(has_m) + usize::from(has_d);
    date_tokens >= 2 || (has_d && !has_time)
}

fn ooxml_serial_to_ymd(serial: f64) -> Option<(i32, u32, u32)> {
    if !serial.is_finite() || !(1.0..=2_958_465.0).contains(&serial) {
        return None;
    }
    let mut days = serial.floor() as i64;
    // ECMA-376 1900 date system includes fictitious 1900-02-29 (serial 60).
    if days == 60 {
        return Some((1900, 2, 29));
    }
    if days > 60 {
        days -= 1;
    }
    // Serial 1 -> 1900-01-01 = Unix epoch day -25567 -> civil days from 0000-03-01.
    let z = days + 693_900;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
    Some((year, m, d))
}

fn format_ooxml_serial_date(raw: &str, fmt: &str) -> Option<String> {
    if !is_ooxml_date_format_code(fmt) {
        return None;
    }
    let serial = raw.trim().parse::<f64>().ok()?;
    let (year, month, day) = ooxml_serial_to_ymd(serial)?;
    const SHORT_MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const LONG_MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let cleaned = strip_format_decorations(fmt);
    let bytes = cleaned.as_bytes();
    let mut out = String::with_capacity(cleaned.len() + 8);
    let mut i = 0usize;
    while i < bytes.len() {
        let ch = bytes[i] as char;
        let low = ch.to_ascii_lowercase();
        if matches!(low, 'y' | 'm' | 'd') {
            let mut j = i + 1;
            while j < bytes.len() && (bytes[j] as char).to_ascii_lowercase() == low {
                j += 1;
            }
            let count = j - i;
            match low {
                'y' => {
                    if count <= 2 {
                        out.push_str(&format!("{:02}", year.rem_euclid(100)));
                    } else {
                        out.push_str(&format!("{:04}", year));
                    }
                }
                'm' => match count {
                    1 => out.push_str(&format!("{}", month)),
                    2 => out.push_str(&format!("{:02}", month)),
                    3 => out.push_str(SHORT_MONTHS[(month.saturating_sub(1) as usize).min(11)]),
                    _ => out.push_str(LONG_MONTHS[(month.saturating_sub(1) as usize).min(11)]),
                },
                'd' => {
                    if count == 1 {
                        out.push_str(&format!("{}", day));
                    } else {
                        out.push_str(&format!("{:02}", day));
                    }
                }
                _ => {}
            }
            i = j;
        } else {
            out.push(ch);
            i += 1;
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

fn parse_string_points(container: &XmlElement) -> Vec<String> {
    let mut is_num_cache = false;
    let cache = container
        .find_child("strRef")
        .and_then(|sr| sr.find_child("strCache"))
        .or_else(|| container.find_child("strLit"))
        .or_else(|| {
            container
                .find_child("multiLvlStrRef")
                .and_then(|m| m.find_child("multiLvlStrCache"))
                .and_then(|mc| mc.find_child("lvl"))
        })
        .or_else(|| {
            let nc = container
                .find_child("numRef")
                .and_then(|nr| nr.find_child("numCache"));
            if nc.is_some() {
                is_num_cache = true;
            }
            nc
        })
        .or_else(|| {
            let nl = container.find_child("numLit");
            if nl.is_some() {
                is_num_cache = true;
            }
            nl
        });

    let c_el = match cache {
        Some(c) => c,
        None => return Vec::new(),
    };

    let fmt_code = if is_num_cache {
        c_el.find_child("formatCode")
            .map(|f| f.text_content().trim().to_string())
            .filter(|s| !s.is_empty())
    } else {
        None
    };

    let pt_count = child_val_u32(c_el, "ptCount").unwrap_or(0) as usize;
    let mut indexed: Vec<(usize, String)> = Vec::new();
    for pt in c_el.child_elements().filter(|e| e.local_name() == "pt") {
        let idx = pt.attr_u32("idx").unwrap_or(indexed.len() as u32) as usize;
        if idx >= MAX_CHART_POINTS {
            continue;
        }
        let raw_val = pt
            .find_child("v")
            .map(|v| v.text_content().trim().to_string())
            .unwrap_or_default();
        let val = fmt_code
            .as_deref()
            .and_then(|fc| format_ooxml_serial_date(&raw_val, fc))
            .unwrap_or(raw_val);
        indexed.push((idx, val));
    }
    if indexed.is_empty() {
        return Vec::new();
    }
    let max_idx = indexed.iter().map(|p| p.0).max().unwrap_or(0);
    let len = pt_count.min(MAX_CHART_POINTS).max(max_idx + 1);
    let mut out = vec![String::new(); len];
    for (idx, val) in indexed {
        if idx < out.len() {
            out[idx] = val;
        }
    }
    out
}

fn parse_numeric_points(container: &XmlElement) -> (Vec<f64>, Option<String>) {
    let cache = container
        .find_child("numRef")
        .and_then(|nr| nr.find_child("numCache"))
        .or_else(|| container.find_child("numLit"));

    let c_el = match cache {
        Some(c) => c,
        None => return (Vec::new(), None),
    };

    let fmt = c_el
        .find_child("formatCode")
        .map(|f| f.text_content().trim().to_string())
        .filter(|s| !s.is_empty());

    let pt_count = child_val_u32(c_el, "ptCount").unwrap_or(0) as usize;
    let mut indexed: Vec<(usize, f64)> = Vec::new();
    for pt in c_el.child_elements().filter(|e| e.local_name() == "pt") {
        let idx = pt.attr_u32("idx").unwrap_or(indexed.len() as u32) as usize;
        if idx >= MAX_CHART_POINTS {
            continue;
        }
        if let Some(v_str) = pt.find_child("v").map(|v| v.text_content()) {
            if let Ok(num) = v_str.trim().parse::<f64>() {
                if num.is_finite() {
                    indexed.push((idx, num));
                }
            }
        }
    }
    if indexed.is_empty() {
        return (Vec::new(), fmt);
    }
    let max_idx = indexed.iter().map(|p| p.0).max().unwrap_or(0);
    let len = pt_count.min(MAX_CHART_POINTS).max(max_idx + 1);
    let mut out = vec![0.0; len];
    for (idx, val) in indexed {
        if idx < out.len() {
            out[idx] = val;
        }
    }
    (out, fmt)
}

fn apply_dlbls_flags(dlbls: &XmlElement, flags: &mut SeriesFlags) {
    if child_val_bool(dlbls, "delete", false) {
        return;
    }
    if child_val_bool(dlbls, "showVal", false) {
        flags.set(SeriesFlags::SHOW_VAL, true);
    }
    if child_val_bool(dlbls, "showPercent", false) {
        flags.set(SeriesFlags::SHOW_PERCENT, true);
    }
    if child_val_bool(dlbls, "showCatName", false) {
        flags.set(SeriesFlags::SHOW_CAT_NAME, true);
    }
    if child_val_bool(dlbls, "showSerName", false) {
        flags.set(SeriesFlags::SHOW_SER_NAME, true);
    }
    if child_val_bool(dlbls, "showLeaderLines", false) {
        flags.set(SeriesFlags::SHOW_LEADER_LINES, true);
    }
    if let Some(ext_lst) = dlbls.find_child("extLst") {
        for ext in ext_lst.child_elements() {
            if child_val_bool(ext, "showLeaderLines", false) {
                flags.set(SeriesFlags::SHOW_LEADER_LINES, true);
            }
        }
    }
    if let Some(pos) = child_val_str(dlbls, "dLblPos") {
        if pos == "outEnd" {
            flags.set(SeriesFlags::DLBL_OUTSIDE_END, true);
        }
    }
}

fn parse_sp_pr_fill_stroke(
    sp_pr: Option<&XmlElement>,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> (Option<FillStyle>, Option<StrokeStyle>, bool) {
    let sp = match sp_pr {
        Some(s) => s,
        None => return (None, None, false),
    };
    let fill = parse_fill_from_container(sp, theme, color_map);
    let mut explicit_no_line = false;
    let mut stroke = None;
    if let Some(ln) = sp.find_child("ln") {
        if ln.find_child("noFill").is_some() {
            explicit_no_line = true;
        } else {
            stroke = parse_stroke_element(ln, theme, color_map);
        }
    }
    (fill, stroke, explicit_no_line)
}

fn parse_series_element(
    ser: &XmlElement,
    plot_dlbls: Option<&XmlElement>,
    default_has_markers: bool,
    arena: &mut ChartDataArena,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> ChartSeriesModel {
    let idx = child_val_u32(ser, "idx").unwrap_or(0);
    let order = child_val_u32(ser, "order").unwrap_or(idx);
    let name = extract_rich_or_v_text(ser, theme, color_map)
        .map(|t| t.0)
        .unwrap_or_else(|| format!("Series {}", idx + 1));

    let mut flags = SeriesFlags::default();
    if let Some(pd) = plot_dlbls {
        apply_dlbls_flags(pd, &mut flags);
    }
    if let Some(sd) = ser.find_child("dLbls") {
        apply_dlbls_flags(sd, &mut flags);
    }
    if child_val_bool(ser, "smooth", false) {
        flags.set(SeriesFlags::SMOOTH, true);
    }
    if child_val_bool(ser, "invertIfNegative", false) {
        flags.set(SeriesFlags::INVERT_IF_NEGATIVE, true);
    }

    let (fill, stroke, no_ln) = parse_sp_pr_fill_stroke(ser.find_child("spPr"), theme, color_map);
    if no_ln {
        flags.set(SeriesFlags::EXPLICIT_NO_LINE, true);
    }

    let mut marker = MarkerSpec {
        symbol: if default_has_markers {
            MarkerSymbol::Auto
        } else {
            MarkerSymbol::None
        },
        size_pt: 5.5,
        fill: None,
        stroke: None,
    };
    if let Some(mk) = ser.find_child("marker") {
        if let Some(sym) = child_val_str(mk, "symbol") {
            marker.symbol = match sym {
                "none" => MarkerSymbol::None,
                "circle" | "dot" => MarkerSymbol::Circle,
                "square" => MarkerSymbol::Square,
                "diamond" => MarkerSymbol::Diamond,
                "triangle" => MarkerSymbol::Triangle,
                "plus" | "star" | "x" | "dash" => MarkerSymbol::Cross,
                _ => MarkerSymbol::Auto,
            };
        } else {
            marker.symbol = MarkerSymbol::Auto;
        }
        if let Some(sz) = child_val_f64(mk, "size") {
            marker.size_pt = sz.clamp(2.0, 36.0);
        }
        let (mf, ms, _) = parse_sp_pr_fill_stroke(mk.find_child("spPr"), theme, color_map);
        marker.fill = mf;
        marker.stroke = ms;
    }

    let mut point_explosions = Vec::new();
    if let Some(exp) = child_val_f64(ser, "explosion") {
        if exp > 0.0 {
            point_explosions.push((u32::MAX, exp));
        }
    }
    let mut point_fills = Vec::new();
    for dpt in ser.child_elements().filter(|e| e.local_name() == "dPt") {
        if let Some(pidx) = child_val_u32(dpt, "idx") {
            if let Some(exp) = child_val_f64(dpt, "explosion") {
                if exp > 0.0 {
                    point_explosions.push((pidx, exp));
                }
            }
            let (pf, _, _) = parse_sp_pr_fill_stroke(dpt.find_child("spPr"), theme, color_map);
            if let Some(f) = pf {
                point_fills.push((pidx, f));
            }
        }
    }

    let mut err_bars = None;
    if let Some(eb) = ser.find_child("errBars") {
        let dir = match child_val_str(eb, "errBarType").unwrap_or("both") {
            "plus" => ErrorBarDir::Plus,
            "minus" => ErrorBarDir::Minus,
            _ => ErrorBarDir::Both,
        };
        let v = child_val_f64(eb, "val").unwrap_or(1.0);
        let amount = match child_val_str(eb, "errValType").unwrap_or("fixedVal") {
            "percentage" => ErrorBarAmount::Percentage(v),
            "stdDev" => ErrorBarAmount::StdDev(v),
            _ => ErrorBarAmount::Fixed(v),
        };
        let end_cap = !child_val_bool(eb, "noEndCap", false);
        let (_, eb_st, _) = parse_sp_pr_fill_stroke(eb.find_child("spPr"), theme, color_map);
        err_bars = Some(ErrorBarSpec {
            dir,
            amount,
            end_cap,
            stroke: eb_st,
        });
    }

    let mut trendline_name = None;
    let mut trendline_stroke = None;
    if let Some(tl) = ser.find_child("trendline") {
        let ttype = child_val_str(tl, "trendlineType").unwrap_or("linear");
        if ttype == "linear" {
            flags.set(SeriesFlags::HAS_LINEAR_TRENDLINE, true);
            trendline_name = tl
                .find_child("name")
                .map(|n| n.text_content().trim().to_string())
                .filter(|s| !s.is_empty())
                .or_else(|| Some(format!("Linear ({})", name)));
            let (_, tst, _) = parse_sp_pr_fill_stroke(tl.find_child("spPr"), theme, color_map);
            trendline_stroke = tst;
        }
    }

    let cats = ser
        .find_child("cat")
        .map(parse_string_points)
        .unwrap_or_default();
    let cat_slice = arena.push_categories(&cats);

    let (x_vals, _) = ser
        .find_child("xVal")
        .map(parse_numeric_points)
        .unwrap_or_default();
    let x_slice = arena.push_values(&x_vals);

    let (y_vals, _) = ser
        .find_child("yVal")
        .or_else(|| ser.find_child("val"))
        .map(parse_numeric_points)
        .unwrap_or_default();
    let y_slice = arena.push_values(&y_vals);

    let (b_vals, _) = ser
        .find_child("bubbleSize")
        .map(parse_numeric_points)
        .unwrap_or_default();
    let bubble_slice = arena.push_values(&b_vals);

    let x_bounds = x_vals
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(mn, mx), &v| {
            (mn.min(v), mx.max(v))
        });
    let y_bounds = y_vals
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(mn, mx), &v| {
            (mn.min(v), mx.max(v))
        });
    let max_bubble = b_vals.iter().copied().fold(1.0f64, f64::max);
    let monotonic_x = x_vals.windows(2).all(|w| w[0] <= w[1]);

    let mut parsed_trendlines = Vec::new();
    for tl_el in ser
        .child_elements()
        .filter(|e| e.local_name() == "trendline")
    {
        let kind = match child_val_str(tl_el, "trendlineType").unwrap_or("linear") {
            "poly" => TrendlineKind::Polynomial,
            "exp" => TrendlineKind::Exponential,
            "log" => TrendlineKind::Logarithmic,
            "power" => TrendlineKind::Power,
            "movingAvg" => TrendlineKind::MovingAverage,
            _ => TrendlineKind::Linear,
        };
        let order = (child_val_u32(tl_el, "order").unwrap_or(2).clamp(2, 6)) as u8;
        let period = (child_val_u32(tl_el, "period").unwrap_or(2).clamp(2, 255)) as u16;
        let forward = child_val_f64(tl_el, "forward").unwrap_or(0.0);
        let backward = child_val_f64(tl_el, "backward").unwrap_or(0.0);
        let intercept = child_val_f64(tl_el, "intercept");
        let disp_eq = child_val_bool(tl_el, "dispEq", false);
        let disp_r_sq = child_val_bool(tl_el, "dispRSqr", false);
        let tl_nm = tl_el
            .find_child("name")
            .map(|n| n.text_content().trim().to_string())
            .filter(|s| !s.is_empty());
        let (_, tl_st, _) = parse_sp_pr_fill_stroke(tl_el.find_child("spPr"), theme, color_map);
        parsed_trendlines.push(TrendlineSpec {
            kind,
            order,
            period,
            forward,
            backward,
            intercept,
            disp_eq,
            disp_r_sq,
            name: tl_nm,
            stroke: tl_st,
        });
    }
    let ser_dlbls = ser.find_child("dLbls").or(plot_dlbls);
    let dlbl_num_fmt = ser_dlbls
        .and_then(|dl| dl.find_child("numFmt"))
        .and_then(|nf| nf.attr("formatCode"))
        .map(|s| s.to_string());
    let dlbl_separator = ser_dlbls
        .and_then(|dl| dl.find_child("separator"))
        .map(|sep| sep.text_content())
        .filter(|s| !s.is_empty());

    ChartSeriesModel {
        idx,
        order,
        name,
        flags,
        fill,
        stroke,
        marker,
        cat_slice,
        x_slice,
        y_slice,
        bubble_slice,
        x_bounds,
        y_bounds,
        max_bubble,
        monotonic_x,
        err_bars,
        trendline_name,
        trendline_stroke,
        trendlines: parsed_trendlines,
        dlbl_num_fmt,
        dlbl_separator,
        point_explosions,
        point_fills,
        subtotal_indices: Vec::new(),
    }
}

fn parse_bar_grouping(el: &XmlElement, default_grp: BarGrouping) -> BarGrouping {
    match child_val_str(el, "grouping") {
        Some("clustered") => BarGrouping::Clustered,
        Some("stacked") => BarGrouping::Stacked,
        Some("percentStacked") => BarGrouping::PercentStacked,
        Some("standard") => BarGrouping::Standard,
        _ => default_grp,
    }
}

fn parse_manual_layout(layout_el: Option<&XmlElement>) -> Option<ManualLayoutNorm> {
    let ml = layout_el?.find_child("manualLayout")?;
    let x = child_val_f64(ml, "x")?;
    let y = child_val_f64(ml, "y")?;
    let w = child_val_f64(ml, "w")?;
    let h = child_val_f64(ml, "h")?;
    if w > 0.05 && h > 0.05 && x >= 0.0 && y >= 0.0 && x + w <= 1.05 && y + h <= 1.05 {
        Some(ManualLayoutNorm { x, y, w, h })
    } else {
        None
    }
}

fn extract_chartex_text(
    parent: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<ExtractedRichText> {
    if let Some(res) = extract_rich_or_v_text(parent, theme, color_map) {
        return Some(res);
    }
    let tx = if parent.local_name() == "tx" {
        parent
    } else {
        parent.find_child("tx")?
    };
    if let Some(tx_data) = tx.find_child("txData") {
        if let Some(v) = tx_data.find_child("v") {
            let s = v.text_content().trim().to_string();
            if !s.is_empty() {
                return Some((s, None, None, None));
            }
        }
    }
    None
}

fn parse_chartex_space_xml(
    root: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<ChartSpaceModel> {
    let mut arena = ChartDataArena::default();
    let mut data_map: BTreeMap<u32, (Vec<String>, Vec<f64>)> = BTreeMap::new();
    if let Some(cd) = root.find_child("chartData") {
        for d_el in cd.child_elements().filter(|e| e.local_name() == "data") {
            let did = d_el.attr_u32("id").unwrap_or(0);
            let mut cats = Vec::new();
            let mut vals = Vec::new();
            for dim in d_el.child_elements() {
                if dim.local_name() == "strDim" {
                    // ChartEx hierarchical charts (Sunburst / Treemap) may have multiple `<cx:lvl>`
                    // levels ordered from leaf (first) to root (last); compose as `"Parent / Child"`.
                    let lvls: Vec<&XmlElement> = dim
                        .child_elements()
                        .filter(|e| e.local_name() == "lvl")
                        .collect();
                    let mut max_n = 0usize;
                    let mut per_lvl: Vec<Vec<String>> = Vec::with_capacity(lvls.len());
                    for lvl in &lvls {
                        let cnt = lvl.attr_u32("ptCount").unwrap_or(0) as usize;
                        let mut pts = Vec::new();
                        for pt in lvl.child_elements().filter(|e| e.local_name() == "pt") {
                            let idx = pt.attr_u32("idx").unwrap_or(pts.len() as u32) as usize;
                            if idx >= MAX_CHART_POINTS {
                                continue;
                            }
                            pts.push((idx, pt.text_content().trim().to_string()));
                        }
                        let n = cnt
                            .min(MAX_CHART_POINTS)
                            .max(pts.iter().map(|p| p.0 + 1).max().unwrap_or(0));
                        max_n = max_n.max(n);
                        let mut row = vec![String::new(); n];
                        for (i, s) in pts {
                            if i < row.len() {
                                row[i] = s;
                            }
                        }
                        per_lvl.push(row);
                    }
                    if per_lvl.len() == 1 {
                        cats = per_lvl.remove(0);
                    } else if per_lvl.len() > 1 {
                        cats = Vec::with_capacity(max_n);
                        for i in 0..max_n {
                            // Reverse so outer (parent) level precedes leaf level.
                            let mut parts = Vec::new();
                            for row in per_lvl.iter().rev() {
                                if let Some(s) = row.get(i).filter(|s| !s.is_empty()) {
                                    parts.push(s.as_str());
                                }
                            }
                            cats.push(parts.join(" / "));
                        }
                    }
                } else if dim.local_name() == "numDim" {
                    if let Some(lvl) = dim.find_child("lvl") {
                        let cnt = lvl.attr_u32("ptCount").unwrap_or(0) as usize;
                        let mut pts = Vec::new();
                        for pt in lvl.child_elements().filter(|e| e.local_name() == "pt") {
                            let idx = pt.attr_u32("idx").unwrap_or(pts.len() as u32) as usize;
                            if idx >= MAX_CHART_POINTS {
                                continue;
                            }
                            if let Ok(v) = pt.text_content().trim().parse::<f64>() {
                                if v.is_finite() {
                                    pts.push((idx, v));
                                }
                            }
                        }
                        let n = cnt
                            .min(MAX_CHART_POINTS)
                            .max(pts.iter().map(|p| p.0 + 1).max().unwrap_or(0));
                        vals = vec![0.0; n];
                        for (i, v) in pts {
                            if i < vals.len() {
                                vals[i] = v;
                            }
                        }
                    }
                }
            }
            data_map.insert(did, (cats, vals));
        }
    }

    let chart_el = root.find_child("chart")?;
    let title = chart_el
        .find_child("title")
        .and_then(|t| extract_chartex_text(t, theme, color_map))
        .map(|(text, sz, bold, color)| ChartTitleModel {
            text,
            font_size_hundredths_pt: sz.unwrap_or(1400),
            bold: bold.unwrap_or(false),
            color,
        });
    let mut flags = ChartFlags::default();
    if let Some(leg) = chart_el.find_child("legend") {
        if leg.attr("vis") != Some("0") {
            flags.set(ChartFlags::HAS_LEGEND, true);
        }
    }
    let legend_pos = match chart_el
        .find_child("legend")
        .and_then(|l| l.attr("pos"))
        .unwrap_or("t")
    {
        "r" => LegendPos::Right,
        "l" => LegendPos::Left,
        "b" => LegendPos::Bottom,
        _ => LegendPos::Top,
    };

    let plot_area_el = chart_el.find_child("plotArea")?;
    let mut hist_bin_count: Option<u16> = None;
    for ax in plot_area_el
        .child_elements()
        .filter(|e| e.local_name() == "axis")
    {
        if let Some(cat_sc) = ax.find_child("catScaling") {
            let _ = cat_sc;
        }
        if let Some(binning) = ax
            .find_child("catScaling")
            .and_then(|c| c.find_child("binning"))
            .or_else(|| ax.find_child("binning"))
        {
            if let Some(bc) = binning
                .find_child("binCount")
                .and_then(|b| b.attr_u32("val"))
            {
                hist_bin_count = Some(bc.clamp(2, 64) as u16);
            }
        }
    }

    let region = plot_area_el.find_child("plotAreaRegion")?;
    let mut plots = Vec::new();
    for (s_idx, ser_el) in region
        .child_elements()
        .filter(|e| e.local_name() == "series")
        .enumerate()
    {
        let layout_id = ser_el.attr("layoutId").unwrap_or("waterfall");
        let lp = ser_el.find_child("layoutPr");
        let ser_bin_count = lp
            .and_then(|l| l.find_child("binning"))
            .and_then(|b| b.find_child("binCount"))
            .and_then(|c| c.attr_u32("val"))
            .map(|v| v.clamp(2, 64) as u16)
            .or(hist_bin_count);
        let kind = match layout_id {
            "treemap" => PlotKind::Treemap,
            "funnel" => PlotKind::Funnel,
            "sunburst" => PlotKind::Sunburst,
            "boxWhisker" => PlotKind::BoxWhisker,
            "histogram" | "clusteredColumn" => PlotKind::Histogram {
                bin_count: ser_bin_count,
            },
            "paretoLine" => PlotKind::Line {
                grouping: BarGrouping::Standard,
            },
            _ => PlotKind::Waterfall,
        };
        let did = ser_el
            .find_child("dataId")
            .and_then(|d| d.attr_u32("val"))
            .unwrap_or(s_idx as u32);
        let (cats, vals) = data_map
            .get(&did)
            .cloned()
            .or_else(|| data_map.values().next().cloned())
            .unwrap_or_default();
        let cat_slice = arena.push_categories(&cats);
        let y_slice = arena.push_values(&vals);
        let y_bounds = vals
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(mn, mx), &v| {
                (mn.min(v), mx.max(v))
            });

        let mut subtotal_indices = Vec::new();
        if let Some(lp) = lp {
            if let Some(subs) = lp.find_child("subtotals") {
                for idx_el in subs.child_elements().filter(|e| e.local_name() == "idx") {
                    if let Some(iv) = idx_el.attr_u32("val") {
                        subtotal_indices.push(iv);
                    }
                }
            }
        }
        let mut sflags = SeriesFlags::default();
        if let Some(dl) = ser_el.find_child("dataLabels") {
            if dl.attr("pos") != Some("hidden") {
                sflags.set(SeriesFlags::SHOW_VAL, true);
            }
        } else {
            sflags.set(SeriesFlags::SHOW_VAL, true);
        }
        let (fill, stroke, _) =
            parse_sp_pr_fill_stroke(ser_el.find_child("spPr"), theme, color_map);
        let name = extract_chartex_text(ser_el, theme, color_map)
            .map(|t| t.0)
            .unwrap_or_else(|| format!("Series {}", s_idx + 1));

        plots.push(ChartPlotGroup {
            kind,
            vary_colors: matches!(
                kind,
                PlotKind::Treemap | PlotKind::Funnel | PlotKind::Sunburst
            ),
            axis_ids: Vec::new(),
            drop_lines: None,
            hi_low_lines: None,
            up_down_bars: None,
            series: vec![ChartSeriesModel {
                idx: s_idx as u32,
                order: s_idx as u32,
                name,
                flags: sflags,
                fill,
                stroke,
                marker: MarkerSpec {
                    symbol: MarkerSymbol::None,
                    ..MarkerSpec::default()
                },
                cat_slice,
                x_slice: ArenaSlice::default(),
                y_slice,
                bubble_slice: ArenaSlice::default(),
                x_bounds: (0.0, (vals.len().max(1)) as f64),
                y_bounds,
                max_bubble: 1.0,
                monotonic_x: true,
                err_bars: None,
                trendline_name: None,
                trendline_stroke: None,
                trendlines: Vec::new(),
                dlbl_num_fmt: None,
                dlbl_separator: None,
                point_explosions: Vec::new(),
                point_fills: Vec::new(),
                subtotal_indices,
            }],
        });
    }
    if plots.is_empty() {
        return None;
    }
    Some(ChartSpaceModel {
        flags,
        style_id: 2,
        default_font_size_100pt: Some(1000),
        title,
        legend_pos,
        chart_bg: None,
        chart_border: None,
        plot_bg: None,
        plot_border: None,
        manual_plot_rect: None,
        view3d: None,
        plots,
        axes: Vec::new(),
        arena,
    })
}

/// Parses a `ppt/charts/chart*.xml` or `chartEx*.xml` root element into a `ChartSpaceModel`.
pub fn parse_chart_space_xml(
    root: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<ChartSpaceModel> {
    if root.find_child("chartData").is_some()
        || root
            .find_child("chart")
            .and_then(|c| c.find_child("plotArea"))
            .and_then(|pa| pa.find_child("plotAreaRegion"))
            .is_some()
    {
        return parse_chartex_space_xml(root, theme, color_map);
    }
    let mut flags = ChartFlags::default();
    if child_val_bool(root, "roundedCorners", false) {
        flags.set(ChartFlags::ROUNDED_CORNERS, true);
    }

    let mut style_id = 2u16;
    for ch in root.effective_children() {
        if ch.local_name() == "style" {
            if let Some(v) = ch.attr_u32("val") {
                style_id = v as u16;
            }
        }
    }

    let default_font_size_100pt = extract_tx_pr_font_size(root.find_child("txPr"));
    let (chart_bg, chart_border, _) =
        parse_sp_pr_fill_stroke(root.find_child("spPr"), theme, color_map);

    let chart_el = root.find_child("chart")?;
    if child_val_bool(chart_el, "autoTitleDeleted", false) {
        flags.set(ChartFlags::AUTO_TITLE_DELETED, true);
    }
    if child_val_bool(chart_el, "plotVisOnly", true) {
        flags.set(ChartFlags::PLOT_VIS_ONLY, true);
    }

    let has_title_el = chart_el.find_child("title").is_some();
    let mut title = chart_el
        .find_child("title")
        .and_then(|t_el| extract_rich_or_v_text(t_el, theme, color_map))
        .map(|(text, sz, b, clr)| ChartTitleModel {
            text,
            font_size_hundredths_pt: sz.unwrap_or(1400),
            bold: b.unwrap_or(false),
            color: clr,
        });

    let mut legend_pos = LegendPos::Bottom;
    if let Some(leg) = chart_el.find_child("legend") {
        flags.set(ChartFlags::HAS_LEGEND, true);
        if child_val_bool(leg, "overlay", false) {
            flags.set(ChartFlags::LEGEND_OVERLAY, true);
        }
        legend_pos = match child_val_str(leg, "legendPos").unwrap_or("r") {
            "b" => LegendPos::Bottom,
            "t" => LegendPos::Top,
            "l" => LegendPos::Left,
            "tr" => LegendPos::TopRight,
            _ => LegendPos::Right,
        };
    }

    let view3d = chart_el.find_child("view3D").map(|v3| View3DSpec {
        rot_x_deg: child_val_f64(v3, "rotX").unwrap_or(15.0).round() as i16,
        rot_y_deg: child_val_f64(v3, "rotY").unwrap_or(20.0).round() as i16,
        perspective_deg: child_val_u32(v3, "perspective").unwrap_or(30) as u16,
        depth_pct: child_val_u32(v3, "depthPercent").unwrap_or(100) as u16,
        height_pct: child_val_u32(v3, "hPercent").unwrap_or(100) as u16,
        right_angle_axes: child_val_bool(v3, "rAngAx", true),
    });
    let plot_area = chart_el.find_child("plotArea")?;
    if let Some(d_tbl) = plot_area.find_child("dTable") {
        flags.set(ChartFlags::SHOW_DATA_TABLE, true);
        flags.set(ChartFlags::DATA_TABLE_FLAGS_SET, true);
        flags.set(
            ChartFlags::DATA_TABLE_HORZ_BORDER,
            child_val_bool(d_tbl, "showHorzBorder", true),
        );
        flags.set(
            ChartFlags::DATA_TABLE_VERT_BORDER,
            child_val_bool(d_tbl, "showVertBorder", true),
        );
        flags.set(
            ChartFlags::DATA_TABLE_OUTLINE,
            child_val_bool(d_tbl, "showOutline", true),
        );
        flags.set(
            ChartFlags::DATA_TABLE_KEYS,
            child_val_bool(d_tbl, "showKeys", true),
        );
    }
    let manual_plot_rect = parse_manual_layout(plot_area.find_child("layout"));
    let (plot_bg, plot_border, _) =
        parse_sp_pr_fill_stroke(plot_area.find_child("spPr"), theme, color_map);

    let mut arena = ChartDataArena::default();
    let mut plots = Vec::new();
    let mut axes = Vec::new();

    for el in plot_area.effective_children() {
        let ln = el.local_name();
        match ln {
            "barChart" | "bar3DChart" => {
                let horizontal = child_val_str(el, "barDir") == Some("bar");
                let grouping = parse_bar_grouping(el, BarGrouping::Clustered);
                let gap_width_pct = child_val_u32(el, "gapWidth").unwrap_or(150) as u16;
                let default_overlap =
                    if matches!(grouping, BarGrouping::Stacked | BarGrouping::PercentStacked) {
                        100
                    } else {
                        0
                    };
                let overlap_pct = child_val_str(el, "overlap")
                    .and_then(|s| s.trim().trim_end_matches('%').parse::<i16>().ok())
                    .unwrap_or(default_overlap);
                let vary_colors = child_val_bool(el, "varyColors", false);
                let pd = el.find_child("dLbls");
                let series = el
                    .child_elements()
                    .filter(|c| c.local_name() == "ser")
                    .map(|s| parse_series_element(s, pd, false, &mut arena, theme, color_map))
                    .collect();
                let axis_ids = el
                    .child_elements()
                    .filter(|c| c.local_name() == "axId")
                    .filter_map(|c| c.attr_u32("val"))
                    .collect();
                let kind = if ln == "bar3DChart" {
                    PlotKind::Bar3D {
                        horizontal,
                        grouping,
                        gap_width_pct,
                        shape: Bar3DShape::from_xml(child_val_str(el, "shape")),
                    }
                } else {
                    PlotKind::Bar {
                        horizontal,
                        grouping,
                        gap_width_pct,
                        overlap_pct,
                    }
                };
                plots.push(ChartPlotGroup {
                    kind,
                    vary_colors,
                    axis_ids,
                    series,
                    drop_lines: None,
                    hi_low_lines: None,
                    up_down_bars: None,
                });
            }
            "lineChart" | "line3DChart" => {
                let grouping = parse_bar_grouping(el, BarGrouping::Standard);
                let vary_colors = child_val_bool(el, "varyColors", false);
                let has_mk = child_val_bool(el, "marker", true);
                let (drop_lines, hi_low_lines, up_down_bars) =
                    parse_plot_analytics_elements(el, theme, color_map);
                let pd = el.find_child("dLbls");
                let series = el
                    .child_elements()
                    .filter(|c| c.local_name() == "ser")
                    .map(|s| {
                        let mut ser =
                            parse_series_element(s, pd, has_mk, &mut arena, theme, color_map);
                        // ECMA-376 CT_LineSer: `<c:smooth>` defaults to true when omitted;
                        // straight-line charts explicitly emit `<c:smooth val="0"/>`.
                        if s.find_child("smooth").is_none() {
                            ser.flags.set(SeriesFlags::SMOOTH, true);
                        }
                        ser
                    })
                    .collect();
                let axis_ids = el
                    .child_elements()
                    .filter(|c| c.local_name() == "axId")
                    .filter_map(|c| c.attr_u32("val"))
                    .collect();
                plots.push(ChartPlotGroup {
                    kind: if ln == "line3DChart" {
                        PlotKind::Line3D { grouping }
                    } else {
                        PlotKind::Line { grouping }
                    },
                    vary_colors,
                    axis_ids,
                    series,
                    drop_lines,
                    hi_low_lines,
                    up_down_bars,
                });
            }
            "areaChart" | "area3DChart" => {
                let grouping = parse_bar_grouping(el, BarGrouping::Standard);
                let vary_colors = child_val_bool(el, "varyColors", false);
                let (drop_lines, hi_low_lines, up_down_bars) =
                    parse_plot_analytics_elements(el, theme, color_map);
                let pd = el.find_child("dLbls");
                let series = el
                    .child_elements()
                    .filter(|c| c.local_name() == "ser")
                    .map(|s| parse_series_element(s, pd, false, &mut arena, theme, color_map))
                    .collect();
                let axis_ids = el
                    .child_elements()
                    .filter(|c| c.local_name() == "axId")
                    .filter_map(|c| c.attr_u32("val"))
                    .collect();
                plots.push(ChartPlotGroup {
                    kind: if ln == "area3DChart" {
                        PlotKind::Area3D { grouping }
                    } else {
                        PlotKind::Area { grouping }
                    },
                    vary_colors,
                    axis_ids,
                    series,
                    drop_lines,
                    hi_low_lines,
                    up_down_bars,
                });
            }
            "pieChart" | "pie3DChart" | "doughnutChart" => {
                let hole_size_pct = if ln == "doughnutChart" {
                    (child_val_u32(el, "holeSize").unwrap_or(50).clamp(10, 90)) as u8
                } else {
                    0
                };
                let first_slice_deg = child_val_f64(el, "firstSliceAng").unwrap_or(0.0);
                let vary_colors = child_val_bool(el, "varyColors", true);
                let pd = el.find_child("dLbls");
                let series = el
                    .child_elements()
                    .filter(|c| c.local_name() == "ser")
                    .map(|s| parse_series_element(s, pd, false, &mut arena, theme, color_map))
                    .collect();
                let kind = if ln == "pie3DChart" {
                    PlotKind::Pie3D { first_slice_deg }
                } else {
                    PlotKind::Pie {
                        hole_size_pct,
                        first_slice_deg,
                    }
                };
                plots.push(ChartPlotGroup {
                    kind,
                    vary_colors,
                    axis_ids: Vec::new(),
                    series,
                    drop_lines: None,
                    hi_low_lines: None,
                    up_down_bars: None,
                });
            }
            "scatterChart" => {
                let st = child_val_str(el, "scatterStyle").unwrap_or("lineMarker");
                let smooth = st.contains("smooth");
                let has_mk = st.contains("Marker") || st == "marker";
                let default_has_lines = st.contains("line") || st.contains("smooth");
                let vary_colors = child_val_bool(el, "varyColors", false);
                let pd = el.find_child("dLbls");
                let mut series: Vec<ChartSeriesModel> = el
                    .child_elements()
                    .filter(|c| c.local_name() == "ser")
                    .map(|s| parse_series_element(s, pd, has_mk, &mut arena, theme, color_map))
                    .collect();
                if smooth {
                    for s in &mut series {
                        s.flags.set(SeriesFlags::SMOOTH, true);
                    }
                }
                let axis_ids = el
                    .child_elements()
                    .filter(|c| c.local_name() == "axId")
                    .filter_map(|c| c.attr_u32("val"))
                    .collect();
                plots.push(ChartPlotGroup {
                    kind: PlotKind::Scatter {
                        has_lines: default_has_lines,
                        smooth,
                    },
                    vary_colors,
                    axis_ids,
                    series,
                    drop_lines: None,
                    hi_low_lines: None,
                    up_down_bars: None,
                });
            }
            "bubbleChart" => {
                let scale_pct = child_val_u32(el, "bubbleScale").unwrap_or(100) as u16;
                let vary_colors = child_val_bool(el, "varyColors", false);
                let pd = el.find_child("dLbls");
                let series = el
                    .child_elements()
                    .filter(|c| c.local_name() == "ser")
                    .map(|s| parse_series_element(s, pd, false, &mut arena, theme, color_map))
                    .collect();
                let axis_ids = el
                    .child_elements()
                    .filter(|c| c.local_name() == "axId")
                    .filter_map(|c| c.attr_u32("val"))
                    .collect();
                plots.push(ChartPlotGroup {
                    kind: PlotKind::Bubble { scale_pct },
                    vary_colors,
                    axis_ids,
                    series,
                    drop_lines: None,
                    hi_low_lines: None,
                    up_down_bars: None,
                });
            }
            "radarChart" => {
                let rst = child_val_str(el, "radarStyle").unwrap_or("standard");
                let filled = rst == "filled";
                let has_markers = rst == "marker";
                let vary_colors = child_val_bool(el, "varyColors", false);
                let pd = el.find_child("dLbls");
                let series = el
                    .child_elements()
                    .filter(|c| c.local_name() == "ser")
                    .map(|s| parse_series_element(s, pd, has_markers, &mut arena, theme, color_map))
                    .collect();
                let axis_ids = el
                    .child_elements()
                    .filter(|c| c.local_name() == "axId")
                    .filter_map(|c| c.attr_u32("val"))
                    .collect();
                plots.push(ChartPlotGroup {
                    kind: PlotKind::Radar {
                        filled,
                        has_markers,
                    },
                    vary_colors,
                    axis_ids,
                    series,
                    drop_lines: None,
                    hi_low_lines: None,
                    up_down_bars: None,
                });
            }
            "stockChart" => {
                let (drop_lines, hi_low_lines, up_down_bars) =
                    parse_plot_analytics_elements(el, theme, color_map);
                let pd = el.find_child("dLbls");
                let series = el
                    .child_elements()
                    .filter(|c| c.local_name() == "ser")
                    .map(|s| parse_series_element(s, pd, false, &mut arena, theme, color_map))
                    .collect();
                let axis_ids = el
                    .child_elements()
                    .filter(|c| c.local_name() == "axId")
                    .filter_map(|c| c.attr_u32("val"))
                    .collect();
                plots.push(ChartPlotGroup {
                    kind: PlotKind::Stock,
                    vary_colors: false,
                    axis_ids,
                    series,
                    drop_lines,
                    hi_low_lines,
                    up_down_bars,
                });
            }
            "ofPieChart" => {
                let sub_kind = match child_val_str(el, "ofPieType") {
                    Some("bar") => OfPieKind::BarOfPie,
                    _ => OfPieKind::PieOfPie,
                };
                let split_type = match child_val_str(el, "splitType") {
                    Some("pos") => OfPieSplitType::Position,
                    Some("val") => OfPieSplitType::Value,
                    Some("percent") => OfPieSplitType::Percent,
                    Some("cust") => OfPieSplitType::Custom,
                    _ => OfPieSplitType::Auto,
                };
                let split_pos = child_val_f64(el, "splitPos").unwrap_or(2.0);
                let second_pie_scale_pct = child_val_u32(el, "secondPieSize").unwrap_or(75) as u16;
                let vary_colors = child_val_bool(el, "varyColors", true);
                let pd = el.find_child("dLbls");
                let series = el
                    .child_elements()
                    .filter(|c| c.local_name() == "ser")
                    .map(|s| parse_series_element(s, pd, false, &mut arena, theme, color_map))
                    .collect();
                plots.push(ChartPlotGroup {
                    kind: PlotKind::OfPie {
                        sub_kind,
                        split_type,
                        split_pos,
                        second_pie_scale_pct,
                    },
                    vary_colors,
                    axis_ids: Vec::new(),
                    series,
                    drop_lines: None,
                    hi_low_lines: None,
                    up_down_bars: None,
                });
            }
            "surfaceChart" | "surface3DChart" => {
                let wireframe = child_val_bool(el, "wireframe", false);
                let pd = el.find_child("dLbls");
                let series = el
                    .child_elements()
                    .filter(|c| c.local_name() == "ser")
                    .map(|s| parse_series_element(s, pd, false, &mut arena, theme, color_map))
                    .collect();
                let axis_ids = el
                    .child_elements()
                    .filter(|c| c.local_name() == "axId")
                    .filter_map(|c| c.attr_u32("val"))
                    .collect();
                plots.push(ChartPlotGroup {
                    kind: PlotKind::Surface { wireframe },
                    vary_colors: false,
                    axis_ids,
                    series,
                    drop_lines: None,
                    hi_low_lines: None,
                    up_down_bars: None,
                });
            }
            "catAx" | "valAx" | "dateAx" | "serAx" => {
                let id = child_val_u32(el, "axId").unwrap_or(0);
                let mut aflags = AxisFlags::default();
                if ln == "valAx" {
                    aflags.set(AxisFlags::IS_VALUE_AXIS, true);
                    if child_val_str(el, "crossBetween") == Some("between") {
                        aflags.set(AxisFlags::CROSS_BETWEEN_BETWEEN, true);
                    }
                }
                if child_val_bool(el, "delete", false)
                    || (ln != "valAx"
                        && child_val_str(el, "tickLblPos") == Some("none")
                        && child_val_str(el, "majorTickMark") == Some("none"))
                {
                    aflags.set(AxisFlags::DELETED, true);
                }
                let mut min = None;
                let mut max = None;
                let mut log_base = 10.0;
                if let Some(sc) = el.find_child("scaling") {
                    if child_val_str(sc, "orientation") == Some("maxMin") {
                        aflags.set(AxisFlags::REVERSE_ORDER, true);
                    }
                    if let Some(lb) = child_val_f64(sc, "logBase") {
                        if lb > 1.0 {
                            aflags.set(AxisFlags::LOG_SCALE, true);
                            log_base = lb;
                        }
                    }
                    min = child_val_f64(sc, "min");
                    max = child_val_f64(sc, "max");
                }
                let pos = match child_val_str(el, "axPos").unwrap_or(if ln == "valAx" {
                    "l"
                } else {
                    "b"
                }) {
                    "l" => AxisPos::Left,
                    "r" => AxisPos::Right,
                    "t" => AxisPos::Top,
                    _ => AxisPos::Bottom,
                };
                let major_unit = child_val_f64(el, "majorUnit");
                let num_fmt = el
                    .find_child("numFmt")
                    .and_then(|nf| nf.attr("formatCode"))
                    .map(|s| s.to_string());
                if let Some(ref nf) = num_fmt {
                    if nf.contains('%') {
                        aflags.set(AxisFlags::PERCENT_FORMAT, true);
                    }
                }

                let mut grid_stroke = None;
                if let Some(mg) = el.find_child("majorGridlines") {
                    aflags.set(AxisFlags::MAJOR_GRIDLINES, true);
                    let (_, gs, _) =
                        parse_sp_pr_fill_stroke(mg.find_child("spPr"), theme, color_map);
                    grid_stroke = gs;
                } else if ln == "valAx" {
                    aflags.set(AxisFlags::MAJOR_GRIDLINES, true);
                }
                if el.find_child("minorGridlines").is_some() {
                    aflags.set(AxisFlags::MINOR_GRIDLINES, true);
                }

                let (_, parsed_line_stroke, explicit_no_axis_line) =
                    parse_sp_pr_fill_stroke(el.find_child("spPr"), theme, color_map);
                let line_stroke = if explicit_no_axis_line {
                    Some(StrokeStyle {
                        color: RgbColor::BLACK,
                        alpha: 0,
                        width: Emu(0),
                        dash: crate::DashPreset::Solid,
                        head_end: crate::ArrowEndKind::None,
                        tail_end: crate::ArrowEndKind::None,
                    })
                } else {
                    parsed_line_stroke
                };
                let ax_title = el
                    .find_child("title")
                    .and_then(|t| extract_rich_or_v_text(t, theme, color_map))
                    .map(|t| t.0);

                axes.push(ChartAxisModel {
                    id,
                    pos,
                    flags: aflags,
                    min,
                    max,
                    major_unit,
                    log_base,
                    title: ax_title,
                    num_fmt,
                    line_stroke,
                    grid_stroke,
                });
            }
            _ => {}
        }
    }

    if plots.is_empty() {
        return None;
    }

    // ECMA-376 §21.2.2.7: when `<c:title>` has no explicit `<c:tx>` and
    // `autoTitleDeleted` is false, single-series charts inherit the series name as title,
    // while multi-series charts render the default "Chart Title" placeholder styled by `<c:txPr>`.
    if title.is_none() && has_title_el && !flags.has(ChartFlags::AUTO_TITLE_DELETED) {
        let (tx_sz, tx_bold, tx_clr) = chart_el
            .find_child("title")
            .map(|t_el| extract_tx_pr_style(t_el, theme, color_map))
            .unwrap_or((None, None, None));
        let mut all_series = plots.iter().flat_map(|pg| pg.series.iter());
        match (all_series.next(), all_series.next()) {
            (Some(only), None) if !only.name.trim().is_empty() => {
                title = Some(ChartTitleModel {
                    text: only.name.clone(),
                    font_size_hundredths_pt: tx_sz
                        .or_else(|| {
                            default_font_size_100pt.map(|sz| (sz * 105 / 100).clamp(1200, 1800))
                        })
                        .unwrap_or(1400),
                    bold: tx_bold.unwrap_or(true),
                    color: tx_clr,
                });
            }
            (Some(_), Some(_)) => {
                title = Some(ChartTitleModel {
                    text: "Chart Title".to_string(),
                    font_size_hundredths_pt: tx_sz.or(default_font_size_100pt).unwrap_or(1400),
                    bold: tx_bold.unwrap_or(false),
                    color: tx_clr,
                });
            }
            _ => {}
        }
    }

    let _ = Emu(0);
    Some(ChartSpaceModel {
        flags,
        style_id,
        default_font_size_100pt,
        title,
        legend_pos,
        chart_bg,
        chart_border,
        plot_bg,
        plot_border,
        manual_plot_rect,
        view3d,
        plots,
        axes,
        arena,
    })
}

#[cfg(test)]
mod date_category_tests {
    use super::*;
    use pptx5_xml::parse_xml;

    #[test]
    fn ooxml_serial_dates_format_according_to_format_code() {
        assert_eq!(
            format_ooxml_serial_date("37261.0", "m/d/yy").as_deref(),
            Some("1/5/02")
        );
        assert_eq!(
            format_ooxml_serial_date("37261", "yyyy-mm-dd").as_deref(),
            Some("2002-01-05")
        );
        assert_eq!(
            format_ooxml_serial_date("37261", "d-mmm-yy").as_deref(),
            Some("5-Jan-02")
        );
        assert_eq!(format_ooxml_serial_date("37261.0", "0.00"), None);
        assert_eq!(format_ooxml_serial_date("37261.0", "General"), None);
        assert_eq!(format_ooxml_serial_date("0.25", "0%"), None);
    }

    #[test]
    fn parse_chart_date_num_cache_formats_category_labels() {
        let xml = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart">
          <c:chart><c:plotArea><c:lineChart>
            <c:ser><c:idx val="0"/><c:order val="0"/>
              <c:cat><c:numRef><c:numCache>
                <c:formatCode>m/d/yy</c:formatCode>
                <c:ptCount val="2"/>
                <c:pt idx="0"><c:v>37261.0</c:v></c:pt>
                <c:pt idx="1"><c:v>37262.0</c:v></c:pt>
              </c:numCache></c:numRef></c:cat>
              <c:val><c:numLit><c:ptCount val="2"/><c:pt idx="0"><c:v>5</c:v></c:pt><c:pt idx="1"><c:v>9</c:v></c:pt></c:numLit></c:val>
            </c:ser>
          </c:lineChart></c:plotArea></c:chart>
        </c:chartSpace>"#;
        let doc = parse_xml(xml).expect("parse chart xml");
        let model = parse_chart_space_xml(&doc.root, &ThemePalette::default(), &BTreeMap::new())
            .expect("chart model");
        assert_eq!(
            model
                .arena
                .categories_of(model.plots[0].series[0].cat_slice),
            &["1/5/02", "1/6/02"]
        );
    }
}
