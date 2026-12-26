use crate::*;
use pptx5_model::{serialize_math_nodes_to_a14_xml, RawSceneNode};
use pptx5_opc::rels_path_for;
use pptx5_xml::{parse_xml, serialize_xml, XmlDocument, XmlElement, XmlNode};
use std::collections::{BTreeMap, HashMap};

pub(crate) fn next_available_chart_index(pkg: &OpcPackage, tx: &PartTransaction) -> usize {
    let mut k = 1usize;
    loop {
        let candidate = format!("ppt/charts/chart{}.xml", k);
        if tx.read_current(pkg, &candidate).is_none() {
            return k;
        }
        k += 1;
    }
}

/// Writes a chart's embedded SpreadsheetML workbook under a vendor-neutral part name
/// (`ppt/embeddings/embeddedWorkbook{N}.xlsx`, first free `N >= chart_num`) and points the
/// chart's `rId1` `package` relationship at it. Readers follow the relationship, so packages
/// produced by other writers keep working whatever their embedding is called.
pub(crate) fn write_chart_embedded_workbook(
    pkg: &OpcPackage,
    tx: &mut PartTransaction,
    chart_part_path: &str,
    chart_num: usize,
    xlsx_bytes: Vec<u8>,
) {
    let mut n = chart_num;
    let file_name = loop {
        let candidate = format!("embeddedWorkbook{}.xlsx", n);
        if tx
            .read_current(pkg, &format!("ppt/embeddings/{}", candidate))
            .is_none()
        {
            break candidate;
        }
        n += 1;
    };
    tx.write_part(pkg, &format!("ppt/embeddings/{}", file_name), xlsx_bytes);
    let chart_rels_xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n  <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/package\" Target=\"../embeddings/{}\"/>\n</Relationships>",
        file_name
    );
    tx.write_part(
        pkg,
        &rels_path_for(chart_part_path),
        chart_rels_xml.into_bytes(),
    );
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
            XmlDocument::new(
                Some("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>".to_string()),
                root,
            )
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

pub(crate) fn ensure_chart_content_type(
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
                .is_some_and(|v| v.eq_ignore_ascii_case(&part_name))
    });
    let has_xlsx_default = doc.root.child_elements().any(|el| {
        el.local_name() == "Default"
            && el
                .attr("Extension")
                .is_some_and(|v| v.eq_ignore_ascii_case("xlsx"))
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

pub(crate) fn build_chart_graphic_frame_xml(
    shape_id: u32,
    spec: &ChartSpec,
    rel_id: &str,
) -> XmlElement {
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

pub(crate) fn c_val_el(tag: &str, val: impl Into<String>) -> XmlElement {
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

pub(crate) fn build_chart_space_document(spec: &ChartSpec) -> XmlDocument {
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

    XmlDocument::new(
        Some("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>".to_string()),
        cs,
    )
}

pub(crate) fn extract_chart_rel_id(gf: &XmlElement) -> Option<String> {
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

pub(crate) fn apply_chart_value_patch_to_doc(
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

pub(crate) fn build_table_graphic_frame_xml(shape_id: u32, spec: &TableSpec) -> XmlElement {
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

pub(crate) fn apply_table_cell_patch(
    gf: &mut XmlElement,
    patch: &TableCellPatch,
) -> Result<(), EngineError> {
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
            _ => true,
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
                _ => true,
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

pub(crate) fn apply_cmd_to_element(
    target_sp: &mut XmlElement,
    cmd: &EditCommand,
) -> Result<(), EngineError> {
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
                _ => true,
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
                _ => true,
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
                _ => true,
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
                _ => true,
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

pub(crate) fn apply_rich_text_spec_to_container(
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
                _ => true,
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
        _ => true,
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

pub(crate) fn find_shape_recursive_ref(
    container: &XmlElement,
    shape_id: u32,
) -> Option<&XmlElement> {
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

pub(crate) fn replace_raw_node_by_id(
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

pub(crate) fn find_shape_recursive_mut(
    container: &mut XmlElement,
    shape_id: u32,
) -> Option<&mut XmlElement> {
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

pub(crate) fn fnv1a_bytes(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

pub(crate) fn fnv1a_xml(mut h: u64, el: &XmlElement) -> u64 {
    h = fnv1a_bytes(h, el.name.as_bytes());
    for (k, v) in &el.attrs {
        h = fnv1a_bytes(h, k.as_bytes());
        h = fnv1a_bytes(h, v.as_bytes());
    }
    for ch in &el.children {
        match ch {
            XmlNode::Element(sub) => h = fnv1a_xml(h, sub),
            XmlNode::Text(t) => h = fnv1a_bytes(h, t.as_bytes()),
            XmlNode::CData(c) => {
                h = fnv1a_bytes(h, b"CDATA:");
                h = fnv1a_bytes(h, c.as_bytes());
            }
            XmlNode::Comment(c) => {
                h = fnv1a_bytes(h, b"COMMENT:");
                h = fnv1a_bytes(h, c.as_bytes());
            }
            XmlNode::ProcessingInstruction { target, data } => {
                h = fnv1a_bytes(h, b"PI:");
                h = fnv1a_bytes(h, target.as_bytes());
                h = fnv1a_bytes(h, data.as_bytes());
            }
        }
    }
    h
}

pub(crate) fn hash_shapes_in_element(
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
