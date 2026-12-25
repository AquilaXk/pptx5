use crate::{LegendPos, RgbColor};
use pptx5_xml::{XmlElement, XmlNode};

mod builders_and_session;
mod plot_classify;
pub use builders_and_session::*;
use plot_classify::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum XlChartType {
    ThreeDArea,
    ThreeDAreaStacked,
    ThreeDAreaStacked100,
    ThreeDBarClustered,
    ThreeDBarStacked,
    ThreeDBarStacked100,
    ThreeDColumn,
    ThreeDColumnClustered,
    ThreeDColumnStacked,
    ThreeDColumnStacked100,
    ThreeDLine,
    ThreeDPie,
    ThreeDPieExploded,
    Area,
    AreaStacked,
    AreaStacked100,
    BarClustered,
    BarOfPie,
    BarStacked,
    BarStacked100,
    Bubble,
    Bubble3DEffect,
    ColumnClustered,
    ColumnStacked,
    ColumnStacked100,
    ConeBarClustered,
    ConeBarStacked,
    ConeBarStacked100,
    ConeCol,
    ConeColClustered,
    ConeColStacked,
    ConeColStacked100,
    CylinderBarClustered,
    CylinderBarStacked,
    CylinderBarStacked100,
    CylinderCol,
    CylinderColClustered,
    CylinderColStacked,
    CylinderColStacked100,
    Doughnut,
    DoughnutExploded,
    Line,
    LineMarkers,
    LineMarkersStacked,
    LineMarkersStacked100,
    LineStacked,
    LineStacked100,
    Pie,
    PieExploded,
    PieOfPie,
    PyramidBarClustered,
    PyramidBarStacked,
    PyramidBarStacked100,
    PyramidCol,
    PyramidColClustered,
    PyramidColStacked,
    PyramidColStacked100,
    Radar,
    RadarFilled,
    RadarMarkers,
    StockHLC,
    StockOHLC,
    StockVHLC,
    StockVOHLC,
    Surface,
    SurfaceTopView,
    SurfaceTopViewWireframe,
    SurfaceWireframe,
    XYScatter,
    XYScatterLines,
    XYScatterLinesNoMarkers,
    XYScatterSmooth,
    XYScatterSmoothNoMarkers,
}

pub const XL_CHART_TYPE_ALL_73: [XlChartType; 73] = [
    XlChartType::ThreeDArea,
    XlChartType::ThreeDAreaStacked,
    XlChartType::ThreeDAreaStacked100,
    XlChartType::ThreeDBarClustered,
    XlChartType::ThreeDBarStacked,
    XlChartType::ThreeDBarStacked100,
    XlChartType::ThreeDColumn,
    XlChartType::ThreeDColumnClustered,
    XlChartType::ThreeDColumnStacked,
    XlChartType::ThreeDColumnStacked100,
    XlChartType::ThreeDLine,
    XlChartType::ThreeDPie,
    XlChartType::ThreeDPieExploded,
    XlChartType::Area,
    XlChartType::AreaStacked,
    XlChartType::AreaStacked100,
    XlChartType::BarClustered,
    XlChartType::BarOfPie,
    XlChartType::BarStacked,
    XlChartType::BarStacked100,
    XlChartType::Bubble,
    XlChartType::Bubble3DEffect,
    XlChartType::ColumnClustered,
    XlChartType::ColumnStacked,
    XlChartType::ColumnStacked100,
    XlChartType::ConeBarClustered,
    XlChartType::ConeBarStacked,
    XlChartType::ConeBarStacked100,
    XlChartType::ConeCol,
    XlChartType::ConeColClustered,
    XlChartType::ConeColStacked,
    XlChartType::ConeColStacked100,
    XlChartType::CylinderBarClustered,
    XlChartType::CylinderBarStacked,
    XlChartType::CylinderBarStacked100,
    XlChartType::CylinderCol,
    XlChartType::CylinderColClustered,
    XlChartType::CylinderColStacked,
    XlChartType::CylinderColStacked100,
    XlChartType::Doughnut,
    XlChartType::DoughnutExploded,
    XlChartType::Line,
    XlChartType::LineMarkers,
    XlChartType::LineMarkersStacked,
    XlChartType::LineMarkersStacked100,
    XlChartType::LineStacked,
    XlChartType::LineStacked100,
    XlChartType::Pie,
    XlChartType::PieExploded,
    XlChartType::PieOfPie,
    XlChartType::PyramidBarClustered,
    XlChartType::PyramidBarStacked,
    XlChartType::PyramidBarStacked100,
    XlChartType::PyramidCol,
    XlChartType::PyramidColClustered,
    XlChartType::PyramidColStacked,
    XlChartType::PyramidColStacked100,
    XlChartType::Radar,
    XlChartType::RadarFilled,
    XlChartType::RadarMarkers,
    XlChartType::StockHLC,
    XlChartType::StockOHLC,
    XlChartType::StockVHLC,
    XlChartType::StockVOHLC,
    XlChartType::Surface,
    XlChartType::SurfaceTopView,
    XlChartType::SurfaceTopViewWireframe,
    XlChartType::SurfaceWireframe,
    XlChartType::XYScatter,
    XlChartType::XYScatterLines,
    XlChartType::XYScatterLinesNoMarkers,
    XlChartType::XYScatterSmooth,
    XlChartType::XYScatterSmoothNoMarkers,
];

