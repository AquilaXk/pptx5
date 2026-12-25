use super::*;
use crate::LegendPos;
use pptx5_xml::{XmlDocument, XmlElement, XmlNode};

pub(super) type CategoryPlotAttrs = (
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
);

pub(super) fn classify_category_plot_attrs(t: XlChartType) -> CategoryPlotAttrs {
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

pub(super) fn build_cat_or_date_axis_xml(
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

pub(super) fn build_val_axis_xml(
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

pub(super) fn build_ser_axis_xml(ax_id: &str, cross_ax_id: &str) -> XmlElement {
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

pub(super) fn wrap_chart_space_root(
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
