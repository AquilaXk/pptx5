use super::*;
use crate::{
    append_slide_relationship, build_embedded_chart_xlsx, find_shape_recursive_ref, read_rels_map,
    Emu, EngineError, PartTransaction, PresentationSession, UndoEntry,
};
use pptx5_opc::{normalize_opc_path, rels_path_for, OpcError, OpcPackage};
use pptx5_xml::{
    canonicalize_ooxml_element, parse_xml, serialize_xml, XmlDocument, XmlElement, XmlNode,
};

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