impl XlChartType {
    pub fn xl_code(self) -> i32 {
        match self {
            Self::ThreeDArea => -4098,
            Self::ThreeDAreaStacked => 78,
            Self::ThreeDAreaStacked100 => 79,
            Self::ThreeDBarClustered => 60,
            Self::ThreeDBarStacked => 61,
            Self::ThreeDBarStacked100 => 62,
            Self::ThreeDColumn => -4100,
            Self::ThreeDColumnClustered => 54,
            Self::ThreeDColumnStacked => 55,
            Self::ThreeDColumnStacked100 => 56,
            Self::ThreeDLine => -4101,
            Self::ThreeDPie => -4102,
            Self::ThreeDPieExploded => 70,
            Self::Area => 1,
            Self::AreaStacked => 76,
            Self::AreaStacked100 => 77,
            Self::BarClustered => 57,
            Self::BarOfPie => 71,
            Self::BarStacked => 58,
            Self::BarStacked100 => 59,
            Self::Bubble => 15,
            Self::Bubble3DEffect => 87,
            Self::ColumnClustered => 51,
            Self::ColumnStacked => 52,
            Self::ColumnStacked100 => 53,
            Self::ConeBarClustered => 102,
            Self::ConeBarStacked => 103,
            Self::ConeBarStacked100 => 104,
            Self::ConeCol => 105,
            Self::ConeColClustered => 99,
            Self::ConeColStacked => 100,
            Self::ConeColStacked100 => 101,
            Self::CylinderBarClustered => 95,
            Self::CylinderBarStacked => 96,
            Self::CylinderBarStacked100 => 97,
            Self::CylinderCol => 98,
            Self::CylinderColClustered => 92,
            Self::CylinderColStacked => 93,
            Self::CylinderColStacked100 => 94,
            Self::Doughnut => -4120,
            Self::DoughnutExploded => 80,
            Self::Line => 4,
            Self::LineMarkers => 65,
            Self::LineMarkersStacked => 66,
            Self::LineMarkersStacked100 => 67,
            Self::LineStacked => 63,
            Self::LineStacked100 => 64,
            Self::Pie => 5,
            Self::PieExploded => 69,
            Self::PieOfPie => 68,
            Self::PyramidBarClustered => 109,
            Self::PyramidBarStacked => 110,
            Self::PyramidBarStacked100 => 111,
            Self::PyramidCol => 112,
            Self::PyramidColClustered => 106,
            Self::PyramidColStacked => 107,
            Self::PyramidColStacked100 => 108,
            Self::Radar => -4151,
            Self::RadarFilled => 82,
            Self::RadarMarkers => 81,
            Self::StockHLC => 88,
            Self::StockOHLC => 89,
            Self::StockVHLC => 90,
            Self::StockVOHLC => 91,
            Self::Surface => 83,
            Self::SurfaceTopView => 85,
            Self::SurfaceTopViewWireframe => 86,
            Self::SurfaceWireframe => 84,
            Self::XYScatter => -4169,
            Self::XYScatterLines => 74,
            Self::XYScatterLinesNoMarkers => 75,
            Self::XYScatterSmooth => 72,
            Self::XYScatterSmoothNoMarkers => 73,
        }
    }

