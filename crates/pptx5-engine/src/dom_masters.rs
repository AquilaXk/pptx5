use crate::{
    append_slide_relationship, find_related_by_suffix, read_rels_map, Emu, EngineError,
    PartTransaction, PresentationSession, RgbColor, UndoEntry,
};
use pptx5_model::{parse_color_map, ThemePalette};
use pptx5_opc::{rels_path_for, OpcError, OpcPackage};
use pptx5_xml::{
    canonicalize_ooxml_element, parse_xml, serialize_xml, XmlDocument, XmlElement, XmlNode,
};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardSlideLayoutKind {
    TitleSlide,
    TitleAndContent,
    SectionHeader,
    TwoContent,
    Comparison,
    TitleOnly,
    Blank,
    ContentWithCaption,
    PictureWithCaption,
    TitleAndVerticalText,
    VerticalTitleAndText,
}

impl StandardSlideLayoutKind {
    pub fn ooxml_type_code(self) -> &'static str {
        match self {
            Self::TitleSlide => "title",
            Self::TitleAndContent => "obj",
            Self::SectionHeader => "secHead",
            Self::TwoContent => "twoObj",
            Self::Comparison => "twoTxTwoObj",
            Self::TitleOnly => "titleOnly",
            Self::Blank => "blank",
            Self::ContentWithCaption => "objTx",
            Self::PictureWithCaption => "picTx",
            Self::TitleAndVerticalText => "vertTx",
            Self::VerticalTitleAndText => "vertTitleAndTx",
        }
    }

    pub fn default_display_name(self) -> &'static str {
        match self {
            Self::TitleSlide => "Title Slide",
            Self::TitleAndContent => "Title and Content",
            Self::SectionHeader => "Section Header",
            Self::TwoContent => "Two Content",
            Self::Comparison => "Comparison",
            Self::TitleOnly => "Title Only",
            Self::Blank => "Blank",
            Self::ContentWithCaption => "Content with Caption",
            Self::PictureWithCaption => "Picture with Caption",
            Self::TitleAndVerticalText => "Title and Vertical Text",
            Self::VerticalTitleAndText => "Vertical Title and Text",
        }
    }

    pub fn from_ooxml_type_code(code: &str) -> Option<Self> {
        match code.trim() {
            "title" => Some(Self::TitleSlide),
            "obj" => Some(Self::TitleAndContent),
            "secHead" => Some(Self::SectionHeader),
            "twoObj" => Some(Self::TwoContent),
            "twoTxTwoObj" => Some(Self::Comparison),
            "titleOnly" => Some(Self::TitleOnly),
            "blank" => Some(Self::Blank),
            "objTx" => Some(Self::ContentWithCaption),
            "picTx" => Some(Self::PictureWithCaption),
            "vertTx" => Some(Self::TitleAndVerticalText),
            "vertTitleAndTx" => Some(Self::VerticalTitleAndText),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutPlaceholderSlot {
    pub shape_id: u32,
    pub shape_name: String,
    pub ph_type: String,
    pub ph_idx: u32,
    pub orient: Option<String>,
    pub sz_hint: Option<String>,
    pub x: Option<Emu>,
    pub y: Option<Emu>,
    pub cx: Option<Emu>,
    pub cy: Option<Emu>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlideLayoutInfo {
    pub layout_index: usize,
    pub master_index: usize,
    pub part_path: String,
    pub master_part_path: String,
    pub name: String,
    pub layout_type: Option<String>,
    pub preserve: bool,
    pub show_master_shapes: bool,
    pub placeholders: Vec<LayoutPlaceholderSlot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlideMasterInfo {
    pub master_index: usize,
    pub master_id: u64,
    pub part_path: String,
    pub theme_part_path: Option<String>,
    pub theme_name: String,
    pub major_latin_font: String,
    pub minor_latin_font: String,
    pub color_map: BTreeMap<String, String>,
    pub layout_part_paths: Vec<String>,
    pub placeholders: Vec<LayoutPlaceholderSlot>,
}

#[derive(Debug, Clone)]
pub struct CustomThemePaletteSpec {
    pub name: String,
    pub dk1: RgbColor,
    pub lt1: RgbColor,
    pub dk2: RgbColor,
    pub lt2: RgbColor,
    pub accent1: RgbColor,
    pub accent2: RgbColor,
    pub accent3: RgbColor,
    pub accent4: RgbColor,
    pub accent5: RgbColor,
    pub accent6: RgbColor,
    pub hlink: RgbColor,
    pub fol_hlink: RgbColor,
    pub major_latin_font: String,
    pub minor_latin_font: String,
}

impl Default for CustomThemePaletteSpec {
    fn default() -> Self {
        Self {
            name: "CleanRoom Corporate".to_string(),
            dk1: RgbColor { r: 0x0F, g: 0x17, b: 0x2A },
            lt1: RgbColor::WHITE,
            dk2: RgbColor { r: 0x33, g: 0x41, b: 0x55 },
            lt2: RgbColor { r: 0xF1, g: 0xF5, b: 0xF9 },
            accent1: RgbColor { r: 0x25, g: 0x63, b: 0xEB },
            accent2: RgbColor { r: 0xEA, g: 0x58, b: 0x0C },
            accent3: RgbColor { r: 0x05, g: 0x96, b: 0x69 },
            accent4: RgbColor { r: 0xD9, g: 0x77, b: 0x06 },
            accent5: RgbColor { r: 0x7C, g: 0x3A, b: 0xED },
            accent6: RgbColor { r: 0xDB, g: 0x27, b: 0x77 },
            hlink: RgbColor { r: 0x1D, g: 0x4E, b: 0xD8 },
            fol_hlink: RgbColor { r: 0x6D, g: 0x28, b: 0xD9 },
            major_latin_font: "Calibri Light".to_string(),
            minor_latin_font: "Calibri".to_string(),
        }
    }
}

pub(crate) fn extract_placeholder_slots_from_doc(doc: &XmlDocument) -> Vec<LayoutPlaceholderSlot> {
    let mut slots = Vec::new();
    let sp_tree = match doc.root.find_child("cSld").and_then(|c| c.find_child("spTree")) {
        Some(t) => t,
        None => return slots,
    };
    for sp in sp_tree.child_elements() {
        let nv_parent = match sp.local_name() {
            "sp" => sp.find_child("nvSpPr"),
            "pic" => sp.find_child("nvPicPr"),
            "graphicFrame" => sp.find_child("nvGraphicFramePr"),
            _ => None,
        };
        let nv_parent = match nv_parent {
            Some(n) => n,
            None => continue,
        };
        let ph_el = match nv_parent.find_child("nvPr").and_then(|np| np.find_child("ph")) {
            Some(p) => p,
            None => continue,
        };
        let cnv = nv_parent.find_child("cNvPr");
        let shape_id = cnv.and_then(|c| c.attr_u32("id")).unwrap_or(0);
        let shape_name = cnv
            .and_then(|c| c.attr("name"))
            .unwrap_or("")
            .to_string();
        let ph_type = ph_el.attr("type").unwrap_or("obj").to_string();
        let ph_idx = ph_el.attr_u32("idx").unwrap_or(0);
        let orient = ph_el.attr("orient").map(|s| s.to_string());
        let sz_hint = ph_el.attr("sz").map(|s| s.to_string());

        let xfrm = sp
            .find_child("spPr")
            .and_then(|pr| pr.find_child("xfrm"))
            .or_else(|| sp.find_child("xfrm"));
        let (x, y) = match xfrm.and_then(|xf| xf.find_child("off")) {
            Some(off) => (off.attr_i64("x").map(Emu), off.attr_i64("y").map(Emu)),
            None => (None, None),
        };
        let (cx, cy) = match xfrm.and_then(|xf| xf.find_child("ext")) {
            Some(ext) => (ext.attr_i64("cx").map(Emu), ext.attr_i64("cy").map(Emu)),
            None => (None, None),
        };

        slots.push(LayoutPlaceholderSlot {
            shape_id,
            shape_name,
            ph_type,
            ph_idx,
            orient,
            sz_hint,
            x,
            y,
            cx,
            cy,
        });
    }
    slots
}

fn read_ordered_master_entries(pkg: &OpcPackage) -> Vec<(u64, String)> {
    let mut out = Vec::new();
    let pres_rels = read_rels_map(pkg, "ppt/presentation.xml");
    if let Ok(pres_str) = pkg.get_part_str("ppt/presentation.xml") {
        if let Ok(pres_doc) = parse_xml(pres_str) {
            if let Some(lst) = pres_doc.root.find_child("sldMasterIdLst") {
                for el in lst.child_elements() {
                    if el.local_name() == "sldMasterId" {
                        let mid = el
                            .attr("id")
                            .and_then(|v| v.parse::<u64>().ok())
                            .unwrap_or(2_147_483_648);
                        if let Some(rid) = el.attr("r:id").or_else(|| el.attr("id")) {
                            if let Some((_, tgt)) = pres_rels.get(rid) {
                                out.push((mid, tgt.clone()));
                            }
                        }
                    }
                }
            }
        }
    }
    if out.is_empty() {
        for (_, (rtype, tgt)) in pres_rels {
            if rtype.ends_with("/slideMaster") {
                out.push((2_147_483_648 + out.len() as u64, tgt));
            }
        }
    }
    out
}

fn read_ordered_layouts_of_master(pkg: &OpcPackage, master_path: &str) -> Vec<String> {
    let mut layouts = Vec::new();
    let m_rels = read_rels_map(pkg, master_path);
    if let Ok(m_str) = pkg.get_part_str(master_path) {
        if let Ok(m_doc) = parse_xml(m_str) {
            if let Some(lst) = m_doc.root.find_child("sldLayoutIdLst") {
                for el in lst.child_elements() {
                    if el.local_name() == "sldLayoutId" {
                        if let Some(rid) = el.attr("r:id") {
                            if let Some((_, tgt)) = m_rels.get(rid) {
                                layouts.push(tgt.clone());
                            }
                        }
                    }
                }
            }
        }
    }
    if layouts.is_empty() {
        for (_, (rtype, tgt)) in m_rels {
            if rtype.ends_with("/slideLayout") {
                layouts.push(tgt);
            }
        }
    }
    layouts
}

fn ensure_override_ct(
    pkg: &OpcPackage,
    tx: &mut PartTransaction,
    part_path: &str,
    mime: &str,
) -> Result<(), EngineError> {
    let ct_path = "[Content_Types].xml";
    let raw = match tx.read_current(pkg, ct_path) {
        Some(b) => b.to_vec(),
        None => return Ok(()),
    };
    let s = std::str::from_utf8(&raw)
        .map_err(|_| EngineError::MissingStructure("non-utf8 [Content_Types].xml"))?;
    let mut doc = parse_xml(s)?;
    let pname = format!("/{}", part_path.trim_start_matches('/'));
    let exists = doc.root.child_elements().any(|el| {
        el.local_name() == "Override"
            && el
                .attr("PartName")
                .map_or(false, |p| p.eq_ignore_ascii_case(&pname))
    });
    if !exists {
        let mut ov = XmlElement::new("Override");
        ov.set_attr("PartName", pname);
        ov.set_attr("ContentType", mime);
        doc.root.children.push(XmlNode::Element(ov));
        tx.write_part(pkg, ct_path, serialize_xml(&doc).into_bytes());
    }
    Ok(())
}

fn build_ph_sp_xml(
    id: u32,
    name: &str,
    ph_type: &str,
    ph_idx: Option<u32>,
    orient: Option<&str>,
    x: i64,
    y: i64,
    cx: i64,
    cy: i64,
) -> XmlElement {
    let mut sp = XmlElement::new("p:sp");
    let mut nv = XmlElement::new("p:nvSpPr");
    let mut cnv = XmlElement::new("p:cNvPr");
    cnv.set_attr("id", id.to_string());
    cnv.set_attr("name", name);
    nv.children.push(XmlNode::Element(cnv));
    let mut cnv_sp = XmlElement::new("p:cNvSpPr");
    let mut locks = XmlElement::new("a:spLocks");
    locks.set_attr("noGrp", "1");
    cnv_sp.children.push(XmlNode::Element(locks));
    nv.children.push(XmlNode::Element(cnv_sp));

    let mut nv_pr = XmlElement::new("p:nvPr");
    let mut ph = XmlElement::new("p:ph");
    if !ph_type.is_empty() {
        ph.set_attr("type", ph_type);
    }
    if let Some(idx_v) = ph_idx {
        if idx_v > 0 {
            ph.set_attr("idx", idx_v.to_string());
        }
    }
    if let Some(or_v) = orient {
        ph.set_attr("orient", or_v);
    }
    nv_pr.children.push(XmlNode::Element(ph));
    nv.children.push(XmlNode::Element(nv_pr));
    sp.children.push(XmlNode::Element(nv));

    let mut sp_pr = XmlElement::new("p:spPr");
    let mut xfrm = XmlElement::new("a:xfrm");
    let mut off = XmlElement::new("a:off");
    off.set_attr("x", x.to_string());
    off.set_attr("y", y.to_string());
    let mut ext = XmlElement::new("a:ext");
    ext.set_attr("cx", cx.to_string());
    ext.set_attr("cy", cy.to_string());
    xfrm.children.push(XmlNode::Element(off));
    xfrm.children.push(XmlNode::Element(ext));
    sp_pr.children.push(XmlNode::Element(xfrm));
    let mut prst = XmlElement::new("a:prstGeom");
    prst.set_attr("prst", "rect");
    prst.children.push(XmlNode::Element(XmlElement::new("a:avLst")));
    sp_pr.children.push(XmlNode::Element(prst));
    sp.children.push(XmlNode::Element(sp_pr));

    let mut tx_body = XmlElement::new("p:txBody");
    let mut body_pr = XmlElement::new("a:bodyPr");
    if orient == Some("vert") {
        body_pr.set_attr("vert", "eaVert");
    }
    tx_body.children.push(XmlNode::Element(body_pr));
    tx_body
        .children
        .push(XmlNode::Element(XmlElement::new("a:lstStyle")));
    let mut p = XmlElement::new("a:p");
    let mut end_rpr = XmlElement::new("a:endParaRPr");
    end_rpr.set_attr("lang", "en-US");
    p.children.push(XmlNode::Element(end_rpr));
    tx_body.children.push(XmlNode::Element(p));
    sp.children.push(XmlNode::Element(tx_body));

    canonicalize_ooxml_element(&mut sp);
    sp
}

fn standard_layout_placeholder_elements(
    kind: StandardSlideLayoutKind,
    slide_w: i64,
    slide_h: i64,
) -> Vec<XmlElement> {
    let margin_x = (slide_w / 14).max(457_200);
    let margin_top = (slide_h / 12).max(365_760);
    let usable_w = (slide_w - margin_x * 2).max(914_400);
    let title_h = (slide_h / 6).max(822_960);
    let body_y = margin_top + title_h + 182_880;
    let footer_reserve = (slide_h / 10).max(457_200);
    let body_h = (slide_h - body_y - footer_reserve).max(914_400);
    let gap = 228_600i64;
    let col_w = ((usable_w - gap) / 2).max(457_200);

    let mut out = Vec::new();
    match kind {
        StandardSlideLayoutKind::Blank => {}
        StandardSlideLayoutKind::TitleOnly => {
            out.push(build_ph_sp_xml(
                2,
                "Title 1",
                "title",
                None,
                None,
                margin_x,
                margin_top,
                usable_w,
                title_h,
            ));
        }
        StandardSlideLayoutKind::TitleSlide => {
            let cy_title = (slide_h * 3 / 10).max(1_143_000);
            let y_title = (slide_h * 3 / 10).max(margin_top);
            out.push(build_ph_sp_xml(
                2,
                "Title 1",
                "ctrTitle",
                None,
                None,
                margin_x,
                y_title,
                usable_w,
                cy_title,
            ));
            out.push(build_ph_sp_xml(
                3,
                "Subtitle 2",
                "subTitle",
                Some(1),
                None,
                margin_x + usable_w / 10,
                y_title + cy_title + 182_880,
                usable_w * 4 / 5,
                (slide_h / 5).max(822_960),
            ));
        }
        StandardSlideLayoutKind::TitleAndContent => {
            out.push(build_ph_sp_xml(
                2,
                "Title 1",
                "title",
                None,
                None,
                margin_x,
                margin_top,
                usable_w,
                title_h,
            ));
            out.push(build_ph_sp_xml(
                3,
                "Content Placeholder 2",
                "obj",
                Some(1),
                None,
                margin_x,
                body_y,
                usable_w,
                body_h,
            ));
        }
        StandardSlideLayoutKind::SectionHeader => {
            let y_hdr = (slide_h * 2 / 5).max(margin_top);
            out.push(build_ph_sp_xml(
                2,
                "Title 1",
                "title",
                None,
                None,
                margin_x,
                y_hdr,
                usable_w,
                title_h,
            ));
            out.push(build_ph_sp_xml(
                3,
                "Text Placeholder 2",
                "body",
                Some(1),
                None,
                margin_x,
                y_hdr + title_h + 137_160,
                usable_w,
                (slide_h / 4).max(731_520),
            ));
        }
        StandardSlideLayoutKind::TwoContent => {
            out.push(build_ph_sp_xml(
                2,
                "Title 1",
                "title",
                None,
                None,
                margin_x,
                margin_top,
                usable_w,
                title_h,
            ));
            out.push(build_ph_sp_xml(
                3,
                "Content Placeholder 2",
                "obj",
                Some(1),
                None,
                margin_x,
                body_y,
                col_w,
                body_h,
            ));
            out.push(build_ph_sp_xml(
                4,
                "Content Placeholder 3",
                "obj",
                Some(2),
                None,
                margin_x + col_w + gap,
                body_y,
                col_w,
                body_h,
            ));
        }
        StandardSlideLayoutKind::Comparison => {
            let sub_h = (body_h / 6).max(411_480);
            let sub_body_y = body_y + sub_h + 91_440;
            let sub_body_h = (body_h - sub_h - 91_440).max(457_200);
            out.push(build_ph_sp_xml(
                2,
                "Title 1",
                "title",
                None,
                None,
                margin_x,
                margin_top,
                usable_w,
                title_h,
            ));
            out.push(build_ph_sp_xml(
                3,
                "Text Placeholder 2",
                "body",
                Some(1),
                None,
                margin_x,
                body_y,
                col_w,
                sub_h,
            ));
            out.push(build_ph_sp_xml(
                4,
                "Content Placeholder 3",
                "obj",
                Some(2),
                None,
                margin_x,
                sub_body_y,
                col_w,
                sub_body_h,
            ));
            out.push(build_ph_sp_xml(
                5,
                "Text Placeholder 4",
                "body",
                Some(3),
                None,
                margin_x + col_w + gap,
                body_y,
                col_w,
                sub_h,
            ));
            out.push(build_ph_sp_xml(
                6,
                "Content Placeholder 5",
                "obj",
                Some(4),
                None,
                margin_x + col_w + gap,
                sub_body_y,
                col_w,
                sub_body_h,
            ));
        }
        StandardSlideLayoutKind::ContentWithCaption => {
            let cap_w = (usable_w / 3).max(914_400);
            let obj_w = (usable_w - cap_w - gap).max(914_400);
            out.push(build_ph_sp_xml(
                2,
                "Title 1",
                "title",
                None,
                None,
                margin_x,
                margin_top,
                cap_w,
                title_h,
            ));
            out.push(build_ph_sp_xml(
                3,
                "Content Placeholder 2",
                "obj",
                Some(1),
                None,
                margin_x + cap_w + gap,
                margin_top,
                obj_w,
                title_h + body_h + 182_880,
            ));
            out.push(build_ph_sp_xml(
                4,
                "Text Placeholder 3",
                "body",
                Some(2),
                None,
                margin_x,
                body_y,
                cap_w,
                body_h,
            ));
        }
        StandardSlideLayoutKind::PictureWithCaption => {
            let pic_h = (body_h * 3 / 4).max(1_371_600);
            let cap_h = (body_h - pic_h - 137_160).max(457_200);
            out.push(build_ph_sp_xml(
                2,
                "Title 1",
                "title",
                None,
                None,
                margin_x,
                margin_top,
                usable_w,
                title_h,
            ));
            out.push(build_ph_sp_xml(
                3,
                "Picture Placeholder 2",
                "pic",
                Some(1),
                None,
                margin_x,
                body_y,
                usable_w,
                pic_h,
            ));
            out.push(build_ph_sp_xml(
                4,
                "Text Placeholder 3",
                "body",
                Some(2),
                None,
                margin_x,
                body_y + pic_h + 137_160,
                usable_w,
                cap_h,
            ));
        }
        StandardSlideLayoutKind::TitleAndVerticalText => {
            out.push(build_ph_sp_xml(
                2,
                "Title 1",
                "title",
                None,
                None,
                margin_x,
                margin_top,
                usable_w,
                title_h,
            ));
            out.push(build_ph_sp_xml(
                3,
                "Vertical Text Placeholder 2",
                "body",
                Some(1),
                Some("vert"),
                margin_x,
                body_y,
                usable_w,
                body_h,
            ));
        }
        StandardSlideLayoutKind::VerticalTitleAndText => {
            let vtitle_w = (usable_w / 5).max(914_400);
            let vbody_w = (usable_w - vtitle_w - gap).max(914_400);
            let full_h = title_h + body_h + 182_880;
            out.push(build_ph_sp_xml(
                2,
                "Vertical Title 1",
                "title",
                None,
                Some("vert"),
                margin_x + vbody_w + gap,
                margin_top,
                vtitle_w,
                full_h,
            ));
            out.push(build_ph_sp_xml(
                3,
                "Vertical Text Placeholder 2",
                "body",
                Some(1),
                Some("vert"),
                margin_x,
                margin_top,
                vbody_w,
                full_h,
            ));
        }
    }
    out
}

impl PresentationSession {
    pub fn slide_masters(&self) -> Vec<SlideMasterInfo> {
        let entries = read_ordered_master_entries(&self.package);
        let mut infos = Vec::with_capacity(entries.len());
        for (m_idx, (master_id, master_path)) in entries.into_iter().enumerate() {
            let m_rels = read_rels_map(&self.package, &master_path);
            let theme_part_path = find_related_by_suffix(&m_rels, "/theme");
            let mut theme_name = String::new();
            let mut major_latin_font = "Calibri Light".to_string();
            let mut minor_latin_font = "Calibri".to_string();
            if let Some(ref tp) = theme_part_path {
                if let Ok(t_xml) = self.package.get_part_str(tp) {
                    if let Ok(t_doc) = parse_xml(t_xml) {
                        theme_name = t_doc.root.attr("name").unwrap_or("").to_string();
                        let parsed_theme = ThemePalette::from_theme_xml(&t_doc.root);
                        if !parsed_theme.major_font.is_empty() {
                            major_latin_font = parsed_theme.major_font;
                        }
                        if !parsed_theme.minor_font.is_empty() {
                            minor_latin_font = parsed_theme.minor_font;
                        }
                    }
                }
            }
            let (color_map, placeholders) = match self
                .package
                .get_part_str(&master_path)
                .ok()
                .and_then(|s| parse_xml(s).ok())
            {
                Some(m_doc) => (
                    parse_color_map(m_doc.root.find_child("clrMap")),
                    extract_placeholder_slots_from_doc(&m_doc),
                ),
                None => (BTreeMap::new(), Vec::new()),
            };
            let layout_part_paths = read_ordered_layouts_of_master(&self.package, &master_path);
            infos.push(SlideMasterInfo {
                master_index: m_idx,
                master_id,
                part_path: master_path,
                theme_part_path,
                theme_name,
                major_latin_font,
                minor_latin_font,
                color_map,
                layout_part_paths,
                placeholders,
            });
        }
        infos
    }

    pub fn slide_layouts(&self) -> Vec<SlideLayoutInfo> {
        let masters = self.slide_masters();
        let mut all = Vec::new();
        for master in &masters {
            for l_path in &master.layout_part_paths {
                if let Some(info) =
                    self.parse_single_layout_info(all.len(), master.master_index, &master.part_path, l_path)
                {
                    all.push(info);
                }
            }
        }
        all
    }

    pub fn slide_layouts_for_master(&self, master_index: usize) -> Vec<SlideLayoutInfo> {
        self.slide_layouts()
            .into_iter()
            .filter(|l| l.master_index == master_index)
            .collect()
    }

    pub fn layout_by_name(&self, layout_name: &str) -> Option<SlideLayoutInfo> {
        let wanted = layout_name.trim();
        self.slide_layouts().into_iter().find(|l| {
            l.name.eq_ignore_ascii_case(wanted)
                || l.layout_type
                    .as_deref()
                    .map_or(false, |t| t.eq_ignore_ascii_case(wanted))
        })
    }

    pub fn slide_layout_of_slide(&self, slide_index: usize) -> Result<Option<SlideLayoutInfo>, EngineError> {
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;
        let s_rels = read_rels_map(&self.package, slide_path);
        let l_path = match find_related_by_suffix(&s_rels, "/slideLayout") {
            Some(p) => p,
            None => return Ok(None),
        };
        Ok(self
            .slide_layouts()
            .into_iter()
            .find(|l| l.part_path == l_path))
    }

    fn parse_single_layout_info(
        &self,
        global_idx: usize,
        master_index: usize,
        master_part_path: &str,
        layout_path: &str,
    ) -> Option<SlideLayoutInfo> {
        let raw = self.package.get_part_str(layout_path).ok()?;
        let doc = parse_xml(raw).ok()?;
        let layout_type = doc.root.attr("type").map(|s| s.to_string());
        let preserve = doc.root.attr_bool("preserve").unwrap_or(false);
        let show_master_shapes = doc.root.attr_bool("showMasterSp").unwrap_or(true);
        let name = doc
            .root
            .find_child("cSld")
            .and_then(|c| c.attr("name"))
            .unwrap_or("")
            .to_string();
        let placeholders = extract_placeholder_slots_from_doc(&doc);
        Some(SlideLayoutInfo {
            layout_index: global_idx,
            master_index,
            part_path: layout_path.to_string(),
            master_part_path: master_part_path.to_string(),
            name,
            layout_type,
            preserve,
            show_master_shapes,
            placeholders,
        })
    }

    pub fn create_standard_slide_layout(
        &mut self,
        master_index: usize,
        kind: StandardSlideLayoutKind,
        custom_name: Option<&str>,
    ) -> Result<SlideLayoutInfo, EngineError> {
        self.flush_dirty_slide_docs();
        let masters = self.slide_masters();
        let target_master = masters
            .get(master_index)
            .ok_or(EngineError::MissingStructure("master_index out of bounds"))?
            .clone();

        let mut tx = PartTransaction::new();
        let mut layout_num = 1usize;
        while tx
            .read_current(
                &self.package,
                &format!("ppt/slideLayouts/slideLayout{}.xml", layout_num),
            )
            .is_some()
        {
            layout_num += 1;
        }
        let layout_path = format!("ppt/slideLayouts/slideLayout{}.xml", layout_num);
        let display_name = custom_name.unwrap_or_else(|| kind.default_display_name());

        let mut root = XmlElement::new("p:sldLayout");
        root.set_attr(
            "xmlns:a",
            "http://schemas.openxmlformats.org/drawingml/2006/main",
        );
        root.set_attr(
            "xmlns:r",
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
        );
        root.set_attr(
            "xmlns:p",
            "http://schemas.openxmlformats.org/presentationml/2006/main",
        );
        root.set_attr("type", kind.ooxml_type_code());
        root.set_attr("preserve", "1");

        let mut csld = XmlElement::new("p:cSld");
        csld.set_attr("name", display_name);
        let mut sp_tree = XmlElement::new("p:spTree");
        let mut nv_grp = XmlElement::new("p:nvGrpSpPr");
        let mut cnv = XmlElement::new("p:cNvPr");
        cnv.set_attr("id", "1");
        cnv.set_attr("name", "");
        nv_grp.children.push(XmlNode::Element(cnv));
        nv_grp
            .children
            .push(XmlNode::Element(XmlElement::new("p:cNvGrpSpPr")));
        nv_grp
            .children
            .push(XmlNode::Element(XmlElement::new("p:nvPr")));
        sp_tree.children.push(XmlNode::Element(nv_grp));

        let mut grp_pr = XmlElement::new("p:grpSpPr");
        let mut xfrm = XmlElement::new("a:xfrm");
        for &(tag, a1, a2) in &[
            ("a:off", "x", "y"),
            ("a:ext", "cx", "cy"),
            ("a:chOff", "x", "y"),
            ("a:chExt", "cx", "cy"),
        ] {
            let mut el = XmlElement::new(tag);
            el.set_attr(a1, "0");
            el.set_attr(a2, "0");
            xfrm.children.push(XmlNode::Element(el));
        }
        grp_pr.children.push(XmlNode::Element(xfrm));
        sp_tree.children.push(XmlNode::Element(grp_pr));

        for ph_el in standard_layout_placeholder_elements(
            kind,
            self.slide_width.0,
            self.slide_height.0,
        ) {
            sp_tree.children.push(XmlNode::Element(ph_el));
        }
        csld.children.push(XmlNode::Element(sp_tree));
        root.children.push(XmlNode::Element(csld));

        let mut clr_ovr = XmlElement::new("p:clrMapOvr");
        clr_ovr
            .children
            .push(XmlNode::Element(XmlElement::new("a:masterClrMapping")));
        root.children.push(XmlNode::Element(clr_ovr));

        let layout_doc = XmlDocument {
            declaration: Some(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>".to_string(),
            ),
            root,
        };
        tx.write_part(
            &self.package,
            &layout_path,
            serialize_xml(&layout_doc).into_bytes(),
        );

        let master_fname = target_master
            .part_path
            .rsplit('/')
            .next()
            .unwrap_or("slideMaster1.xml");
        let layout_rels_xml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n  <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster\" Target=\"../slideMasters/{}\"/>\n</Relationships>",
            master_fname
        );
        tx.write_part(
            &self.package,
            &rels_path_for(&layout_path),
            layout_rels_xml.into_bytes(),
        );

        let mut master_live_rels = read_rels_map(&self.package, &target_master.part_path);
        let rel_id_on_master = append_slide_relationship(
            &self.package,
            &mut tx,
            &target_master.part_path,
            &mut master_live_rels,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout",
            &format!("../slideLayouts/slideLayout{}.xml", layout_num),
            &layout_path,
        )?;

        let master_raw = tx
            .read_current(&self.package, &target_master.part_path)
            .ok_or_else(|| {
                EngineError::Opc(OpcError::PartNotFound(target_master.part_path.clone()))
            })?
            .to_vec();
        let mut master_doc = parse_xml(
            std::str::from_utf8(&master_raw)
                .map_err(|_| EngineError::MissingStructure("non-utf8 slideMaster xml"))?,
        )?;
        let mut max_lid = 2_147_483_649u64 + (layout_num as u64);
        if let Some(lst) = master_doc.root.find_child("sldLayoutIdLst") {
            for item in lst.child_elements() {
                if let Some(v) = item.attr("id").and_then(|s| s.parse::<u64>().ok()) {
                    max_lid = max_lid.max(v + 1);
                }
            }
        } else {
            master_doc
                .root
                .children
                .push(XmlNode::Element(XmlElement::new("p:sldLayoutIdLst")));
        }
        if let Some(lst_mut) = master_doc.root.find_child_mut("sldLayoutIdLst") {
            let mut lid_el = XmlElement::new("p:sldLayoutId");
            lid_el.set_attr("id", max_lid.to_string());
            lid_el.set_attr("r:id", rel_id_on_master);
            lst_mut.children.push(XmlNode::Element(lid_el));
        }
        canonicalize_ooxml_element(&mut master_doc.root);
        tx.write_part(
            &self.package,
            &target_master.part_path,
            serialize_xml(&master_doc).into_bytes(),
        );

        ensure_override_ct(
            &self.package,
            &mut tx,
            &layout_path,
            "application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml",
        )?;

        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();

        self.slide_layouts()
            .into_iter()
            .find(|l| l.part_path == layout_path)
            .ok_or(EngineError::MissingStructure("created layout missing"))
    }

    pub fn add_slide_with_layout_info(
        &mut self,
        layout: &SlideLayoutInfo,
        clone_placeholders: bool,
    ) -> Result<usize, EngineError> {
        let layout_num = layout
            .part_path
            .rsplit('/')
            .next()
            .and_then(|f| f.strip_prefix("slideLayout"))
            .and_then(|f| f.strip_suffix(".xml"))
            .and_then(|d| d.parse::<usize>().ok())
            .unwrap_or(1);
        let slide_idx = self.add_slide(layout_num)?;
        if clone_placeholders {
            self.clone_layout_placeholders_to_slide(slide_idx)?;
        }
        Ok(slide_idx)
    }

    pub fn set_slide_layout(
        &mut self,
        slide_index: usize,
        layout_part_path: &str,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        if self.package.get_part(layout_part_path).is_none() {
            return Err(EngineError::Opc(OpcError::PartNotFound(
                layout_part_path.to_string(),
            )));
        }
        let layout_fname = layout_part_path
            .rsplit('/')
            .next()
            .ok_or(EngineError::MissingStructure("invalid layout path"))?;
        let rel_target = format!("../slideLayouts/{}", layout_fname);
        let rpath = rels_path_for(&slide_path);
        let mut tx = PartTransaction::new();
        let mut rdoc = match self.package.get_part_str(&rpath) {
            Ok(s) => parse_xml(s)?,
            Err(_) => {
                let mut root = XmlElement::new("Relationships");
                root.set_attr(
                    "xmlns",
                    "http://schemas.openxmlformats.org/package/2006/relationships",
                );
                XmlDocument {
                    declaration: Some(
                        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>".to_string(),
                    ),
                    root,
                }
            }
        };
        let mut updated = false;
        for child in &mut rdoc.root.children {
            if let XmlNode::Element(rel) = child {
                if rel.local_name() == "Relationship"
                    && rel
                        .attr("Type")
                        .map_or(false, |t| t.ends_with("/slideLayout"))
                {
                    rel.set_attr("Target", rel_target.clone());
                    updated = true;
                    break;
                }
            }
        }
        if !updated {
            let mut next_num = 1usize;
            while rdoc.root.child_elements().any(|r| {
                r.attr("Id")
                    .map_or(false, |id| id == format!("rId{}", next_num))
            }) {
                next_num += 1;
            }
            let mut rel = XmlElement::new("Relationship");
            rel.set_attr("Id", format!("rId{}", next_num));
            rel.set_attr(
                "Type",
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout",
            );
            rel.set_attr("Target", rel_target);
            rdoc.root.children.push(XmlNode::Element(rel));
        }
        tx.write_part(&self.package, &rpath, serialize_xml(&rdoc).into_bytes());
        let committed = tx.finish(&mut self.package);
        self.slide_cache.borrow_mut().remove(&slide_index);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn set_master_theme_palette(
        &mut self,
        master_index: usize,
        palette: &CustomThemePaletteSpec,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let masters = self.slide_masters();
        let target = masters
            .get(master_index)
            .ok_or(EngineError::MissingStructure("master_index out of bounds"))?;
        let theme_path = target
            .theme_part_path
            .clone()
            .unwrap_or_else(|| "ppt/theme/theme1.xml".to_string());

        let hex = |c: RgbColor| format!("{:02X}{:02X}{:02X}", c.r, c.g, c.b);
        let theme_xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="{name}">
  <a:themeElements>
    <a:clrScheme name="{name}">
      <a:dk1><a:srgbClr val="{dk1}"/></a:dk1>
      <a:lt1><a:srgbClr val="{lt1}"/></a:lt1>
      <a:dk2><a:srgbClr val="{dk2}"/></a:dk2>
      <a:lt2><a:srgbClr val="{lt2}"/></a:lt2>
      <a:accent1><a:srgbClr val="{a1}"/></a:accent1>
      <a:accent2><a:srgbClr val="{a2}"/></a:accent2>
      <a:accent3><a:srgbClr val="{a3}"/></a:accent3>
      <a:accent4><a:srgbClr val="{a4}"/></a:accent4>
      <a:accent5><a:srgbClr val="{a5}"/></a:accent5>
      <a:accent6><a:srgbClr val="{a6}"/></a:accent6>
      <a:hlink><a:srgbClr val="{hl}"/></a:hlink>
      <a:folHlink><a:srgbClr val="{fhl}"/></a:folHlink>
    </a:clrScheme>
    <a:fontScheme name="{name}">
      <a:majorFont><a:latin typeface="{maj}"/></a:majorFont>
      <a:minorFont><a:latin typeface="{min}"/></a:minorFont>
    </a:fontScheme>
    <a:fmtScheme name="{name}">
      <a:fillStyleLst>
        <a:solidFill><a:schemeClr val="phClr"/></a:solidFill>
        <a:solidFill><a:schemeClr val="phClr"><a:tint val="95000"/></a:schemeClr></a:solidFill>
        <a:solidFill><a:schemeClr val="phClr"><a:shade val="85000"/></a:schemeClr></a:solidFill>
      </a:fillStyleLst>
      <a:lnStyleLst>
        <a:ln w="9525"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln>
        <a:ln w="19050"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln>
        <a:ln w="25400"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln>
      </a:lnStyleLst>
      <a:effectStyleLst>
        <a:effectStyle><a:effectLst/></a:effectStyle>
      </a:effectStyleLst>
      <a:bgFillStyleLst>
        <a:solidFill><a:schemeClr val="phClr"/></a:solidFill>
        <a:solidFill><a:schemeClr val="phClr"><a:tint val="95000"/></a:schemeClr></a:solidFill>
        <a:solidFill><a:schemeClr val="phClr"><a:shade val="80000"/></a:schemeClr></a:solidFill>
      </a:bgFillStyleLst>
    </a:fmtScheme>
  </a:themeElements>
</a:theme>"#,
            name = palette.name,
            dk1 = hex(palette.dk1),
            lt1 = hex(palette.lt1),
            dk2 = hex(palette.dk2),
            lt2 = hex(palette.lt2),
            a1 = hex(palette.accent1),
            a2 = hex(palette.accent2),
            a3 = hex(palette.accent3),
            a4 = hex(palette.accent4),
            a5 = hex(palette.accent5),
            a6 = hex(palette.accent6),
            hl = hex(palette.hlink),
            fhl = hex(palette.fol_hlink),
            maj = palette.major_latin_font,
            min = palette.minor_latin_font,
        );

        let mut tx = PartTransaction::new();
        tx.write_part(&self.package, &theme_path, theme_xml.into_bytes());
        let committed = tx.finish(&mut self.package);
        self.slide_cache.borrow_mut().clear();
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }
}
