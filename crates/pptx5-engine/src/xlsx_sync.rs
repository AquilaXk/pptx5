//! Pure-Rust Embedded SpreadsheetML (`ppt/embeddings/Microsoft_Excel_WorksheetN.xlsx`)
//! generator and live chart synchronizer built directly on `pptx5-opc` and `pptx5-xml`.

use crate::EngineError;
use pptx5_opc::OpcPackage;
use pptx5_xml::{parse_xml, serialize_xml, XmlDocument, XmlElement, XmlNode};

fn col_index_to_letters(mut col_zero_based: usize) -> String {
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

pub fn build_embedded_chart_xlsx(
    categories: &[String],
    series: &[(String, Vec<f64>)],
) -> Result<Vec<u8>, EngineError> {
    let mut pkg = OpcPackage::new_empty();

    pkg.set_part(
        "[Content_Types].xml",
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
  <Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>
</Types>"#
            .to_vec(),
    );

    pkg.set_part(
        "_rels/.rels",
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#
            .to_vec(),
    );

    pkg.set_part(
        "xl/workbook.xml",
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
    <sheet name="Sheet1" sheetId="1" r:id="rId1"/>
  </sheets>
</workbook>"#
            .to_vec(),
    );

    pkg.set_part(
        "xl/_rels/workbook.xml.rels",
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>"#
            .to_vec(),
    );

    pkg.set_part(
        "xl/styles.xml",
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <fonts count="1"><font><sz val="11"/><name val="Calibri"/></font></fonts>
  <fills count="1"><fill><patternFill patternType="none"/></fill></fills>
  <borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders>
  <cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs>
  <cellXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/></cellXfs>
</styleSheet>"#
            .to_vec(),
    );

    let mut ws = XmlElement::new("worksheet");
    ws.set_attr(
        "xmlns",
        "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
    );
    let mut sd = XmlElement::new("sheetData");

    let mut row1 = XmlElement::new("row");
    row1.set_attr("r", "1");
    row1.children
        .push(XmlNode::Element(build_inline_str_cell("A1", "")));
    for (si, (sname, _)) in series.iter().enumerate() {
        let cell_ref = format!("{}1", col_index_to_letters(si + 1));
        row1.children
            .push(XmlNode::Element(build_inline_str_cell(&cell_ref, sname)));
    }
    sd.children.push(XmlNode::Element(row1));

    let max_rows = categories
        .len()
        .max(series.iter().map(|(_, v)| v.len()).max().unwrap_or(0));

    for ri in 0..max_rows {
        let excel_row = ri + 2;
        let mut row_el = XmlElement::new("row");
        row_el.set_attr("r", excel_row.to_string());
        let cat_lbl = categories
            .get(ri)
            .cloned()
            .unwrap_or_else(|| format!("{}", ri + 1));
        let cat_ref = format!("A{}", excel_row);
        row_el
            .children
            .push(XmlNode::Element(build_inline_str_cell(&cat_ref, &cat_lbl)));

        for (si, (_, vals)) in series.iter().enumerate() {
            if let Some(&v) = vals.get(ri) {
                let cell_ref = format!("{}{}", col_index_to_letters(si + 1), excel_row);
                let mut c = XmlElement::new("c");
                c.set_attr("r", cell_ref);
                let mut v_el = XmlElement::new("v");
                v_el.children.push(XmlNode::Text(format!("{}", v)));
                c.children.push(XmlNode::Element(v_el));
                row_el.children.push(XmlNode::Element(c));
            }
        }
        sd.children.push(XmlNode::Element(row_el));
    }

    ws.children.push(XmlNode::Element(sd));
    let sheet_doc = XmlDocument {
        declaration: Some(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>".to_string(),
        ),
        root: ws,
    };
    pkg.set_part(
        "xl/worksheets/sheet1.xml",
        serialize_xml(&sheet_doc).into_bytes(),
    );
    Ok(pkg.to_bytes()?)
}

fn build_inline_str_cell(cell_ref: &str, text: &str) -> XmlElement {
    let mut c = XmlElement::new("c");
    c.set_attr("r", cell_ref);
    c.set_attr("t", "inlineStr");
    let mut is_el = XmlElement::new("is");
    let mut t_el = XmlElement::new("t");
    t_el.children.push(XmlNode::Text(text.to_string()));
    is_el.children.push(XmlNode::Element(t_el));
    c.children.push(XmlNode::Element(is_el));
    c
}

pub fn sync_chart_doc_to_xlsx_bytes(chart_space: &XmlElement) -> Result<Vec<u8>, EngineError> {
    let mut categories: Vec<String> = Vec::new();
    let mut series_out: Vec<(String, Vec<f64>)> = Vec::new();

    if let Some(pa) = chart_space
        .find_child("chart")
        .and_then(|c| c.find_child("plotArea"))
    {
        for plot_el in pa.child_elements() {
            if !plot_el.local_name().ends_with("Chart") {
                continue;
            }
            for ser_el in plot_el.child_elements().filter(|e| e.local_name() == "ser") {
                let sname = ser_el
                    .find_child("tx")
                    .and_then(|tx| {
                        tx.find_child("v").map(|v| v.text_content()).or_else(|| {
                            tx.find_child("strRef")
                                .and_then(|sr| sr.find_child("strCache"))
                                .and_then(|sc| sc.find_child("pt"))
                                .and_then(|pt| pt.find_child("v"))
                                .map(|v| v.text_content())
                        })
                    })
                    .unwrap_or_else(|| format!("Series {}", series_out.len() + 1));

                if categories.is_empty() {
                    if let Some(cat_el) = ser_el
                        .find_child("cat")
                        .or_else(|| ser_el.find_child("xVal"))
                    {
                        if let Some(cache) = cat_el
                            .find_child("strRef")
                            .and_then(|r| r.find_child("strCache"))
                            .or_else(|| cat_el.find_child("strLit"))
                            .or_else(|| {
                                cat_el
                                    .find_child("numRef")
                                    .and_then(|r| r.find_child("numCache"))
                            })
                            .or_else(|| cat_el.find_child("numLit"))
                        {
                            for pt in cache.child_elements().filter(|e| e.local_name() == "pt") {
                                let idx =
                                    pt.attr_u32("idx").unwrap_or(categories.len() as u32) as usize;
                                if idx >= 100_000 {
                                    continue;
                                }
                                if categories.len() <= idx {
                                    categories.resize(idx + 1, String::new());
                                }
                                categories[idx] = pt
                                    .find_child("v")
                                    .map(|v| v.text_content().trim().to_string())
                                    .unwrap_or_default();
                            }
                        }
                    }
                }

                let mut vals = Vec::new();
                if let Some(val_el) = ser_el
                    .find_child("val")
                    .or_else(|| ser_el.find_child("yVal"))
                {
                    if let Some(cache) = val_el
                        .find_child("numRef")
                        .and_then(|r| r.find_child("numCache"))
                        .or_else(|| val_el.find_child("numLit"))
                    {
                        for pt in cache.child_elements().filter(|e| e.local_name() == "pt") {
                            let idx = pt.attr_u32("idx").unwrap_or(vals.len() as u32) as usize;
                            if idx >= 100_000 {
                                continue;
                            }
                            if vals.len() <= idx {
                                vals.resize(idx + 1, 0.0);
                            }
                            if let Some(vs) = pt.find_child("v").map(|v| v.text_content()) {
                                if let Ok(num) = vs.trim().parse::<f64>() {
                                    vals[idx] = num;
                                }
                            }
                        }
                    }
                }
                series_out.push((sname, vals));
            }
        }
    }

    build_embedded_chart_xlsx(&categories, &series_out)
}

pub fn read_xlsx_sheet1_cells<B: AsRef<[u8]>>(
    xlsx_bytes: B,
) -> Result<Vec<(String, String)>, EngineError> {
    let pkg = OpcPackage::from_bytes(xlsx_bytes.as_ref(), pptx5_opc::ArchiveLimits::default())?;
    let xml = pkg.get_part_str("xl/worksheets/sheet1.xml")?;
    let doc = parse_xml(xml)?;
    let mut out = Vec::new();
    if let Some(sd) = doc.root.find_child("sheetData") {
        for row in sd.child_elements().filter(|e| e.local_name() == "row") {
            for c in row.child_elements().filter(|e| e.local_name() == "c") {
                let r = c.attr("r").unwrap_or("").to_string();
                let val = if let Some(is_el) = c.find_child("is") {
                    is_el
                        .find_child("t")
                        .map(|t| t.text_content())
                        .unwrap_or_default()
                } else {
                    c.find_child("v")
                        .map(|v| v.text_content())
                        .unwrap_or_default()
                };
                out.push((r, val));
            }
        }
    }
    Ok(out)
}