    pub fn from_xl_code(code: i32) -> Option<Self> {
        XL_CHART_TYPE_ALL_73
            .iter()
            .copied()
            .find(|t| t.xl_code() == code)
    }

    pub fn is_3d(self) -> bool {
        matches!(
            self,
            Self::ThreeDArea
                | Self::ThreeDAreaStacked
                | Self::ThreeDAreaStacked100
                | Self::ThreeDBarClustered
                | Self::ThreeDBarStacked
                | Self::ThreeDBarStacked100
                | Self::ThreeDColumn
                | Self::ThreeDColumnClustered
                | Self::ThreeDColumnStacked
                | Self::ThreeDColumnStacked100
                | Self::ThreeDLine
                | Self::ThreeDPie
                | Self::ThreeDPieExploded
                | Self::ConeBarClustered
                | Self::ConeBarStacked
                | Self::ConeBarStacked100
                | Self::ConeCol
                | Self::ConeColClustered
                | Self::ConeColStacked
                | Self::ConeColStacked100
                | Self::CylinderBarClustered
                | Self::CylinderBarStacked
                | Self::CylinderBarStacked100
                | Self::CylinderCol
                | Self::CylinderColClustered
                | Self::CylinderColStacked
                | Self::CylinderColStacked100
                | Self::PyramidBarClustered
                | Self::PyramidBarStacked
                | Self::PyramidBarStacked100
                | Self::PyramidCol
                | Self::PyramidColClustered
                | Self::PyramidColStacked
                | Self::PyramidColStacked100
                | Self::Surface
                | Self::SurfaceTopView
                | Self::SurfaceTopViewWireframe
                | Self::SurfaceWireframe
        )
    }

    pub fn requires_axes(self) -> bool {
        !matches!(
            self,
            Self::Pie
                | Self::PieExploded
                | Self::ThreeDPie
                | Self::ThreeDPieExploded
                | Self::PieOfPie
                | Self::BarOfPie
                | Self::Doughnut
                | Self::DoughnutExploded
        )
    }
}

#[derive(Debug, Clone)]
pub struct CategorySeriesAuthor {
    pub name: String,
    pub values: Vec<Option<f64>>,
    pub color: Option<RgbColor>,
    pub number_format: Option<String>,
    pub show_data_labels: bool,
}

impl CategorySeriesAuthor {
    pub fn new(name: impl Into<String>, values: Vec<f64>) -> Self {
        Self {
            name: name.into(),
            values: values.into_iter().map(Some).collect(),
            color: None,
            number_format: None,
            show_data_labels: false,
        }
    }

    pub fn with_nullable_values(name: impl Into<String>, values: Vec<Option<f64>>) -> Self {
        Self {
            name: name.into(),
            values,
            color: None,
            number_format: None,
            show_data_labels: false,
        }
    }

    pub fn color_rgb(mut self, color: RgbColor) -> Self {
        self.color = Some(color);
        self
    }

    pub fn num_fmt(mut self, code: impl Into<String>) -> Self {
        self.number_format = Some(code.into());
        self
    }

    pub fn data_labels(mut self, show: bool) -> Self {
        self.show_data_labels = show;
        self
    }
}

#[derive(Debug, Clone)]
pub struct CategoryChartData {
    pub categories: Vec<String>,
    pub parent_group_categories: Option<Vec<String>>,
    pub category_number_format: Option<String>,
    pub is_date_axis: bool,
    pub series: Vec<CategorySeriesAuthor>,
}

impl CategoryChartData {
    pub fn new(categories: Vec<String>) -> Self {
        Self {
            categories,
            parent_group_categories: None,
            category_number_format: None,
            is_date_axis: false,
            series: Vec::new(),
        }
    }

