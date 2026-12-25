use crate::{
    find_shape_recursive_mut, DashPreset, EditCommand, Emu, EngineError, PartTransaction,
    PresentationSession, RgbColor, StrokeStyle, TableCellSpec, TableFlags, TableSpec, TextAlign,
    TextAnchor, UndoEntry,
};
use pptx5_xml::{canonicalize_ooxml_element, parse_xml, serialize_xml, XmlElement, XmlNode};

#[derive(Debug, Clone, Default)]
pub struct TableCellBorderBox {
    pub left: Option<StrokeStyle>,
    pub right: Option<StrokeStyle>,
    pub top: Option<StrokeStyle>,
    pub bottom: Option<StrokeStyle>,
    pub diag_top_left_to_bottom_right: Option<StrokeStyle>,
    pub diag_bottom_left_to_top_right: Option<StrokeStyle>,
}

impl TableCellBorderBox {
    pub fn uniform_outline(stroke: StrokeStyle) -> Self {
        Self {
            left: Some(stroke),
            right: Some(stroke),
            top: Some(stroke),
            bottom: Some(stroke),
            diag_top_left_to_bottom_right: None,
            diag_bottom_left_to_top_right: None,
        }
    }

    pub fn with_diagonals(
        mut self,
        tl_to_br: Option<StrokeStyle>,
        bl_to_tr: Option<StrokeStyle>,
    ) -> Self {
        self.diag_top_left_to_bottom_right = tl_to_br;
        self.diag_bottom_left_to_top_right = bl_to_tr;
        self
    }
}

#[derive(Debug, Clone)]
pub struct ParsedHtmlTableCell {
    pub text: String,
    pub colspan: usize,
    pub rowspan: usize,
    pub is_header: bool,
    pub bold: bool,
    pub italic: bool,
    pub align: TextAlign,
    pub bg_color: Option<RgbColor>,
    pub text_color: Option<RgbColor>,
}

#[derive(Debug, Clone)]
pub struct HtmlTableImportOpts {
    pub layout_number: usize,
    pub x: Emu,
    pub y: Emu,
    pub width: Emu,
    pub max_height_per_slide: Emu,
    pub default_row_height: Emu,
    pub repeat_header_rows: bool,
    pub header_fill: RgbColor,
}

impl Default for HtmlTableImportOpts {
    fn default() -> Self {
        Self {
            layout_number: 1,
            x: Emu(457_200),
            y: Emu(914_400),
            width: Emu(8_229_600),
            max_height_per_slide: Emu(5_257_800),
            default_row_height: Emu(411_480),
            repeat_header_rows: true,
            header_fill: RgbColor {
                r: 0x1E,
                g: 0x3A,
                b: 0x8A,
            },
        }
    }
}

fn find_tbl_mut(sp_tree: &mut XmlElement, shape_id: u32) -> Result<&mut XmlElement, EngineError> {
    let gf =
        find_shape_recursive_mut(sp_tree, shape_id).ok_or(EngineError::ShapeNotFound(shape_id))?;
    gf.find_child_mut("graphic")
        .and_then(|g| g.find_child_mut("graphicData"))
        .and_then(|gd| gd.find_child_mut("tbl"))
        .ok_or(EngineError::MissingStructure(
            "shape does not contain a:tbl",
        ))
}

fn build_empty_tc_xml(text: &str) -> XmlElement {
    let mut tc = XmlElement::new("a:tc");
    let mut tx_body = XmlElement::new("a:txBody");
    tx_body
        .children
        .push(XmlNode::Element(XmlElement::new("a:bodyPr")));
    tx_body
        .children
        .push(XmlNode::Element(XmlElement::new("a:lstStyle")));
    let mut p = XmlElement::new("a:p");
    if text.is_empty() {
        let mut end_rpr = XmlElement::new("a:endParaRPr");
        end_rpr.set_attr("lang", "en-US");
        p.children.push(XmlNode::Element(end_rpr));
    } else {
        let mut r = XmlElement::new("a:r");
        let mut rpr = XmlElement::new("a:rPr");
        rpr.set_attr("lang", "en-US");
        r.children.push(XmlNode::Element(rpr));
        let mut t = XmlElement::new("a:t");
        t.children.push(XmlNode::Text(text.to_string()));
        r.children.push(XmlNode::Element(t));
        p.children.push(XmlNode::Element(r));
    }
    tx_body.children.push(XmlNode::Element(p));
    tc.children.push(XmlNode::Element(tx_body));
    tc.children
        .push(XmlNode::Element(XmlElement::new("a:tcPr")));
    tc
}

