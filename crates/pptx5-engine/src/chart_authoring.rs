use crate::{
    append_slide_relationship, build_embedded_chart_xlsx, find_shape_recursive_ref, read_rels_map,
    Emu, EngineError, LegendPos, PartTransaction, PresentationSession, RgbColor, UndoEntry,
};
use pptx5_opc::{normalize_opc_path, rels_path_for, OpcError, OpcPackage};
use pptx5_xml::{
    canonicalize_ooxml_element, parse_xml, serialize_xml, XmlDocument, XmlElement, XmlNode,
};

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

fn col_letters(mut col_zero_based: usize) -> String {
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

fn c_val(tag: &str, val: &str) -> XmlElement {
    let mut el = XmlElement::new(tag);
    el.set_attr("val", val);
    el
}

fn c_text(tag: &str, text: &str) -> XmlElement {
    let mut el = XmlElement::new(tag);
    el.children.push(XmlNode::Text(text.to_string()));
    el
}

fn build_ser_tx_formula(col_idx: usize, name: &str) -> XmlElement {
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

fn build_cat_element(data: &CategoryChartData) -> XmlElement {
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

fn build_val_element(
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

fn append_series_color_sppr(ser: &mut XmlElement, color: Option<RgbColor>, is_line: bool) {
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

fn build_category_plot_xml(
    chart_type: XlChartType,
    data: &CategoryChartData,
    series_slice: &[CategorySeriesAuthor],
    ser_idx_offset: usize,
    col_offset: usize,
    cat_ax_id: &str,
    val_ax_id: &str,
    ser_ax_id: Option<&str>,
) -> XmlElement {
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

#[allow(clippy::type_complexity)]
fn classify_category_plot_attrs(
    t: XlChartType,
) -> (
    &'static str,
    Option<&'static str>,
    Option<&'static str>,
    Option<&'static str>,
    Option<&'static str>,
    Option<&'static str>,
    Option<&'static str>,
    bool,
    bool,
    bool,
) {
    match t {
        XlChartType::ThreeDArea => (
            "c:area3DChart",
            None,
            Some("standard"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ThreeDAreaStacked => (
            "c:area3DChart",
            None,
            Some("stacked"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ThreeDAreaStacked100 => (
            "c:area3DChart",
            None,
            Some("percentStacked"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ThreeDBarClustered => (
            "c:bar3DChart",
            Some("bar"),
            Some("clustered"),
            Some("box"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ThreeDBarStacked => (
            "c:bar3DChart",
            Some("bar"),
            Some("stacked"),
            Some("box"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ThreeDBarStacked100 => (
            "c:bar3DChart",
            Some("bar"),
            Some("percentStacked"),
            Some("box"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ThreeDColumn => (
            "c:bar3DChart",
            Some("col"),
            Some("standard"),
            Some("box"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ThreeDColumnClustered => (
            "c:bar3DChart",
            Some("col"),
            Some("clustered"),
            Some("box"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ThreeDColumnStacked => (
            "c:bar3DChart",
            Some("col"),
            Some("stacked"),
            Some("box"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ThreeDColumnStacked100 => (
            "c:bar3DChart",
            Some("col"),
            Some("percentStacked"),
            Some("box"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ThreeDLine => (
            "c:line3DChart",
            None,
            Some("standard"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ThreeDPie => (
            "c:pie3DChart",
            None,
            None,
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ThreeDPieExploded => (
            "c:pie3DChart",
            None,
            None,
            None,
            None,
            None,
            Some("25"),
            false,
            false,
            false,
        ),
        XlChartType::Area => (
            "c:areaChart",
            None,
            Some("standard"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::AreaStacked => (
            "c:areaChart",
            None,
            Some("stacked"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::AreaStacked100 => (
            "c:areaChart",
            None,
            Some("percentStacked"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::BarClustered => (
            "c:barChart",
            Some("bar"),
            Some("clustered"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::BarStacked => (
            "c:barChart",
            Some("bar"),
            Some("stacked"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::BarStacked100 => (
            "c:barChart",
            Some("bar"),
            Some("percentStacked"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::BarOfPie => (
            "c:ofPieChart",
            None,
            None,
            None,
            None,
            Some("bar"),
            None,
            false,
            false,
            false,
        ),
        XlChartType::PieOfPie => (
            "c:ofPieChart",
            None,
            None,
            None,
            None,
            Some("pie"),
            None,
            false,
            false,
            false,
        ),
        XlChartType::ColumnClustered => (
            "c:barChart",
            Some("col"),
            Some("clustered"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ColumnStacked => (
            "c:barChart",
            Some("col"),
            Some("stacked"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ColumnStacked100 => (
            "c:barChart",
            Some("col"),
            Some("percentStacked"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ConeBarClustered => (
            "c:bar3DChart",
            Some("bar"),
            Some("clustered"),
            Some("cone"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ConeBarStacked => (
            "c:bar3DChart",
            Some("bar"),
            Some("stacked"),
            Some("cone"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ConeBarStacked100 => (
            "c:bar3DChart",
            Some("bar"),
            Some("percentStacked"),
            Some("cone"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ConeCol => (
            "c:bar3DChart",
            Some("col"),
            Some("standard"),
            Some("cone"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ConeColClustered => (
            "c:bar3DChart",
            Some("col"),
            Some("clustered"),
            Some("cone"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ConeColStacked => (
            "c:bar3DChart",
            Some("col"),
            Some("stacked"),
            Some("cone"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::ConeColStacked100 => (
            "c:bar3DChart",
            Some("col"),
            Some("percentStacked"),
            Some("cone"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::CylinderBarClustered => (
            "c:bar3DChart",
            Some("bar"),
            Some("clustered"),
            Some("cylinder"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::CylinderBarStacked => (
            "c:bar3DChart",
            Some("bar"),
            Some("stacked"),
            Some("cylinder"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::CylinderBarStacked100 => (
            "c:bar3DChart",
            Some("bar"),
            Some("percentStacked"),
            Some("cylinder"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::CylinderCol => (
            "c:bar3DChart",
            Some("col"),
            Some("standard"),
            Some("cylinder"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::CylinderColClustered => (
            "c:bar3DChart",
            Some("col"),
            Some("clustered"),
            Some("cylinder"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::CylinderColStacked => (
            "c:bar3DChart",
            Some("col"),
            Some("stacked"),
            Some("cylinder"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::CylinderColStacked100 => (
            "c:bar3DChart",
            Some("col"),
            Some("percentStacked"),
            Some("cylinder"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::Doughnut => (
            "c:doughnutChart",
            None,
            None,
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::DoughnutExploded => (
            "c:doughnutChart",
            None,
            None,
            None,
            None,
            None,
            Some("25"),
            false,
            false,
            false,
        ),
        XlChartType::Line => (
            "c:lineChart",
            None,
            Some("standard"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::LineMarkers => (
            "c:lineChart",
            None,
            Some("standard"),
            None,
            None,
            None,
            None,
            true,
            false,
            false,
        ),
        XlChartType::LineMarkersStacked => (
            "c:lineChart",
            None,
            Some("stacked"),
            None,
            None,
            None,
            None,
            true,
            false,
            false,
        ),
        XlChartType::LineMarkersStacked100 => (
            "c:lineChart",
            None,
            Some("percentStacked"),
            None,
            None,
            None,
            None,
            true,
            false,
            false,
        ),
        XlChartType::LineStacked => (
            "c:lineChart",
            None,
            Some("stacked"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::LineStacked100 => (
            "c:lineChart",
            None,
            Some("percentStacked"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::Pie => (
            "c:pieChart",
            None,
            None,
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::PieExploded => (
            "c:pieChart",
            None,
            None,
            None,
            None,
            None,
            Some("25"),
            false,
            false,
            false,
        ),
        XlChartType::PyramidBarClustered => (
            "c:bar3DChart",
            Some("bar"),
            Some("clustered"),
            Some("pyramid"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::PyramidBarStacked => (
            "c:bar3DChart",
            Some("bar"),
            Some("stacked"),
            Some("pyramid"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::PyramidBarStacked100 => (
            "c:bar3DChart",
            Some("bar"),
            Some("percentStacked"),
            Some("pyramid"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::PyramidCol => (
            "c:bar3DChart",
            Some("col"),
            Some("standard"),
            Some("pyramid"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::PyramidColClustered => (
            "c:bar3DChart",
            Some("col"),
            Some("clustered"),
            Some("pyramid"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::PyramidColStacked => (
            "c:bar3DChart",
            Some("col"),
            Some("stacked"),
            Some("pyramid"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::PyramidColStacked100 => (
            "c:bar3DChart",
            Some("col"),
            Some("percentStacked"),
            Some("pyramid"),
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::Radar => (
            "c:radarChart",
            None,
            None,
            None,
            Some("standard"),
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::RadarFilled => (
            "c:radarChart",
            None,
            None,
            None,
            Some("filled"),
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::RadarMarkers => (
            "c:radarChart",
            None,
            None,
            None,
            Some("marker"),
            None,
            None,
            true,
            false,
            false,
        ),
        XlChartType::StockHLC
        | XlChartType::StockOHLC
        | XlChartType::StockVHLC
        | XlChartType::StockVOHLC => (
            "c:stockChart",
            None,
            None,
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::Surface => (
            "c:surface3DChart",
            None,
            None,
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::SurfaceWireframe => (
            "c:surface3DChart",
            None,
            None,
            None,
            None,
            None,
            None,
            false,
            false,
            true,
        ),
        XlChartType::SurfaceTopView => (
            "c:surfaceChart",
            None,
            None,
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
        XlChartType::SurfaceTopViewWireframe => (
            "c:surfaceChart",
            None,
            None,
            None,
            None,
            None,
            None,
            false,
            false,
            true,
        ),
        _ => (
            "c:barChart",
            Some("col"),
            Some("clustered"),
            None,
            None,
            None,
            None,
            false,
            false,
            false,
        ),
    }
}

fn build_cat_or_date_axis_xml(
    ax_id: &str,
    cross_ax_id: &str,
    is_date: bool,
    fmt_code: Option<&str>,
    pos: &str,
) -> XmlElement {
    let mut ax = XmlElement::new(if is_date { "c:dateAx" } else { "c:catAx" });
    ax.children.push(XmlNode::Element(c_val("c:axId", ax_id)));
    let mut scaling = XmlElement::new("c:scaling");
    scaling
        .children
        .push(XmlNode::Element(c_val("c:orientation", "minMax")));
    ax.children.push(XmlNode::Element(scaling));
    ax.children.push(XmlNode::Element(c_val("c:delete", "0")));
    ax.children.push(XmlNode::Element(c_val("c:axPos", pos)));
    if let Some(code) = fmt_code {
        let mut nf = XmlElement::new("c:numFmt");
        nf.set_attr("formatCode", code);
        nf.set_attr("sourceLinked", "0");
        ax.children.push(XmlNode::Element(nf));
    }
    ax.children
        .push(XmlNode::Element(c_val("c:majorTickMark", "out")));
    ax.children
        .push(XmlNode::Element(c_val("c:minorTickMark", "none")));
    ax.children
        .push(XmlNode::Element(c_val("c:tickLblPos", "nextTo")));
    ax.children
        .push(XmlNode::Element(c_val("c:crossAx", cross_ax_id)));
    ax.children
        .push(XmlNode::Element(c_val("c:crosses", "autoZero")));
    ax.children.push(XmlNode::Element(c_val("c:auto", "1")));
    ax
}

fn build_val_axis_xml(
    ax_id: &str,
    cross_ax_id: &str,
    pos: &str,
    crosses: &str,
    fmt_code: Option<&str>,
    with_gridlines: bool,
) -> XmlElement {
    let mut ax = XmlElement::new("c:valAx");
    ax.children.push(XmlNode::Element(c_val("c:axId", ax_id)));
    let mut scaling = XmlElement::new("c:scaling");
    scaling
        .children
        .push(XmlNode::Element(c_val("c:orientation", "minMax")));
    ax.children.push(XmlNode::Element(scaling));
    ax.children.push(XmlNode::Element(c_val("c:delete", "0")));
    ax.children.push(XmlNode::Element(c_val("c:axPos", pos)));
    if with_gridlines {
        ax.children
            .push(XmlNode::Element(XmlElement::new("c:majorGridlines")));
    }
    let mut nf = XmlElement::new("c:numFmt");
    nf.set_attr("formatCode", fmt_code.unwrap_or("General"));
    nf.set_attr("sourceLinked", if fmt_code.is_some() { "0" } else { "1" });
    ax.children.push(XmlNode::Element(nf));
    ax.children
        .push(XmlNode::Element(c_val("c:majorTickMark", "out")));
    ax.children
        .push(XmlNode::Element(c_val("c:minorTickMark", "none")));
    ax.children
        .push(XmlNode::Element(c_val("c:tickLblPos", "nextTo")));
    ax.children
        .push(XmlNode::Element(c_val("c:crossAx", cross_ax_id)));
    ax.children
        .push(XmlNode::Element(c_val("c:crosses", crosses)));
    ax.children
        .push(XmlNode::Element(c_val("c:crossBetween", "between")));
    ax
}

fn build_ser_axis_xml(ax_id: &str, cross_ax_id: &str) -> XmlElement {
    let mut ax = XmlElement::new("c:serAx");
    ax.children.push(XmlNode::Element(c_val("c:axId", ax_id)));
    let mut scaling = XmlElement::new("c:scaling");
    scaling
        .children
        .push(XmlNode::Element(c_val("c:orientation", "minMax")));
    ax.children.push(XmlNode::Element(scaling));
    ax.children.push(XmlNode::Element(c_val("c:delete", "0")));
    ax.children.push(XmlNode::Element(c_val("c:axPos", "b")));
    ax.children
        .push(XmlNode::Element(c_val("c:tickLblPos", "nextTo")));
    ax.children
        .push(XmlNode::Element(c_val("c:crossAx", cross_ax_id)));
    ax.children
        .push(XmlNode::Element(c_val("c:crosses", "autoZero")));
    ax
}

fn wrap_chart_space_root(
    plot_area: XmlElement,
    is_3d: bool,
    opts: &ChartAuthorLayoutOpts,
) -> XmlDocument {
    let mut root = XmlElement::new("c:chartSpace");
    root.set_attr(
        "xmlns:c",
        "http://schemas.openxmlformats.org/drawingml/2006/chart",
    );
    root.set_attr(
        "xmlns:a",
        "http://schemas.openxmlformats.org/drawingml/2006/main",
    );
    root.set_attr(
        "xmlns:r",
        "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
    );
    root.children
        .push(XmlNode::Element(c_val("c:date1904", "0")));
    root.children
        .push(XmlNode::Element(c_val("c:roundedCorners", "0")));

    let mut chart = XmlElement::new("c:chart");
    if let Some(ref title_str) = opts.title {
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
        rpr.set_attr("lang", "en-US");
        rpr.set_attr("sz", "1400");
        rpr.set_attr("b", "1");
        r.children.push(XmlNode::Element(rpr));
        r.children.push(XmlNode::Element(c_text("a:t", title_str)));
        p.children.push(XmlNode::Element(r));
        rich.children.push(XmlNode::Element(p));
        tx.children.push(XmlNode::Element(rich));
        title.children.push(XmlNode::Element(tx));
        title
            .children
            .push(XmlNode::Element(c_val("c:overlay", "0")));
        chart.children.push(XmlNode::Element(title));
        chart
            .children
            .push(XmlNode::Element(c_val("c:autoTitleDeleted", "0")));
    } else {
        chart
            .children
            .push(XmlNode::Element(c_val("c:autoTitleDeleted", "1")));
    }

    if is_3d {
        let mut v3d = XmlElement::new("c:view3D");
        v3d.children.push(XmlNode::Element(c_val(
            "c:rotX",
            &opts.rot_x_deg.to_string(),
        )));
        v3d.children.push(XmlNode::Element(c_val(
            "c:rotY",
            &opts.rot_y_deg.to_string(),
        )));
        v3d.children.push(XmlNode::Element(c_val("c:rAngAx", "1")));
        v3d.children.push(XmlNode::Element(c_val(
            "c:perspective",
            &opts.perspective.to_string(),
        )));
        chart.children.push(XmlNode::Element(v3d));
    }

    chart.children.push(XmlNode::Element(plot_area));

    if let Some(lpos) = opts.legend {
        let mut leg = XmlElement::new("c:legend");
        let code = match lpos {
            LegendPos::Right => "r",
            LegendPos::Top => "t",
            LegendPos::Bottom => "b",
            LegendPos::Left => "l",
            LegendPos::TopRight => "tr",
        };
        leg.children
            .push(XmlNode::Element(c_val("c:legendPos", code)));
        leg.children.push(XmlNode::Element(c_val("c:overlay", "0")));
        chart.children.push(XmlNode::Element(leg));
    }
    chart
        .children
        .push(XmlNode::Element(c_val("c:plotVisOnly", "1")));
    chart
        .children
        .push(XmlNode::Element(c_val("c:dispBlanksAs", "gap")));
    root.children.push(XmlNode::Element(chart));

    XmlDocument {
        declaration: Some(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>".to_string(),
        ),
        root,
    }
}

pub fn build_category_chart_document_73(
    chart_type: XlChartType,
    data: &CategoryChartData,
    opts: &ChartAuthorLayoutOpts,
) -> XmlDocument {
    let mut plot_area = XmlElement::new("c:plotArea");
    plot_area
        .children
        .push(XmlNode::Element(XmlElement::new("c:layout")));

    let col_offset = if data.parent_group_categories.is_some() {
        2
    } else {
        1
    };

    if chart_type == XlChartType::StockVHLC || chart_type == XlChartType::StockVOHLC {
        let vol_slice = &data.series[0..data.series.len().min(1)];
        let bar_plot = build_category_plot_xml(
            XlChartType::ColumnClustered,
            data,
            vol_slice,
            0,
            col_offset,
            "101",
            "102",
            None,
        );
        plot_area.children.push(XmlNode::Element(bar_plot));

        let price_slice = if data.series.len() > 1 {
            &data.series[1..]
        } else {
            &[]
        };
        let stock_plot = build_category_plot_xml(
            XlChartType::StockOHLC,
            data,
            price_slice,
            1,
            col_offset + 1,
            "101",
            "104",
            None,
        );
        plot_area.children.push(XmlNode::Element(stock_plot));
        if opts.show_data_table {
            plot_area
                .children
                .push(XmlNode::Element(build_dtable_xml()));
        }
        plot_area
            .children
            .push(XmlNode::Element(build_cat_or_date_axis_xml(
                "101",
                "102",
                data.is_date_axis,
                data.category_number_format.as_deref(),
                "b",
            )));
        plot_area.children.push(XmlNode::Element(build_val_axis_xml(
            "102",
            "101",
            "l",
            "autoZero",
            opts.value_num_fmt.as_deref(),
            true,
        )));
        plot_area.children.push(XmlNode::Element(build_val_axis_xml(
            "104",
            "101",
            "r",
            "max",
            opts.value_num_fmt.as_deref(),
            false,
        )));
        return wrap_chart_space_root(plot_area, false, opts);
    }

    let needs_ser_ax = matches!(
        chart_type,
        XlChartType::ThreeDArea
            | XlChartType::ThreeDAreaStacked
            | XlChartType::ThreeDAreaStacked100
            | XlChartType::ThreeDLine
            | XlChartType::ThreeDColumn
            | XlChartType::ConeCol
            | XlChartType::CylinderCol
            | XlChartType::PyramidCol
            | XlChartType::Surface
            | XlChartType::SurfaceWireframe
            | XlChartType::SurfaceTopView
            | XlChartType::SurfaceTopViewWireframe
    );
    let plot_el = build_category_plot_xml(
        chart_type,
        data,
        &data.series,
        0,
        col_offset,
        "101",
        "102",
        if needs_ser_ax { Some("103") } else { None },
    );
    plot_area.children.push(XmlNode::Element(plot_el));
    if opts.show_data_table {
        plot_area
            .children
            .push(XmlNode::Element(build_dtable_xml()));
    }
    if chart_type.requires_axes() {
        let is_horiz_bar = matches!(
            chart_type,
            XlChartType::BarClustered
                | XlChartType::BarStacked
                | XlChartType::BarStacked100
                | XlChartType::ThreeDBarClustered
                | XlChartType::ThreeDBarStacked
                | XlChartType::ThreeDBarStacked100
                | XlChartType::ConeBarClustered
                | XlChartType::ConeBarStacked
                | XlChartType::ConeBarStacked100
                | XlChartType::CylinderBarClustered
                | XlChartType::CylinderBarStacked
                | XlChartType::CylinderBarStacked100
                | XlChartType::PyramidBarClustered
                | XlChartType::PyramidBarStacked
                | XlChartType::PyramidBarStacked100
        );
        let (cat_pos, val_pos) = if is_horiz_bar { ("l", "b") } else { ("b", "l") };
        plot_area
            .children
            .push(XmlNode::Element(build_cat_or_date_axis_xml(
                "101",
                "102",
                data.is_date_axis,
                data.category_number_format.as_deref(),
                cat_pos,
            )));
        plot_area.children.push(XmlNode::Element(build_val_axis_xml(
            "102",
            "101",
            val_pos,
            "autoZero",
            opts.value_num_fmt.as_deref(),
            true,
        )));
        if needs_ser_ax {
            plot_area
                .children
                .push(XmlNode::Element(build_ser_axis_xml("103", "102")));
        }
    }
    wrap_chart_space_root(plot_area, chart_type.is_3d(), opts)
}

pub fn build_xy_chart_document_73(
    chart_type: XlChartType,
    data: &XyChartData,
    opts: &ChartAuthorLayoutOpts,
) -> XmlDocument {
    let mut plot_area = XmlElement::new("c:plotArea");
    plot_area
        .children
        .push(XmlNode::Element(XmlElement::new("c:layout")));

    let mut scat = XmlElement::new("c:scatterChart");
    let (style_code, show_markers, smooth, no_line) = match chart_type {
        XlChartType::XYScatter => (" lineMarker".trim(), true, false, true),
        XlChartType::XYScatterLines => ("lineMarker", true, false, false),
        XlChartType::XYScatterLinesNoMarkers => ("line", false, false, false),
        XlChartType::XYScatterSmooth => ("smoothMarker", true, true, false),
        XlChartType::XYScatterSmoothNoMarkers => ("smooth", false, true, false),
        _ => ("lineMarker", true, false, false),
    };
    scat.children
        .push(XmlNode::Element(c_val("c:scatterStyle", style_code)));
    scat.children
        .push(XmlNode::Element(c_val("c:varyColors", "0")));

    for (si, s) in data.series.iter().enumerate() {
        let mut ser = XmlElement::new("c:ser");
        ser.children
            .push(XmlNode::Element(c_val("c:idx", &si.to_string())));
        ser.children
            .push(XmlNode::Element(c_val("c:order", &si.to_string())));
        ser.children
            .push(XmlNode::Element(build_ser_tx_formula(si * 2 + 1, &s.name)));
        if no_line {
            let mut sp_pr = XmlElement::new("c:spPr");
            let mut ln = XmlElement::new("a:ln");
            ln.children
                .push(XmlNode::Element(XmlElement::new("a:noFill")));
            sp_pr.children.push(XmlNode::Element(ln));
            ser.children.push(XmlNode::Element(sp_pr));
        } else {
            append_series_color_sppr(&mut ser, s.color, true);
        }
        let mut mk = XmlElement::new("c:marker");
        mk.children.push(XmlNode::Element(c_val(
            "c:symbol",
            if show_markers { "circle" } else { "none" },
        )));
        ser.children.push(XmlNode::Element(mk));

        let xs: Vec<Option<f64>> = s.points.iter().map(|p| Some(p.0)).collect();
        let ys: Vec<Option<f64>> = s.points.iter().map(|p| Some(p.1)).collect();
        ser.children.push(XmlNode::Element(build_val_element(
            "c:xVal",
            si * 2,
            &xs,
            None,
        )));
        ser.children.push(XmlNode::Element(build_val_element(
            "c:yVal",
            si * 2 + 1,
            &ys,
            opts.value_num_fmt.as_deref(),
        )));
        ser.children.push(XmlNode::Element(c_val(
            "c:smooth",
            if smooth { "1" } else { "0" },
        )));
        scat.children.push(XmlNode::Element(ser));
    }
    scat.children.push(XmlNode::Element(c_val("c:axId", "101")));
    scat.children.push(XmlNode::Element(c_val("c:axId", "102")));
    plot_area.children.push(XmlNode::Element(scat));
    plot_area.children.push(XmlNode::Element(build_val_axis_xml(
        "101", "102", "b", "autoZero", None, false,
    )));
    plot_area.children.push(XmlNode::Element(build_val_axis_xml(
        "102",
        "101",
        "l",
        "autoZero",
        opts.value_num_fmt.as_deref(),
        true,
    )));
    wrap_chart_space_root(plot_area, false, opts)
}

pub fn build_bubble_chart_document_73(
    chart_type: XlChartType,
    data: &BubbleChartData,
    opts: &ChartAuthorLayoutOpts,
) -> XmlDocument {
    let mut plot_area = XmlElement::new("c:plotArea");
    plot_area
        .children
        .push(XmlNode::Element(XmlElement::new("c:layout")));
    let mut bub = XmlElement::new("c:bubbleChart");
    bub.children
        .push(XmlNode::Element(c_val("c:varyColors", "0")));
    let is_3d_bub = chart_type == XlChartType::Bubble3DEffect;

    for (si, s) in data.series.iter().enumerate() {
        let mut ser = XmlElement::new("c:ser");
        ser.children
            .push(XmlNode::Element(c_val("c:idx", &si.to_string())));
        ser.children
            .push(XmlNode::Element(c_val("c:order", &si.to_string())));
        ser.children
            .push(XmlNode::Element(build_ser_tx_formula(si * 3 + 1, &s.name)));
        append_series_color_sppr(&mut ser, s.color, false);
        let xs: Vec<Option<f64>> = s.points.iter().map(|p| Some(p.0)).collect();
        let ys: Vec<Option<f64>> = s.points.iter().map(|p| Some(p.1)).collect();
        let bs: Vec<Option<f64>> = s.points.iter().map(|p| Some(p.2)).collect();
        ser.children.push(XmlNode::Element(build_val_element(
            "c:xVal",
            si * 3,
            &xs,
            None,
        )));
        ser.children.push(XmlNode::Element(build_val_element(
            "c:yVal",
            si * 3 + 1,
            &ys,
            opts.value_num_fmt.as_deref(),
        )));
        ser.children.push(XmlNode::Element(build_val_element(
            "c:bubbleSize",
            si * 3 + 2,
            &bs,
            None,
        )));
        ser.children.push(XmlNode::Element(c_val(
            "c:bubble3D",
            if is_3d_bub { "1" } else { "0" },
        )));
        bub.children.push(XmlNode::Element(ser));
    }
    bub.children.push(XmlNode::Element(c_val("c:axId", "101")));
    bub.children.push(XmlNode::Element(c_val("c:axId", "102")));
    plot_area.children.push(XmlNode::Element(bub));
    plot_area.children.push(XmlNode::Element(build_val_axis_xml(
        "101", "102", "b", "autoZero", None, false,
    )));
    plot_area.children.push(XmlNode::Element(build_val_axis_xml(
        "102",
        "101",
        "l",
        "autoZero",
        opts.value_num_fmt.as_deref(),
        true,
    )));
    wrap_chart_space_root(plot_area, false, opts)
}

pub fn build_combo_chart_document(spec: &ComboChartAuthorSpec) -> XmlDocument {
    let mut plot_area = XmlElement::new("c:plotArea");
    plot_area
        .children
        .push(XmlNode::Element(XmlElement::new("c:layout")));
    let col_offset = if spec.primary_data.parent_group_categories.is_some() {
        2
    } else {
        1
    };
    let p_count = spec.primary_data.series.len();
    let prim_plot = build_category_plot_xml(
        spec.primary_type,
        &spec.primary_data,
        &spec.primary_data.series,
        0,
        col_offset,
        "101",
        "102",
        None,
    );
    let sec_plot = build_category_plot_xml(
        spec.secondary_type,
        &spec.primary_data,
        &spec.secondary_series,
        p_count,
        col_offset + p_count,
        "201",
        "202",
        None,
    );
    plot_area.children.push(XmlNode::Element(prim_plot));
    plot_area.children.push(XmlNode::Element(sec_plot));
    if spec.opts.show_data_table {
        plot_area
            .children
            .push(XmlNode::Element(build_dtable_xml()));
    }

    plot_area
        .children
        .push(XmlNode::Element(build_cat_or_date_axis_xml(
            "101",
            "102",
            spec.primary_data.is_date_axis,
            spec.primary_data.category_number_format.as_deref(),
            "b",
        )));
    plot_area.children.push(XmlNode::Element(build_val_axis_xml(
        "102",
        "101",
        "l",
        "autoZero",
        spec.opts.value_num_fmt.as_deref(),
        true,
    )));
    let mut sec_cat = build_cat_or_date_axis_xml(
        "201",
        "202",
        spec.primary_data.is_date_axis,
        spec.primary_data.category_number_format.as_deref(),
        "t",
    );
    if let Some(del) = sec_cat.find_child_mut("delete") {
        del.set_attr("val", "1");
    }
    plot_area.children.push(XmlNode::Element(sec_cat));
    plot_area.children.push(XmlNode::Element(build_val_axis_xml(
        "202",
        "201",
        "r",
        "max",
        spec.secondary_value_num_fmt.as_deref(),
        false,
    )));

    wrap_chart_space_root(plot_area, false, &spec.opts)
}

fn build_dtable_xml() -> XmlElement {
    let mut dt = XmlElement::new("c:dTable");
    dt.children
        .push(XmlNode::Element(c_val("c:showHorzBorder", "1")));
    dt.children
        .push(XmlNode::Element(c_val("c:showVertBorder", "1")));
    dt.children
        .push(XmlNode::Element(c_val("c:showOutline", "1")));
    dt.children.push(XmlNode::Element(c_val("c:showKeys", "1")));
    dt
}

fn ensure_chart_ct_and_xlsx_default(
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
    let has_xlsx = doc.root.child_elements().any(|el| {
        el.local_name() == "Default"
            && el
                .attr("Extension")
                .map_or(false, |v| v.eq_ignore_ascii_case("xlsx"))
    });
    if !has_xlsx {
        let mut def = XmlElement::new("Default");
        def.set_attr("Extension", "xlsx");
        def.set_attr(
            "ContentType",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        );
        doc.root.children.insert(0, XmlNode::Element(def));
    }
    let pname = format!("/{}", chart_part_path.trim_start_matches('/'));
    let has_ov = doc.root.child_elements().any(|el| {
        el.local_name() == "Override"
            && el
                .attr("PartName")
                .map_or(false, |v| v.eq_ignore_ascii_case(&pname))
    });
    if !has_ov {
        let mut ov = XmlElement::new("Override");
        ov.set_attr("PartName", pname);
        ov.set_attr(
            "ContentType",
            "application/vnd.openxmlformats-officedocument.drawingml.chart+xml",
        );
        doc.root.children.push(XmlNode::Element(ov));
    }
    tx.write_part(pkg, ct_path, serialize_xml(&doc).into_bytes());
    Ok(())
}

fn next_free_chart_number(pkg: &OpcPackage, tx: &PartTransaction) -> usize {
    let mut idx = 1usize;
    loop {
        let p = format!("ppt/charts/chart{}.xml", idx);
        if tx.read_current(pkg, &p).is_none() {
            return idx;
        }
        idx += 1;
    }
}

fn build_chart_gf_element(
    shape_id: u32,
    name: &str,
    rel_id: &str,
    x: Emu,
    y: Emu,
    cx: Emu,
    cy: Emu,
) -> XmlElement {
    let mut gf = XmlElement::new("p:graphicFrame");
    let mut nv = XmlElement::new("p:nvGraphicFramePr");
    let mut cnv = XmlElement::new("p:cNvPr");
    cnv.set_attr("id", shape_id.to_string());
    cnv.set_attr("name", name);
    nv.children.push(XmlNode::Element(cnv));
    let mut cnv_gf = XmlElement::new("p:cNvGraphicFramePr");
    let mut locks = XmlElement::new("a:graphicFrameLocks");
    locks.set_attr("noGrp", "1");
    cnv_gf.children.push(XmlNode::Element(locks));
    nv.children.push(XmlNode::Element(cnv_gf));
    nv.children
        .push(XmlNode::Element(XmlElement::new("p:nvPr")));
    gf.children.push(XmlNode::Element(nv));

    let mut xfrm = XmlElement::new("p:xfrm");
    let mut off = XmlElement::new("a:off");
    off.set_attr("x", x.0.to_string());
    off.set_attr("y", y.0.to_string());
    let mut ext = XmlElement::new("a:ext");
    ext.set_attr("cx", cx.0.to_string());
    ext.set_attr("cy", cy.0.to_string());
    xfrm.children.push(XmlNode::Element(off));
    xfrm.children.push(XmlNode::Element(ext));
    gf.children.push(XmlNode::Element(xfrm));

    let mut graphic = XmlElement::new("a:graphic");
    let mut gdata = XmlElement::new("a:graphicData");
    gdata.set_attr(
        "uri",
        "http://schemas.openxmlformats.org/drawingml/2006/chart",
    );
    let mut ch_ref = XmlElement::new("c:chart");
    ch_ref.set_attr(
        "xmlns:c",
        "http://schemas.openxmlformats.org/drawingml/2006/chart",
    );
    ch_ref.set_attr(
        "xmlns:r",
        "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
    );
    ch_ref.set_attr("r:id", rel_id);
    gdata.children.push(XmlNode::Element(ch_ref));
    graphic.children.push(XmlNode::Element(gdata));
    gf.children.push(XmlNode::Element(graphic));
    gf
}

impl PresentationSession {
    #[allow(clippy::too_many_arguments)]
    pub fn add_chart_73(
        &mut self,
        slide_index: usize,
        chart_type: XlChartType,
        data: &CategoryChartData,
        opts: &ChartAuthorLayoutOpts,
        x: Emu,
        y: Emu,
        cx: Emu,
        cy: Emu,
    ) -> Result<u32, EngineError> {
        let chart_doc = build_category_chart_document_73(chart_type, data, opts);
        let xlsx_series: Vec<(String, Vec<f64>)> = data
            .series
            .iter()
            .map(|s| {
                (
                    s.name.clone(),
                    s.values.iter().map(|v| v.unwrap_or(0.0)).collect(),
                )
            })
            .collect();
        let xlsx_bytes = build_embedded_chart_xlsx(&data.categories, &xlsx_series)?;
        self.commit_authored_chart_package(slide_index, chart_doc, xlsx_bytes, x, y, cx, cy)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_xy_chart_73(
        &mut self,
        slide_index: usize,
        chart_type: XlChartType,
        data: &XyChartData,
        opts: &ChartAuthorLayoutOpts,
        x: Emu,
        y: Emu,
        cx: Emu,
        cy: Emu,
    ) -> Result<u32, EngineError> {
        let chart_doc = build_xy_chart_document_73(chart_type, data, opts);
        let mut xlsx_series = Vec::new();
        for s in &data.series {
            xlsx_series.push((
                format!("{} X", s.name),
                s.points.iter().map(|p| p.0).collect(),
            ));
            xlsx_series.push((
                format!("{} Y", s.name),
                s.points.iter().map(|p| p.1).collect(),
            ));
        }
        let xlsx_bytes = build_embedded_chart_xlsx(&[], &xlsx_series)?;
        self.commit_authored_chart_package(slide_index, chart_doc, xlsx_bytes, x, y, cx, cy)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_bubble_chart_73(
        &mut self,
        slide_index: usize,
        chart_type: XlChartType,
        data: &BubbleChartData,
        opts: &ChartAuthorLayoutOpts,
        x: Emu,
        y: Emu,
        cx: Emu,
        cy: Emu,
    ) -> Result<u32, EngineError> {
        let chart_doc = build_bubble_chart_document_73(chart_type, data, opts);
        let mut xlsx_series = Vec::new();
        for s in &data.series {
            xlsx_series.push((
                format!("{} X", s.name),
                s.points.iter().map(|p| p.0).collect(),
            ));
            xlsx_series.push((
                format!("{} Y", s.name),
                s.points.iter().map(|p| p.1).collect(),
            ));
            xlsx_series.push((
                format!("{} Size", s.name),
                s.points.iter().map(|p| p.2).collect(),
            ));
        }
        let xlsx_bytes = build_embedded_chart_xlsx(&[], &xlsx_series)?;
        self.commit_authored_chart_package(slide_index, chart_doc, xlsx_bytes, x, y, cx, cy)
    }

    pub fn add_combo_chart(
        &mut self,
        slide_index: usize,
        spec: &ComboChartAuthorSpec,
        x: Emu,
        y: Emu,
        cx: Emu,
        cy: Emu,
    ) -> Result<u32, EngineError> {
        let chart_doc = build_combo_chart_document(spec);
        let mut xlsx_series: Vec<(String, Vec<f64>)> = spec
            .primary_data
            .series
            .iter()
            .map(|s| {
                (
                    s.name.clone(),
                    s.values.iter().map(|v| v.unwrap_or(0.0)).collect(),
                )
            })
            .collect();
        for s in &spec.secondary_series {
            xlsx_series.push((
                s.name.clone(),
                s.values.iter().map(|v| v.unwrap_or(0.0)).collect(),
            ));
        }
        let xlsx_bytes = build_embedded_chart_xlsx(&spec.primary_data.categories, &xlsx_series)?;
        self.commit_authored_chart_package(slide_index, chart_doc, xlsx_bytes, x, y, cx, cy)
    }

    #[allow(clippy::too_many_arguments)]
    fn commit_authored_chart_package(
        &mut self,
        slide_index: usize,
        mut chart_doc: XmlDocument,
        xlsx_bytes: Vec<u8>,
        x: Emu,
        y: Emu,
        cx: Emu,
        cy: Emu,
    ) -> Result<u32, EngineError> {
        self.flush_dirty_slide_docs();
        let shape_id = self.next_shape_id_on_slide(slide_index)?;
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();

        let mut tx = PartTransaction::new();
        let chart_num = next_free_chart_number(&self.package, &tx);
        let chart_part_path = format!("ppt/charts/chart{}.xml", chart_num);
        let xlsx_part_path = format!("ppt/embeddings/Microsoft_Excel_Worksheet{}.xlsx", chart_num);

        ensure_chart_ct_and_xlsx_default(&self.package, &mut tx, &chart_part_path)?;
        tx.write_part(&self.package, &xlsx_part_path, xlsx_bytes);

        let chart_rels_xml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n  <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/package\" Target=\"../embeddings/Microsoft_Excel_Worksheet{}.xlsx\"/>\n</Relationships>",
            chart_num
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
            .push(XmlNode::Element(c_val("c:autoUpdate", "0")));
        chart_doc.root.children.push(XmlNode::Element(ext_data));
        canonicalize_ooxml_element(&mut chart_doc.root);
        tx.write_part(
            &self.package,
            &chart_part_path,
            serialize_xml(&chart_doc).into_bytes(),
        );

        let mut live_rels = read_rels_map(&self.package, &slide_path);
        let rid = append_slide_relationship(
            &self.package,
            &mut tx,
            &slide_path,
            &mut live_rels,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart",
            &format!("../charts/chart{}.xml", chart_num),
            &chart_part_path,
        )?;

        let gf =
            build_chart_gf_element(shape_id, &format!("Chart {}", shape_id), &rid, x, y, cx, cy);
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            sp_tree.children.push(XmlNode::Element(gf));
        }
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(shape_id)
    }

    pub fn replace_chart_category_data(
        &mut self,
        slide_index: usize,
        chart_shape_id: u32,
        chart_type: XlChartType,
        data: &CategoryChartData,
        opts: &ChartAuthorLayoutOpts,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        let sp_tree = doc
            .root
            .find_child("cSld")
            .and_then(|c| c.find_child("spTree"))
            .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
        let gf = find_shape_recursive_ref(sp_tree, chart_shape_id)
            .ok_or(EngineError::ShapeNotFound(chart_shape_id))?;
        let rid = gf
            .find_child("graphic")
            .and_then(|g| g.find_child("graphicData"))
            .and_then(|gd| gd.find_child("chart"))
            .and_then(|c| c.attr("r:id").or_else(|| c.attr("id")))
            .ok_or(EngineError::MissingStructure("shape is not a chart"))?;
        let slide_rels = read_rels_map(&self.package, &slide_path);
        let (_, chart_part_path) = slide_rels
            .get(rid)
            .cloned()
            .ok_or(EngineError::MissingStructure("missing chart relationship"))?;

        let mut new_doc = build_category_chart_document_73(chart_type, data, opts);
        let chart_rels_path = rels_path_for(&chart_part_path);
        let mut target_xlsx: Option<String> = None;
        if let Ok(crels_str) = self.package.get_part_str(&chart_rels_path) {
            if let Ok(crels_doc) = parse_xml(crels_str) {
                for rel in crels_doc.root.child_elements() {
                    if let (Some(id), Some(tgt)) = (rel.attr("Id"), rel.attr("Target")) {
                        if tgt.to_ascii_lowercase().ends_with(".xlsx") {
                            let mut ext_data = XmlElement::new("c:externalData");
                            ext_data.set_attr("r:id", id);
                            ext_data
                                .children
                                .push(XmlNode::Element(c_val("c:autoUpdate", "0")));
                            new_doc.root.children.push(XmlNode::Element(ext_data));
                            target_xlsx = Some(normalize_opc_path(&chart_part_path, tgt));
                            break;
                        }
                    }
                }
            }
        }
        canonicalize_ooxml_element(&mut new_doc.root);

        let mut tx = PartTransaction::new();
        tx.write_part(
            &self.package,
            &chart_part_path,
            serialize_xml(&new_doc).into_bytes(),
        );
        if let Some(xp) = target_xlsx {
            let xlsx_series: Vec<(String, Vec<f64>)> = data
                .series
                .iter()
                .map(|s| {
                    (
                        s.name.clone(),
                        s.values.iter().map(|v| v.unwrap_or(0.0)).collect(),
                    )
                })
                .collect();
            let xlsx_bytes = build_embedded_chart_xlsx(&data.categories, &xlsx_series)?;
            tx.write_part(&self.package, &xp, xlsx_bytes);
        } else if self.package.get_part(&chart_part_path).is_none() {
            return Err(EngineError::Opc(OpcError::PartNotFound(chart_part_path)));
        }
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }
}