    pub fn with_two_level_categories(outer_groups: Vec<String>, inner_leaves: Vec<String>) -> Self {
        Self {
            categories: inner_leaves,
            parent_group_categories: Some(outer_groups),
            category_number_format: None,
            is_date_axis: false,
            series: Vec::new(),
        }
    }

    pub fn as_date_axis(mut self, num_fmt: impl Into<String>) -> Self {
        self.is_date_axis = true;
        self.category_number_format = Some(num_fmt.into());
        self
    }

    pub fn add_series(mut self, series: CategorySeriesAuthor) -> Self {
        self.series.push(series);
        self
    }
}

#[derive(Debug, Clone)]
pub struct XySeriesAuthor {
    pub name: String,
    pub points: Vec<(f64, f64)>,
    pub color: Option<RgbColor>,
}

#[derive(Debug, Clone, Default)]
pub struct XyChartData {
    pub series: Vec<XySeriesAuthor>,
}

impl XyChartData {
    pub fn new() -> Self {
        Self { series: Vec::new() }
    }

    pub fn add_series(
        mut self,
        name: impl Into<String>,
        points: Vec<(f64, f64)>,
        color: Option<RgbColor>,
    ) -> Self {
        self.series.push(XySeriesAuthor {
            name: name.into(),
            points,
            color,
        });
        self
    }
}

#[derive(Debug, Clone)]
pub struct BubbleSeriesAuthor {
    pub name: String,
    pub points: Vec<(f64, f64, f64)>,
    pub color: Option<RgbColor>,
}

#[derive(Debug, Clone, Default)]
pub struct BubbleChartData {
    pub series: Vec<BubbleSeriesAuthor>,
}

impl BubbleChartData {
    pub fn new() -> Self {
        Self { series: Vec::new() }
    }

    pub fn add_series(
        mut self,
        name: impl Into<String>,
        points: Vec<(f64, f64, f64)>,
        color: Option<RgbColor>,
    ) -> Self {
        self.series.push(BubbleSeriesAuthor {
            name: name.into(),
            points,
            color,
        });
        self
    }
}

#[derive(Debug, Clone)]
pub struct ChartAuthorLayoutOpts {
    pub title: Option<String>,
    pub legend: Option<LegendPos>,
    pub show_data_table: bool,
    pub value_num_fmt: Option<String>,
    pub rot_x_deg: i8,
    pub rot_y_deg: u16,
    pub perspective: u8,
}