fn build_border_ln_xml(tag: &str, stroke: &StrokeStyle) -> XmlElement {
    let mut ln = XmlElement::new(tag);
    ln.set_attr("w", stroke.width.0.max(0).to_string());
    ln.set_attr("cap", "flat");
    ln.set_attr("cmpd", "sng");
    ln.set_attr("algn", "ctr");
    let mut sf = XmlElement::new("a:solidFill");
    let mut srgb = XmlElement::new("a:srgbClr");
    srgb.set_attr(
        "val",
        format!(
            "{:02X}{:02X}{:02X}",
            stroke.color.r, stroke.color.g, stroke.color.b
        ),
    );
    sf.children.push(XmlNode::Element(srgb));
    ln.children.push(XmlNode::Element(sf));
    let dash_val = match stroke.dash {
        DashPreset::Solid => "solid",
        DashPreset::Dot | DashPreset::SysDot => "sysDot",
        DashPreset::Dash | DashPreset::SysDash => "dash",
        DashPreset::LgDash => "lgDash",
        DashPreset::DashDot | DashPreset::SysDashDot => "dashDot",
        DashPreset::LgDashDot => "lgDashDot",
        DashPreset::LgDashDotDot | DashPreset::SysDashDotDot => "lgDashDotDot",
        DashPreset::Custom(..) => "dash",
        DashPreset::Compound(_) => "solid",
    };
    let mut pd = XmlElement::new("a:prstDash");
    pd.set_attr("val", dash_val);
    ln.children.push(XmlNode::Element(pd));
    ln
}

fn remove_attr_by_local(el: &mut XmlElement, local: &str) {
    el.attrs
        .retain(|(k, _)| !k.eq_ignore_ascii_case(local) && pptx5_xml::local_tag_name(k) != local);
}

fn sync_gf_extent_from_tbl(gf: &mut XmlElement) {
    let (total_w, total_h) = match gf
        .find_child("graphic")
        .and_then(|g| g.find_child("graphicData"))
        .and_then(|gd| gd.find_child("tbl"))
    {
        Some(tbl) => {
            let w: i64 = tbl
                .find_child("tblGrid")
                .map(|grid| {
                    grid.child_elements()
                        .filter(|c| c.local_name() == "gridCol")
                        .filter_map(|c| c.attr_i64("w"))
                        .sum()
                })
                .unwrap_or(0);
            let h: i64 = tbl
                .child_elements()
                .filter(|c| c.local_name() == "tr")
                .filter_map(|r| r.attr_i64("h"))
                .sum();
            (w, h)
        }
        None => return,
    };
    if let Some(xfrm) = gf.find_child_mut("xfrm") {
        if let Some(ext) = xfrm.find_child_mut("ext") {
            if total_w > 0 {
                ext.set_attr("cx", total_w.to_string());
            }
            if total_h > 0 {
                ext.set_attr("cy", total_h.to_string());
            }
        }
    }
}

pub fn parse_html_table_rows(html: &str) -> Vec<(bool, Vec<ParsedHtmlTableCell>)> {
    let bytes = html.as_bytes();
    let mut i = 0usize;
    let mut in_thead = false;
    let mut rows: Vec<(bool, Vec<ParsedHtmlTableCell>)> = Vec::new();
    let mut current_row: Option<(bool, Vec<ParsedHtmlTableCell>)> = None;

    while i < bytes.len() {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        let tag_end = match html[i..].find('>') {
            Some(off) => i + off,
            None => break,
        };
        let raw_tag = html[i + 1..tag_end].trim();
        if raw_tag.starts_with("!--") {
            if let Some(end_c) = html[i..].find("-->") {
                i += end_c + 3;
                continue;
            }
        }
        let is_close = raw_tag.starts_with('/');
        let body = if is_close {
            raw_tag[1..].trim()
        } else {
            raw_tag.trim_end_matches('/').trim()
        };
        let tag_name_end = body.find(|c: char| c.is_whitespace()).unwrap_or(body.len());
        let tag_lower = body[..tag_name_end].to_ascii_lowercase();
        let attrs_str = body[tag_name_end..].trim();

        match (tag_lower.as_str(), is_close) {
            ("thead", false) => in_thead = true,
            ("thead", true) => in_thead = false,
            ("tr", false) => {
                current_row = Some((in_thead, Vec::new()));
            }
            ("tr", true) => {
                if let Some((row_hdr, cells)) = current_row.take() {
                    if !cells.is_empty() {
                        let all_th = cells.iter().all(|c| c.is_header);
                        rows.push((row_hdr || all_th, cells));
                    }
                }
            }
            ("td" | "th", false) => {
                let is_th = tag_lower == "th";
                let close_needle = if is_th { "</th" } else { "</td" };
                let cell_start = tag_end + 1;
                let cell_end = find_case_insensitive(&html[cell_start..], close_needle)
                    .map(|off| cell_start + off)
                    .unwrap_or(bytes.len());
                let inner_html = &html[cell_start..cell_end];
                let parsed_cell = build_parsed_html_cell(attrs_str, inner_html, is_th || in_thead);
                if let Some((_, ref mut list)) = current_row {
                    list.push(parsed_cell);
                }
                if cell_end < bytes.len() {
                    if let Some(gt) = html[cell_end..].find('>') {
                        i = cell_end + gt + 1;
                        continue;
                    }
                }
                i = cell_end;
                continue;
            }
            _ => {}
        }
        i = tag_end + 1;
    }
    if let Some((row_hdr, cells)) = current_row.take() {
        if !cells.is_empty() {
            rows.push((row_hdr, cells));
        }
    }
    rows
}

fn find_case_insensitive(haystack: &str, needle_lower: &str) -> Option<usize> {
    let nlen = needle_lower.len();
    if haystack.len() < nlen {
        return None;
    }
    let hb = haystack.as_bytes();
    let nb = needle_lower.as_bytes();
    for idx in 0..=(hb.len() - nlen) {
        if hb[idx..idx + nlen]
            .iter()
            .zip(nb.iter())
            .all(|(&a, &b)| a.to_ascii_lowercase() == b)
        {
            return Some(idx);
        }
    }
    None
}

fn extract_html_attr(attrs: &str, wanted: &str) -> Option<String> {
    let lower = attrs.to_ascii_lowercase();
    let pat = format!("{}=", wanted.to_ascii_lowercase());
    let idx = lower.find(&pat)?;
    let rest = attrs[idx + pat.len()..].trim_start();
    if let Some(stripped) = rest.strip_prefix('"') {
        let end = stripped.find('"')?;
        Some(stripped[..end].to_string())
    } else if let Some(stripped) = rest.strip_prefix('\'') {
        let end = stripped.find('\'')?;
        Some(stripped[..end].to_string())
    } else {
        let end = rest.find(|c: char| c.is_whitespace()).unwrap_or(rest.len());
        Some(rest[..end].to_string())
    }
}

fn parse_css_hex_or_named_rgb(val: &str) -> Option<RgbColor> {
    let t = val.trim().trim_end_matches("!important").trim();
    if let Some(hex) = t.strip_prefix('#') {
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            return Some(RgbColor { r, g, b });
        } else if hex.len() == 3 {
            let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            return Some(RgbColor { r, g, b });
        }
    }
    if let Some(inner) = t.strip_prefix("rgb(").and_then(|s| s.strip_suffix(')')) {
        let mut parts = inner.split(',').filter_map(|p| p.trim().parse::<u8>().ok());
        let r = parts.next()?;
        let g = parts.next()?;
        let b = parts.next()?;
        return Some(RgbColor { r, g, b });
    }
    pptx5_model::lookup_preset_color(t)
}