impl Default for ChartAuthorLayoutOpts {
    fn default() -> Self {
        Self {
            title: None,
            legend: Some(LegendPos::Bottom),
            show_data_table: false,
            value_num_fmt: None,
            rot_x_deg: 15,
            rot_y_deg: 20,
            perspective: 30,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ComboChartAuthorSpec {
    pub primary_type: XlChartType,
    pub primary_data: CategoryChartData,
    pub secondary_type: XlChartType,
    pub secondary_series: Vec<CategorySeriesAuthor>,
    pub secondary_value_num_fmt: Option<String>,
    pub opts: ChartAuthorLayoutOpts,
}

pub(super) fn col_letters(mut col_zero_based: usize) -> String {
    let mut chars = Vec::new();
    loop {
        let rem = col_zero_based % 26;
        chars.push((b'A' + (rem as u8)) as char);
        if col_zero_based < 26 {
            break;
        }
        col_zero_based = (col_zero_based / 26) - 1;
    }
    chars.into_iter().rev().collect()
}

pub(super) fn c_val(tag: &str, val: &str) -> XmlElement {
    let mut el = XmlElement::new(tag);
    el.set_attr("val", val);
    el
}

pub(super) fn c_text(tag: &str, text: &str) -> XmlElement {
    let mut el = XmlElement::new(tag);
    el.children.push(XmlNode::Text(text.to_string()));
    el
}

pub(super) fn build_ser_tx_formula(col_idx: usize, name: &str) -> XmlElement {
    let mut tx = XmlElement::new("c:tx");
    let mut sref = XmlElement::new("c:strRef");
    let col = col_letters(col_idx);
    sref.children.push(XmlNode::Element(c_text(
        "c:f",
        &format!("Sheet1!${}$1", col),
    )));
    let mut cache = XmlElement::new("c:strCache");
    cache
        .children
        .push(XmlNode::Element(c_val("c:ptCount", "1")));
    let mut pt = XmlElement::new("c:pt");
    pt.set_attr("idx", "0");
    pt.children.push(XmlNode::Element(c_text("c:v", name)));
    cache.children.push(XmlNode::Element(pt));
    sref.children.push(XmlNode::Element(cache));
    tx.children.push(XmlNode::Element(sref));
    tx
}

pub(super) fn build_cat_element(data: &CategoryChartData) -> XmlElement {
    let mut cat = XmlElement::new("c:cat");
    let n = data.categories.len();
    if let Some(ref parents) = data.parent_group_categories {
        let mut mref = XmlElement::new("c:multiLvlStrRef");
        let end_row = (n + 1).max(2);
        mref.children.push(XmlNode::Element(c_text(
            "c:f",
            &format!("Sheet1!$A$2:$B${}", end_row),
        )));
        let mut mcache = XmlElement::new("c:multiLvlStrCache");
        mcache
            .children
            .push(XmlNode::Element(c_val("c:ptCount", &n.to_string())));

        let mut lvl_leaf = XmlElement::new("c:lvl");
        for (i, lbl) in data.categories.iter().enumerate() {
            let mut pt = XmlElement::new("c:pt");
            pt.set_attr("idx", i.to_string());
            pt.children.push(XmlNode::Element(c_text("c:v", lbl)));
            lvl_leaf.children.push(XmlNode::Element(pt));
        }
        mcache.children.push(XmlNode::Element(lvl_leaf));

        let mut lvl_outer = XmlElement::new("c:lvl");
        for (i, grp) in parents.iter().enumerate() {
            let mut pt = XmlElement::new("c:pt");
            pt.set_attr("idx", i.to_string());
            pt.children.push(XmlNode::Element(c_text("c:v", grp)));
            lvl_outer.children.push(XmlNode::Element(pt));
        }
        mcache.children.push(XmlNode::Element(lvl_outer));
        mref.children.push(XmlNode::Element(mcache));
        cat.children.push(XmlNode::Element(mref));
        return cat;
    }

    let end_row = (n + 1).max(2);
    if data.is_date_axis && data.categories.iter().all(|s| s.parse::<f64>().is_ok()) {
        let mut nref = XmlElement::new("c:numRef");
        nref.children.push(XmlNode::Element(c_text(
            "c:f",
            &format!("Sheet1!$A$2:$A${}", end_row),
        )));
        let mut ncache = XmlElement::new("c:numCache");
        ncache.children.push(XmlNode::Element(c_text(
            "c:formatCode",
            data.category_number_format
                .as_deref()
                .unwrap_or("yyyy-mm-dd"),
        )));
        ncache
            .children
            .push(XmlNode::Element(c_val("c:ptCount", &n.to_string())));
        for (i, raw) in data.categories.iter().enumerate() {
            let mut pt = XmlElement::new("c:pt");
            pt.set_attr("idx", i.to_string());
            pt.children.push(XmlNode::Element(c_text("c:v", raw)));
            ncache.children.push(XmlNode::Element(pt));
        }
        nref.children.push(XmlNode::Element(ncache));
        cat.children.push(XmlNode::Element(nref));
    } else {
        let mut sref = XmlElement::new("c:strRef");
        sref.children.push(XmlNode::Element(c_text(
            "c:f",
            &format!("Sheet1!$A$2:$A${}", end_row),
        )));
        let mut scache = XmlElement::new("c:strCache");
        scache
            .children
            .push(XmlNode::Element(c_val("c:ptCount", &n.to_string())));
        for (i, lbl) in data.categories.iter().enumerate() {
            let mut pt = XmlElement::new("c:pt");
            pt.set_attr("idx", i.to_string());
            pt.children.push(XmlNode::Element(c_text("c:v", lbl)));
            scache.children.push(XmlNode::Element(pt));
        }
        sref.children.push(XmlNode::Element(scache));
        cat.children.push(XmlNode::Element(sref));
    }
    cat
}

pub(super) fn build_val_element(
    tag_name: &str,
    col_idx: usize,
    values: &[Option<f64>],
    fmt_code: Option<&str>,
) -> XmlElement {
    let mut val = XmlElement::new(tag_name);
    let mut nref = XmlElement::new("c:numRef");
    let col = col_letters(col_idx);
    let end_row = (values.len() + 1).max(2);
    nref.children.push(XmlNode::Element(c_text(
        "c:f",
        &format!("Sheet1!${}$2:${}${}", col, col, end_row),
    )));
    let mut cache = XmlElement::new("c:numCache");
    cache.children.push(XmlNode::Element(c_text(
        "c:formatCode",
        fmt_code.unwrap_or("General"),
    )));
    cache.children.push(XmlNode::Element(c_val(
        "c:ptCount",
        &values.len().to_string(),
    )));
    for (i, maybe_v) in values.iter().enumerate() {
        if let Some(v) = maybe_v {
            if v.is_finite() {
                let mut pt = XmlElement::new("c:pt");
                pt.set_attr("idx", i.to_string());
                pt.children
                    .push(XmlNode::Element(c_text("c:v", &format!("{}", v))));
                cache.children.push(XmlNode::Element(pt));
            }
        }
    }
    nref.children.push(XmlNode::Element(cache));
    val.children.push(XmlNode::Element(nref));
    val
}

pub(super) fn append_series_color_sppr(
    ser: &mut XmlElement,
    color: Option<RgbColor>,
    is_line: bool,
) {
    let c = match color {
        Some(rgb) => rgb,
        None => return,
    };
    let hex = format!("{:02X}{:02X}{:02X}", c.r, c.g, c.b);
    let mut sp_pr = XmlElement::new("c:spPr");
    if is_line {
        let mut ln = XmlElement::new("a:ln");
        ln.set_attr("w", "25400");
        let mut sf = XmlElement::new("a:solidFill");
        let mut srgb = XmlElement::new("a:srgbClr");
        srgb.set_attr("val", hex);
        sf.children.push(XmlNode::Element(srgb));
        ln.children.push(XmlNode::Element(sf));
        sp_pr.children.push(XmlNode::Element(ln));
    } else {
        let mut sf = XmlElement::new("a:solidFill");
        let mut srgb = XmlElement::new("a:srgbClr");
        srgb.set_attr("val", hex);
        sf.children.push(XmlNode::Element(srgb));
        sp_pr.children.push(XmlNode::Element(sf));
    }
    ser.children.push(XmlNode::Element(sp_pr));
}

pub(super) fn build_category_plot_xml(
    chart_type: XlChartType,
    data: &CategoryChartData,
    series_slice: &[CategorySeriesAuthor],
    offsets: (usize, usize),
    axis_ids: (&str, &str, Option<&str>),
) -> XmlElement {
    let (ser_idx_offset, col_offset) = offsets;
    let (cat_ax_id, val_ax_id, ser_ax_id) = axis_ids;
    let (
        plot_tag,
        bar_dir,
        grouping,
        shape_code,
        radar_style,
        of_pie_type,
        explosion,
        markers,
        smooth,
        wire,
    ) = classify_category_plot_attrs(chart_type);

    let mut plot = XmlElement::new(plot_tag);
    if let Some(of_t) = of_pie_type {
        plot.children
            .push(XmlNode::Element(c_val("c:ofPieType", of_t)));
    }
    if let Some(dir) = bar_dir {
        plot.children.push(XmlNode::Element(c_val("c:barDir", dir)));
    }
    if let Some(grp) = grouping {
        plot.children
            .push(XmlNode::Element(c_val("c:grouping", grp)));
    }
    if let Some(rs) = radar_style {
        plot.children
            .push(XmlNode::Element(c_val("c:radarStyle", rs)));
    }
    if wire {
        plot.children
            .push(XmlNode::Element(c_val("c:wireframe", "1")));
    }
    if matches!(
        plot_tag,
        "c:pieChart" | "c:pie3DChart" | "c:doughnutChart" | "c:ofPieChart"
    ) {
        plot.children
            .push(XmlNode::Element(c_val("c:varyColors", "1")));
    } else {
        plot.children
            .push(XmlNode::Element(c_val("c:varyColors", "0")));
    }

    let is_line_like = matches!(
        plot_tag,
        "c:lineChart" | "c:line3DChart" | "c:radarChart" | "c:stockChart"
    );

    for (local_i, s) in series_slice.iter().enumerate() {
        let global_si = ser_idx_offset + local_i;
        let excel_col = col_offset + local_i;
        let mut ser = XmlElement::new("c:ser");
        ser.children
            .push(XmlNode::Element(c_val("c:idx", &global_si.to_string())));
        ser.children
            .push(XmlNode::Element(c_val("c:order", &global_si.to_string())));
        ser.children
            .push(XmlNode::Element(build_ser_tx_formula(excel_col, &s.name)));
        append_series_color_sppr(&mut ser, s.color, is_line_like);

        if plot_tag == "c:lineChart" || plot_tag == "c:radarChart" {
            let mut mk = XmlElement::new("c:marker");
            mk.children.push(XmlNode::Element(c_val(
                "c:symbol",
                if markers { "circle" } else { "none" },
            )));
            ser.children.push(XmlNode::Element(mk));
        }
        if let Some(exp) = explosion {
            ser.children
                .push(XmlNode::Element(c_val("c:explosion", exp)));
        }
        if s.show_data_labels {
            let mut dl = XmlElement::new("c:dLbls");
            dl.children
                .push(XmlNode::Element(c_val("c:showLegendKey", "0")));
            dl.children.push(XmlNode::Element(c_val("c:showVal", "1")));
            dl.children
                .push(XmlNode::Element(c_val("c:showCatName", "0")));
            dl.children
                .push(XmlNode::Element(c_val("c:showSerName", "0")));
            dl.children
                .push(XmlNode::Element(c_val("c:showPercent", "0")));
            ser.children.push(XmlNode::Element(dl));
        }

        ser.children.push(XmlNode::Element(build_cat_element(data)));
        ser.children.push(XmlNode::Element(build_val_element(
            "c:val",
            excel_col,
            &s.values,
            s.number_format.as_deref(),
        )));
        if plot_tag == "c:lineChart" && smooth {
            ser.children.push(XmlNode::Element(c_val("c:smooth", "1")));
        }
        if let Some(sh) = shape_code {
            ser.children.push(XmlNode::Element(c_val("c:shape", sh)));
        }
        plot.children.push(XmlNode::Element(ser));
    }

    if (grouping == Some("stacked") || grouping == Some("percentStacked"))
        && plot_tag == "c:barChart"
    {
        plot.children
            .push(XmlNode::Element(c_val("c:overlap", "100")));
    }
    if plot_tag == "c:doughnutChart" {
        plot.children
            .push(XmlNode::Element(c_val("c:holeSize", "50")));
    }
    if plot_tag == "c:ofPieChart" {
        plot.children
            .push(XmlNode::Element(c_val("c:gapWidth", "100")));
        plot.children
            .push(XmlNode::Element(c_val("c:secondPieSize", "75")));
        plot.children
            .push(XmlNode::Element(XmlElement::new("c:serLines")));
    }

    if chart_type.requires_axes() {
        plot.children
            .push(XmlNode::Element(c_val("c:axId", cat_ax_id)));
        plot.children
            .push(XmlNode::Element(c_val("c:axId", val_ax_id)));
        if let Some(sax) = ser_ax_id {
            if matches!(
                plot_tag,
                "c:area3DChart" | "c:line3DChart" | "c:surface3DChart" | "c:surfaceChart"
            ) || chart_type == XlChartType::ThreeDColumn
                || chart_type == XlChartType::ConeCol
                || chart_type == XlChartType::CylinderCol
                || chart_type == XlChartType::PyramidCol
            {
                plot.children.push(XmlNode::Element(c_val("c:axId", sax)));
            }
        }
    }
    plot
}