fn build_parsed_html_cell(attrs: &str, inner_html: &str, is_header: bool) -> ParsedHtmlTableCell {
    let colspan = extract_html_attr(attrs, "colspan")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(1)
        .max(1);
    let rowspan = extract_html_attr(attrs, "rowspan")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(1)
        .max(1);

    let mut align = if is_header {
        TextAlign::Center
    } else {
        TextAlign::Left
    };
    if let Some(al) = extract_html_attr(attrs, "align") {
        align = match al.to_ascii_lowercase().as_str() {
            "center" | "middle" => TextAlign::Center,
            "right" => TextAlign::Right,
            "justify" => TextAlign::Justify,
            _ => TextAlign::Left,
        };
    }
    let mut bg_color = extract_html_attr(attrs, "bgcolor")
        .as_deref()
        .and_then(parse_css_hex_or_named_rgb);
    let mut text_color = None;
    let mut bold = is_header
        || find_case_insensitive(inner_html, "<b>").is_some()
        || find_case_insensitive(inner_html, "<strong>").is_some();
    let mut italic = find_case_insensitive(inner_html, "<i>").is_some()
        || find_case_insensitive(inner_html, "<em>").is_some();

    if let Some(style_str) = extract_html_attr(attrs, "style") {
        for decl in style_str.split(';') {
            if let Some(colon) = decl.find(':') {
                let prop = decl[..colon].trim().to_ascii_lowercase();
                let val = decl[colon + 1..].trim();
                match prop.as_str() {
                    "background-color" | "background" => {
                        if let Some(c) = parse_css_hex_or_named_rgb(val) {
                            bg_color = Some(c);
                        }
                    }
                    "color" => {
                        if let Some(c) = parse_css_hex_or_named_rgb(val) {
                            text_color = Some(c);
                        }
                    }
                    "font-weight" => {
                        let vl = val.to_ascii_lowercase();
                        if vl == "bold" || vl == "700" || vl == "800" || vl == "900" {
                            bold = true;
                        }
                    }
                    "font-style" => {
                        if val.eq_ignore_ascii_case("italic") {
                            italic = true;
                        }
                    }
                    "text-align" => {
                        align = match val.to_ascii_lowercase().as_str() {
                            "center" => TextAlign::Center,
                            "right" | "end" => TextAlign::Right,
                            "justify" => TextAlign::Justify,
                            _ => TextAlign::Left,
                        };
                    }
                    _ => {}
                }
            }
        }
    }

    let text = strip_html_tags_and_entities(inner_html);
    ParsedHtmlTableCell {
        text,
        colspan,
        rowspan,
        is_header,
        bold,
        italic,
        align,
        bg_color,
        text_color,
    }
}

fn strip_html_tags_and_entities(src: &str) -> String {
    let mut raw = String::with_capacity(src.len());
    let bytes = src.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            let end = match src[i..].find('>') {
                Some(off) => i + off,
                None => break,
            };
            let tag = src[i + 1..end].trim().to_ascii_lowercase();
            if tag.starts_with("br") || tag == "/p" || tag == "/div" || tag == "/li" {
                raw.push('\n');
            }
            i = end + 1;
        } else {
            let next_lt = src[i..].find('<').map(|o| i + o).unwrap_or(bytes.len());
            raw.push_str(&src[i..next_lt]);
            i = next_lt;
        }
    }
    let decoded = decode_basic_html_entities(&raw);
    let lines: Vec<String> = decoded
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty())
        .collect();
    lines.join("\n")
}

fn decode_basic_html_entities(s: &str) -> String {
    s.replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
}

impl PresentationSession {
    pub fn add_table_row(
        &mut self,
        slide_index: usize,
        table_shape_id: u32,
        row_height: Emu,
        cell_texts: &[String],
    ) -> Result<usize, EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        let new_row_idx = {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            let tbl = find_tbl_mut(sp_tree, table_shape_id)?;
            let col_count = tbl
                .find_child("tblGrid")
                .map(|g| {
                    g.child_elements()
                        .filter(|c| c.local_name() == "gridCol")
                        .count()
                })
                .unwrap_or(0)
                .max(1);
            let existing_rows = tbl
                .child_elements()
                .filter(|c| c.local_name() == "tr")
                .count();
            let mut tr = XmlElement::new("a:tr");
            tr.set_attr("h", row_height.0.max(91_440).to_string());
            for ci in 0..col_count {
                let txt = cell_texts.get(ci).map(|s| s.as_str()).unwrap_or("");
                tr.children.push(XmlNode::Element(build_empty_tc_xml(txt)));
            }
            tbl.children.push(XmlNode::Element(tr));
            if let Some(gf) = find_shape_recursive_mut(sp_tree, table_shape_id) {
                sync_gf_extent_from_tbl(gf);
            }
            existing_rows
        };
        let mut tx = PartTransaction::new();
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(new_row_idx)
    }

    pub fn remove_table_row(
        &mut self,
        slide_index: usize,
        table_shape_id: u32,
        row_index: usize,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            let tbl = find_tbl_mut(sp_tree, table_shape_id)?;
            let mut tr_indices = Vec::new();
            for (idx, n) in tbl.children.iter().enumerate() {
                if let XmlNode::Element(el) = n {
                    if el.local_name() == "tr" {
                        tr_indices.push(idx);
                    }
                }
            }
            if tr_indices.len() <= 1 || row_index >= tr_indices.len() {
                return Err(EngineError::MissingStructure(
                    "cannot remove last or out-of-range table row",
                ));
            }
            tbl.children.remove(tr_indices[row_index]);
            if let Some(gf) = find_shape_recursive_mut(sp_tree, table_shape_id) {
                sync_gf_extent_from_tbl(gf);
            }
        }
        let mut tx = PartTransaction::new();
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn add_table_column(
        &mut self,
        slide_index: usize,
        table_shape_id: u32,
        col_width: Emu,
        cell_texts: &[String],
    ) -> Result<usize, EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        let new_col_idx = {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            let tbl = find_tbl_mut(sp_tree, table_shape_id)?;
            let mut col_idx = 0usize;
            if let Some(grid) = tbl.find_child_mut("tblGrid") {
                col_idx = grid
                    .child_elements()
                    .filter(|c| c.local_name() == "gridCol")
                    .count();
                let mut gc = XmlElement::new("a:gridCol");
                gc.set_attr("w", col_width.0.max(91_440).to_string());
                grid.children.push(XmlNode::Element(gc));
            }
            let mut r_ord = 0usize;
            for node in &mut tbl.children {
                if let XmlNode::Element(tr) = node {
                    if tr.local_name() == "tr" {
                        let txt = cell_texts.get(r_ord).map(|s| s.as_str()).unwrap_or("");
                        tr.children.push(XmlNode::Element(build_empty_tc_xml(txt)));
                        r_ord += 1;
                    }
                }
            }
            if let Some(gf) = find_shape_recursive_mut(sp_tree, table_shape_id) {
                sync_gf_extent_from_tbl(gf);
            }
            col_idx
        };
        let mut tx = PartTransaction::new();
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(new_col_idx)
    }

    pub fn remove_table_column(
        &mut self,
        slide_index: usize,
        table_shape_id: u32,
        col_index: usize,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            let tbl = find_tbl_mut(sp_tree, table_shape_id)?;
            if let Some(grid) = tbl.find_child_mut("tblGrid") {
                let mut gc_pos = Vec::new();
                for (i, n) in grid.children.iter().enumerate() {
                    if let XmlNode::Element(el) = n {
                        if el.local_name() == "gridCol" {
                            gc_pos.push(i);
                        }
                    }
                }
                if gc_pos.len() <= 1 || col_index >= gc_pos.len() {
                    return Err(EngineError::MissingStructure(
                        "cannot remove last or out-of-range table column",
                    ));
                }
                grid.children.remove(gc_pos[col_index]);
            }
            for node in &mut tbl.children {
                if let XmlNode::Element(tr) = node {
                    if tr.local_name() == "tr" {
                        let mut tc_pos = Vec::new();
                        for (i, n) in tr.children.iter().enumerate() {
                            if let XmlNode::Element(el) = n {
                                if el.local_name() == "tc" {
                                    tc_pos.push(i);
                                }
                            }
                        }
                        if col_index < tc_pos.len() {
                            tr.children.remove(tc_pos[col_index]);
                        }
                    }
                }
            }
            if let Some(gf) = find_shape_recursive_mut(sp_tree, table_shape_id) {
                sync_gf_extent_from_tbl(gf);
            }
        }
        let mut tx = PartTransaction::new();
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn merge_table_cells_dom(
        &mut self,
        slide_index: usize,
        table_shape_id: u32,
        start_row: usize,
        start_col: usize,
        end_row: usize,
        end_col: usize,
    ) -> Result<(), EngineError> {
        let r0 = start_row.min(end_row);
        let r1 = start_row.max(end_row);
        let c0 = start_col.min(end_col);
        let c1 = start_col.max(end_col);
        let row_span = r1 - r0 + 1;
        let grid_span = c1 - c0 + 1;
        if row_span == 1 && grid_span == 1 {
            return Ok(());
        }

        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            let tbl = find_tbl_mut(sp_tree, table_shape_id)?;
            let mut r_idx = 0usize;
            for node in &mut tbl.children {
                if let XmlNode::Element(tr) = node {
                    if tr.local_name() != "tr" {
                        continue;
                    }
                    if r_idx >= r0 && r_idx <= r1 {
                        let mut c_idx = 0usize;
                        for cnode in &mut tr.children {
                            if let XmlNode::Element(tc) = cnode {
                                if tc.local_name() != "tc" {
                                    continue;
                                }
                                if c_idx >= c0 && c_idx <= c1 {
                                    remove_attr_by_local(tc, "rowSpan");
                                    remove_attr_by_local(tc, "gridSpan");
                                    remove_attr_by_local(tc, "vMerge");
                                    remove_attr_by_local(tc, "hMerge");
                                    if r_idx == r0 && c_idx == c0 {
                                        if row_span > 1 {
                                            tc.set_attr("rowSpan", row_span.to_string());
                                        }
                                        if grid_span > 1 {
                                            tc.set_attr("gridSpan", grid_span.to_string());
                                        }
                                    } else {
                                        if r_idx > r0 && c_idx == c0 && grid_span > 1 {
                                            tc.set_attr("gridSpan", grid_span.to_string());
                                        }
                                        if r_idx > r0 {
                                            tc.set_attr("vMerge", "1");
                                        }
                                        if c_idx > c0 {
                                            tc.set_attr("hMerge", "1");
                                        }
                                    }
                                }
                                c_idx += 1;
                            }
                        }
                    }
                    r_idx += 1;
                }
            }
        }
        let mut tx = PartTransaction::new();
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn split_table_cell_dom(
        &mut self,
        slide_index: usize,
        table_shape_id: u32,
        anchor_row: usize,
        anchor_col: usize,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            let tbl = find_tbl_mut(sp_tree, table_shape_id)?;
            let mut row_span = 1usize;
            let mut grid_span = 1usize;
            let mut r_idx = 0usize;
            for node in &tbl.children {
                if let XmlNode::Element(tr) = node {
                    if tr.local_name() == "tr" {
                        if r_idx == anchor_row {
                            if let Some(tc) = tr
                                .child_elements()
                                .filter(|e| e.local_name() == "tc")
                                .nth(anchor_col)
                            {
                                row_span = tc.attr_u32("rowSpan").unwrap_or(1).max(1) as usize;
                                grid_span = tc.attr_u32("gridSpan").unwrap_or(1).max(1) as usize;
                            }
                            break;
                        }
                        r_idx += 1;
                    }
                }
            }
            let r1 = anchor_row + row_span - 1;
            let c1 = anchor_col + grid_span - 1;
            let mut r_cur = 0usize;
            for node in &mut tbl.children {
                if let XmlNode::Element(tr) = node {
                    if tr.local_name() != "tr" {
                        continue;
                    }
                    if r_cur >= anchor_row && r_cur <= r1 {
                        let mut c_cur = 0usize;
                        for cnode in &mut tr.children {
                            if let XmlNode::Element(tc) = cnode {
                                if tc.local_name() != "tc" {
                                    continue;
                                }
                                if c_cur >= anchor_col && c_cur <= c1 {
                                    remove_attr_by_local(tc, "rowSpan");
                                    remove_attr_by_local(tc, "gridSpan");
                                    remove_attr_by_local(tc, "vMerge");
                                    remove_attr_by_local(tc, "hMerge");
                                }
                                c_cur += 1;
                            }
                        }
                    }
                    r_cur += 1;
                }
            }
        }
        let mut tx = PartTransaction::new();
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn set_table_cell_borders(
        &mut self,
        slide_index: usize,
        table_shape_id: u32,
        row: usize,
        col: usize,
        borders: &TableCellBorderBox,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            let tbl = find_tbl_mut(sp_tree, table_shape_id)?;
            let tr = tbl
                .children
                .iter_mut()
                .filter_map(|n| match n {
                    XmlNode::Element(el) if el.local_name() == "tr" => Some(el),
                    _ => None,
                })
                .nth(row)
                .ok_or(EngineError::MissingStructure("table row out of range"))?;
            let tc = tr
                .children
                .iter_mut()
                .filter_map(|n| match n {
                    XmlNode::Element(el) if el.local_name() == "tc" => Some(el),
                    _ => None,
                })
                .nth(col)
                .ok_or(EngineError::MissingStructure("table col out of range"))?;

            if tc.find_child("tcPr").is_none() {
                tc.children
                    .push(XmlNode::Element(XmlElement::new("a:tcPr")));
            }
            if let Some(tc_pr) = tc.find_child_mut("tcPr") {
                tc_pr.children.retain(|n| match n {
                    XmlNode::Element(e) => !matches!(
                        e.local_name(),
                        "lnL" | "lnR" | "lnT" | "lnB" | "lnTlToBr" | "lnBlToTr"
                    ),
                    XmlNode::Text(_) => true,
                });
                if let Some(ref s) = borders.left {
                    tc_pr
                        .children
                        .push(XmlNode::Element(build_border_ln_xml("a:lnL", s)));
                }
                if let Some(ref s) = borders.right {
                    tc_pr
                        .children
                        .push(XmlNode::Element(build_border_ln_xml("a:lnR", s)));
                }
                if let Some(ref s) = borders.top {
                    tc_pr
                        .children
                        .push(XmlNode::Element(build_border_ln_xml("a:lnT", s)));
                }
                if let Some(ref s) = borders.bottom {
                    tc_pr
                        .children
                        .push(XmlNode::Element(build_border_ln_xml("a:lnB", s)));
                }
                if let Some(ref s) = borders.diag_top_left_to_bottom_right {
                    tc_pr
                        .children
                        .push(XmlNode::Element(build_border_ln_xml("a:lnTlToBr", s)));
                }
                if let Some(ref s) = borders.diag_bottom_left_to_top_right {
                    tc_pr
                        .children
                        .push(XmlNode::Element(build_border_ln_xml("a:lnBlToTr", s)));
                }
                canonicalize_ooxml_element(tc_pr);
            }
        }
        let mut tx = PartTransaction::new();
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn import_html_table_to_slides(
        &mut self,
        html: &str,
        opts: &HtmlTableImportOpts,
    ) -> Result<Vec<(usize, u32)>, EngineError> {
        let parsed_rows = parse_html_table_rows(html);
        if parsed_rows.is_empty() {
            return Ok(Vec::new());
        }
        let max_cols = parsed_rows
            .iter()
            .map(|(_, cells)| cells.iter().map(|c| c.colspan).sum::<usize>())
            .max()
            .unwrap_or(1)
            .max(1);

        let total_rows = parsed_rows.len();
        let mut occupied = vec![vec![false; max_cols]; total_rows];
        let mut grid_cells: Vec<Vec<TableCellSpec>> = (0..total_rows)
            .map(|_| (0..max_cols).map(|_| TableCellSpec::default()).collect())
            .collect();
        let mut is_header_row_vec = vec![false; total_rows];

        for (r_idx, (is_hdr_row, cells)) in parsed_rows.iter().enumerate() {
            is_header_row_vec[r_idx] = *is_hdr_row;
            let mut c_cursor = 0usize;
            for cell in cells {
                while c_cursor < max_cols && occupied[r_idx][c_cursor] {
                    c_cursor += 1;
                }
                if c_cursor >= max_cols {
                    break;
                }
                let cs = cell.colspan.min(max_cols - c_cursor).max(1);
                let rs = cell.rowspan.min(total_rows - r_idx).max(1);
                for dr in 0..rs {
                    for dc in 0..cs {
                        occupied[r_idx + dr][c_cursor + dc] = true;
                        if dr > 0 || dc > 0 {
                            grid_cells[r_idx + dr][c_cursor + dc].v_merge = dr > 0;
                            grid_cells[r_idx + dr][c_cursor + dc].h_merge = dc > 0;
                            if dr > 0 && dc == 0 && cs > 1 {
                                grid_cells[r_idx + dr][c_cursor + dc].grid_span = cs as u16;
                            }
                        }
                    }
                }
                let spec_cell = TableCellSpec {
                    text: cell.text.clone(),
                    fill: cell.bg_color.or({
                        if *is_hdr_row || cell.is_header {
                            Some(opts.header_fill)
                        } else {
                            None
                        }
                    }),
                    text_color: cell.text_color.or({
                        if *is_hdr_row || cell.is_header {
                            Some(RgbColor::WHITE)
                        } else {
                            None
                        }
                    }),
                    font_size_hundredths_pt: Some(if *is_hdr_row || cell.is_header {
                        1200
                    } else {
                        1100
                    }),
                    bold: Some(cell.bold || *is_hdr_row || cell.is_header),
                    align: Some(cell.align),
                    anchor: Some(TextAnchor::Middle),
                    grid_span: cs as u16,
                    row_span: rs as u16,
                    h_merge: false,
                    v_merge: false,
                };
                grid_cells[r_idx][c_cursor] = spec_cell;
                c_cursor += cs;
            }
        }

        let header_count = if opts.repeat_header_rows {
            is_header_row_vec
                .iter()
                .take_while(|&&h| h)
                .count()
                .min(total_rows.saturating_sub(1))
        } else {
            0
        };
        let header_slice: Vec<Vec<TableCellSpec>> = grid_cells[..header_count].to_vec();
        let body_slice = &grid_cells[header_count..];

        let row_h = opts.default_row_height.0.max(182_880);
        let max_rows_per_slide =
            ((opts.max_height_per_slide.0 / row_h) as usize).max(header_count + 1);
        let body_budget = (max_rows_per_slide - header_count).max(1);
        let col_w = Emu((opts.width.0 / (max_cols as i64)).max(182_880));

        let mut created = Vec::new();
        let chunks: Vec<&[Vec<TableCellSpec>]> = if body_slice.is_empty() {
            vec![&[]]
        } else {
            body_slice.chunks(body_budget).collect()
        };

        for chunk in chunks {
            let s_idx = self.add_slide(opts.layout_number)?;
            let shape_id = self.next_shape_id_on_slide(s_idx)?;
            let mut page_cells = Vec::with_capacity(header_slice.len() + chunk.len());
            page_cells.extend(header_slice.iter().cloned());
            page_cells.extend(chunk.iter().cloned());
            let page_rows = page_cells.len();

            let mut flags = TableFlags::default();
            if header_count > 0 {
                flags.set(TableFlags::FIRST_ROW, true);
            }
            flags.set(TableFlags::BAND_ROW, true);

            let flat_cells: Vec<TableCellSpec> = page_cells.into_iter().flatten().collect();
            let tspec = TableSpec {
                name: format!("Imported HTML Table {}", shape_id),
                x: opts.x,
                y: opts.y,
                table_flags: flags,
                style_id: Some("{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}".to_string()),
                col_widths: vec![col_w; max_cols],
                row_heights: vec![Emu(row_h); page_rows],
                cells: flat_cells,
            };
            self.apply(EditCommand::AddTable {
                slide_index: s_idx,
                shape_id,
                spec: tspec,
            })?;
            created.push((s_idx, shape_id));
        }

        Ok(created)
    }
}
